//! 审计事件（MLT-ARCH-012 §13 + MLT-11-05）。
//!
//! 审计事件一旦写入不可修改/删除（完整性保护）。

use modlattice_kernel::{ActorId, PrincipalId, Timestamp};
use serde::{Deserialize, Serialize};

/// 审计事件类型（ARCH-012 §13.1 + MLT-11-05 十四类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AuditEventType {
    /// 认证事件。
    Authentication,
    /// 授权决策。
    Authorization,
    /// 主体管理。
    PrincipalManagement,
    /// 委托操作。
    Delegation,
    /// 审批操作。
    Approval,
    /// 模型操作。
    ModelOperation,
    /// 能力执行。
    CapabilityExecution,
    /// 配置变更。
    ConfigurationChange,
    /// 数据访问。
    DataAccess,
    /// 数据修改。
    DataModification,
    /// 安全策略变更。
    SecurityPolicyChange,
    /// 系统启动/关闭。
    SystemLifecycle,
    /// 错误/异常。
    Error,
    /// 其他。
    Other,
}

impl AuditEventType {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            AuditEventType::Authentication => "AUTHENTICATION",
            AuditEventType::Authorization => "AUTHORIZATION",
            AuditEventType::PrincipalManagement => "PRINCIPAL_MANAGEMENT",
            AuditEventType::Delegation => "DELEGATION",
            AuditEventType::Approval => "APPROVAL",
            AuditEventType::ModelOperation => "MODEL_OPERATION",
            AuditEventType::CapabilityExecution => "CAPABILITY_EXECUTION",
            AuditEventType::ConfigurationChange => "CONFIGURATION_CHANGE",
            AuditEventType::DataAccess => "DATA_ACCESS",
            AuditEventType::DataModification => "DATA_MODIFICATION",
            AuditEventType::SecurityPolicyChange => "SECURITY_POLICY_CHANGE",
            AuditEventType::SystemLifecycle => "SYSTEM_LIFECYCLE",
            AuditEventType::Error => "ERROR",
            AuditEventType::Other => "OTHER",
        }
    }

    /// 词表（14 种）。
    pub const ALL: [AuditEventType; 14] = [
        AuditEventType::Authentication,
        AuditEventType::Authorization,
        AuditEventType::PrincipalManagement,
        AuditEventType::Delegation,
        AuditEventType::Approval,
        AuditEventType::ModelOperation,
        AuditEventType::CapabilityExecution,
        AuditEventType::ConfigurationChange,
        AuditEventType::DataAccess,
        AuditEventType::DataModification,
        AuditEventType::SecurityPolicyChange,
        AuditEventType::SystemLifecycle,
        AuditEventType::Error,
        AuditEventType::Other,
    ];
}

/// 审计决策结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AuditDecision {
    /// 放行。
    Allowed,
    /// 拒绝。
    Denied,
    /// 需要审批。
    RequiresApproval,
}

impl AuditDecision {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            AuditDecision::Allowed => "ALLOWED",
            AuditDecision::Denied => "DENIED",
            AuditDecision::RequiresApproval => "REQUIRES_APPROVAL",
        }
    }

    /// 词表（3 种）。
    pub const ALL: [AuditDecision; 3] = [
        AuditDecision::Allowed,
        AuditDecision::Denied,
        AuditDecision::RequiresApproval,
    ];
}

/// 审计事件（ARCH-012 §13.1 十七字段）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEvent {
    /// 事件身份。
    pub event_id: String,
    /// 事件类型。
    pub event_type: AuditEventType,
    /// 事件时间。
    pub timestamp: Timestamp,
    /// 主体身份。
    pub principal_id: Option<PrincipalId>,
    /// 执行身份。
    pub actor_id: Option<ActorId>,
    /// 决策结论。
    pub decision: Option<AuditDecision>,
    /// 目标资源。
    pub resource: Option<String>,
    /// 操作。
    pub action: Option<String>,
    /// 结果描述。
    pub result: Option<String>,
    /// 来源 IP。
    pub source_ip: Option<String>,
    /// User-Agent。
    pub user_agent: Option<String>,
    /// 会话身份。
    pub session_id: Option<String>,
    /// 关联执行身份。
    pub execution_id: Option<String>,
    /// 关联链标识。
    pub correlation_id: Option<String>,
    /// 数据分类。
    pub data_classification: Option<String>,
    /// 风险等级。
    pub risk_level: Option<String>,
    /// 附加上下文（JSON 文本）。
    pub context_json: Option<String>,
}

/// 审计服务 trait。
pub trait AuditService: Send + Sync {
    /// 记录审计事件（一旦写入不可修改/删除）。
    fn record(&self, event: AuditEvent) -> Result<(), String>;

    /// 查询审计事件。
    fn query(&self, filter: &AuditFilter) -> Result<Vec<AuditEvent>, String>;
}

/// 审计查询过滤器。
#[derive(Debug, Clone, Default)]
pub struct AuditFilter {
    /// 按事件类型过滤。
    pub event_type: Option<AuditEventType>,
    /// 按主体身份过滤。
    pub principal_id: Option<PrincipalId>,
    /// 按时间范围过滤。
    pub since: Option<Timestamp>,
    /// 按时间范围过滤。
    pub until: Option<Timestamp>,
    /// 最大返回条数。
    pub limit: Option<usize>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn audit_event_type_round_trips() {
        assert_eq!(AuditEventType::ALL.len(), 14);
        for et in AuditEventType::ALL {
            let text = et.as_str();
            assert!(!text.is_empty());
        }
    }

    #[test]
    fn audit_event_is_constructable() {
        let event = AuditEvent {
            event_id: "evt-1".to_string(),
            event_type: AuditEventType::Authorization,
            timestamp: Timestamp::now_utc(),
            principal_id: Some(PrincipalId::generate()),
            actor_id: None,
            decision: Some(AuditDecision::Allowed),
            resource: Some("model:read".to_string()),
            action: Some("read".to_string()),
            result: Some("success".to_string()),
            source_ip: None,
            user_agent: None,
            session_id: None,
            execution_id: None,
            correlation_id: None,
            data_classification: None,
            risk_level: None,
            context_json: None,
        };
        assert_eq!(event.event_type, AuditEventType::Authorization);
    }
}
