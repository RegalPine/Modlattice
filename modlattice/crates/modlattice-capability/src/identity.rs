//! Capability 身份与契约版本（MLT-IMPL-07 §3.1/§3.4、MLT-ARCH-006 §5.3）。
//!
//! ## 三种身份互不替代
//!
//! - [`CapabilityId`]：能力的**稳定语义身份**（点式命名空间串，如 `model.create`）。
//!   §3.1 末句要求它「不因实现类或 API 路径变化而改变」，因此它**不是** `HandlerId`，
//!   也不是协议路径。
//! - [`HandlerId`]：实现绑定的标识，可随重构改变（§5 约束 1「一个正式 Capability
//!   必须绑定明确的 Handler」说的是绑定关系，不是身份本身）。
//! - [`CapabilityMatrixRef`]：MLT-BASE-03 能力矩阵的正式编号（`CAP-MOD-01` 形态）。
//!   ARCH-006 §5.3 明确「ID 由能力矩阵分配……未登记能力应先提交基线评审，**禁止自动
//!   推导正式 ID**」，因此本类型只能显式构造，且缺它不等于「未知即最新」。
//!
//! ## 与 RISK-LEDGER R-3 的关系
//!
//! 阶段 1 的 `model.revision.create`、`model.discover` 与全部 `taskflow.*` 一律登记为
//! [`CapabilityProvenance::ImplementationOnly`]，即「实施专用能力，未进 BASE-03 矩阵」。
//! 当时的待评审映射见 `modlattice/docs/decisions/capability-mapping.md`（§1～§4 为历史
//! 处置，§6 为 B05 裁决结果）。
//!
//! **B05 后的口径**（MLT-ADR-023）：矩阵已新增 CAP-MOD-13 并显式登记运行时 ID 映射，
//! 而已登记的 `(id, version)` 定义**不原地改写**（IMPL-05 §4.2 契约不可变），因此这些
//! 能力的 `provenance` 仍为 `ImplementationOnly`。不得拿它当作「矩阵未收录」的证据，
//! 也不得为了看起来正式而就地改成 `Formal`——把实施专用能力伪装成 `Formal` 即静默改写
//! 权威能力目录，属本模块刻意阻断的路径
//! （见 `implementation_only_capability_cannot_claim_a_matrix_ref`）。

use std::fmt;

use modlattice_kernel::error::{DomainError, ErrorCategory, code};
use serde::{Deserialize, Serialize};

/// 错误路径前缀，便于调用方定位是哪个身份字段不合语法。
const PATH: &str = "/capability";

fn invalid(field: &str, detail: impl AsRef<str>) -> DomainError {
    DomainError::new(
        ErrorCategory::Validation,
        code::INVALID_ARGUMENT,
        format!("{field} 语法不符；{}", detail.as_ref()),
    )
    .with_path(format!("{PATH}/{field}"))
}

/// 能力稳定身份（MLT-IMPL-07 §3.1）。
///
/// 语法：至少两段、点分隔、每段以小写字母开头、段内只允许小写字母/数字/连字符。
/// 例：`model.create`、`taskflow.project.create`、`requirement.analyze`。
///
/// 之所以强制「至少两段」：§3.1 的取值全部带领域命名空间，单段串无法表达领域归属，
/// 也容易与展示名混淆；之所以禁大写：矩阵编号是另一套身份（[`CapabilityMatrixRef`]），
/// 两套词表不得混用（同一语义不得采用不同形态，ARCH-014 §8.3 同理）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CapabilityId(String);

impl CapabilityId {
    /// 身份串最大长度（防止把整段描述塞进 ID）。
    pub const MAX_LEN: usize = 64;

