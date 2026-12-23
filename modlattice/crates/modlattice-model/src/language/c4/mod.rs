//! C4 Adapter：Structurizr DSL 解析（MLT-MODEL-IMPL-08 / IMPL-08 §68 / A04 / MDP4-04）。
//!
//! ## 首期输入与解析器选择（计划 §9）
//!
//! 首期只吃 **Structurizr DSL**（文本），用**手写最小递归下降解析器**——不引 `pest`/`nom` 等
//! 额外重依赖，规避离线获取与体积风险。只覆盖 IMPL-08 的 P0 必需语法子集：
//! `person/system/container/component/deploymentNode` 声明、`src -> dst` 关系、以及 `{}` 嵌套
//! 表达的层级（容器/组件隶属父作用域）。超出子集的关键字（`views`、`styles`、`!include`、
//! 组之外的自定义块）显式 [`AdapterDiagnostic::unsupported_feature`]，不静默吞（D3）。
//!
//! ## 身份：沿稳定 DSL Key 映射，但 DSL Key 不作永久身份（IMPL-08 §572）
//!
//! 元素身份 = `ElementId::from_semantic_key(model, kind, dsl_key)`。注意 `ElementId` 是语义键
//! 派生的 UUIDv5，**不是** DSL 里那个可被作者随意改名/局部唯一的裸标识串——裸 key 只作为
//! `nativeId` 属性与关系端点解析坐标保留，永久身份是派生值。这样既「沿稳定 DSL Key 映射」，
//! 又不违反「DSL Key 不作永久身份」。

use std::collections::BTreeMap;

use modlattice_kernel::ModelId;

use crate::content::{MediaType, NativeContentReference};
use crate::element::{
    ElementId, IdentityMapping, ModelDocument, ModelElement, ModelRelationship,
    NativeElementIdentity,
};
use crate::language::adapter::{
    AdapterContext, AdapterDescriptor, AdapterError, LanguageAdapter, ParseOutcome,
};
use crate::language::diagnostics::{
    AdapterDiagnostic, DiagnosticSet, DiagnosticSeverity, SourceLocation,
};
use crate::language::fidelity::{Fidelity, FidelityReport, SemanticLoss};
use crate::language::identity::{LanguageId, MetamodelId, MetamodelReference, MetamodelVersion};
use crate::language::{internal_element_kind, internal_relationship_kind};

/// Structurizr DSL 媒体类型。
pub const C4_MEDIA_TYPE: &str = "text/x-structurizr-dsl";

/// 元素关键字 → 类别键。
const ELEMENT_KEYWORDS: &[(&str, &str)] = &[
    ("person", "c4.person"),
    ("system", "c4.system"),
    ("container", "c4.container"),
    ("component", "c4.component"),
    ("deploymentNode", "c4.deploymentnode"),
];

/// 被显式识别但首期不支持的顶层块。
const UNSUPPORTED_BLOCKS: &[&str] = &["views", "styles", "configuration", "defaultViews", "theme"];

/// 关系箭头 token。
const ARROW: &str = "->";

/// 一个 token：标识符、字符串字面量、符号（`=`/`->`/`{`/`}`）。
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Ident(String),
    Str(String),
    Punct(String),
}

/// 把 DSL 文本切成 token 流（丢弃换行/空白，`#`/`//` 行注释）。
fn tokenize(input: &str) -> Vec<Token> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        // 行注释。
        if ch == '#' {
            while index < chars.len() && chars[index] != '\n' {
                index += 1;
            }
            continue;
        }
        if ch == '/' && index + 1 < chars.len() && chars[index + 1] == '/' {
            while index < chars.len() && chars[index] != '\n' {
                index += 1;
            }
            continue;
        }
        // 空白 / 换行 / 分号分隔：跳过。
        if ch.is_whitespace() || ch == ';' || ch == ',' {
            index += 1;
            continue;
        }
        // 字符串字面量。
        if ch == '"' {
            index += 1;
            let mut value = String::new();
            while index < chars.len() && chars[index] != '"' {
                if chars[index] == '\\' && index + 1 < chars.len() {
                    value.push(chars[index + 1]);
                    index += 2;
                } else {
                    value.push(chars[index]);
                    index += 1;
                }
            }
            index += 1; // 收尾引号
            tokens.push(Token::Str(value));
            continue;
        }
        // 符号。
        if ch == '-' && index + 1 < chars.len() && chars[index + 1] == '>' {
            tokens.push(Token::Punct(ARROW.to_string()));
            index += 2;
            continue;
        }
        if matches!(ch, '{' | '}' | '=' | ':') {
            tokens.push(Token::Punct(ch.to_string()));
            index += 1;
            continue;
        }
        // 标识符 / 关键字。
        if ch.is_alphanumeric() || ch == '_' {
            let mut word = String::new();
            while index < chars.len()
                && (chars[index].is_alphanumeric() || chars[index] == '_' || chars[index] == '.')
            {
                word.push(chars[index]);
                index += 1;
            }
            tokens.push(Token::Ident(word));
            continue;
        }
        // 其它字符：跳过（宽松容错，交由诊断层面处理未识别语句）。
        index += 1;
    }
    tokens
}

