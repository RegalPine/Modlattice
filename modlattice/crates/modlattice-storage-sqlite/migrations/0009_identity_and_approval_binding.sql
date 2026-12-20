-- 0009: 身份与审批绑定（完整 P0 收口 B03 §2 / §4；ARCH-011 §5、ARCH-012 §4/§9）。
-- 只追加：credentials / tenants 两张新表 + approvals 绑定列。

-- 凭据表：只存验证子串的摘要（secret_digest），绝不存原始秘密。
CREATE TABLE IF NOT EXISTS credentials (
    credential_id TEXT PRIMARY KEY NOT NULL,
    principal_id TEXT NOT NULL REFERENCES principals(principal_id),
    method TEXT NOT NULL,
    secret_digest TEXT NOT NULL,
    lifecycle_status TEXT NOT NULL DEFAULT 'ACTIVE',
    created_at TEXT NOT NULL,
    rotated_at TEXT
);

-- 同一活动摘要只能对应一条凭据（认证按摘要定位，需唯一）；
-- 撤销后释放约束，允许将来以相同验证子串重新登记。
CREATE UNIQUE INDEX IF NOT EXISTS ux_credentials_active_digest
    ON credentials(secret_digest) WHERE lifecycle_status = 'ACTIVE';
CREATE INDEX IF NOT EXISTS ix_credentials_principal ON credentials(principal_id);

-- 租户表：数据隔离边界的生命周期登记。
CREATE TABLE IF NOT EXISTS tenants (
    tenant_id TEXT PRIMARY KEY NOT NULL,
    display_name TEXT NOT NULL,
    lifecycle_status TEXT NOT NULL DEFAULT 'ACTIVE',
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS ix_tenants_status ON tenants(lifecycle_status);

-- approvals 绑定列：主体 / 操作 / 目标资源 / 输入摘要 / 有效期。
-- 旧记录（本迁移前写入）保留为 NULL，视为「未绑定」，不作为有效高风险批准。
ALTER TABLE approvals ADD COLUMN subject TEXT;
ALTER TABLE approvals ADD COLUMN operation TEXT;
ALTER TABLE approvals ADD COLUMN workspace_id TEXT;
ALTER TABLE approvals ADD COLUMN project_id TEXT;
ALTER TABLE approvals ADD COLUMN input_digest TEXT;
ALTER TABLE approvals ADD COLUMN expires_at TEXT;

-- 便于「按绑定要素核对复用」的检索（授权先于回读，跨输入/跨操作不可复用）。
CREATE INDEX IF NOT EXISTS ix_approvals_binding ON approvals(input_digest);