    /// 受校验构造：外部输入必须经此入口，不得直接取内部 `String`。
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        if text.is_empty() {
            return Err(invalid("capability_id", "不得为空"));
        }
        if text.len() > Self::MAX_LEN {
            return Err(invalid(
                "capability_id",
                format!("长度 {} 超过上限 {}", text.len(), Self::MAX_LEN),
            ));
        }
        let segments: Vec<&str> = text.split('.').collect();
        if segments.len() < 2 {
            return Err(invalid(
                "capability_id",
                format!("`{text}` 缺少领域命名空间（点式 ID 至少两段，如 `model.create`）"),
            ));
        }
        for segment in &segments {
            let head_ok = segment
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_lowercase());
            let body_ok = segment
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-');
            if !head_ok || !body_ok {
                return Err(invalid(
                    "capability_id",
                    format!(
                        "段 `{segment}` 必须以小写字母开头、只含小写字母/数字/连字符：`{text}`"
                    ),
                ));
            }
        }
        Ok(Self(text.to_string()))
    }

    /// 身份串文本。
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 领域命名空间（首段），供按域发现使用（ARCH-006 §6.1「按 domain 查询」）。
    pub fn namespace(&self) -> &str {
        // 构造时已保证至少两段，故 split_once 必成功。
        self.0
            .split_once('.')
            .map(|(head, _)| head)
            .unwrap_or(&self.0)
    }
}

impl fmt::Display for CapabilityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<&str> for CapabilityId {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl TryFrom<String> for CapabilityId {
    type Error = DomainError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<CapabilityId> for String {
    fn from(value: CapabilityId) -> Self {
        value.0
    }
}

/// MLT-BASE-03 能力矩阵正式编号（ARCH-006 §5.3）。
///
/// 语法：`CAP-<领域码 2~4 位大写字母>-<两位以上数字>`，如 `CAP-MOD-01`。
/// 只能由显式字符串构造——没有任何「由 `capability_id` 推导」的入口，
/// 这正是 §5.3「禁止自动推导正式 ID」的类型化落点。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CapabilityMatrixRef(String);

impl CapabilityMatrixRef {
    /// 受校验构造。
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let shape_ok = match text.strip_prefix("CAP-") {
            Some(rest) => match rest.rsplit_once('-') {
                Some((domain, number)) => {
                    !domain.is_empty()
                        && domain.len() <= 4
                        && domain.chars().all(|ch| ch.is_ascii_uppercase())
                        && number.len() >= 2
                        && number.chars().all(|ch| ch.is_ascii_digit())
                }
                None => false,
            },
            None => false,
        };
        if !shape_ok {
            return Err(invalid(
                "formal_ref",
                format!("矩阵编号必须形如 `CAP-MOD-01`，实际 `{text}`"),
            ));
        }
        Ok(Self(text.to_string()))
    }

    /// 编号文本。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CapabilityMatrixRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<&str> for CapabilityMatrixRef {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl TryFrom<String> for CapabilityMatrixRef {
    type Error = DomainError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<CapabilityMatrixRef> for String {
    fn from(value: CapabilityMatrixRef) -> Self {
        value.0
    }
}

/// 能力的身份来源（RISK-LEDGER R-3 的类型化落点）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CapabilityProvenance {
    /// 已登记进 MLT-BASE-03 能力矩阵的正式能力，携带矩阵编号。
    Formal(CapabilityMatrixRef),
    /// 未进权威矩阵的实施专用能力：契约可用，映射状态看本枚举所属
    /// `Definition` 的登记批次（B05 后的现行口径见模块文档）。
    ImplementationOnly,
}

impl CapabilityProvenance {
    /// 是否属于权威矩阵正式能力。
    pub fn is_formal(&self) -> bool {
        matches!(self, CapabilityProvenance::Formal(_))
    }
}

/// 能力契约版本（MLT-IMPL-07 §3.4：`MAJOR.MINOR.PATCH`）。
///
/// 管理能力**接口契约**的演进，不等同于程序发布版本；契约变化必须新建版本，
/// 而已发布的定义视为不可变契约（§4.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CapabilityVersion {
    major: u32,
    minor: u32,
    patch: u32,
}