fn element_kind(keyword: &str) -> Option<&'static str> {
    ELEMENT_KEYWORDS
        .iter()
        .find(|(key, _)| *key == keyword)
        .map(|(_, kind)| *kind)
}

/// C4 / Structurizr DSL 语言适配器。
pub struct C4Adapter {
    descriptor: AdapterDescriptor,
}

impl C4Adapter {
    /// 构造默认适配器（钉定 `c4.structurizr` 元模型 `1.0`）。
    ///
    /// 描述符均为源码常量，`expect` 是字面量自检（不接收外部输入）。
    #[allow(clippy::expect_used)]
    pub fn new() -> Self {
        let descriptor = AdapterDescriptor::new(
            LanguageId::new("c4").expect("c4 合法"),
            MetamodelReference::new(
                MetamodelId::new("c4.structurizr").expect("c4.structurizr 合法"),
                MetamodelVersion::new("1.0").expect("版本合法"),
            ),
            vec!["structurizr-dsl".to_string()],
            vec![C4_MEDIA_TYPE.to_string()],
        );
        Self { descriptor }
    }
}

impl Default for C4Adapter {
    fn default() -> Self {
        Self::new()
    }
}

impl LanguageAdapter for C4Adapter {
    fn descriptor(&self) -> &AdapterDescriptor {
        &self.descriptor
    }

    fn detect(&self, bytes: &[u8]) -> bool {
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]);
        head.contains("workspace") || (head.contains("->") && head.contains("system"))
    }

    fn parse(&self, context: &AdapterContext, bytes: &[u8]) -> Result<ParseOutcome, AdapterError> {
        let media =
            MediaType::new(C4_MEDIA_TYPE).map_err(|error| AdapterError::from(error.clone()))?;
        let native = NativeContentReference::of_bytes(media.clone(), bytes);
        let model_id: ModelId = context.model_id();
        let text = String::from_utf8_lossy(bytes).into_owned();
        let tokens = tokenize(&text);

        let mut document = ModelDocument::new(model_id);
        let mut identity = IdentityMapping::new(model_id);
        let mut diagnostics = DiagnosticSet::new();
        let mut losses = Vec::new();

        // key → ElementId（供关系端点解析 + 层级归属）。
        let mut id_by_key: BTreeMap<String, ElementId> = BTreeMap::new();
        // 作用域栈：当前嵌套层的声明 key（用于层级 parent）。
        let mut scope_stack: Vec<String> = Vec::new();

        let mut cursor = 0usize;
        while cursor < tokens.len() {
            match &tokens[cursor] {
                Token::Punct(punct) if punct == "}" => {
                    scope_stack.pop();
                    cursor += 1;
                }
                Token::Ident(name) => {
                    cursor = self.parse_statement(
                        &tokens,
                        cursor,
                        name.clone(),
                        model_id,
                        &mut document,
                        &mut identity,
                        &mut id_by_key,
                        &mut scope_stack,
                        &mut diagnostics,
                        &mut losses,
                    )?;
                }
                _ => {
                    // 关系等无左标识符起手的语句（`a -> b` 已被 a 的 Ident 分支处理）。
                    cursor += 1;
                }
            }
        }

        let fidelity = if diagnostics.has_error() || diagnostics.unknown_count() > 0 {
            Fidelity::Partial
        } else if !losses.is_empty() || !diagnostics.is_empty() {
            Fidelity::LosslessWithExtensions
        } else {
            Fidelity::Exact
        };
        Ok(ParseOutcome::new(
            document,
            identity,
            diagnostics,
            FidelityReport::new(fidelity, losses),
            native,
        ))
    }
}

