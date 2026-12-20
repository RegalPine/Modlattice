-- MLT B10 / 0002_security_identity —— 身份与安全端口结构（对齐 SQLite 权威 0005/0007/0009）。
-- 承接 0001_core：补齐 tenants 生命周期列，新建 principals / credentials / role_assignments。
-- 方言纪律：
--   * 不复用 PRAGMA / AUTOINCREMENT；时间戳端口层以 RFC-3339 文本入参，故新表用 TEXT，
--     与 SQLite 的 `created_at: String` 记录口径一致（保证 get 往返字节相同）；
--   * 唯一冲突（主键 / 活动摘要）与外键冲突分别由独立约束表达，便于错误分类映射；
--   * 活动摘要唯一用 PG 部分唯一索引 `WHERE lifecycle_status='ACTIVE'`，撤销即释放。
-- 租户身份表刻意**不带 tenant_id**：主体/凭据/角色是全局身份平面（ARCH-012 §4/§6），
-- 与 SQLite 权威及 Port trait 的入参签名一致；跨租户业务隔离仍由 projects/models 的 RLS 承担。

-- tenants 是控制平面：补生命周期列（0001 只有身份与创建时刻）。
ALTER TABLE tenants ADD COLUMN IF NOT EXISTS display_name     TEXT NOT NULL DEFAULT '';
ALTER TABLE tenants ADD COLUMN IF NOT EXISTS lifecycle_status TEXT NOT NULL DEFAULT 'ACTIVE';
CREATE INDEX IF NOT EXISTS ix_tenants_status ON tenants (lifecycle_status);

-- 主体：User / Service / Agent 统一身份（ARCH-012 §4）。
CREATE TABLE IF NOT EXISTS principals (
    principal_id          TEXT PRIMARY KEY,
    principal_type        TEXT NOT NULL,
    display_name          TEXT NOT NULL,
    lifecycle_status      TEXT NOT NULL DEFAULT 'ACTIVE',
    authentication_method TEXT,
    created_at            TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ix_principals_type   ON principals (principal_type);
CREATE INDEX IF NOT EXISTS ix_principals_status ON principals (lifecycle_status);

-- 凭据：只存验证子串摘要，绝不存原始秘密（ARCH-011 §5）。principal_id 外键约束防孤儿身份。
CREATE TABLE IF NOT EXISTS credentials (
    credential_id    TEXT PRIMARY KEY,
    principal_id     TEXT NOT NULL REFERENCES principals (principal_id),
    method           TEXT NOT NULL,
    secret_digest    TEXT NOT NULL,
    lifecycle_status TEXT NOT NULL DEFAULT 'ACTIVE',
    created_at       TEXT NOT NULL,
    rotated_at       TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS ux_credentials_active_digest
    ON credentials (secret_digest) WHERE lifecycle_status = 'ACTIVE';
CREATE INDEX IF NOT EXISTS ix_credentials_principal ON credentials (principal_id);

-- 角色分配：主体在某一范围内的角色（ARCH-012 §6）。
CREATE TABLE IF NOT EXISTS role_assignments (
    assignment_id TEXT PRIMARY KEY,
    principal_id  TEXT NOT NULL REFERENCES principals (principal_id),
    role          TEXT NOT NULL,
    scope         TEXT NOT NULL,
    granted_at    TEXT NOT NULL,
    expires_at    TEXT
);
CREATE INDEX IF NOT EXISTS ix_role_assignments_principal ON role_assignments (principal_id);
CREATE INDEX IF NOT EXISTS ix_role_assignments_scope     ON role_assignments (scope);

-- 授权 mlt_app 只读活动视图：业务认证路径可查凭据/主体/角色以判定权限，
-- 但写入一律经控制平面端口（admin 连接），应用角色不得改身份平面（防提权）。
GRANT USAGE ON SCHEMA public TO mlt_app;
GRANT SELECT ON principals, credentials, role_assignments TO mlt_app;
