-- MLT B10 / 0008_schema_validation —— Schema 定义登记表与验证结果表（MLT-IMPL-06 §4/§5）+ RLS。
-- 对齐 SQLite 权威 0001_init.sql：schemas 主键 (schema_id, schema_version)、validation_results 主键 validation_id。
-- 定义/结果整体落 JSON blob（`definition`/`payload`），另存 `content_digest` 作可寻址凭据；
-- 时间列用 canonical TEXT，身份列用 TEXT。validation_results.model_id/revision_id 在本 PG 交付集内
-- 存为普通 TEXT（Model／Revision 端口尚未落地，不建跨表外键，与 provenance/trace 的 asset_ref 口径一致）。
-- 两表均加 tenant_id 外键 + ENABLE/FORCE RLS，令 §346「Scoped RepositorySet」的租户隔离由数据库强制。

CREATE TABLE IF NOT EXISTS schemas (
    schema_id      TEXT NOT NULL,
    tenant_id      TEXT NOT NULL REFERENCES tenants (tenant_id),
    schema_version TEXT NOT NULL,
    model_type     TEXT NOT NULL,
    status         TEXT NOT NULL,
    content_digest TEXT NOT NULL,
    definition     TEXT NOT NULL,
    registered_at  TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'),
    PRIMARY KEY (schema_id, schema_version)
);
CREATE INDEX IF NOT EXISTS ix_schemas_tenant_model_type ON schemas (tenant_id, model_type);

CREATE TABLE IF NOT EXISTS validation_results (
    validation_id TEXT PRIMARY KEY,
    tenant_id     TEXT NOT NULL REFERENCES tenants (tenant_id),
    model_id      TEXT NOT NULL,
    revision_id   TEXT NOT NULL,
    status        TEXT NOT NULL,
    error_count   BIGINT NOT NULL,
    started_at    TEXT NOT NULL,
    completed_at  TEXT NOT NULL,
    payload       TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ix_validations_tenant_revision ON validation_results (tenant_id, revision_id, completed_at DESC);

GRANT SELECT, INSERT, UPDATE, DELETE ON schemas TO mlt_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON validation_results TO mlt_app;

ALTER TABLE schemas            ENABLE ROW LEVEL SECURITY;
ALTER TABLE schemas            FORCE  ROW LEVEL SECURITY;
ALTER TABLE validation_results ENABLE ROW LEVEL SECURITY;
ALTER TABLE validation_results FORCE  ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation_schemas ON schemas;
CREATE POLICY tenant_isolation_schemas ON schemas
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));

DROP POLICY IF EXISTS tenant_isolation_validations ON validation_results;
CREATE POLICY tenant_isolation_validations ON validation_results
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));
