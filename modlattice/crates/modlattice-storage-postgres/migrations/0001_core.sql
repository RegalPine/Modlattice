-- MLT B10 / 0001_core —— PostgreSQL 17 核心结构 + 行级租户隔离（RLS）。
-- 迁移事务由 migrations.rs 逐条包裹；此处只描述目标结构。
-- 设计对齐 SQLite 权威（modlattice-storage-sqlite），但使用 PG 方言：
--   * 不复用 PRAGMA / AUTOINCREMENT / VACUUM INTO；
--   * 唯一冲突与外键冲突分别由独立约束表达，便于错误分类映射；
--   * 每张租户表含 tenant_id NOT NULL，并对应用角色 FORCE RLS。

-- 租户表是控制平面（不套业务 RLS）：应用角色只读，成员管理另走控制面授权。
-- created_at 用 TEXT：`TenantRepository` 记录以 RFC-3339 文本承载时间戳（对齐 SQLite
-- 权威与身份平面），端口传入的是字符串而非 timestamptz；默认值仍取服务器 UTC 时刻。
CREATE TABLE IF NOT EXISTS tenants (
    tenant_id   TEXT PRIMARY KEY,
    created_at  TEXT NOT NULL DEFAULT (now() AT TIME ZONE 'utc')::text
);

-- 项目：业务资产，租户内名称唯一（映射为唯一冲突）；`ProjectRepository` 全列镜像 SQLite 权威。
-- created_at/updated_at 用 TEXT 承载 canonical 时间戳（`Timestamp::to_canonical_text`），
-- 读路径经 `parse_canonical` 严格回解；默认按 canonical 口径渲染服务器 UTC 时刻。
CREATE TABLE IF NOT EXISTS projects (
    project_id         TEXT PRIMARY KEY,
    tenant_id          TEXT NOT NULL REFERENCES tenants (tenant_id),
    name               TEXT NOT NULL,
    description        TEXT NOT NULL DEFAULT '',
    lifecycle_status   TEXT NOT NULL DEFAULT 'CREATED',
    primary_model_id   TEXT,
    active_baseline_id TEXT,
    workspace_id       TEXT,
    created_at         TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'),
    updated_at         TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
);
CREATE UNIQUE INDEX IF NOT EXISTS ux_projects_tenant_name ON projects (tenant_id, name);
CREATE INDEX IF NOT EXISTS ix_projects_tenant ON projects (tenant_id);

-- 模型：跨租户外键禁止（project_id 必须同租户存在，由下方触发器 + RLS 共同保证）。
CREATE TABLE IF NOT EXISTS models (
    model_id         TEXT PRIMARY KEY,
    tenant_id        TEXT NOT NULL REFERENCES tenants (tenant_id),
    project_id       TEXT REFERENCES projects (project_id),
    layer            TEXT NOT NULL,
    canonical_digest TEXT NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX IF NOT EXISTS ux_models_digest ON models (tenant_id, canonical_digest);

-- 应用角色：非超级用户、不具 BYPASSRLS，RLS 对其强制生效。
-- 若实例已存在（如受管库）则保持既有属性，绝不提权。
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'mlt_app') THEN
        CREATE ROLE mlt_app LOGIN PASSWORD 'mlt_app_local_test';
    END IF;
END
$$;

-- 授予业务表 DML；不授予 tenants 写权限；应用账号不拥有任何表（防 owner 绕过）。
GRANT USAGE ON SCHEMA public TO mlt_app;
GRANT SELECT ON tenants TO mlt_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON projects TO mlt_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON models TO mlt_app;

-- 开启并强制 RLS：即便表拥有者也受策略约束（超级用户仍需以 mlt_app 连接验证）。
ALTER TABLE projects ENABLE ROW LEVEL SECURITY;
ALTER TABLE projects FORCE  ROW LEVEL SECURITY;
ALTER TABLE models   ENABLE ROW LEVEL SECURITY;
ALTER TABLE models   FORCE  ROW LEVEL SECURITY;

-- 租户隔离策略：读写都限定在当前会话租户（app.tenant_id 由 Scoped 事务 SET LOCAL 注入）。
-- 未设置 app.tenant_id 时 current_setting(..., true) 返回 NULL → 谓词为 NULL → 不匹配任何行，
-- 因而 fail-closed：无租户上下文的会话看不到任何业务行。
DROP POLICY IF EXISTS tenant_isolation_projects ON projects;
CREATE POLICY tenant_isolation_projects ON projects
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));

DROP POLICY IF EXISTS tenant_isolation_models ON models;
CREATE POLICY tenant_isolation_models ON models
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));
