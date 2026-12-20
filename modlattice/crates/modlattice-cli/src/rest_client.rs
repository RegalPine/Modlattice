//! CLI → 宿主 REST 的阻塞式 HTTP 客户端（B08 §6／§300／§308）。
//!
//! ## 为什么是 HTTP 客户端而非进程内直连
//!
//! `deps-check.py` 将 CLI 归入协议适配器（ADAPTERS），禁止其直接依赖
//! `modlattice-runtime`／各领域 crate（禁令「协议适配器必须经过 application，
//! 不能直接持业务仓储或引擎」）。因此 CLI 无法在自身进程内装配 `CoreRuntime`。
//! B08 §308 要求「真实 CLI 进程、REST 请求、MCP 子进程及 Remote 客户端完成相同
//! 操作并回读同一事实」——最忠实的实现正是让 CLI 经 REST 调用宿主持有的**同一**
//! 可信受理入口与应用服务，与浏览器 REST 客户端、MCP 子进程走完全相同的代码路径，
//! 从而对同一能力产生同一事实。
//!
//! ## 错误模型决定退出码
//!
//! 客户端解析宿主的标准响应：成功读 `data`，失败读 `error_code`／`message`／
//! `execution_id`（[`ErrorResponse`] 契约）。网络不可达、非 JSON 或未知状态一律
//! 归入稳定错误码，由 `exit_codes::from_error_code` 映射退出码——绝不因命令「启动
//! 成功」而返回 0。

use serde_json::Value;

use modlattice_adapter_common::error_response::ErrorResponse;
use modlattice_kernel::error::code as err_code;

use crate::commands::{
    Commands, ExecutionAction, GenerateAction, ModelAction, ProjectAction, PrototypeAction,
    SchemaAction,
};

/// 一次 REST 调用的规范化结果。
#[derive(Debug)]
pub enum CallOutcome {
    /// 成功：宿主返回的 `data` 负载（渲染到 stdout）。
    Success(Value),
    /// 失败：稳定错误码 + 人类可读说明 + 可选执行 ID（渲染到 stderr，决定退出码）。
    Failure {
        /// 稳定错误码（`modlattice_kernel::error::code`）。
        error_code: String,
        /// 人类可读说明。
        message: String,
        /// 关联执行 ID（受理失败可空）。
        execution_id: Option<String>,
    },
}

impl CallOutcome {
    /// 构造「资源不可用」失败（无宿主／未接线端点／网络不可达共用）。
    #[must_use]
    pub fn unavailable(message: impl Into<String>) -> Self {
        Self::Failure {
            error_code: err_code::RESOURCE_UNAVAILABLE.to_string(),
            message: message.into(),
            execution_id: None,
        }
    }

    /// 将失败转换为统一 [`ErrorResponse`]（供 CLI 渲染到 stderr）。
    #[must_use]
    pub fn to_error_response(&self) -> Option<ErrorResponse> {
        match self {
            Self::Success(_) => None,
            Self::Failure {
                error_code,
                message,
                execution_id,
            } => Some(ErrorResponse {
                error_code: error_code.clone(),
                message: message.clone(),
                context: Vec::new(),
                details: None,
                execution_id: execution_id.clone(),
                correlation_id: None,
                retryable: false,
            }),
        }
    }
}

/// 无可达宿主时的统一失败（未提供 `--base-url`／`MODLATTICE_URL`）。
#[must_use]
pub fn no_host() -> CallOutcome {
    CallOutcome::unavailable("未配置宿主 REST 基址（--base-url 或 MODLATTICE_URL），未调用平台服务")
}

/// 阻塞式 REST 客户端。
pub struct RestClient {
    base: String,
    client: reqwest::blocking::Client,
}

