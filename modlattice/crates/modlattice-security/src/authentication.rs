//! 可信身份与会话（MLT-ARCH-011 §5、MLT-ARCH-012 §4/§5；完整 P0 收口 B03 第 2 项）。
//!
//! 本模块回答一个边界问题：**执行/授权所依赖的身份从哪里来**。答案只能是
//! 「已校验的 Bearer 令牌」或「OS 安全存储里的本地会话」，绝不能是协议请求体里
//! 自带的 `actor_id` / `roles` / `tenant_id` 字段——那些是**待验证的断言**，不是信任源。
//!
//! 因此：
//!
//! 1. [`VerifiedIdentity`] 的字段全部私有，只能由本 crate 的 [`Authenticator`]（或本地
//!    OS 会话构造入口）产出，外部 crate 与协议层无法凭空 `struct` 出一个可信身份。
//! 2. [`BearerToken`] 是**不透明**凭据：仓储侧只存其摘要 [`ContentDigest`]，明文只在签发时
//!    一次性返回给客户端；`Debug` 输出对明文脱敏，避免令牌泄漏进日志。
//! 3. 会话是**短期**的：签发必须带 TTL，过期后 [`Authenticator::verify`] 直接拒绝；支持
//!    撤销（[`Authenticator::revoke_session`]）与轮换（[`Authenticator::rotate`]）。
//! 4. 令牌携带的 `roles` / `tenant_id` 来自签发时写入的可信记录，`verify` 回读时以记录为准，
//!    请求方无法在校验阶段篡改。
//!
//! 依赖纪律：本模块只依赖 `modlattice-kernel` 与 crate 内既有类型，不引入 model/repository/
//! capability（由 `architecture.rs` 与 `deps-check.py` 强制）。真实的凭据校验（口令/ OIDC 回调）
//! 与令牌落库由 `modlattice-repository`/`modlattice-storage-*` 提供（B03 的
//! `credential_repository` / `security_store`），此处提供的是**身份可信化与会话生命周期机制**。

use std::collections::HashMap;
use std::fmt;

use modlattice_kernel::{ActorId, ContentDigest, EntityId, PrincipalId, TenantId, Timestamp};

use crate::error::SecurityError;
use crate::principal::AuthenticationMethod;
use crate::rbac::Role;

/// 一次签发允许的默认最大存活秒数（短期会话上界，约 12 小时）。
///
/// 签发 TTL 超过该上界会被拒绝：可信身份不应通过一张长效令牌被无限期复用。
pub const DEFAULT_MAX_TTL_SECS: i64 = 12 * 60 * 60;

/// 会话身份：一次已认证登录的短期标识，用于撤销/轮换与审计关联。
///
/// 包装 [`EntityId`]，与 `PrincipalId`（长期主体）、`ActorId`（执行主体）语义分离：
/// 同一 `PrincipalId` 可以同时持有多个活动 `SessionId`，撤销其一不影响其它。
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionId(EntityId);

impl SessionId {
    /// 生成新的随机会话身份（UUIDv7）。
    fn generate() -> Self {
        Self(EntityId::now_v7())
    }

    /// 稳定文本表示（持久化列 / 审计引用）。
    #[must_use]
    pub fn to_text(&self) -> String {
        self.0.to_text()
    }

    /// 严格解析外部输入（仓储读路径 / 协议回传）。非法形状返回认证失败错误。
    pub fn parse(input: &str) -> Result<Self, SecurityError> {
        EntityId::parse(input)
            .map(Self)
            .map_err(|err| SecurityError::AuthenticationFailed {
                reason: format!("会话标识无法解析：{err}"),
            })
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Debug for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SessionId({})", self.0)
    }
}

/// 不透明 Bearer 令牌的明文载体。
///
/// 只在 [`Authenticator::issue`] / [`Authenticator::rotate`] 的结果中出现一次，交给客户端；
/// 服务端仓储侧只保存 `BearerToken::digest`（`pub(crate)`）。`Debug` 对明文脱敏，防止日志泄漏。
#[derive(Clone)]
pub struct BearerToken {
    secret: String,
}

