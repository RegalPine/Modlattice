//! 引用解析器（MLT-IMPL-05 §8）。
//!
//! ## 阶段 1 的支持范围
//!
//! §8 列出五类引用（Model / Requirement / Schema / Prototype / Project），并在末段
//! 规定「首期只实现 Model Reference 与 Schema Reference」。本模块因此把**五类都建进词表**
//! （否则协议侧无法区分「暂不支持」与「非法引用」），但只有前两类真正解析：
//! 其余三类返回 [`ReferenceProblem::UnsupportedKind`]，不会被静默放过。
//!
//! ## §8 末段的五个必答问题
//!
//! [`ReferenceProblem`] 的每个变体对应其中一问，一问一答、语义互不重叠：
//!
//! | §8 问题 | 变体 | 分类 |
//! |---|---|---|
//! | 是否存在 | `Missing` | NotFound |
//! | 是否可访问 | `Inaccessible` | Authorization |
//! | 是否版本匹配 | `VersionMismatch` | Compatibility |
//! | 是否允许跨 Workspace | `CrossWorkspaceDenied` | Authorization |
//! | 是否存在循环依赖 | `Cyclic` | Conflict |
//!
//! **「不存在」与「不可访问」必须是两条语义**（§8 末句、IMPL-01 §7.4 第 4 条）：
//! 合并回答会泄露不可访问资源的存在性，反之则让调用方无法区分「该找别人授权」与「目标已删除」。
//! 本模块因此在类型层就把两者分开，`tests/reference_resolution.rs` 逐条断言分类与码都不同。
//!
//! ## 引用文本必须钉定版本
//!
//! 语法见 [`parse_reference`]：`model://<uuid>?revision=<uuid>`、`?version=<uuid>`、
//! `schema://<uuid>?version=<标签>`。**不存在** `?revision=latest` 或省略 pin 的形态——
//! MLT-IMPL-04 §7.3 与 §6.2 的「不得自动选最新」在文本层就被语法排除。

use std::collections::BTreeMap;

use modlattice_kernel::{ModelId, RevisionId, SchemaId, VersionId, WorkspaceId};
use modlattice_model::{ModelReference, SchemaReference, SchemaVersion};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{SchemaFailure, SchemaResult};

/// 引用文本里表示「未钉定」的保留字，出现即拒。
pub const FORBIDDEN_LATEST: &str = "latest";

/// 引用目标类别（§8 五类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReferenceKind {
    /// 模型引用。
    Model,
    /// 需求引用（阶段 1 不解析）。
    Requirement,
    /// Schema 引用。
    Schema,
    /// 原型引用（阶段 1 不解析）。
    Prototype,
    /// 项目引用（阶段 1 不解析）。
    Project,
}

impl ReferenceKind {
    /// 文本前缀（`model://` 里的 scheme）。
    pub fn scheme(self) -> &'static str {
        match self {
            ReferenceKind::Model => "model",
            ReferenceKind::Requirement => "requirement",
            ReferenceKind::Schema => "schema",
            ReferenceKind::Prototype => "prototype",
            ReferenceKind::Project => "project",
        }
    }

    /// 五类词表。
    pub const ALL: [ReferenceKind; 5] = [
        ReferenceKind::Model,
        ReferenceKind::Requirement,
        ReferenceKind::Schema,
        ReferenceKind::Prototype,
        ReferenceKind::Project,
    ];

    /// 阶段 1 是否可解析。
    pub fn is_supported(self) -> bool {
        matches!(self, ReferenceKind::Model | ReferenceKind::Schema)
    }

    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ReferenceKind::Model => "MODEL",
            ReferenceKind::Requirement => "REQUIREMENT",
            ReferenceKind::Schema => "SCHEMA",
            ReferenceKind::Prototype => "PROTOTYPE",
            ReferenceKind::Project => "PROJECT",
        }
    }
}

/// 已解析的引用（保留 F3 的正式引用类型，不复造结构）。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ParsedReference {
    /// 指向某模型确定状态的引用。
    Model(ModelReference),
    /// 指向某 Schema 确定版本的引用。
    Schema(SchemaReference),
    /// 词表内但阶段 1 不解析的类别（保留原文用于诊断）。
    Unsupported {
        /// 目标类别。
        kind: ReferenceKind,
        /// 原始文本。
        text: String,
    },
}

