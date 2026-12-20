-- 阶段 5：Project Workspace 与增量演进（MLT-ARCH-010 §4~§6, §12）。
-- 新增表：projects / workspaces / artifacts / journal_entries。
-- 口径与 0001_init.sql 一致：身份 TEXT（UUID），时间 TEXT（RFC 3339）。

CREATE TABLE projects (
    project_id          TEXT    NOT NULL PRIMARY KEY,
    name                TEXT    NOT NULL,
    description         TEXT    NOT NULL DEFAULT '',
    lifecycle_status    TEXT    NOT NULL CHECK (lifecycle_status IN (
        'CREATED', 'INITIALIZING', 'ACTIVE', 'ARCHIVED', 'DELETED'
    )),
    primary_model_id    TEXT,
    active_baseline_id  TEXT,
    workspace_id        TEXT,
    created_at          TEXT    NOT NULL,
    updated_at          TEXT    NOT NULL
);

CREATE TABLE workspaces (
    workspace_id    TEXT    NOT NULL PRIMARY KEY,
    project_id      TEXT    NOT NULL REFERENCES projects(project_id),
    name            TEXT    NOT NULL,
    workspace_type  TEXT    NOT NULL CHECK (workspace_type IN ('LOCAL', 'TEMPORARY')),
    root_path       TEXT    NOT NULL,
    needs_recovery  INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT    NOT NULL,
    updated_at      TEXT    NOT NULL
);

CREATE INDEX idx_workspaces_project ON workspaces(project_id);

CREATE TABLE artifacts (
    artifact_id         TEXT    NOT NULL PRIMARY KEY,
    workspace_id        TEXT    NOT NULL REFERENCES workspaces(workspace_id),
    project_id          TEXT    NOT NULL REFERENCES projects(project_id),
    file_path           TEXT    NOT NULL,
    ownership           TEXT    NOT NULL,
    content_hash        TEXT    NOT NULL,
    source_model_id     TEXT,
    source_baseline_id  TEXT,
    source_trace_id     TEXT,
    last_generated_at   TEXT,
    last_observed_hash  TEXT,
    created_at          TEXT    NOT NULL,
    updated_at          TEXT    NOT NULL
);

CREATE INDEX idx_artifacts_workspace ON artifacts(workspace_id);
CREATE UNIQUE INDEX idx_artifacts_workspace_path ON artifacts(workspace_id, file_path);

CREATE TABLE journal_entries (
    operation_id        TEXT    NOT NULL PRIMARY KEY,
    project_id          TEXT    NOT NULL REFERENCES projects(project_id),
    workspace_id        TEXT    NOT NULL REFERENCES workspaces(workspace_id),
    operation_type      TEXT    NOT NULL,
    target_paths        TEXT    NOT NULL DEFAULT '[]',
    execution_status    TEXT    NOT NULL CHECK (execution_status IN (
        'STARTED', 'COMPLETED', 'FAILED'
    )),
    recorded_at         TEXT    NOT NULL
);

CREATE INDEX idx_journal_workspace ON journal_entries(workspace_id);
CREATE INDEX idx_journal_status ON journal_entries(workspace_id, execution_status);