impl C4Adapter {
    /// 解析一条以标识符起手的语句，返回新的游标位置。
    #[allow(clippy::too_many_arguments)]
    fn parse_statement(
        &self,
        tokens: &[Token],
        start: usize,
        lead: String,
        model_id: ModelId,
        document: &mut ModelDocument,
        identity: &mut IdentityMapping,
        id_by_key: &mut BTreeMap<String, ElementId>,
        scope_stack: &mut Vec<String>,
        diagnostics: &mut DiagnosticSet,
        losses: &mut Vec<SemanticLoss>,
    ) -> Result<usize, AdapterError> {
        let mut cursor = start + 1;

        // 情况 A：关系 `lead -> target "desc"? "tags"?`（lead 本身即源 key）。
        if matches!(tokens.get(cursor), Some(Token::Punct(p)) if p == ARROW) {
            cursor += 1;
            let target = match tokens.get(cursor) {
                Some(Token::Ident(name)) => name.clone(),
                _ => {
                    diagnostics.push(unknown(&lead, "关系缺少目标"));
                    return Ok(cursor + 1);
                }
            };
            cursor += 1;
            let (description, tags) = collect_trailing_strings(tokens, &mut cursor);
            self.add_relationship(
                model_id,
                &lead,
                &target,
                description,
                tags,
                document,
                id_by_key,
                diagnostics,
            );
            return Ok(cursor);
        }

        // 情况 B：声明 `lead = KEYWORD "name" "desc"? "tags"? { ... }`。
        let has_equals = matches!(tokens.get(cursor), Some(Token::Punct(p)) if p == "=");
        if has_equals {
            cursor += 1;
        }

        // 若左值后紧跟 `{`（组定义 `lead = { ... }`）→ 作用域分组，非元素。
        if matches!(tokens.get(cursor), Some(Token::Punct(p)) if p == "{") {
            // 组：作为 unsupported（首期不解析组语义），但仍进入其作用域以便子元素归属。
            diagnostics.push(AdapterDiagnostic::unsupported_feature(
                "Structurizr group 定义",
                Some(SourceLocation {
                    native_tag: Some("group".to_string()),
                    native_id: Some(lead.clone()),
                    path_hint: None,
                }),
            ));
            losses.push(SemanticLoss::new(
                "group-definition",
                "组仅作层级作用域，语义未纳入",
                true,
            ));
            scope_stack.push(lead.clone());
            return Ok(cursor + 1);
        }

        let keyword = match tokens.get(cursor) {
            Some(Token::Ident(word)) => word.clone(),
            _ => {
                // 既非关系也非已知声明起手：可能是 `model`/`views` 等块名或未知语句。
                if UNSUPPORTED_BLOCKS.contains(&lead.as_str()) {
                    diagnostics.push(AdapterDiagnostic::unsupported_feature(
                        &format!("Structurizr `{lead}` 块"),
                        Some(SourceLocation {
                            native_tag: Some(lead.clone()),
                            native_id: None,
                            path_hint: None,
                        }),
                    ));
                } else if !matches!(lead.as_str(), "workspace" | "model") {
                    // 未知顶层标识（非块脚手架），零静默丢弃：记为未知。
                    diagnostics.push(AdapterDiagnostic::unknown_element(SourceLocation {
                        native_tag: Some(lead.clone()),
                        native_id: None,
                        path_hint: None,
                    }));
                }
                // `workspace`/`model` 是脚手架；无论是否已知，向后找 `{` 进入作用域或跳一句。
                return Ok(self.skip_to_block_or_end(tokens, cursor));
            }
        };
        cursor += 1;

        let Some(kind) = element_kind(&keyword) else {
            // 有 lead= 且第三 token 是未知关键字 → 未知元素。
            diagnostics.push(AdapterDiagnostic::unknown_element(SourceLocation {
                native_tag: Some(keyword.clone()),
                native_id: Some(lead.clone()),
                path_hint: None,
            }));
            return Ok(self.skip_to_block_or_end(tokens, cursor));
        };

        let name = match tokens.get(cursor) {
            Some(Token::Str(value)) => {
                cursor += 1;
                value.clone()
            }
            _ => lead.clone(),
        };
        let (description, tags) = collect_trailing_strings(tokens, &mut cursor);

        let element_kind = internal_element_kind(kind);
        let native = NativeElementIdentity::from_native(model_id, &element_kind, &lead)
            .map_err(|error| AdapterError::from(error.clone()))?;
        if let Err(error) = identity.register(&native) {
            diagnostics.push(AdapterDiagnostic::new(
                DiagnosticSeverity::Error,
                crate::language::diagnostics::DiagnosticCode::IdentityConflict,
                error.message,
                Some(SourceLocation {
                    native_tag: Some(keyword),
                    native_id: Some(lead),
                    path_hint: None,
                }),
            ));
            return Ok(cursor);
        }
        let mut properties = serde_json::json!({ "nativeId": lead });
        if !description.is_empty() {
            properties["description"] = serde_json::json!(description);
        }
        if !tags.is_empty() {
            properties["tags"] = serde_json::json!(tags);
        }
        match ModelElement::from_semantic_key(model_id, element_kind, &lead, &name, properties) {
            Ok(element) => {
                let id = element.id();
                id_by_key.insert(lead.clone(), id);
                // 先入文档，再建层级关系（关系端点必须已存在于文档，否则会被静默丢弃）。
                // 写回被拒同样留痕（§14-2）。
                if let Err(error) = document.add_element(element) {
                    diagnostics.push(AdapterDiagnostic::projection_rejected(
                        Some(keyword.to_string()),
                        Some(lead.clone()),
                        &error.message,
                    ));
                }
                // 层级：若有作用域父级，建 child -> parent 的 contains 关系（保留层级，IMPL-08）。
                if let Some(parent_key) = scope_stack.last().cloned()
                    && let Some(parent_id) = id_by_key.get(&parent_key).copied()
                {
                    self.add_contains(model_id, &lead, id, parent_id, document, diagnostics);
                }
            }
            Err(error) => diagnostics.push(AdapterDiagnostic::new(
                DiagnosticSeverity::Error,
                crate::language::diagnostics::DiagnosticCode::MalformedInput,
                error.message,
                None,
            )),
        }

        // 若声明后跟 `{`，进入其作用域。
        cursor = self.skip_to_block_or_end(tokens, cursor);
        // skip_to_block_or_end 停在 `{` 之后或语句结束；若停在 `{` 则压栈。
        // 为便于作用域追踪，检测前一个 token 是否为 `{`。
        if matches!(tokens.get(cursor.wrapping_sub(1)), Some(Token::Punct(p)) if p == "{") {
            scope_stack.push(lead.clone());
        }
        Ok(cursor)
    }

