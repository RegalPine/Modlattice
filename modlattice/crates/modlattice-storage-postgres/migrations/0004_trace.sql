-- MLT B10 / 0004_trace —— 追溯边表（ARCH-010/011 §5）+ RLS。
-- 对齐 SQLite 权威 trace_store：边表存文本端点（需求/模型/工件各属不同 newtype）。
-- relationship_id 全局唯一（link 的 ON CONFLICT(relationship_id) DO NOTHING 幂等键）。
-- created_at 用 canonical TEXT；status/origin 用列值文本（ACTIVE/INVALIDATED 等，与端口词表一致）。

CREATE TABLE IF NOT EXISTS traces (
    relationship_id TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants (tenant_id),
    from_id         TEXT NOT NULL,
    to_id           TEXT NOT NULL,
    kind            TEXT NOT NULL,
    status          TEXT NOT NULL DEFAULT 'ACTIVE',
    origin          TEXT NOT NULL DEFAULT 'SYSTEM_GENERATED',
    execution_id    TEXT,
    version_ref     TEXT,
    created_at      TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
);
CREATE INDEX IF NOT EXISTS ix_traces_from ON traces (tenant_id, from_id, kind, to_id);
CREATE INDEX IF NOT EXISTS ix_traces_to   ON traces (tenant_id, to_id, kind, from_id);
CREATE INDEX IF NOT EXISTS ix_traces_tenant ON traces (tenant_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON traces TO mlt_app;

ALTER TABLE traces ENABLE ROW LEVEL SECURITY;
ALTER TABLE traces FORCE  ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation_traces ON traces;
CREATE POLICY tenant_isolation_traces ON traces
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));
