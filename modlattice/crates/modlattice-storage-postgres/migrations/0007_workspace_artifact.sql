-- MLT B10 / 0007_workspace_artifact —— Workspace 描述符与 Artifact 登记表（ARCH-010 §5~§6）+ RLS。
-- 对齐 SQLite 权威 0002_workspace.sql：workspaces/artifacts 两表，跨表外键
-- （workspaces.project_id→projects、artifacts.workspace_id→workspaces、artifacts.project_id→projects）
-- 与 artifacts(workspace_id,file_path) 唯一约束一律保留（负例可测）。
-- needs_recovery 用 BOOLEAN（SQLite 用 INTEGER 0/1）；时间列用 canonical TEXT；身份列用 TEXT。

CREATE TABLE IF NOT EXISTS workspaces (
    workspace_id   TEXT PRIMARY KEY,
    tenant_id      TEXT NOT NULL REFERENCES tenants (tenant_id),
    project_id     TEXT NOT NULL REFERENCES projects (project_id),
    name           TEXT NOT NULL,
    workspace_type TEXT NOT NULL CHECK (workspace_type IN ('LOCAL', 'TEMPORARY')),
    root_path      TEXT NOT NULL,
    needs_recovery BOOLEAN NOT NULL DEFAULT false,
    created_at     TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'),
    updated_at     TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
);
CREATE INDEX IF NOT EXISTS ix_workspaces_tenant_project ON workspaces (tenant_id, project_id);

CREATE TABLE IF NOT EXISTS artifacts (
    artifact_id        TEXT PRIMARY KEY,
    tenant_id          TEXT NOT NULL REFERENCES tenants (tenant_id),
    workspace_id       TEXT NOT NULL REFERENCES workspaces (workspace_id),
    project_id         TEXT NOT NULL REFERENCES projects (project_id),
    file_path          TEXT NOT NULL,
    ownership          TEXT NOT NULL,
    content_hash       TEXT NOT NULL,
    source_model_id    TEXT,
    source_baseline_id TEXT,
    source_trace_id    TEXT,
    last_generated_at  TEXT,
    last_observed_hash TEXT,
    created_at         TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'),
    updated_at         TEXT NOT NULL DEFAULT to_char(now() AT TIME ZONE 'utc', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
);
CREATE INDEX IF NOT EXISTS ix_artifacts_tenant_workspace ON artifacts (tenant_id, workspace_id);
CREATE UNIQUE INDEX IF NOT EXISTS ux_artifacts_workspace_path ON artifacts (workspace_id, file_path);

GRANT SELECT, INSERT, UPDATE, DELETE ON workspaces TO mlt_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON artifacts TO mlt_app;

ALTER TABLE workspaces ENABLE ROW LEVEL SECURITY;
ALTER TABLE workspaces FORCE  ROW LEVEL SECURITY;
ALTER TABLE artifacts  ENABLE ROW LEVEL SECURITY;
ALTER TABLE artifacts  FORCE  ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation_workspaces ON workspaces;
CREATE POLICY tenant_isolation_workspaces ON workspaces
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));

DROP POLICY IF EXISTS tenant_isolation_artifacts ON artifacts;
CREATE POLICY tenant_isolation_artifacts ON artifacts
    USING      (tenant_id = current_setting('app.tenant_id', true))
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true));
