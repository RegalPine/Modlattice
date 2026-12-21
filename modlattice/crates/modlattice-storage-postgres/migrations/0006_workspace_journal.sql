-- MLT B10 / 0006_workspace_journal —— Workspace Journal 元数据索引表（ARCH-010 §12）+ RLS。
-- 对齐 SQLite 权威 journal_store：Journal 主体是追加式 JSONL 文件，本表只是关系库侧的
-- 快速查询索引（操作历史/恢复诊断），不必扫描 JSONL。
-- target_paths 存 JSON 数组文本；operation_type/execution_status 存列值文本（词表与端口一致）。
-- recorded_at 用 canonical TEXT。operation_id 全局唯一（追加式，find/update 按它定位）。

CREATE TABLE IF NOT EXISTS journal_entries (
    operation_id     TEXT PRIMARY KEY,
    tenant_id        TEXT NOT NULL REFERENCES tenants (tenant_id),
    project_id       TEXT NOT NULL,
    workspace_id     TEXT NOT NULL,
    operation_type   TEXT NOT NULL,
    target_paths     TEXT NOT NULL DEFAULT '[]',
    execution_status TEXT NOT NULL,
    recorded_at      TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
);
CREATE INDEX IF NOT EXISTS ix_journal_recent ON journal_entries (tenant_id, workspace_id, recorded_at DESC);
CREATE INDEX IF NOT EXISTS ix_journal_unclosed ON journal_entries (tenant_id, workspace_id, execution_status);

GRANT SELECT, INSERT, UPDATE, DELETE ON journal_entries TO mlt_app;

ALTER TABLE journal_entries ENABLE ROW LEVEL SECURITY;
ALTER TABLE journal_entries FORCE  ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation_journal_entries ON journal_entries;
CREATE POLICY tenant_isolation_journal_entries ON journal_entries
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));