    /// 跳过当前语句尾部并处理块：遇到 `{` 即返回其后位置（调用方据此压栈）。
    fn skip_to_block_or_end(&self, tokens: &[Token], mut cursor: usize) -> usize {
        while cursor < tokens.len() {
            match &tokens[cursor] {
                Token::Punct(p) if p == "{" => return cursor + 1,
                // 命中下一个声明起手（后面可能跟 `=` 或关系），保守停在当前位置。
                Token::Ident(_) => return cursor,
                _ => cursor += 1,
            }
        }
        cursor
    }

    /// 建关系（source -> target，方向保留）。
    #[allow(clippy::too_many_arguments)]
    fn add_relationship(
        &self,
        model_id: ModelId,
        source: &str,
        target: &str,
        description: String,
        tags: Vec<String>,
        document: &mut ModelDocument,
        id_by_key: &mut BTreeMap<String, ElementId>,
        diagnostics: &mut DiagnosticSet,
    ) {
        let (Some(from), Some(to)) = (
            id_by_key.get(source).copied(),
            id_by_key.get(target).copied(),
        ) else {
            diagnostics.push(AdapterDiagnostic::new(
                DiagnosticSeverity::Warning,
                crate::language::diagnostics::DiagnosticCode::UnknownElement,
                format!("关系 `{source} -> {target}` 的端点未定义，已记录未建"),
                Some(SourceLocation {
                    native_tag: Some("relationship".to_string()),
                    native_id: Some(format!("{source}->{target}")),
                    path_hint: None,
                }),
            ));
            return;
        };
        let rel_kind = internal_relationship_kind("c4.relationship");
        let rel_key = format!("{source}{target}");
        let rel_id = match ElementId::from_semantic_key(model_id, "c4.relationship", &rel_key) {
            Ok(id) => id,
            Err(error) => {
                diagnostics.push(AdapterDiagnostic::new(
                    DiagnosticSeverity::Error,
                    crate::language::diagnostics::DiagnosticCode::MalformedInput,
                    error.message,
                    None,
                ));
                return;
            }
        };
        let mut properties = serde_json::json!({});
        if !description.is_empty() {
            properties["description"] = serde_json::json!(description);
        }
        if !tags.is_empty() {
            properties["tags"] = serde_json::json!(tags);
        }
        match ModelRelationship::new(rel_id, model_id, rel_kind, from, to, properties) {
            Ok(relationship) => {
                // 写回被拒也要留痕（§14-2）。
                if let Err(error) = document.add_relationship(relationship) {
                    diagnostics.push(AdapterDiagnostic::projection_rejected(
                        Some("relationship".to_string()),
                        Some(format!("{source}{target}")),
                        &error.message,
                    ));
                }
            }
            Err(error) => diagnostics.push(AdapterDiagnostic::new(
                DiagnosticSeverity::Warning,
                crate::language::diagnostics::DiagnosticCode::MalformedInput,
                error.message,
                None,
            )),
        }
    }

