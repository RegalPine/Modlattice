//! POC-05 预研 spike：Agent & MCP 接入机制可行性（ARCH-015 §11）。
//!
//! 范围纪律（计划 §C2 / IMPL-01 §10.2）：只证明「最小 Tool + 输入 Schema + 调用往返」在
//! Rust 侧可用，**不建 MCP Server 产品件**（阶段 3 交付），也不接真实 Agent 运行时。
//!
//! 三条边界约束在本 crate 中以代码形状体现（ARCH-015 §5.3 / R-004）：
//! 1. **领域侧不得把 SDK 内部结构当领域模型**：本模块（`lib.rs`）不引用 `rmcp`，只暴露
//!    [`ToolSpec`]（只读投影）与 [`CapabilityPort`]；SDK 类型全部收在 [`edge`] 模块内。
//!    该约束由 `tests/boundary.rs` 以源码/清单断言锁死，而非仅写在文档里。
//! 2. **所有工具调用汇聚到单一能力入口** [`CapabilityPort::invoke`]（Capability Executor
//!    统一入口方向的预研证据），边缘层拿不到 repository/DB句柄。
//! 3. Schema 映射方向为「领域参数类型 → JSON Schema → 线上协议」，反向（线上 JSON 直接
//!    充当领域模型）在本设计中不可表达。

use poc01_domain_core::error::{DomainError, DomainResult};

pub mod edge;

/// 领域侧的工具描述投影：由边缘层从 SDK 元数据转换而来，**不含任何 SDK 类型**。
///
/// 用途是「本系统对外声明了哪些能力」的可追溯快照（可入库、可参与追溯链），
/// 而不是运行时调用参数对象。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolSpec {
    /// 工具名（MCP `tools/list` 的 name）。
    pub name: String,
    /// 工具描述。
    pub description: Option<String>,
    /// 输入 JSON Schema（Draft 2020-12 子集），以 `serde_json::Value` 承载以保持中立。
    pub input_schema: serde_json::Value,
}

/// 能力统一入口：工具名 + 已解析参数 → 领域结果。
///
/// 边缘层只能经此调用，且只能拿到 `&dyn CapabilityPort`——这是 R-004（Agent 越过领域边界）
/// 的机制性缓解方向：越界在类型上不可表达。
pub trait CapabilityPort: Send + Sync {
    /// 本端口注册的能力名清单（阶段 3 由 Capability Registry 提供，此处静态）。
    fn capabilities(&self) -> &'static [&'static str];

    /// 调用能力。失败必须返回领域分类错误（`DomainError`），由边缘层映射为协议错误。
    fn invoke(&self, capability: &str, args: serde_json::Value) -> DomainResult<String>;
}

/// 内存桩能力实现：真实调用 POC-02 的模型解析与内容哈希，
/// 用于证明「工具 → 领域服务」链路成立（而非工具直连存储）。
#[derive(Debug, Clone)]
pub struct StubCapabilityPort {
    models: Vec<(&'static str, &'static str)>,
}

impl Default for StubCapabilityPort {
    fn default() -> Self {
        Self {
            models: vec![
                (
                    "taskflow-project",
                    r#"{"kind":"Project","name":"TaskFlow","tasks":[{"id":"t-1","title":"建骨架"}]}"#,
                ),
                (
                    "taskflow-task",
                    r#"{"kind":"Task","id":"t-1","title":"建骨架","status":"TODO"}"#,
                ),
            ],
        }
    }
}

impl StubCapabilityPort {
    /// 暴露给测试：验证未知能力名走 NotFound 分支。
    pub fn new(models: Vec<(&'static str, &'static str)>) -> Self {
        Self { models }
    }
}

/// 能力名常量，避免边缘层与领域层各写一份字符串。
pub mod capability {
    /// 列出已注册模型名称。
    pub const MODEL_LIST: &str = "model.list";
    /// 返回指定模型的规范化内容摘要（内容寻址身份）。
    pub const MODEL_CONTENT_HASH: &str = "model.content_hash";
}

impl CapabilityPort for StubCapabilityPort {
    fn capabilities(&self) -> &'static [&'static str] {
        [capability::MODEL_LIST, capability::MODEL_CONTENT_HASH].as_slice()
    }

    fn invoke(&self, capability: &str, args: serde_json::Value) -> DomainResult<String> {
        use poc01_domain_core::error::ErrorCategory;
        use poc01_domain_core::identity::SchemaId;
        use poc02_model_schema::ModelInstance;

        match capability {
            capability::MODEL_LIST => {
                let names: Vec<&str> = self.models.iter().map(|(n, _)| *n).collect();
                serde_json::to_string(&names).map_err(|e| {
                    DomainError::new(
                        ErrorCategory::Internal,
                        "CAPABILITY_ENCODE_FAILED",
                        e.to_string(),
                    )
                })
            }
            capability::MODEL_CONTENT_HASH => {
                let name = args.get("name").and_then(|v| v.as_str()).ok_or_else(|| {
                    DomainError::new(
                        ErrorCategory::Validation,
                        "CAPABILITY_ARG_MISSING",
                        "缺少必填参数 name",
                    )
                    .with_path("name")
                })?;
                let raw = self
                    .models
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, raw)| *raw)
                    .ok_or_else(|| {
                        DomainError::new(
                            ErrorCategory::NotFound,
                            "MODEL_NOT_REGISTERED",
                            format!("模型 {name} 未注册"),
                        )
                        .with_path(name.to_string())
                    })?;
                // 真实领域动作：解析 + 规范化 + 内容哈希（POC-02 已结论机制）。
                let instance = ModelInstance::parse(SchemaId::new(), 1, raw)?;
                Ok(instance.content_hash())
            }
            other => Err(DomainError::new(
                ErrorCategory::NotFound,
                "CAPABILITY_NOT_REGISTERED",
                format!("能力 {other} 未注册"),
            )),
        }
    }
}