impl CapabilityVersion {
    /// 构造（不校验「不得倒退」——倒退版本由注册表按 §4.2 的冲突规则判定）。
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// 解析 `MAJOR.MINOR.PATCH`。
    ///
    /// 刻意只接受三段纯数字：预发布/构建元数据（`1.0.0-rc1`）与「latest」一类
    /// 别名一律拒绝，因为 §3.4 末句要求「执行请求必须明确解析到具体能力版本，
    /// 不能依赖不确定的默认版本」——允许别名就等于把不确定性放回请求侧。
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 3 {
            return Err(invalid(
                "capability_version",
                format!("`{text}` 不是 MAJOR.MINOR.PATCH 三段形态"),
            ));
        }
        let numbers: Vec<u32> = parts
            .iter()
            .filter_map(|part| {
                if part.is_empty() || !part.chars().all(|ch| ch.is_ascii_digit()) {
                    return None;
                }
                // 拒绝前导零：`01` 与 `1` 指向同一版本会造成「同版本不同写法」的静默重复注册。
                if part.len() > 1 && part.starts_with('0') {
                    return None;
                }
                part.parse::<u32>().ok()
            })
            .collect();
        if numbers.len() != 3 {
            return Err(invalid(
                "capability_version",
                format!("`{text}` 的某一段不是无前导零的十进制数字"),
            ));
        }
        Ok(Self::new(numbers[0], numbers[1], numbers[2]))
    }

    /// 主版本：不兼容变更（§3.4）。
    pub fn major(self) -> u32 {
        self.major
    }

    /// 次版本：向后兼容的能力扩展（§3.4）。
    pub fn minor(self) -> u32 {
        self.minor
    }

    /// 修订：不改变契约语义（§3.4）。
    pub fn patch(self) -> u32 {
        self.patch
    }

    /// 归一化文本，用于持久化列与稳定码拼装。
    pub fn to_text(self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }

    /// 与另一版本的关系（§3.4 兼容性判断的领域侧表达）。
    pub fn compatibility(self, other: CapabilityVersion) -> VersionCompatibility {
        match (self.major, other.major) {
            (a, b) if a != b => VersionCompatibility::Breaking,
            (a, b) if a == b && self.minor < other.minor => VersionCompatibility::Backward,
            (a, b) if a == b && self.minor > other.minor => VersionCompatibility::Forward,
            (_, _) => VersionCompatibility::ContractRevision,
        }
    }
}

impl fmt::Display for CapabilityVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_text())
    }
}

impl Serialize for CapabilityVersion {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_text())
    }
}

impl<'de> Deserialize<'de> for CapabilityVersion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}

/// 两个契约版本之间的关系（MLT-IMPL-07 §3.4 三条判断的枚举化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionCompatibility {
    /// 主版本不同：不兼容变更。
    Breaking,
    /// 主版本相同、请求侧次版本更高：旧调用方对新契约向后兼容。
    Backward,
    /// 主版本相同、请求侧次版本更低：新契约对旧调用方需前向兼容评估。
    Forward,
    /// 仅 PATCH 差异：不改变契约语义的修订。
    ContractRevision,
}

/// Handler 绑定标识（§5 约束 1）。
///
/// 与 [`CapabilityId`] 分离：实现重构、拆类、换包路径都不得牵动能力身份（§3.1 末句），
/// 反过来 Handler 也不得以能力 ID 自居——注册记录里两者各占一列。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct HandlerId(String);

