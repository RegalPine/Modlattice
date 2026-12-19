//! Input Validator——Tool 参数 JSON Schema 校验（ARCH-007 §10.4~§10.5）。
//!
//! 本模块实现 MCP Gateway 七步链的第五步：输入校验。
//!
//! ## 校验职责
//!
//! 1. **结构校验**：输入是否符合 input_schema 定义的 JSON Schema；
//! 2. **安全校验**：检测 Prompt Injection 攻击（外部文本标记不可信）；
//! 3. **敏感数据过滤**：最小必要返回，不泄露内部信息。
//!
//! ## Prompt Injection 防护
//!
//! 外部 Agent 递交的文本参数可能包含恶意指令。本模块通过以下方式防护：
//!
//! - 标记外部文本为不可信（`untrusted` 标签）；
//! - 不将外部文本直接拼接到系统提示或领域查询中；
//! - 检测常见的注入模式（如 `ignore previous instructions`）。
//!
//! ## 当前状态
//!
//! M4 实现基础校验框架。完整的 JSON Schema 校验由领域侧的 ContractValidator 承载。

pub mod injection;

pub use injection::PromptInjectionDetector;