impl ParsedReference {
    /// 目标类别。
    pub fn kind(&self) -> ReferenceKind {
        match self {
            ParsedReference::Model(_) => ReferenceKind::Model,
            ParsedReference::Schema(_) => ReferenceKind::Schema,
            ParsedReference::Unsupported { kind, .. } => *kind,
        }
    }

    /// 规范化文本（进摘要与诊断；等价写法收敛到同一串）。
    pub fn to_text(&self) -> String {
        match self {
            ParsedReference::Model(reference) => match reference.target() {
                modlattice_model::PinnedTarget::Revision(id) => format!(
                    "model://{}?revision={}",
                    reference.model_id().to_text(),
                    id.to_text()
                ),
                modlattice_model::PinnedTarget::Version(id) => format!(
                    "model://{}?version={}",
                    reference.model_id().to_text(),
                    id.to_text()
                ),
            },
            ParsedReference::Schema(reference) => format!(
                "schema://{}?version={}",
                reference.schema_id().to_text(),
                reference.version()
            ),
            ParsedReference::Unsupported { text, .. } => text.clone(),
        }
    }
}

/// 解析引用文本（不做可达性判断，只判语法与钉定）。
///
/// 语法错误一律 `InvalidDefinition`；出现 `latest` 同样按语法错误处理——
/// 「指向最新」在本系统里不是一个可表达的引用（§6.2）。
pub fn parse_reference(text: &str) -> SchemaResult<ParsedReference> {
    let bad = |reason: &str| {
        SchemaFailure::InvalidDefinition.error_at(
            "ReferenceResolver",
            format!("引用 `{text}` {reason}"),
            "$.reference",
        )
    };
    let Some((scheme, rest)) = text.split_once("://") else {
        return Err(bad("缺少 `scheme://` 前缀"));
    };
    let kind = ReferenceKind::ALL
        .into_iter()
        .find(|kind| kind.scheme() == scheme)
        .ok_or_else(|| bad("使用了不支持的 scheme"))?;
    if !kind.is_supported() {
        return Ok(ParsedReference::Unsupported {
            kind,
            text: text.to_string(),
        });
    }
    let Some((identity, query)) = rest.split_once('?') else {
        return Err(bad("缺少版本钉定（`?revision=` / `?version=`）"));
    };
    if identity.contains('/') {
        // POC-02 曾允许 `model://<uuid>/<element>`；正式口径改用 F3 的钉定引用，
        // 元素级定位由实例内容承载，不再混进引用文本。
        return Err(bad("含元素路径片段（元素定位不写进引用文本）"));
    }
    let mut pins: BTreeMap<&str, &str> = BTreeMap::new();
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let Some((key, value)) = pair.split_once('=') else {
            return Err(bad("查询片段不是 `k=v` 形式"));
        };
        if pins.insert(key, value).is_some() {
            return Err(bad("同一钉定键重复出现"));
        }
    }
    match kind {
        ReferenceKind::Model => {
            let model_id = ModelId::parse(identity).map_err(|_| bad("模型身份不是合法 UUID"))?;
            if let Some(revision) = pins.get("revision") {
                if *revision == FORBIDDEN_LATEST {
                    return Err(bad("以 `latest` 指定修订"));
                }
                let revision_id =
                    RevisionId::parse(revision).map_err(|_| bad("修订身份不是合法 UUID"))?;
                return Ok(ParsedReference::Model(ModelReference::to_revision(
                    model_id,
                    revision_id,
                )));
            }
            if let Some(version) = pins.get("version") {
                if *version == FORBIDDEN_LATEST {
                    return Err(bad("以 `latest` 指定版本"));
                }
                let version_id =
                    VersionId::parse(version).map_err(|_| bad("版本身份不是合法 UUID"))?;
                return Ok(ParsedReference::Model(ModelReference::to_version(
                    model_id, version_id,
                )));
            }
            Err(bad("必须同时给出模型身份与 revision/version 之一"))
        }
        ReferenceKind::Schema => {
            let schema_id =
                SchemaId::parse(identity).map_err(|_| bad("Schema 身份不是合法 UUID"))?;
            let Some(version) = pins.get("version") else {
                return Err(bad("Schema 引用必须带 `?version=`"));
            };
            if *version == FORBIDDEN_LATEST {
                return Err(bad("以 `latest` 指定版本"));
            }
            let label = SchemaVersion::new(version).map_err(|_| bad("版本标签不合法"))?;
            Ok(ParsedReference::Schema(SchemaReference::new(
                schema_id, label,
            )))
        }
        other => Ok(ParsedReference::Unsupported {
            kind: other,
            text: text.to_string(),
        }),
    }
}