impl HandlerId {
    /// 受校验构造：非空、无空白字符、长度受限。
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        if text.trim().is_empty() {
            return Err(invalid("handler_id", "不得为空或全空白"));
        }
        if text.contains(char::is_whitespace) {
            return Err(invalid(
                "handler_id",
                format!("`{text}` 含空白字符（Handler 标识应是稳定引用名）"),
            ));
        }
        if text.len() > Self::MAX_LEN {
            return Err(invalid(
                "handler_id",
                format!("长度超过上限 {}", Self::MAX_LEN),
            ));
        }
        Ok(Self(text.to_string()))
    }

    /// 长度上限。
    pub const MAX_LEN: usize = 128;

    /// 标识文本。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for HandlerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<&str> for HandlerId {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl TryFrom<String> for HandlerId {
    type Error = DomainError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<HandlerId> for String {
    fn from(value: HandlerId) -> Self {
        value.0
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn capability_id_requires_namespaced_dotted_form() {
        for good in [
            "model.create",
            "requirement.analyze",
            "taskflow.project.create",
            "schema.resolve",
            "engineering.generate",
        ] {
            let id = CapabilityId::parse(good).unwrap_or_else(|err| panic!("{good}: {err}"));
            assert_eq!(id.as_str(), good);
        }
        // 单段无领域归属、大写与点式矩阵编号都不是本词表。
        for bad in [
            "",
            "model",
            "Model.create",
            "CAP-MOD-01",
            "model..create",
            "model.",
        ]
        .iter()
        {
            let err = CapabilityId::parse(bad).expect_err(&format!("{bad:?} 必须被拒"));
            assert_eq!(err.category, ErrorCategory::Validation);
            assert_eq!(err.code, code::INVALID_ARGUMENT);
        }
        let oversized = format!("model.{}", "a".repeat(CapabilityId::MAX_LEN));
        assert!(CapabilityId::parse(&oversized).is_err());
    }

    #[test]
    fn namespace_drives_discovery() {
        assert_eq!(
            CapabilityId::parse("taskflow.task.update")
                .unwrap()
                .namespace(),
            "taskflow"
        );
        assert_eq!(
            CapabilityId::parse("model.validate").unwrap().namespace(),
            "model"
        );
    }

    #[test]
    fn matrix_ref_is_never_derived_from_capability_id() {
        // ARCH-006 §5.3：正式编号只能显式登记，点式 ID 推不出它。
        for bad in [
            "CAP-MOD-1",
            "cap-mod-01",
            "CAP--01",
            "CAP-MODDL-01",
            "MOD-01",
        ]
        .iter()
        {
            assert!(
                CapabilityMatrixRef::parse(bad).is_err(),
                "{bad:?} 不该被当成合法矩阵编号"
            );
        }
        let good = CapabilityMatrixRef::parse("CAP-MOD-01").unwrap();
        assert_eq!(good.as_str(), "CAP-MOD-01");
        assert!(CapabilityProvenance::Formal(good).is_formal());
        assert!(!CapabilityProvenance::ImplementationOnly.is_formal());
    }

    #[test]
    fn version_refuses_aliases_and_leading_zeros() {
        assert_eq!(
            CapabilityVersion::parse("1.2.3").unwrap(),
            CapabilityVersion::new(1, 2, 3)
        );
        // 「latest」等别名会把不确定性重新引回执行请求（§3.4 末句）。
        for bad in ["latest", "1.2", "1.2.3.4", "1.02.3", "v1.2.3", "1.2.3-rc1"].iter() {
            assert!(
                CapabilityVersion::parse(bad).is_err(),
                "{bad:?} 必须被拒而非就近取整"
            );
        }
        assert_eq!(
            CapabilityVersion::parse("1.2.3").unwrap().to_text(),
            "1.2.3"
        );
    }

    #[test]
    fn version_compatibility_follows_semver_rules() {
        use VersionCompatibility::*;
        let one = CapabilityVersion::new(1, 0, 0);
        assert_eq!(one.compatibility(CapabilityVersion::new(2, 0, 0)), Breaking);
        assert_eq!(one.compatibility(CapabilityVersion::new(1, 1, 0)), Backward);
        assert_eq!(
            one.compatibility(CapabilityVersion::new(1, 0, 1)),
            ContractRevision
        );
        // 自身对自身的「倒退」也不得判成兼容修订之外的第三种语义。
        assert_eq!(CapabilityVersion::new(1, 3, 0).compatibility(one), Forward);
    }

    #[test]
    fn identities_round_trip_through_serde_without_form_drift() {
        // 身份类型只有一套序列化形态（见 RISK-LEDGER R-14 的教训）：
        // derive 的形态即持久化形态，不得出现「写入 camelCase、读回要求 snake_case」。
        let id = CapabilityId::parse("model.revision.create").unwrap();
        let version = CapabilityVersion::new(1, 0, 0);
        let handler = HandlerId::parse("taskflow.revision.handler").unwrap();
        let ref_ = CapabilityMatrixRef::parse("CAP-MOD-04").unwrap();
        let text =
            serde_json::to_string(&(id.clone(), version, handler.clone(), ref_.clone())).unwrap();
        let back: (
            CapabilityId,
            CapabilityVersion,
            HandlerId,
            CapabilityMatrixRef,
        ) = serde_json::from_str(&text).unwrap();
        assert_eq!((id, version, handler, ref_), back);
        // 非文本形态（数字、对象）不得被当成合法身份。
        assert!(serde_json::from_str::<CapabilityVersion>("1").is_err());
        assert!(serde_json::from_str::<CapabilityId>("{\"v\":\"model.create\"}").is_err());
    }

    #[test]
    fn handler_id_is_separate_from_capability_id() {
        assert!(HandlerId::parse("  ").is_err());
        assert!(HandlerId::parse("model create").is_err());
        let handler = HandlerId::parse("svc.model.create.v1").unwrap();
        let capability = CapabilityId::parse("model.create").unwrap();
        assert_ne!(handler.as_str(), capability.as_str());
    }
}