impl BearerToken {
    /// 计算摘要——这是允许落库/入内存索引的唯一形态。
    pub(crate) fn digest(&self) -> ContentDigest {
        ContentDigest::of_bytes(self.secret.as_bytes())
    }

    /// 取回可发送给客户端的明文（HTTP `Authorization` 头等）。
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.secret
    }
}

impl fmt::Debug for BearerToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // 绝不打印明文：仅暴露长度，便于诊断"是否误把令牌写进日志"。
        write!(f, "BearerToken(<redacted len={}>)", self.secret.len())
    }
}

/// 可信身份快照：授权与执行只应引用它，而不是请求体里的原始字段。
///
/// 字段私有且无 setter——一旦签发即不可变（防 Agent 自行提权，与
/// [`crate::security_context::SecurityContext`] 同口径）。通过访问器读取。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedIdentity {
    principal_id: PrincipalId,
    actor_id: ActorId,
    tenant_id: TenantId,
    roles: Vec<Role>,
    session_id: SessionId,
    authentication_method: AuthenticationMethod,
    issued_at: Timestamp,
    expires_at: Timestamp,
}

impl VerifiedIdentity {
    /// 长期主体身份。
    #[must_use]
    pub fn principal_id(&self) -> PrincipalId {
        self.principal_id
    }

    /// 执行主体身份（对应 `ExecutionContext.actor_id`）。
    #[must_use]
    pub fn actor_id(&self) -> ActorId {
        self.actor_id
    }

    /// 租户边界。
    #[must_use]
    pub fn tenant_id(&self) -> &TenantId {
        &self.tenant_id
    }

    /// 已认证角色集合（来自签发时的可信记录，非请求自报）。
    #[must_use]
    pub fn roles(&self) -> &[Role] {
        &self.roles
    }

    /// 会话身份。
    #[must_use]
    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    /// 认证方式。
    #[must_use]
    pub fn authentication_method(&self) -> AuthenticationMethod {
        self.authentication_method
    }

    /// 签发时刻。
    #[must_use]
    pub fn issued_at(&self) -> Timestamp {
        self.issued_at
    }

    /// 过期时刻。
    #[must_use]
    pub fn expires_at(&self) -> Timestamp {
        self.expires_at
    }

    /// 是否持有指定角色。
    #[must_use]
    pub fn has_role(&self, role: Role) -> bool {
        self.roles.contains(&role)
    }

    /// 是否在给定时刻过期（`now >= expires_at` 视为过期，边界取拒绝）。
    #[must_use]
    pub fn is_expired(&self, now: Timestamp) -> bool {
        now >= self.expires_at
    }

    /// 请求体声称的执行主体是否与可信身份一致。
    ///
    /// 用于协议层：请求可以携带 `actor_id` 作为**断言**，只有与可信身份相符才被采纳；
    /// 不符即以可信身份为准（或直接拒绝），从而落实"请求字段不构成信任"。
    #[must_use]
    pub fn matches_actor(&self, claimed: ActorId) -> bool {
        self.actor_id == claimed
    }
}

/// 签发一条会话所需的可信输入。
///
/// 由认证子系统在校验凭据成功后构造（口令校验、OIDC 回调、本地 OS 会话），
/// 其中的 `roles` / `tenant_id` 必须来自可信主体/成员关系存储。
#[derive(Debug, Clone)]
pub struct SessionSpec {
    /// 长期主体身份。
    pub principal_id: PrincipalId,
    /// 执行主体身份。
    pub actor_id: ActorId,
    /// 租户边界。
    pub tenant_id: TenantId,
    /// 已认证角色集合。
    pub roles: Vec<Role>,
    /// 认证方式。
    pub authentication_method: AuthenticationMethod,
    /// 存活秒数（相对签发时刻）。
    pub ttl_secs: i64,
}

/// 一次签发/轮换的结果：明文令牌（仅返回一次）+ 可回读的可信身份。
#[derive(Debug, Clone)]
pub struct IssuedSession {
    /// 交给客户端的不透明令牌明文。
    pub token: BearerToken,
    /// 会话身份（撤销/轮换/审计引用）。
    pub session_id: SessionId,
    /// 对应的可信身份。
    pub identity: VerifiedIdentity,
}