impl RestClient {
    /// 以宿主基址构造客户端（去掉末尾斜杠）。
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            base: base_url.trim_end_matches('/').to_string(),
            client: reqwest::blocking::Client::new(),
        }
    }

    /// 将 CLI 命令分发到对应 REST 端点，返回规范化结果。
    ///
    /// 仅映射到已存在的宿主路由；对尚无 REST 端点的本地生命周期命令
    /// （`doctor`／`init`／`config`、`verify`、`model compare`）如实返回
    /// `RESOURCE_UNAVAILABLE`，不猜测端点、不伪造成功（B08 §10）。
    #[must_use]
    pub fn dispatch(&self, command: &Commands) -> CallOutcome {
        match command {
            Commands::Execution(args) => match &args.action {
                ExecutionAction::List => self.get("/api/v1/executions"),
                ExecutionAction::Run {
                    capability,
                    version,
                    input,
                    idempotency_key,
                } => {
                    let parsed: Value = match serde_json::from_str(input) {
                        Ok(value) => value,
                        Err(_) => {
                            return CallOutcome::Failure {
                                error_code: err_code::INVALID_ARGUMENT.to_string(),
                                message: "--input 不是合法 JSON".to_string(),
                                execution_id: None,
                            };
                        }
                    };
                    let body = serde_json::json!({
                        "capability_id": capability,
                        "capability_version": version,
                        "input": parsed,
                        "idempotency_key": idempotency_key,
                    });
                    self.post("/api/v1/executions", body)
                }
                ExecutionAction::Inspect { execution_id } => {
                    self.get(&format!("/api/v1/executions/{execution_id}"))
                }
                ExecutionAction::Logs { execution_id } => {
                    self.get(&format!("/api/v1/executions/{execution_id}/logs"))
                }
                ExecutionAction::Cancel { execution_id } => self.post(
                    &format!("/api/v1/executions/{execution_id}/cancel"),
                    Value::Null,
                ),
            },
            Commands::Model(args) => match &args.action {
                ModelAction::Inspect { model_id } => {
                    self.get(&format!("/api/v1/models/{model_id}"))
                }
                ModelAction::Validate { model_id } => {
                    self.post(&format!("/api/v1/models/{model_id}/validate"), Value::Null)
                }
                ModelAction::Baseline { model_id, name } => {
                    let body = serde_json::json!({
                        "modelId": model_id,
                        "name": name.clone().unwrap_or_else(|| format!("baseline-{model_id}")),
                    });
                    self.post("/api/v1/baselines/model", body)
                }
                ModelAction::Compare { .. } => {
                    CallOutcome::unavailable("model compare 尚无对应 REST 端点")
                }
            },
            Commands::Schema(args) => match &args.action {
                SchemaAction::List => self.get("/api/v1/schemas"),
                SchemaAction::Inspect { schema_id } => {
                    self.get(&format!("/api/v1/schemas/{schema_id}"))
                }
                SchemaAction::Validate { schema_id, .. } => self.post(
                    &format!("/api/v1/schemas/{schema_id}/validate"),
                    Value::Null,
                ),
            },
            Commands::Prototype(args) => match &args.action {
                PrototypeAction::List => self.get("/api/v1/prototypes"),
                PrototypeAction::Inspect { prototype_id } => {
                    self.get(&format!("/api/v1/prototypes/{prototype_id}"))
                }
                PrototypeAction::Validate { prototype_id } => self.post(
                    &format!("/api/v1/prototypes/{prototype_id}/validate"),
                    Value::Null,
                ),
            },
            Commands::Generate(args) => match &args.action {
                GenerateAction::Plan { project_id } => {
                    let body = serde_json::json!({ "project_id": project_id });
                    self.post("/api/v1/generations/plan", body)
                }
                GenerateAction::Run { project_id } => {
                    let body = serde_json::json!({ "project_id": project_id });
                    self.post("/api/v1/generations/run", body)
                }
                GenerateAction::Diff { project_id } => {
                    self.get(&format!("/api/v1/generations/{project_id}/diff"))
                }
            },
            Commands::Project(args) => match &args.action {
                ProjectAction::Inspect { project_id } => {
                    self.get(&format!("/api/v1/projects/{project_id}"))
                }
                ProjectAction::Sync { project_id } => {
                    self.post(&format!("/api/v1/projects/{project_id}/sync"), Value::Null)
                }
            },
            // 尚无对应 REST 端点：如实报告资源不可用（B08 §10）。
            Commands::Version
            | Commands::Doctor
            | Commands::Init(_)
            | Commands::Config(_)
            | Commands::Verify(_) => CallOutcome::unavailable("该命令尚无对应 REST 端点"),
        }
    }

    /// 发起 GET 请求。
    #[must_use]
    pub fn get(&self, path: &str) -> CallOutcome {
        let url = format!("{}{}", self.base, path);
        self.interpret(self.client.get(url).send())
    }

    /// 发起 POST 请求（`Value::Null` 视为空对象 `{}`）。
    #[must_use]
    pub fn post(&self, path: &str, body: Value) -> CallOutcome {
        let url = format!("{}{}", self.base, path);
        let payload = if body.is_null() {
            Value::Object(Default::default())
        } else {
            body
        };
        self.interpret(self.client.post(url).json(&payload).send())
    }

    /// 把 HTTP 响应（或传输错误）转换为 [`CallOutcome`]。
    fn interpret(
        &self,
        result: Result<reqwest::blocking::Response, reqwest::Error>,
    ) -> CallOutcome {
        let response = match result {
            Ok(response) => response,
            Err(err) => {
                return CallOutcome::unavailable(format!("无法连接宿主 REST 服务：{err}"));
            }
        };
        let status = response.status();
        let body: Value = match response.json() {
            Ok(value) => value,
            Err(err) => {
                // 非 JSON 响应（如 404 空体、网关 HTML）：按 HTTP 语义归类。
                return match status.as_u16() {
                    404 => CallOutcome::Failure {
                        error_code: err_code::RESOURCE_NOT_FOUND.to_string(),
                        message: "宿主未提供该端点".to_string(),
                        execution_id: None,
                    },
                    401 => CallOutcome::Failure {
                        error_code: err_code::AUTHENTICATION_FAILED.to_string(),
                        message: "身份认证失败".to_string(),
                        execution_id: None,
                    },
                    403 => CallOutcome::Failure {
                        error_code: err_code::AUTHORIZATION_DENIED.to_string(),
                        message: "权限不足".to_string(),
                        execution_id: None,
                    },
                    _ => CallOutcome::unavailable(format!(
                        "宿主返回非 JSON 响应（HTTP {status}）：{err}"
                    )),
                };
            }
        };

        if status.is_success() {
            let data = body.get("data").cloned().unwrap_or(body);
            return CallOutcome::Success(data);
        }

        // 错误响应：沿用宿主稳定码，缺失时按 HTTP 状态归类，绝不猜测成功。
        let error_code = body
            .get("error_code")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| http_status_to_code(status.as_u16()));
        let message = body
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("宿主返回错误")
            .to_string();
        let execution_id = body
            .get("execution_id")
            .and_then(Value::as_str)
            .map(str::to_string);
        CallOutcome::Failure {
            error_code,
            message,
            execution_id,
        }
    }
}

/// HTTP 状态码 → 稳定错误码（仅用于宿主未携带 `error_code` 的兜底）。
fn http_status_to_code(status: u16) -> String {
    let code = match status {
        400 => err_code::INVALID_ARGUMENT,
        401 => err_code::AUTHENTICATION_FAILED,
        403 => err_code::AUTHORIZATION_DENIED,
        404 => err_code::RESOURCE_NOT_FOUND,
        409 => err_code::REVISION_CONFLICT,
        422 => err_code::VALIDATION_FAILED,
        429 => err_code::RESOURCE_LIMIT_EXCEEDED,
        503 => err_code::RESOURCE_UNAVAILABLE,
        _ => err_code::INTERNAL_ERROR,
    };
    code.to_string()
}