/// §8 五问中判定不通过的答案。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceProblem {
    /// 目标不存在。
    Missing,
    /// 目标存在但调用方无权访问。
    Inaccessible,
    /// 目标存在但钉定的版本/修订不匹配。
    VersionMismatch,
    /// 目标在别的 Workspace 且未获准跨域。
    CrossWorkspaceDenied,
    /// 引用链成环。
    Cyclic,
    /// 类别在阶段 1 不支持解析。
    UnsupportedKind,
}

impl ReferenceProblem {
    /// 对应的错误场景（分类与码由此决定，调用方不得自行改）。
    pub fn failure(self) -> SchemaFailure {
        match self {
            ReferenceProblem::Missing => SchemaFailure::TargetNotFound,
            // 不可访问与跨域都是授权语义，但 §8 把它们算作两问，消息里分别说明。
            ReferenceProblem::Inaccessible | ReferenceProblem::CrossWorkspaceDenied => {
                SchemaFailure::AccessDenied
            }
            ReferenceProblem::VersionMismatch => SchemaFailure::VersionUnavailable,
            ReferenceProblem::Cyclic => SchemaFailure::Incompatible,
            ReferenceProblem::UnsupportedKind => SchemaFailure::Incompatible,
        }
    }

    /// §8 五问的对应条目（进诊断消息，便于对照规范验收）。
    pub fn question(self) -> &'static str {
        match self {
            ReferenceProblem::Missing => "目标是否存在",
            ReferenceProblem::Inaccessible => "目标是否可访问",
            ReferenceProblem::VersionMismatch => "版本是否匹配",
            ReferenceProblem::CrossWorkspaceDenied => "是否允许跨 Workspace",
            ReferenceProblem::Cyclic => "是否存在循环依赖",
            ReferenceProblem::UnsupportedKind => "阶段 1 是否支持该引用类别",
        }
    }

    /// 产出带定位的领域错误。
    pub fn error(self, reference: &str) -> modlattice_kernel::DomainError {
        self.failure().error_at(
            "ReferenceResolver",
            format!(
                "引用 `{reference}` 未通过「{}」判定：{}",
                self.question(),
                self.detail()
            ),
            "$.reference",
        )
    }

    fn detail(self) -> &'static str {
        match self {
            ReferenceProblem::Missing => "目标不存在",
            ReferenceProblem::Inaccessible => "目标存在但当前调用方不可访问",
            ReferenceProblem::VersionMismatch => "钉定的版本/修订不可用",
            ReferenceProblem::CrossWorkspaceDenied => "跨 Workspace 引用未获准",
            ReferenceProblem::Cyclic => "引用链中出现环",
            ReferenceProblem::UnsupportedKind => "该类别在阶段 1 未实现解析",
        }
    }
}

/// 解析成功后的目标摘要。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTarget {
    /// 目标类别。
    pub kind: ReferenceKind,
    /// 目标身份文本。
    pub identity: String,
    /// 目标所在 Workspace（`None` 表示全局资产）。
    pub workspace_id: Option<WorkspaceId>,
}

/// 解析结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReferenceOutcome {
    /// 五问全部通过。
    Resolved(ResolvedTarget),
    /// 某一问未通过。
    Unresolvable(ReferenceProblem),
}

impl ReferenceOutcome {
    /// 是否解析成功。
    pub fn is_resolved(&self) -> bool {
        matches!(self, ReferenceOutcome::Resolved(_))
    }

    /// 成功时取目标。
    pub fn target(&self) -> Option<&ResolvedTarget> {
        match self {
            ReferenceOutcome::Resolved(target) => Some(target),
            ReferenceOutcome::Unresolvable(_) => None,
        }
    }
}

/// 解析请求。
#[derive(Debug, Clone)]
pub struct ReferenceRequest {
    /// 已解析的引用。
    pub reference: ParsedReference,
    /// 调用方所在 Workspace（跨域判定输入）。
    pub actor_workspace: Option<WorkspaceId>,
    /// 是否允许跨 Workspace（由上层授权决策给出，解析器不自行放宽）。
    pub allow_cross_workspace: bool,
    /// 已访问过的引用文本（环检测输入）。
    pub visited: Vec<String>,
}