/// 服务端保存的会话记录：只存令牌摘要，绝不存明文。
#[derive(Debug, Clone)]
struct SessionRecord {
    digest_hex: String,
    principal_id: PrincipalId,
    actor_id: ActorId,
    tenant_id: TenantId,
    roles: Vec<Role>,
    session_id: SessionId,
    authentication_method: AuthenticationMethod,
    issued_at: Timestamp,
    expires_at: Timestamp,
    revoked: bool,
}

impl SessionRecord {
    fn to_identity(&self) -> VerifiedIdentity {
        VerifiedIdentity {
            principal_id: self.principal_id,
            actor_id: self.actor_id,
            tenant_id: self.tenant_id.clone(),
            roles: self.roles.clone(),
            session_id: self.session_id,
            authentication_method: self.authentication_method,
            issued_at: self.issued_at,
            expires_at: self.expires_at,
        }
    }
}

/// 会话签发与校验器（可信身份的唯一产出入口）。
///
/// 阶段 1 用进程内会话表承载已签发令牌摘要；生产 Server 侧（B10）由
/// `security_store` 把这些记录持久化并支持跨进程/重启回读，接口语义不变。
#[derive(Debug, Default, Clone)]
pub struct Authenticator {
    /// 令牌摘要 -> 记录。
    by_digest: HashMap<String, SessionRecord>,
    /// 会话身份 -> 令牌摘要（撤销/轮换需要按会话定位）。
    digest_by_session: HashMap<String, String>,
    max_ttl_secs: i64,
}

impl Authenticator {
    /// 以默认 TTL 上界构造。
    #[must_use]
    pub fn new() -> Self {
        Self::with_max_ttl_secs(DEFAULT_MAX_TTL_SECS)
    }

    /// 自定义 TTL 上界（<=0 视为配置缺陷，回落默认值）。
    #[must_use]
    pub fn with_max_ttl_secs(max_ttl_secs: i64) -> Self {
        Self {
            by_digest: HashMap::new(),
            digest_by_session: HashMap::new(),
            max_ttl_secs: if max_ttl_secs <= 0 {
                DEFAULT_MAX_TTL_SECS
            } else {
                max_ttl_secs
            },
        }
    }

    /// 签发一条短期会话，返回明文令牌与可信身份。
    ///
    /// `ttl_secs` 必须落在 `(0, max_ttl_secs]`；越界以认证失败拒绝，避免长效凭据。
    pub fn issue(
        &mut self,
        spec: &SessionSpec,
        now: Timestamp,
    ) -> Result<IssuedSession, SecurityError> {
        if spec.ttl_secs <= 0 {
            return Err(SecurityError::AuthenticationFailed {
                reason: format!("会话 TTL 必须为正秒数，收到 {}", spec.ttl_secs),
            });
        }
        if spec.ttl_secs > self.max_ttl_secs {
            return Err(SecurityError::AuthenticationFailed {
                reason: format!(
                    "会话 TTL {} 超过上界 {}（短期会话约束）",
                    spec.ttl_secs, self.max_ttl_secs
                ),
            });
        }
        let token = BearerToken {
            secret: Self::random_secret(),
        };
        let session_id = SessionId::generate();
        let expires_at = Self::plus_secs(now, spec.ttl_secs);
        let record = SessionRecord {
            digest_hex: token.digest().to_hex(),
            principal_id: spec.principal_id,
            actor_id: spec.actor_id,
            tenant_id: spec.tenant_id.clone(),
            roles: spec.roles.clone(),
            session_id,
            authentication_method: spec.authentication_method,
            issued_at: now,
            expires_at,
            revoked: false,
        };
        let identity = record.to_identity();
        self.digest_by_session
            .insert(session_id.to_text(), record.digest_hex.clone());
        self.by_digest.insert(record.digest_hex.clone(), record);
        Ok(IssuedSession {
            token,
            session_id,
            identity,
        })
    }

