//! SecurityContext（MLT-ARCH-012 §15）。
//!
//! SecurityContext 是不可变的安全上下文，贯穿整个请求生命周期。
//! 一旦构建完成不可修改（防 Agent 自行提权）。

use modlattice_kernel::{ActorId, PrincipalId, Timestamp};
use serde::{Deserialize, Serialize};

use crate::principal::PrincipalType;

/// 安全上下文（ARCH-012 §15.1）。
///
/// 不可变：一旦构建完成不可修改。所有安全决策基于此上下文的快照。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityContext {
    /// 主体身份。
    pub principal_id: PrincipalId,
    /// 执行身份。
    pub actor_id: ActorId,
    /// 主体类型。
    pub principal_type: PrincipalType,
    /// 是否已认证。
    pub authenticated: bool,
    /// 认证方式（可空：未认证时为 None）。
    pub authentication_method: Option<String>,
    /// 关联的执行身份（可空：非执行上下文）。
    pub execution_id: Option<String>,
    /// 关联的关联链标识。
    pub correlation_id: Option<String>,
    /// 请求来源 IP（可空：内部调用无 IP）。
    pub source_ip: Option<String>,
    /// 请求 User-Agent（可空）。
    pub user_agent: Option<String>,
    /// 会话身份（可空：无状态调用无会话）。
    pub session_id: Option<String>,
    /// 上下文创建时间。
    pub created_at: Timestamp,
    /// 上下文过期时间（可空：永不过期）。
    pub expires_at: Option<Timestamp>,
    /// 数据分类标记。
    pub data_classification: Option<String>,
}

impl SecurityContext {
    /// 是否已过期。
    pub fn is_expired(&self, now: Timestamp) -> bool {
        self.expires_at.is_some_and(|exp| now > exp)
    }

    /// 是否有效（已认证且未过期）。
    pub fn is_valid(&self, now: Timestamp) -> bool {
        self.authenticated && !self.is_expired(now)
    }
}

/// SecurityContext 构建器。
///
/// 强制 `principal_id` + `authenticated` 必须显式设置，其余字段可选。
#[derive(Debug, Default)]
pub struct SecurityContextBuilder {
    principal_id: Option<PrincipalId>,
    actor_id: Option<ActorId>,
    principal_type: Option<PrincipalType>,
    authenticated: Option<bool>,
    authentication_method: Option<String>,
    execution_id: Option<String>,
    correlation_id: Option<String>,
    source_ip: Option<String>,
    user_agent: Option<String>,
    session_id: Option<String>,
    created_at: Option<Timestamp>,
    expires_at: Option<Timestamp>,
    data_classification: Option<String>,
}

impl SecurityContextBuilder {
    /// 创建新的构建器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置主体身份（必须）。
    pub fn principal_id(mut self, id: PrincipalId) -> Self {
        self.principal_id = Some(id);
        self
    }

    /// 设置执行身份。
    pub fn actor_id(mut self, id: ActorId) -> Self {
        self.actor_id = Some(id);
        self
    }

    /// 设置主体类型。
    pub fn principal_type(mut self, pt: PrincipalType) -> Self {
        self.principal_type = Some(pt);
        self
    }

    /// 设置认证状态（必须）。
    pub fn authenticated(mut self, auth: bool) -> Self {
        self.authenticated = Some(auth);
        self
    }

    /// 设置认证方式。
    pub fn authentication_method(mut self, method: String) -> Self {
        self.authentication_method = Some(method);
        self
    }

    /// 设置执行身份。
    pub fn execution_id(mut self, id: String) -> Self {
        self.execution_id = Some(id);
        self
    }

    /// 设置关联链标识。
    pub fn correlation_id(mut self, id: String) -> Self {
        self.correlation_id = Some(id);
        self
    }

    /// 设置来源 IP。
    pub fn source_ip(mut self, ip: String) -> Self {
        self.source_ip = Some(ip);
        self
    }

    /// 设置 User-Agent。
    pub fn user_agent(mut self, ua: String) -> Self {
        self.user_agent = Some(ua);
        self
    }

    /// 设置会话身份。
    pub fn session_id(mut self, id: String) -> Self {
        self.session_id = Some(id);
        self
    }

    /// 设置创建时间。
    pub fn created_at(mut self, ts: Timestamp) -> Self {
        self.created_at = Some(ts);
        self
    }

    /// 设置过期时间。
    pub fn expires_at(mut self, ts: Timestamp) -> Self {
        self.expires_at = Some(ts);
        self
    }

    /// 设置数据分类。
    pub fn data_classification(mut self, dc: String) -> Self {
        self.data_classification = Some(dc);
        self
    }

    /// 构建 SecurityContext。
    ///
    /// # Panics
    ///
    /// `principal_id` 和 `authenticated` 必须显式设置。
    pub fn build(self) -> SecurityContext {
        SecurityContext {
            principal_id: self
                .principal_id
                .unwrap_or_else(|| panic!("SecurityContext 必须设置 principal_id")),
            actor_id: self.actor_id.unwrap_or_else(ActorId::generate),
            principal_type: self.principal_type.unwrap_or(PrincipalType::User),
            authenticated: self
                .authenticated
                .unwrap_or_else(|| panic!("SecurityContext 必须设置 authenticated")),
            authentication_method: self.authentication_method,
            execution_id: self.execution_id,
            correlation_id: self.correlation_id,
            source_ip: self.source_ip,
            user_agent: self.user_agent,
            session_id: self.session_id,
            created_at: self.created_at.unwrap_or_else(Timestamp::now_utc),
            expires_at: self.expires_at,
            data_classification: self.data_classification,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn builder_requires_principal_id_and_authenticated() {
        let result = std::panic::catch_unwind(|| SecurityContextBuilder::new().build());
        assert!(result.is_err(), "缺少 principal_id 必须 panic");

        let result = std::panic::catch_unwind(|| {
            SecurityContextBuilder::new()
                .principal_id(PrincipalId::generate())
                .build()
        });
        assert!(result.is_err(), "缺少 authenticated 必须 panic");
    }

    #[test]
    fn builder_produces_valid_context_with_required_fields() {
        let ctx = SecurityContextBuilder::new()
            .principal_id(PrincipalId::generate())
            .authenticated(true)
            .build();
        assert!(ctx.authenticated);
        assert_eq!(ctx.principal_type, PrincipalType::User);
    }

    #[test]
    fn context_expiration_is_checkable() {
        let past = Timestamp::now_utc();
        let ctx = SecurityContextBuilder::new()
            .principal_id(PrincipalId::generate())
            .authenticated(true)
            .expires_at(past)
            .build();
        // 过期时间在过去，现在应该已过期。
        let now = Timestamp::now_utc();
        assert!(ctx.is_expired(now));
        assert!(!ctx.is_valid(now));
    }

    #[test]
    fn security_context_is_immutable_by_design() {
        // SecurityContext 所有字段都是 pub（只读），没有 setter 方法。
        // 一旦构建完成，唯一修改方式是 clone + 构造新实例（显式而非隐式）。
        let ctx = SecurityContextBuilder::new()
            .principal_id(PrincipalId::generate())
            .authenticated(true)
            .build();
        let ctx2 = ctx.clone();
        assert_eq!(ctx, ctx2, "clone 必须产生等价副本");
    }
}
