//! 统一主体模型（MLT-ARCH-012 §4）。
//!
//! 每个与系统交互的实体（用户、Agent、服务、MCP 客户端等）都有一个 `Principal` 记录，
//! 由 `PrincipalId` 唯一标识。主体类型决定默认权限边界与审计粒度。

use modlattice_kernel::{ActorId, PrincipalId, Timestamp};
use serde::{Deserialize, Serialize};

/// 主体类型（ARCH-012 §4.1 六类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrincipalType {
    /// 人类用户。
    User,
    /// AI Agent（受委托执行）。
    Agent,
    /// 内部服务（后台任务、定时作业）。
    Service,
    /// MCP 客户端（外部工具集成）。
    McpClient,
    /// 系统自身（内核操作、迁移）。
    System,
    /// CLI 客户端（命令行工具）。
    CliClient,
}

impl PrincipalType {
    /// 稳定标识串（列值）。
    pub fn as_str(self) -> &'static str {
        match self {
            PrincipalType::User => "USER",
            PrincipalType::Agent => "AGENT",
            PrincipalType::Service => "SERVICE",
            PrincipalType::McpClient => "MCP_CLIENT",
            PrincipalType::System => "SYSTEM",
            PrincipalType::CliClient => "CLI_CLIENT",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> Option<Self> {
        match text {
            "USER" => Some(PrincipalType::User),
            "AGENT" => Some(PrincipalType::Agent),
            "SERVICE" => Some(PrincipalType::Service),
            "MCP_CLIENT" => Some(PrincipalType::McpClient),
            "SYSTEM" => Some(PrincipalType::System),
            "CLI_CLIENT" => Some(PrincipalType::CliClient),
            _ => None,
        }
    }

    /// 词表（6 种）。
    pub const ALL: [PrincipalType; 6] = [
        PrincipalType::User,
        PrincipalType::Agent,
        PrincipalType::Service,
        PrincipalType::McpClient,
        PrincipalType::System,
        PrincipalType::CliClient,
    ];
}

/// 主体生命周期状态（ARCH-012 §4.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrincipalStatus {
    /// 活跃。
    Active,
    /// 已暂停（临时禁用，可恢复）。
    Suspended,
    /// 已禁用（管理员手动停用）。
    Disabled,
    /// 已锁定（安全事件触发自动锁定）。
    Locked,
    /// 待激活（已创建但未完成验证）。
    PendingActivation,
    /// 已归档（不再活跃，保留审计记录）。
    Archived,
}

impl PrincipalStatus {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            PrincipalStatus::Active => "ACTIVE",
            PrincipalStatus::Suspended => "SUSPENDED",
            PrincipalStatus::Disabled => "DISABLED",
            PrincipalStatus::Locked => "LOCKED",
            PrincipalStatus::PendingActivation => "PENDING_ACTIVATION",
            PrincipalStatus::Archived => "ARCHIVED",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> Option<Self> {
        match text {
            "ACTIVE" => Some(PrincipalStatus::Active),
            "SUSPENDED" => Some(PrincipalStatus::Suspended),
            "DISABLED" => Some(PrincipalStatus::Disabled),
            "LOCKED" => Some(PrincipalStatus::Locked),
            "PENDING_ACTIVATION" => Some(PrincipalStatus::PendingActivation),
            "ARCHIVED" => Some(PrincipalStatus::Archived),
            _ => None,
        }
    }

    /// 是否可执行操作（仅 `Active` 允许）。
    pub fn is_operational(self) -> bool {
        self == PrincipalStatus::Active
    }

    /// 词表（6 种）。
    pub const ALL: [PrincipalStatus; 6] = [
        PrincipalStatus::Active,
        PrincipalStatus::Suspended,
        PrincipalStatus::Disabled,
        PrincipalStatus::Locked,
        PrincipalStatus::PendingActivation,
        PrincipalStatus::Archived,
    ];
}

/// 认证方式（ARCH-012 §5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AuthenticationMethod {
    /// 本地密码。
    LocalPassword,
    /// OpenID Connect。
    Oidc,
    /// 单点登录。
    Sso,
    /// 多因素认证。
    Mfa,
    /// API 密钥。
    ApiKey,
    /// CLI 令牌。
    CliToken,
}

