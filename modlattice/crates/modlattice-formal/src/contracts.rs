//! 编译期契约资产清单（FVP2 测试组织的地基）。
//!
//! 本模块用 [`include_str!`] 把 `contracts/` 下 **30 份契约文件**（19 JSON Schema
//! + 5 状态机 YAML + 5 规则 YAML + 1 registry.yaml）嵌入二进制：任何一份文件缺失
//! 或改名都会导致 **编译失败**，天然防止「漏登记 / 空 registry 假通过」。
//!
//! 正负例夹具（`contracts/examples/**`）数量大且需保持「路径可 `ls`」，故不在此
//! 嵌入，改由 `tests/` 运行期从 `contracts::CONTRACTS_DIR` 相对路径遍历。
//!
//! 说明：自 FVP3-01 起，`jsonschema` / `serde_yaml` 校验栈已作为生产依赖供
//! `registry` / `validation` 等执行器模块使用；本模块只暴露静态文本清单，
//! 自身不引入校验依赖。

/// 契约资产根目录（相对 crate 清单目录），供 `tests/` 运行期遍历 `examples/`。
pub const CONTRACTS_DIR: &str = "contracts";

/// 一份被编译期嵌入的契约文件：`name` 为去扩展名的叶子名，`content` 为原始文本。
#[derive(Debug, Clone, Copy)]
pub struct ContractFile {
    /// 契约叶子名（如 `object-identity`），与 `$id` 末段、`examples/<name>/` 目录对齐。
    pub name: &'static str,
    /// 文件原始文本内容（编译期嵌入）。
    pub content: &'static str,
}

/// 返回全部 19 份顶层 JSON Schema（编译期嵌入，缺文件即编译失败）。
pub fn schemas() -> Vec<ContractFile> {
    vec![
        // 公共契约（common，真名）
        cf(
            "object-identity",
            include_str!("../contracts/schemas/object-identity.schema.json"),
        ),
        cf(
            "object-version",
            include_str!("../contracts/schemas/object-version.schema.json"),
        ),
        cf(
            "object-reference",
            include_str!("../contracts/schemas/object-reference.schema.json"),
        ),
        cf(
            "content-hash",
            include_str!("../contracts/schemas/content-hash.schema.json"),
        ),
        // 有定义核心对象（照 CORE-IMPL-002~005 真名）
        cf(
            "formal-property",
            include_str!("../contracts/schemas/formal-property.schema.json"),
        ),
        cf(
            "proof-obligation",
            include_str!("../contracts/schemas/proof-obligation.schema.json"),
        ),
        cf(
            "verification-task",
            include_str!("../contracts/schemas/verification-task.schema.json"),
        ),
        cf(
            "verification-attempt",
            include_str!("../contracts/schemas/verification-attempt.schema.json"),
        ),
        cf(
            "verification-result",
            include_str!("../contracts/schemas/verification-result.schema.json"),
        ),
        cf(
            "proof-evidence",
            include_str!("../contracts/schemas/proof-evidence.schema.json"),
        ),
        cf(
            "aggregation-decision",
            include_str!("../contracts/schemas/aggregation-decision.schema.json"),
        ),
        // 最小结构骨架（DRAFT，字段级定义待 FV 规范补齐）
        cf(
            "project",
            include_str!("../contracts/schemas/project.schema.json"),
        ),
        cf(
            "model-set",
            include_str!("../contracts/schemas/model-set.schema.json"),
        ),
        cf(
            "model",
            include_str!("../contracts/schemas/model.schema.json"),
        ),
        cf(
            "semantic-definition",
            include_str!("../contracts/schemas/semantic-definition.schema.json"),
        ),
        cf(
            "semantic-context",
            include_str!("../contracts/schemas/semantic-context.schema.json"),
        ),
        cf(
            "baseline",
            include_str!("../contracts/schemas/baseline.schema.json"),
        ),
        cf(
            "coverage",
            include_str!("../contracts/schemas/coverage.schema.json"),
        ),
        cf(
            "adequacy",
            include_str!("../contracts/schemas/adequacy.schema.json"),
        ),
    ]
}

/// 返回全部 5 份状态机 YAML（编译期嵌入）。
pub fn state_machines() -> Vec<ContractFile> {
    vec![
        cf(
            "formal-property",
            include_str!("../contracts/state-machines/formal-property.yaml"),
        ),
        cf(
            "proof-obligation",
            include_str!("../contracts/state-machines/proof-obligation.yaml"),
        ),
        cf(
            "verification-task",
            include_str!("../contracts/state-machines/verification-task.yaml"),
        ),
        cf(
            "verification-attempt",
            include_str!("../contracts/state-machines/verification-attempt.yaml"),
        ),
        cf(
            "proof-evidence",
            include_str!("../contracts/state-machines/proof-evidence.yaml"),
        ),
    ]
}

/// 返回全部 5 份规则 YAML（3 result-mapping + 2 aggregation，编译期嵌入）。
pub fn rules() -> Vec<ContractFile> {
    vec![
        cf(
            "result-mapping-implication",
            include_str!("../contracts/rules/result-mapping-implication.yaml"),
        ),
        cf(
            "result-mapping-satisfiability",
            include_str!("../contracts/rules/result-mapping-satisfiability.yaml"),
        ),
        cf(
            "result-mapping-bounded-verification",
            include_str!("../contracts/rules/result-mapping-bounded-verification.yaml"),
        ),
        cf(
            "aggregation-obligation",
            include_str!("../contracts/rules/aggregation-obligation.yaml"),
        ),
        cf(
            "aggregation-property",
            include_str!("../contracts/rules/aggregation-property.yaml"),
        ),
    ]
}

/// 返回契约注册表 `registry.yaml` 原始文本（编译期嵌入）。
pub fn registry() -> &'static str {
    include_str!("../contracts/registry.yaml")
}

/// 构造 [`ContractFile`] 的辅助函数（内部使用，不对外暴露）。
fn cf(name: &'static str, content: &'static str) -> ContractFile {
    ContractFile { name, content }
}
