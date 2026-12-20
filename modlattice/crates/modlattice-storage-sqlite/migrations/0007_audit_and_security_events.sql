-- 0007: 审计与安全事件表（ARCH-012 §13）。
-- audit_events / security_events
-- 审计表完整性保护：仅 INSERT，无 UPDATE/DELETE 触发器。

CREATE TABLE IF NOT EXISTS audit_events (
    event_id TEXT PRIMARY KEY NOT NULL,
    event_type TEXT NOT NULL,
    timestamp TEXT NOT NULL,
    principal_id TEXT,
    actor_id TEXT,
    decision TEXT,
    resource TEXT,
    action TEXT,
    result TEXT,
    source_ip TEXT,
    user_agent TEXT,
    session_id TEXT,
    execution_id TEXT,
    correlation_id TEXT,
    data_classification TEXT,
    risk_level TEXT,
    context_json TEXT
);

CREATE INDEX IF NOT EXISTS ix_audit_events_type ON audit_events(event_type);
CREATE INDEX IF NOT EXISTS ix_audit_events_principal ON audit_events(principal_id);
CREATE INDEX IF NOT EXISTS ix_audit_events_timestamp ON audit_events(timestamp);

-- 完整性保护：禁止 UPDATE 和 DELETE。
CREATE TRIGGER IF NOT EXISTS trg_audit_events_no_update
BEFORE UPDATE ON audit_events
BEGIN
    SELECT RAISE(ABORT, 'audit_events 不可修改（完整性保护）');
END;

CREATE TRIGGER IF NOT EXISTS trg_audit_events_no_delete
BEFORE DELETE ON audit_events
BEGIN
    SELECT RAISE(ABORT, 'audit_events 不可删除（完整性保护）');
END;

CREATE TABLE IF NOT EXISTS security_events (
    event_id TEXT PRIMARY KEY NOT NULL,
    event_type TEXT NOT NULL,
    severity TEXT NOT NULL,
    timestamp TEXT NOT NULL,
    principal_id TEXT,
    description TEXT NOT NULL,
    source_ip TEXT,
    audit_event_id TEXT,
    response_action TEXT
);

CREATE INDEX IF NOT EXISTS ix_security_events_type ON security_events(event_type);
CREATE INDEX IF NOT EXISTS ix_security_events_severity ON security_events(severity);
CREATE INDEX IF NOT EXISTS ix_security_events_timestamp ON security_events(timestamp);
