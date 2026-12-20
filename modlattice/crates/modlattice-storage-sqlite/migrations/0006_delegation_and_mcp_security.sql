-- 0006: 委托与 MCP 安全表（ARCH-012 §7~§9）。
-- delegations / approvals / mcp_clients / tool_security_metadata

CREATE TABLE IF NOT EXISTS delegations (
    delegation_id TEXT PRIMARY KEY NOT NULL,
    principal_id TEXT NOT NULL,
    agent_id TEXT NOT NULL,
    project_scope TEXT,
    capability_scope TEXT NOT NULL DEFAULT '[]',
    resource_scope TEXT NOT NULL DEFAULT '[]',
    risk_limit TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    revocation_status TEXT NOT NULL DEFAULT 'ACTIVE',
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS ix_delegations_agent ON delegations(agent_id);
CREATE INDEX IF NOT EXISTS ix_delegations_principal ON delegations(principal_id);
CREATE INDEX IF NOT EXISTS ix_delegations_status ON delegations(revocation_status);

CREATE TABLE IF NOT EXISTS approvals (
    approval_id TEXT PRIMARY KEY NOT NULL,
    requester_id TEXT NOT NULL,
    approver_id TEXT NOT NULL,
    decision TEXT NOT NULL DEFAULT 'PENDING',
    execution_id TEXT,
    delegation_id TEXT,
    created_at TEXT NOT NULL,
    decided_at TEXT
);

CREATE INDEX IF NOT EXISTS ix_approvals_approver ON approvals(approver_id);
CREATE INDEX IF NOT EXISTS ix_approvals_requester ON approvals(requester_id);

CREATE TABLE IF NOT EXISTS mcp_clients (
    client_id TEXT PRIMARY KEY NOT NULL,
    source TEXT NOT NULL,
    authentication_method TEXT,
    authorization_scope TEXT NOT NULL DEFAULT '[]',
    associated_principal TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tool_security_metadata (
    tool_id TEXT PRIMARY KEY NOT NULL,
    capability_id TEXT NOT NULL,
    input_schema TEXT,
    output_schema TEXT,
    required_permission TEXT,
    risk_level TEXT NOT NULL DEFAULT 'R0',
    side_effect TEXT NOT NULL DEFAULT 'NONE',
    execution_limit INTEGER
);

CREATE INDEX IF NOT EXISTS ix_tool_security_capability ON tool_security_metadata(capability_id);
