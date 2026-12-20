-- 0005: 安全基础表（ARCH-012 §4/§6）。
-- principals / agent_identities / role_assignments

CREATE TABLE IF NOT EXISTS principals (
    principal_id TEXT PRIMARY KEY NOT NULL,
    principal_type TEXT NOT NULL,
    display_name TEXT NOT NULL,
    lifecycle_status TEXT NOT NULL DEFAULT 'ACTIVE',
    authentication_method TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS ix_principals_type ON principals(principal_type);
CREATE INDEX IF NOT EXISTS ix_principals_status ON principals(lifecycle_status);

CREATE TABLE IF NOT EXISTS agent_identities (
    agent_id TEXT PRIMARY KEY NOT NULL,
    principal_id TEXT NOT NULL REFERENCES principals(principal_id),
    owner_user_id TEXT NOT NULL,
    agent_type TEXT NOT NULL,
    capability_scope TEXT NOT NULL DEFAULT '[]',
    lifecycle_status TEXT NOT NULL DEFAULT 'ACTIVE',
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS ix_agent_identities_principal ON agent_identities(principal_id);
CREATE INDEX IF NOT EXISTS ix_agent_identities_owner ON agent_identities(owner_user_id);

CREATE TABLE IF NOT EXISTS role_assignments (
    assignment_id TEXT PRIMARY KEY NOT NULL,
    principal_id TEXT NOT NULL REFERENCES principals(principal_id),
    role TEXT NOT NULL,
    scope TEXT NOT NULL,
    granted_at TEXT NOT NULL,
    expires_at TEXT
);

CREATE INDEX IF NOT EXISTS ix_role_assignments_principal ON role_assignments(principal_id);
CREATE INDEX IF NOT EXISTS ix_role_assignments_scope ON role_assignments(scope);