impl ReferenceRequest {
    /// 从引用构造（无跨域许可、无历史链）。
    pub fn new(reference: ParsedReference) -> Self {
        Self {
            reference,
            actor_workspace: None,
            allow_cross_workspace: false,
            visited: Vec::new(),
        }
    }

    /// 设置调用方 Workspace。
    pub fn in_workspace(mut self, workspace: WorkspaceId) -> Self {
        self.actor_workspace = Some(workspace);
        self
    }

    /// 允许跨 Workspace。
    pub fn allow_cross_workspace(mut self, allow: bool) -> Self {
        self.allow_cross_workspace = allow;
        self
    }

    /// 追加已访问链。
    pub fn visited(mut self, visited: Vec<String>) -> Self {
        self.visited = visited;
        self
    }
}

/// 引用解析端口。
///
/// 阶段 1 由装配层提供内存目录实现；F5 之后由 repository 提供持久化实现，
/// **端口形状不变**（IMPL-05 §12 的「Runtime 不依赖具体数据库」由此保证）。
pub trait ReferenceResolver: Send + Sync {
    /// 解析一个引用，回答 §8 的五问。
    fn resolve(&self, request: &ReferenceRequest) -> ReferenceOutcome;
}

/// 收集实例里所有形如 `<scheme>://…` 的字符串（引用候选）。
///
/// 引擎的 Reference 层与 §7.1 的「引用解析准备」阶段共用这一份实现：
/// 两处都必须**不漏报**，否则同一实例在解析与验证两个环节看到的引用集合会不一致。
pub fn collect_reference_candidates(node: &Value, path: &str, out: &mut Vec<(String, String)>) {
    match node {
        Value::Object(map) => {
            for (key, value) in map {
                collect_reference_candidates(value, &format!("{path}.{key}"), out);
            }
        }
        Value::Array(items) => {
            for (index, value) in items.iter().enumerate() {
                collect_reference_candidates(value, &format!("{path}[{index}]"), out);
            }
        }
        Value::String(text) if is_reference_text(text) => {
            out.push((path.to_string(), text.clone()));
        }
        _ => {}
    }
}

/// 是否是带已知名词表前缀的引用文本。
pub fn is_reference_text(text: &str) -> bool {
    ReferenceKind::ALL
        .iter()
        .map(|kind| kind.scheme())
        .any(|scheme| {
            text.strip_prefix(scheme)
                .is_some_and(|rest| rest.starts_with("://"))
        })
}

/// 目录条目（内存实现的登记内容）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryEntry {
    /// 目标所在 Workspace（`None` 表示全局资产）。
    pub workspace_id: Option<WorkspaceId>,
    /// 当前调用方是否可访问。
    pub accessible: bool,
    /// 钉定的版本/修订是否可用。
    pub version_available: bool,
}

impl DirectoryEntry {
    /// 一个可见、版本齐备的条目。
    pub fn available(workspace_id: Option<WorkspaceId>) -> Self {
        Self {
            workspace_id,
            accessible: true,
            version_available: true,
        }
    }
}

/// 阶段 1 的内存目录实现（装配层与测试用）。
#[derive(Debug, Clone, Default)]
pub struct DirectoryReferenceResolver {
    entries: BTreeMap<String, DirectoryEntry>,
}

impl DirectoryReferenceResolver {
    /// 空目录。
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记目标（键为引用的规范化文本），消费式链式构造。
    pub fn with_entry(mut self, reference: &ParsedReference, entry: DirectoryEntry) -> Self {
        self.entries.insert(reference.to_text(), entry);
        self
    }

