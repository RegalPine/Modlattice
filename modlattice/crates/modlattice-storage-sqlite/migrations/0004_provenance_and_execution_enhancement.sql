-- 迁移 0004：来源记录表 + 执行表增强列（ARCH-011 §7.2 / §8）。
--
-- 1. executions 表新增 execution_type / parent_execution_id 两列。
-- 2. 新建 provenance_records 表（来源记录主表）。
-- 3. 新建 provenance_sources 表（多来源展开，一行一个 source_asset_ref）。

-- ── 1. executions 表扩展 ──
ALTER TABLE executions ADD COLUMN execution_type TEXT NOT NULL DEFAULT 'GENERATION';
ALTER TABLE executions ADD COLUMN parent_execution_id TEXT;

CREATE INDEX IF NOT EXISTS ix_executions_parent
    ON executions(parent_execution_id)
    WHERE parent_execution_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS ix_executions_type
    ON executions(execution_type);

-- ── 2. provenance_records 主表 ──
CREATE TABLE IF NOT EXISTS provenance_records (
    provenance_id      TEXT NOT NULL PRIMARY KEY,
    target_asset_ref   TEXT NOT NULL,
    transformation_ref TEXT,
    execution_id       TEXT,
    provenance_type    TEXT NOT NULL,
    created_at         TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS ix_provenance_target
    ON provenance_records(target_asset_ref);

CREATE INDEX IF NOT EXISTS ix_provenance_type
    ON provenance_records(provenance_type);

-- ── 3. provenance_sources 多来源展开表 ──
CREATE TABLE IF NOT EXISTS provenance_sources (
    provenance_id   TEXT NOT NULL,
    source_asset_ref TEXT NOT NULL,
    PRIMARY KEY (provenance_id, source_asset_ref),
    FOREIGN KEY (provenance_id) REFERENCES provenance_records(provenance_id)
);

CREATE INDEX IF NOT EXISTS ix_provenance_sources_source
    ON provenance_sources(source_asset_ref);