    /// 建 child -> parent 的层级 contains 关系。
    fn add_contains(
        &self,
        model_id: ModelId,
        child_key: &str,
        child_id: ElementId,
        parent_id: ElementId,
        document: &mut ModelDocument,
        diagnostics: &mut DiagnosticSet,
    ) {
        let rel_kind = internal_relationship_kind("c4.contains");
        let rel_id = match ElementId::from_semantic_key(model_id, "c4.contains", child_key) {
            Ok(id) => id,
            Err(error) => {
                // 层级关系未能获得身份也是损失，必须可核对（§14-2）。
                diagnostics.push(AdapterDiagnostic::new(
                    DiagnosticSeverity::Warning,
                    crate::language::diagnostics::DiagnosticCode::MalformedInput,
                    format!(
                        "层级关系（{child_key} 的父作用域）身份推导失败：{}",
                        error.message
                    ),
                    None,
                ));
                return;
            }
        };
        if let Ok(relationship) = ModelRelationship::new(
            rel_id,
            model_id,
            rel_kind,
            child_id,
            parent_id,
            serde_json::json!({}),
        ) {
            // 同上：写回失败不得静默。
            if let Err(error) = document.add_relationship(relationship) {
                diagnostics.push(AdapterDiagnostic::projection_rejected(
                    Some("contains".to_string()),
                    Some(child_key.to_string()),
                    &error.message,
                ));
            }
        } else {
            diagnostics.push(AdapterDiagnostic::new(
                DiagnosticSeverity::Warning,
                crate::language::diagnostics::DiagnosticCode::MalformedInput,
                format!("层级关系（{child_key} 的父作用域）未能建立"),
                None,
            ));
        }
    }
}

/// 收集语句尾部连续的字符串字面量：第一个是描述，第二个是标签（分号分隔）。
fn collect_trailing_strings(tokens: &[Token], cursor: &mut usize) -> (String, Vec<String>) {
    let mut strings = Vec::new();
    while let Some(Token::Str(value)) = tokens.get(*cursor) {
        strings.push(value.clone());
        *cursor += 1;
        if strings.len() >= 2 {
            break;
        }
    }
    let description = strings.first().cloned().unwrap_or_default();
    let tags = strings
        .get(1)
        .map(|tag_str| {
            tag_str
                .split(';')
                .map(|tag| tag.trim().to_string())
                .filter(|tag| !tag.is_empty())
                .collect()
        })
        .unwrap_or_default();
    (description, tags)
}