    /// 已登记数量。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl ReferenceResolver for DirectoryReferenceResolver {
    fn resolve(&self, request: &ReferenceRequest) -> ReferenceOutcome {
        let reference = &request.reference;
        let kind = reference.kind();
        if !kind.is_supported() {
            return ReferenceOutcome::Unresolvable(ReferenceProblem::UnsupportedKind);
        }
        let text = reference.to_text();
        // 环检测先看链：成环时不再报告存在性，避免把环伪装成「找不到」。
        if request.visited.iter().any(|seen| seen == &text) {
            return ReferenceOutcome::Unresolvable(ReferenceProblem::Cyclic);
        }
        let Some(entry) = self.entries.get(&text) else {
            return ReferenceOutcome::Unresolvable(ReferenceProblem::Missing);
        };
        if !entry.accessible {
            return ReferenceOutcome::Unresolvable(ReferenceProblem::Inaccessible);
        }
        if !entry.version_available {
            return ReferenceOutcome::Unresolvable(ReferenceProblem::VersionMismatch);
        }
        if entry.workspace_id.is_some()
            && request.actor_workspace.is_some()
            && entry.workspace_id != request.actor_workspace
            && !request.allow_cross_workspace
        {
            return ReferenceOutcome::Unresolvable(ReferenceProblem::CrossWorkspaceDenied);
        }
        let identity = match reference {
            ParsedReference::Model(model) => model.model_id().to_text(),
            ParsedReference::Schema(schema) => schema.schema_id().to_text(),
            ParsedReference::Unsupported { .. } => unreachable!("上面已排除"),
        };
        ReferenceOutcome::Resolved(ResolvedTarget {
            kind,
            identity,
            workspace_id: entry.workspace_id,
        })
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn uuid(tail: u8) -> String {
        format!("00000000-0000-4000-8000-0000000000{tail:02x}")
    }

    fn model_pin() -> String {
        format!("model://{}?revision={}", uuid(1), uuid(2))
    }

    fn schema_pin() -> String {
        format!("schema://{}?version=1.0.0", uuid(3))
    }

    #[test]
    fn both_supported_kinds_round_trip_through_the_grammar() {
        let model = parse_reference(&model_pin()).unwrap();
        assert_eq!(model.kind(), ReferenceKind::Model);
        assert_eq!(model.to_text(), model_pin());
        let schema = parse_reference(&schema_pin()).unwrap();
        assert_eq!(schema.kind(), ReferenceKind::Schema);
        assert_eq!(schema.to_text(), schema_pin());
        // version 形式的模型引用同样可用。
        let pinned = format!("model://{}?version={}", uuid(1), uuid(4));
        let parsed = parse_reference(&pinned).unwrap();
        assert_eq!(parsed.to_text(), pinned);
        assert!(matches!(parsed, ParsedReference::Model(_)));
    }

    #[test]
    fn every_unpinned_or_latest_form_is_a_syntax_error() {
        let candidates = [
            format!("model://{}", uuid(1)),
            format!("model://{}?revision=latest", uuid(1)),
            format!("model://{}?version=latest", uuid(1)),
            format!("schema://{}", uuid(3)),
            "schema://…?version=latest".to_string(),
            format!(
                "model://{}?revision={}&revision={}",
                uuid(1),
                uuid(2),
                uuid(5)
            ),
            format!("model://{}/element-7?revision={}", uuid(1), uuid(2)),
            format!("weird://{}/x", uuid(1)),
            "订单模型 v2".to_string(),
        ];
        for text in candidates {
            let error = parse_reference(&text).expect_err("{text} 必须被拒");
            assert_eq!(error.category, ErrorCategory::Validation, "{text}");
            assert_eq!(error.code, code::INVALID_ARGUMENT, "{text}");
            assert_eq!(error.path.as_deref(), Some("$.reference"), "{text}");
        }
    }

    #[test]
    fn the_other_three_kinds_are_named_but_unsupported() {
        // 词表完整（五类），解析范围是前两：其余明确报「阶段 1 未实现」。
        assert_eq!(ReferenceKind::ALL.len(), 5);
        assert!(!ReferenceKind::Requirement.is_supported());
        assert!(!ReferenceKind::Prototype.is_supported());
        assert!(!ReferenceKind::Project.is_supported());
        for kind in [
            ReferenceKind::Requirement,
            ReferenceKind::Prototype,
            ReferenceKind::Project,
        ] {
            let text = format!("{}://{}", kind.scheme(), uuid(6));
            let parsed = parse_reference(&text).unwrap();
            assert_eq!(parsed.kind(), kind);
            assert!(matches!(parsed, ParsedReference::Unsupported { .. }));
            let resolver = DirectoryReferenceResolver::new();
            let outcome = resolver.resolve(&ReferenceRequest::new(parsed));
            assert_eq!(
                outcome,
                ReferenceOutcome::Unresolvable(ReferenceProblem::UnsupportedKind)
            );
            let error = ReferenceProblem::UnsupportedKind.error(&text);
            assert_eq!(error.category, ErrorCategory::Compatibility);
            assert_eq!(error.code, code::INCOMPATIBLE_ASSET);
        }
    }

    #[test]
    fn missing_and_inaccessible_are_different_answers() {
        // §8 末句：NotFound 与权限拒绝保持不同语义。
        let resolver = DirectoryReferenceResolver::new().with_entry(
            &parse_reference(&model_pin()).unwrap(),
            DirectoryEntry {
                workspace_id: None,
                accessible: false,
                version_available: true,
            },
        );
        let present = resolver.resolve(&ReferenceRequest::new(
            parse_reference(&model_pin()).unwrap(),
        ));
        assert_eq!(
            present,
            ReferenceOutcome::Unresolvable(ReferenceProblem::Inaccessible)
        );
        let absent = resolver.resolve(&ReferenceRequest::new(
            parse_reference(&schema_pin()).unwrap(),
        ));
        assert_eq!(
            absent,
            ReferenceOutcome::Unresolvable(ReferenceProblem::Missing)
        );
        let denied = ReferenceProblem::Inaccessible.error(&model_pin());
        let missing = ReferenceProblem::Missing.error(&model_pin());
        assert_ne!(denied.category, missing.category);
        assert_ne!(denied.code, missing.code);
        assert_eq!(denied.category, ErrorCategory::Authorization);
        assert_eq!(missing.category, ErrorCategory::NotFound);
        // 两者的诊断文本都点明是五问中的哪一问。
        assert!(denied.message.contains("是否可访问"), "{}", denied.message);
        assert!(missing.message.contains("是否存在"), "{}", missing.message);
    }

    #[test]
    fn version_and_workspace_and_cycle_are_answered_separately() {
        let reference = parse_reference(&model_pin()).unwrap();
        let mine = WorkspaceId::parse(&uuid(10)).unwrap();
        let theirs = WorkspaceId::parse(&uuid(11)).unwrap();

        // 版本不匹配。
        let resolver = DirectoryReferenceResolver::new().with_entry(
            &reference,
            DirectoryEntry {
                workspace_id: None,
                accessible: true,
                version_available: false,
            },
        );
        assert_eq!(
            resolver.resolve(&ReferenceRequest::new(reference.clone())),
            ReferenceOutcome::Unresolvable(ReferenceProblem::VersionMismatch)
        );

        // 跨 Workspace。
        let resolver = DirectoryReferenceResolver::new()
            .with_entry(&reference, DirectoryEntry::available(Some(theirs)));
        assert_eq!(
            resolver.resolve(&ReferenceRequest::new(reference.clone()).in_workspace(mine)),
            ReferenceOutcome::Unresolvable(ReferenceProblem::CrossWorkspaceDenied)
        );
        assert!(
            resolver
                .resolve(
                    &ReferenceRequest::new(reference.clone())
                        .in_workspace(mine)
                        .allow_cross_workspace(true)
                )
                .is_resolved()
        );
        // 全局资产（workspace 为 None）不受跨域限制。
        let global = DirectoryReferenceResolver::new()
            .with_entry(&reference, DirectoryEntry::available(None));
        assert!(
            global
                .resolve(&ReferenceRequest::new(reference.clone()).in_workspace(mine))
                .is_resolved()
        );

        // 循环依赖。
        let text = reference.to_text();
        let outcome = resolver.resolve(
            &ReferenceRequest::new(reference.clone())
                .in_workspace(theirs)
                .visited(vec![text.clone(), "model://…".to_string()])
                .allow_cross_workspace(true),
        );
        assert_eq!(
            outcome,
            ReferenceOutcome::Unresolvable(ReferenceProblem::Cyclic)
        );
        assert_eq!(
            ReferenceProblem::Cyclic.error(&text).code,
            code::INCOMPATIBLE_ASSET
        );
    }

    #[test]
    fn resolved_target_reports_kind_identity_and_workspace() {
        let reference = parse_reference(&schema_pin()).unwrap();
        let workspace = WorkspaceId::parse(&uuid(12)).unwrap();
        let resolver = DirectoryReferenceResolver::new()
            .with_entry(&reference, DirectoryEntry::available(Some(workspace)));
        let outcome = resolver.resolve(&ReferenceRequest::new(reference));
        let target = outcome.target().expect("应解析成功");
        assert_eq!(target.kind, ReferenceKind::Schema);
        assert_eq!(target.identity, uuid(3));
        assert_eq!(target.workspace_id, Some(workspace));
        assert_eq!(resolver.len(), 1);
    }
}
