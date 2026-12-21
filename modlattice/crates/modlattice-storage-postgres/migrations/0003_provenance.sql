-- MLT B10 / 0003_provenance —— 来源记录（ARCH-011 §8）业务表 + RLS。
-- 对齐 SQLite 权威 provenance_store：provenance_records 主记录 + provenance_sources 多来源展开。
-- 两表均含 tenant_id 并 FORCE RLS；created_at 用 canonical TEXT（Timestamp::to_canonical_text 口径）。

CREATE TABLE IF NOT EXISTS provenance_records (
    provenance_id      TEXT PRIMARY KEY,
    tenant_id          TEXT NOT NULL REFERENCES tenants (tenant_id),
    target_asset_ref   TEXT NOT NULL,
    transformation_ref TEXT,
    execution_id       TEXT,
    provenance_type    TEXT NOT NULL,
    created_at         TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
);
CREATE INDEX IF NOT EXISTS ix_provenance_target ON provenance_records (tenant_id, target_asset_ref);
CREATE INDEX IF NOT EXISTS ix_provenance_tenant ON provenance_records (tenant_id);

-- 多来源展开表：一条来源记录可对应多条来源资产（ARCH-011 §8 多来源关系）。
-- 复合主键去重（对齐 SQLite INSERT OR IGNORE）；随主记录同租户。
CREATE TABLE IF NOT EXISTS provenance_sources (
    provenance_id   TEXT NOT NULL REFERENCES provenance_records (provenance_id) ON DELETE CASCADE,
    source_asset_ref TEXT NOT NULL,
    tenant_id       TEXT NOT NULL REFERENCES tenants (tenant_id),
    PRIMARY KEY (provenance_id, source_asset_ref)
);
CREATE INDEX IF NOT EXISTS ix_provenance_source ON provenance_sources (tenant_id, source_asset_ref);

-- 应用角色 DML；不拥有表（防 owner 绕过 RLS）。
GRANT SELECT, INSERT, UPDATE, DELETE ON provenance_records TO mlt_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON provenance_sources TO mlt_app;

-- 开启并强制 RLS。
ALTER TABLE provenance_records ENABLE ROW LEVEL SECURITY;
ALTER TABLE provenance_records FORCE  ROW LEVEL SECURITY;
ALTER TABLE provenance_sources ENABLE ROW LEVEL SECURITY;
ALTER TABLE provenance_sources FORCE  ROW LEVEL SECURITY;

-- 租户隔离策略：未设 app.tenant_id 时 current_setting(...,true) 返回 NULL → 谓词为 NULL → 不匹配任何行（fail-closed）。
DROP POLICY IF EXISTS tenant_isolation_provenance_records ON provenance_records;
CREATE POLICY tenant_isolation_provenance_records ON provenance_records
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));

DROP POLICY IF EXISTS tenant_isolation_provenance_sources ON provenance_sources;
CREATE POLICY tenant_isolation_provenance_sources ON provenance_sources
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));
