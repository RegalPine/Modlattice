-- MLT B10 / 0005_mapping —— Prototype / Model Mapping 两套分开表（B06 §3、ARCH-009 §5）+ RLS。
-- 对齐 SQLite 权威 mapping_store：mapping 列存 canonical JSON 全文（单一事实来源），
-- content_digest 为调用方 ContentDigest::of_bytes 摘要；同 mapping_id 内容漂移即冲突。
-- 两表各自 mapping_id 主键（同名不同表互不冲突），created_at 用 canonical TEXT。

CREATE TABLE IF NOT EXISTS prototype_mappings (
    mapping_id     TEXT PRIMARY KEY,
    tenant_id      TEXT NOT NULL REFERENCES tenants (tenant_id),
    prototype_id   TEXT NOT NULL,
    version        TEXT NOT NULL,
    mapping        TEXT NOT NULL,
    content_digest TEXT NOT NULL,
    created_at     TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
);
CREATE INDEX IF NOT EXISTS ix_prototype_mappings_prototype ON prototype_mappings (tenant_id, prototype_id);

CREATE TABLE IF NOT EXISTS model_mappings (
    mapping_id      TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants (tenant_id),
    source_model_id TEXT NOT NULL,
    target_model_id TEXT NOT NULL,
    mapping         TEXT NOT NULL,
    content_digest  TEXT NOT NULL,
    created_at      TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
);
CREATE INDEX IF NOT EXISTS ix_model_mappings_tenant ON model_mappings (tenant_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON prototype_mappings TO mlt_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON model_mappings TO mlt_app;

ALTER TABLE prototype_mappings ENABLE ROW LEVEL SECURITY;
ALTER TABLE prototype_mappings FORCE  ROW LEVEL SECURITY;
ALTER TABLE model_mappings   ENABLE ROW LEVEL SECURITY;
ALTER TABLE model_mappings   FORCE  ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation_prototype_mappings ON prototype_mappings;
CREATE POLICY tenant_isolation_prototype_mappings ON prototype_mappings
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));

DROP POLICY IF EXISTS tenant_isolation_model_mappings ON model_mappings;
CREATE POLICY tenant_isolation_model_mappings ON model_mappings
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));