    /// 校验令牌，成功返回可信身份，失败给出可诊断的 [`SecurityError`]。
    ///
    /// 未知令牌 / 已撤销 / 已过期分别拒绝；未知与撤销统一按认证失败处理，不泄漏差异。
    pub fn verify(
        &self,
        token: &BearerToken,
        now: Timestamp,
    ) -> Result<VerifiedIdentity, SecurityError> {
        let digest_hex = token.digest().to_hex();
        let Some(record) = self.by_digest.get(&digest_hex) else {
            return Err(SecurityError::AuthenticationFailed {
                reason: "令牌未对应任何已签发会话（未知或已销毁）".to_string(),
            });
        };
        if record.revoked {
            return Err(SecurityError::AuthenticationFailed {
                reason: format!("会话 {} 已撤销", record.session_id),
            });
        }
        if now >= record.expires_at {
            return Err(SecurityError::CredentialExpired {
                principal_id: record.principal_id.to_text(),
            });
        }
        Ok(record.to_identity())
    }

    /// 按会话身份撤销：返回是否命中一条此前未撤销的会话。
    pub fn revoke_session(&mut self, session_id: &SessionId) -> bool {
        let Some(digest_hex) = self.digest_by_session.get(&session_id.to_text()).cloned() else {
            return false;
        };
        match self.by_digest.get_mut(&digest_hex) {
            Some(record) if !record.revoked => {
                record.revoked = true;
                true
            }
            _ => false,
        }
    }

    /// 轮换：撤销旧令牌对应会话并以其可信记录重签一条新短期会话。
    ///
    /// 旧令牌必须仍有效（未撤销、未过期），否则拒绝——不允许用失效令牌换取新令牌。
    pub fn rotate(
        &mut self,
        token: &BearerToken,
        now: Timestamp,
    ) -> Result<IssuedSession, SecurityError> {
        let digest_hex = token.digest().to_hex();
        let Some(record) = self.by_digest.get(&digest_hex).cloned() else {
            return Err(SecurityError::AuthenticationFailed {
                reason: "轮换令牌未对应任何已签发会话".to_string(),
            });
        };
        if record.revoked {
            return Err(SecurityError::AuthenticationFailed {
                reason: format!("会话 {} 已撤销，无法轮换", record.session_id),
            });
        }
        if now >= record.expires_at {
            return Err(SecurityError::CredentialExpired {
                principal_id: record.principal_id.to_text(),
            });
        }
        // 先撤销旧记录，保证一次登录只有一个有效令牌。
        self.revoke_session(&record.session_id);
        let remaining = Self::secs_between(now, record.expires_at).max(1);
        let ttl_secs = remaining.min(self.max_ttl_secs);
        let spec = SessionSpec {
            principal_id: record.principal_id,
            actor_id: record.actor_id,
            tenant_id: record.tenant_id,
            roles: record.roles,
            authentication_method: record.authentication_method,
            ttl_secs,
        };
        self.issue(&spec, now)
    }

    /// 当前未撤销的活动会话数（诊断 / 测试）。
    #[must_use]
    pub fn active_session_count(&self) -> usize {
        self.by_digest
            .values()
            .filter(|record| !record.revoked)
            .count()
    }

    /// 生成不可猜测的令牌明文：拼接两个 UUIDv7 的字节十六进制。
    fn random_secret() -> String {
        let a = EntityId::now_v7();
        let b = EntityId::now_v7();
        format!("{}.{}", a.to_text(), b.to_text())
    }

    /// 时间加法（秒），用 unix_nanos 做纯算术，避免引入额外时钟库。
    fn plus_secs(base: Timestamp, secs: i64) -> Timestamp {
        let nanos = base.unix_nanos() + i128::from(secs) * 1_000_000_000;
        Timestamp::from_unix_nanos(nanos).unwrap_or(base)
    }

