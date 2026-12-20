-- 阶段 6 追溯关系模型扩展（MLT-ARCH-011 §5）。
--
-- 将 traces 表从阶段 1 的最小边表（4 列 + 复合主键）扩展为携带 ARCH-011 §5.1 全部
-- 元数据的完整追溯关系表。主键从 (from_id, kind, to_id) 改为 relationship_id（全局唯一），
-- 旧数据通过重建表迁移，旧 kind 值由存储层 from_storage() 自动映射到 ARCH-011 标准类型。

-- 1. 重建 traces 表（SQLite 不支持 ALTER PRIMARY KEY）。
-- 保留旧表数据，映射旧 kind 值到新类型。
CREATE TABLE traces_new (
    from_id         TEXT NOT NULL,
    to_id           TEXT NOT NULL,
    kind            TEXT NOT NULL,
    created_at      TEXT NOT NULL,
    relationship_id TEXT NOT NULL,
    status          TEXT NOT NULL DEFAULT 'ACTIVE',
    origin          TEXT NOT NULL DEFAULT 'SYSTEM_GENERATED',
    execution_id    TEXT,
    version_ref     TEXT,
    PRIMARY KEY (relationship_id)
);

-- 迁移旧数据：为每条旧边生成唯一 relationship_id。
-- 旧 kind 值保留原样（存储层 from_storage 负责映射到 ARCH-011 标准类型）。
INSERT INTO traces_new (from_id, to_id, kind, created_at, relationship_id, status, origin)
SELECT
    from_id,
    to_id,
    kind,
    created_at,
    lower(hex(randomblob(16))),
    'ACTIVE',
    'SYSTEM_GENERATED'
FROM traces;

-- 2. 替换旧表。
DROP TABLE traces;
ALTER TABLE traces_new RENAME TO traces;

-- 3. 重建索引。
CREATE UNIQUE INDEX ux_traces_relationship_id ON traces(relationship_id);
CREATE INDEX ix_traces_from ON traces(from_id, kind, status);
CREATE INDEX ix_traces_to ON traces(to_id, kind, status);
CREATE INDEX ix_traces_kind_status ON traces(kind, status);
CREATE INDEX ix_traces_execution ON traces(execution_id) WHERE execution_id IS NOT NULL;