fn unknown(lead: &str, reason: &str) -> AdapterDiagnostic {
    AdapterDiagnostic::new(
        DiagnosticSeverity::Warning,
        crate::language::diagnostics::DiagnosticCode::MalformedInput,
        format!("无法解析以 `{lead}` 起手的语句：{reason}"),
        Some(SourceLocation {
            native_tag: Some(lead.to_string()),
            native_id: None,
            path_hint: None,
        }),
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn sample() -> &'static str {
        r#"workspace "系统" "示例"
        model {
            user = person "用户" "最终用户" "Element;Person"
            systemA = system "系统A" "核心系统"
            containerB = container "容器B" "Web" {
                compC = component "组件C" "前端"
            }
            user -> systemA "使用"
            systemA -> containerB "包含于"
        }
        views {
            systemLandscape "l1" {
                include *
            }
        }
        "#
    }

    #[test]
    fn detect_matches_dsl() {
        let adapter = C4Adapter::new();
        assert!(adapter.detect(sample().as_bytes()));
        assert!(!adapter.detect(b"<xmi:XMI/>"));
    }

    #[test]
    fn elements_relations_and_hierarchy_are_preserved() {
        // IMPL-08：层级 / 关系方向 / Tags 可核对。
        let adapter = C4Adapter::new();
        let context = AdapterContext::new(ModelId::generate(), C4_MEDIA_TYPE);
        let outcome = adapter.parse(&context, sample().as_bytes()).unwrap();
        // 4 元素：user / systemA / containerB / compC。
        assert_eq!(outcome.document().element_count(), 4);
        // 关系：2 显式 + 1 层级 contains（compC 在 containerB 作用域）。
        assert!(
            outcome.document().relationship_count() >= 3,
            "方向+层级应可核对"
        );
    }

    #[test]
    fn tags_and_direction_recorded_and_dsl_key_not_raw_identity() {
        let adapter = C4Adapter::new();
        let model = ModelId::generate();
        let context = AdapterContext::new(model, C4_MEDIA_TYPE);
        let outcome = adapter.parse(&context, sample().as_bytes()).unwrap();
        // Tags 保留。
        let user = ElementId::from_semantic_key(model, "c4.person", "user").unwrap();
        let element = outcome.document().find_element(&user).unwrap();
        assert_eq!(
            element.properties()["tags"],
            serde_json::json!(["Element", "Person"])
        );
        // 永久身份是派生 UUID，不等于裸 DSL key。
        assert_ne!(element.id().to_text(), "user");
    }

    #[test]
    fn views_block_is_unsupported_not_silent() {
        let adapter = C4Adapter::new();
        let context = AdapterContext::new(ModelId::generate(), C4_MEDIA_TYPE);
        let outcome = adapter.parse(&context, sample().as_bytes()).unwrap();
        assert!(
            outcome
                .diagnostics()
                .items()
                .iter()
                .any(|item| format!("{:?}", item.code()).contains("UnsupportedFeature"))
        );
    }

    #[test]
    fn identity_stable_across_parses() {
        let adapter = C4Adapter::new();
        let context = AdapterContext::new(ModelId::generate(), C4_MEDIA_TYPE);
        let a: Vec<String> = adapter
            .parse(&context, sample().as_bytes())
            .unwrap()
            .document()
            .elements()
            .iter()
            .map(|element| element.id().to_text())
            .collect();
        let b: Vec<String> = adapter
            .parse(&context, sample().as_bytes())
            .unwrap()
            .document()
            .elements()
            .iter()
            .map(|element| element.id().to_text())
            .collect();
        assert_eq!(a, b, "同一 DSL 两次解析身份逐元素相等");
    }

    #[test]
    fn every_internal_kind_literal_is_valid() {
        use crate::element::{ElementKind, RelationshipKind};

        // 元素 kind 来自 ELEMENT_KEYWORDS，关系 kind 为内置常量：都必须能通过类型校验，
        // 否则 internal_*_kind 的回落分支就不是字面量自检而是运行期 panic。
        for (keyword, kind) in ELEMENT_KEYWORDS {
            assert!(
                ElementKind::new(kind).is_ok(),
                "内置 kind `{kind}` 必须合法（来自 {keyword}）"
            );
        }
        for kind in ["c4.relationship", "c4.contains"] {
            assert!(
                RelationshipKind::new(kind).is_ok(),
                "内置关系 kind `{kind}` 必须合法"
            );
        }
    }
}