    /// 两个时刻间的整秒数（`to - from`，向下取整；负数归零）。
    fn secs_between(from: Timestamp, to: Timestamp) -> i64 {
        let delta = to.unix_nanos() - from.unix_nanos();
        if delta <= 0 {
            0
        } else {
            (delta / 1_000_000_000) as i64
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn spec(tenant: &str, roles: Vec<Role>, ttl: i64) -> SessionSpec {
        SessionSpec {
            principal_id: PrincipalId::generate(),
            actor_id: ActorId::generate(),
            tenant_id: TenantId::parse(tenant).unwrap(),
            roles,
            authentication_method: AuthenticationMethod::Oidc,
            ttl_secs: ttl,
        }
    }

    fn now() -> Timestamp {
        Timestamp::now_utc()
    }

    #[test]
    fn issued_token_verifies_and_carries_trusted_roles() {
        let mut auth = Authenticator::new();
        let base = now();
        let issued = auth
            .issue(&spec("acme", vec![Role::ProjectEditor], 3600), base)
            .unwrap();
        let identity = auth.verify(&issued.token, base).unwrap();
        assert_eq!(identity.principal_id(), issued.identity.principal_id());
        assert_eq!(identity.tenant_id().as_str(), "acme");
        assert!(identity.has_role(Role::ProjectEditor));
        assert!(!identity.has_role(Role::SystemAdmin));
    }

    #[test]
    fn unknown_token_is_denied() {
        let auth = Authenticator::new();
        let forged = BearerToken {
            secret: "guess-me-not".to_string(),
        };
        let err = auth.verify(&forged, now()).unwrap_err();
        assert_eq!(err.code(), "SECURITY_AUTHENTICATION_FAILED");
    }

    #[test]
    fn expired_session_is_denied() {
        let mut auth = Authenticator::new();
        let base = now();
        let issued = auth
            .issue(&spec("acme", vec![Role::ProjectViewer], 60), base)
            .unwrap();
        // 越过过期时刻。
        let later = Authenticator::plus_secs(base, 61);
        let err = auth.verify(&issued.token, later).unwrap_err();
        assert_eq!(err.code(), "SECURITY_CREDENTIAL_EXPIRED");
    }

    #[test]
    fn revoked_session_no_longer_verifies() {
        let mut auth = Authenticator::new();
        let base = now();
        let issued = auth
            .issue(&spec("acme", vec![Role::ProjectEditor], 3600), base)
            .unwrap();
        assert!(auth.revoke_session(&issued.session_id));
        // 二次撤销不再命中。
        assert!(!auth.revoke_session(&issued.session_id));
        let err = auth.verify(&issued.token, base).unwrap_err();
        assert_eq!(err.code(), "SECURITY_AUTHENTICATION_FAILED");
    }

    #[test]
    fn rotation_invalidates_old_token_and_preserves_trusted_fields() {
        let mut auth = Authenticator::new();
        let base = now();
        let issued = auth
            .issue(&spec("tenant-1", vec![Role::AgentOperator], 3600), base)
            .unwrap();
        let rotated = auth.rotate(&issued.token, base).unwrap();
        // 旧令牌失效。
        assert!(auth.verify(&issued.token, base).is_err());
        // 新令牌继承可信角色与租户（非请求可改）。
        let identity = auth.verify(&rotated.token, base).unwrap();
        assert_eq!(identity.tenant_id().as_str(), "tenant-1");
        assert!(identity.has_role(Role::AgentOperator));
        // 一次登录只留一条活动会话。
        assert_eq!(auth.active_session_count(), 1);
    }

    #[test]
    fn overlong_ttl_is_rejected() {
        let mut auth = Authenticator::with_max_ttl_secs(100);
        let base = now();
        assert!(
            auth.issue(&spec("acme", vec![Role::Auditor], 101), base)
                .is_err()
        );
        assert!(
            auth.issue(&spec("acme", vec![Role::Auditor], 0), base)
                .is_err()
        );
        assert!(
            auth.issue(&spec("acme", vec![Role::Auditor], -5), base)
                .is_err()
        );
    }

    #[test]
    fn token_debug_redacts_secret() {
        let token = BearerToken {
            secret: "super-secret-value".to_string(),
        };
        let debug = format!("{token:?}");
        assert!(
            !debug.contains("super-secret-value"),
            "Debug 不得泄漏明文：{debug}"
        );
    }

    #[test]
    fn request_claimed_actor_must_match_trusted_identity() {
        let mut auth = Authenticator::new();
        let base = now();
        let s = spec("acme", vec![Role::ProjectViewer], 3600);
        let actor = s.actor_id;
        let issued = auth.issue(&s, base).unwrap();
        let identity = auth.verify(&issued.token, base).unwrap();
        assert!(identity.matches_actor(actor));
        assert!(!identity.matches_actor(ActorId::generate()));
    }
}