impl AuthenticationMethod {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            AuthenticationMethod::LocalPassword => "LOCAL_PASSWORD",
            AuthenticationMethod::Oidc => "OIDC",
            AuthenticationMethod::Sso => "SSO",
            AuthenticationMethod::Mfa => "MFA",
            AuthenticationMethod::ApiKey => "API_KEY",
            AuthenticationMethod::CliToken => "CLI_TOKEN",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> Option<Self> {
        match text {
            "LOCAL_PASSWORD" => Some(AuthenticationMethod::LocalPassword),
            "OIDC" => Some(AuthenticationMethod::Oidc),
            "SSO" => Some(AuthenticationMethod::Sso),
            "MFA" => Some(AuthenticationMethod::Mfa),
            "API_KEY" => Some(AuthenticationMethod::ApiKey),
            "CLI_TOKEN" => Some(AuthenticationMethod::CliToken),
            _ => None,
        }
    }

    /// 词表（6 种）。
    pub const ALL: [AuthenticationMethod; 6] = [
        AuthenticationMethod::LocalPassword,
        AuthenticationMethod::Oidc,
        AuthenticationMethod::Sso,
        AuthenticationMethod::Mfa,
        AuthenticationMethod::ApiKey,
        AuthenticationMethod::CliToken,
    ];
}

/// 安全主体（ARCH-012 §4）。
///
/// 每个与系统交互的实体的权威记录。主体一旦创建，其 `principal_id` 不可变；
/// 生命周期状态由管理员或安全事件驱动转换。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Principal {
    /// 主体身份（全局唯一）。
    pub principal_id: PrincipalId,
    /// 主体类型。
    pub principal_type: PrincipalType,
    /// 显示名称（用于 UI 与审计日志）。
    pub display_name: String,
    /// 生命周期状态。
    pub lifecycle_status: PrincipalStatus,
    /// 认证方式（可空：系统主体无需认证）。
    pub authentication_method: Option<AuthenticationMethod>,
    /// 创建时间。
    pub created_at: Timestamp,
}

impl Principal {
    /// 构造一个新主体（默认 `Active` 状态）。
    pub fn new(
        principal_id: PrincipalId,
        principal_type: PrincipalType,
        display_name: String,
        authentication_method: Option<AuthenticationMethod>,
        created_at: Timestamp,
    ) -> Self {
        Self {
            principal_id,
            principal_type,
            display_name,
            lifecycle_status: PrincipalStatus::Active,
            authentication_method,
            created_at,
        }
    }

    /// 是否可执行操作。
    pub fn is_operational(&self) -> bool {
        self.lifecycle_status.is_operational()
    }
}

/// Agent 身份绑定（ARCH-012 §4.3）。
///
/// Agent 作为独立主体参与系统交互，但必须绑定到其所有者用户。
/// Agent 的权限不得超越其所有者的权限（委托链约束）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentIdentity {
    /// Agent 的执行身份（与 `ActorId` 对应）。
    pub agent_id: ActorId,
    /// 关联的主体身份。
    pub principal_id: PrincipalId,
    /// 所有者用户身份（Agent 权限不得超过此用户的权限）。
    pub owner_user_id: PrincipalId,
    /// Agent 类型标识（如 `coding-agent`、`review-agent`）。
    pub agent_type: String,
    /// 能力范围（允许调用的 capability 列表）。
    pub capability_scope: Vec<String>,
    /// 生命周期状态。
    pub lifecycle_status: PrincipalStatus,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn principal_type_round_trips() {
        for pt in PrincipalType::ALL {
            assert_eq!(PrincipalType::from_storage(pt.as_str()), Some(pt));
        }
        assert_eq!(PrincipalType::ALL.len(), 6);
        assert_eq!(PrincipalType::from_storage("UNKNOWN"), None);
    }

    #[test]
    fn principal_status_round_trips() {
        for ps in PrincipalStatus::ALL {
            assert_eq!(PrincipalStatus::from_storage(ps.as_str()), Some(ps));
        }
        assert_eq!(PrincipalStatus::ALL.len(), 6);
        assert!(PrincipalStatus::Active.is_operational());
        assert!(!PrincipalStatus::Suspended.is_operational());
        assert!(!PrincipalStatus::Locked.is_operational());
    }

    #[test]
    fn authentication_method_round_trips() {
        for am in AuthenticationMethod::ALL {
            assert_eq!(AuthenticationMethod::from_storage(am.as_str()), Some(am));
        }
        assert_eq!(AuthenticationMethod::ALL.len(), 6);
    }

    #[test]
    fn principal_construction_defaults_to_active() {
        let id = PrincipalId::generate();
        let principal = Principal::new(
            id,
            PrincipalType::User,
            "Test User".to_string(),
            Some(AuthenticationMethod::Oidc),
            Timestamp::now_utc(),
        );
        assert!(principal.is_operational());
        assert_eq!(principal.lifecycle_status, PrincipalStatus::Active);
    }
}
