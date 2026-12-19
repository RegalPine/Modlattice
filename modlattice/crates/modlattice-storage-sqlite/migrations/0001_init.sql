-- MLT-IMPL-06 §5 逻辑表结构 + §5.2 索引要求 + MLT-IMPL-08 §9 表清单的落地形态。
-- 本文件由 migrations.rs 经 include_str! 内嵌，随二进制分发（§11「迁移脚本随版本发布」）。
--
-- 口径说明（逐条对应规范）：
-- * 身份一律 TEXT（UUID 小写连字符），不引入 rowid 语义：§3.3 禁止自增主键进入 Port，
--   故所有表以领域身份为主键，`rowid` 只是 SQLite 的内部实现细节，永不被查询引用。
-- * 时间一律 TEXT（RFC 3339 / kernel `Timestamp::to_canonical_text`），不用 SQLite 日期函数：
--   跨平台可复现，且排序按字典序即时间序（同一归一 UTC 格式）。
-- * `models.model_layer` 列刻意不存在：ModelLayer 是「模型类型注册表」的属性
--   （MLT-IMPL-04 §6 末段：层级与类型分离），存进模型行会造成可与注册表漂移的第二事实源。
--   取值口径 = 读取时经 `ModelTypeRegistry::layer_of(model_type)` 派生。
--   该列缺失已登记为对 §5 逻辑表的偏离（见 docs/implementation/F5-evidence.md）。
-- * `PRAGMA foreign_keys = ON` 由 adapter 在建连时下发，§5.1 的关系约束因此是真约束。
--   例外：`models.current_revision_id` **不声明外键**——它与 `model_revisions.model_id`
--   构成循环依赖，两阶段写入要求「先写修订、后推进指针」，带外键会迫使推迟检查
--   （DEFERRABLE 在 WAL 并发下语义易误用）。指针悬空由 §9.2 的一致性检测兜底
--   （`InconsistencyKind::DanglingPointer`）。

CREATE TABLE models (
    model_id            TEXT    NOT NULL PRIMARY KEY,
    name                TEXT    NOT NULL,
    slug                TEXT    NOT NULL,
    description         TEXT,
    model_type          TEXT    NOT NULL,
    schema_id           TEXT    NOT NULL,
    status              TEXT    NOT NULL,
    current_revision_id TEXT,
    row_version         INTEGER NOT NULL DEFAULT 1,
    created_at          TEXT    NOT NULL,
    created_by          TEXT    NOT NULL,
    updated_at          TEXT    NOT NULL,
    updated_by          TEXT    NOT NULL,
    associations        TEXT    NOT NULL
);

-- 内容不落本表：ADR-014 走 `content/` 内容寻址目录，本表只存摘要（可寻址键）。
CREATE TABLE model_revisions (
    revision_id     TEXT    NOT NULL PRIMARY KEY,
    model_id        TEXT    NOT NULL REFERENCES models(model_id),
    revision_number INTEGER NOT NULL,
    base_revision   TEXT    REFERENCES model_revisions(revision_id),
    schema_id       TEXT    NOT NULL,
    schema_version  TEXT    NOT NULL,
    content_digest  TEXT    NOT NULL,
    write_state     TEXT    NOT NULL CHECK (write_state IN ('PREPARED', 'COMMITTED', 'FAILED')),
    change_summary  TEXT    NOT NULL,
    created_at      TEXT    NOT NULL,
    created_by      TEXT    NOT NULL
);

CREATE TABLE model_versions (
    version_id         TEXT    NOT NULL PRIMARY KEY,
    model_id           TEXT    NOT NULL REFERENCES models(model_id),
    version_label      TEXT    NOT NULL,
    source_revision_id TEXT    NOT NULL REFERENCES model_revisions(revision_id),
    content_digest     TEXT    NOT NULL,
    release_notes      TEXT,
    published_at       TEXT    NOT NULL,
    published_by       TEXT    NOT NULL
);

CREATE TABLE model_baselines (
    baseline_id   TEXT    NOT NULL PRIMARY KEY,
    name          TEXT    NOT NULL,
    description   TEXT,
    members_digest TEXT   NOT NULL,
    created_at    TEXT    NOT NULL,
    created_by    TEXT    NOT NULL
);

CREATE TABLE model_baseline_members (
    baseline_id    TEXT NOT NULL REFERENCES model_baselines(baseline_id),
    model_id       TEXT NOT NULL REFERENCES models(model_id),
    revision_id    TEXT NOT NULL REFERENCES model_revisions(revision_id),
    version_id     TEXT REFERENCES model_versions(version_id),
    content_digest TEXT NOT NULL,
    PRIMARY KEY (baseline_id, model_id)
);

CREATE TABLE schemas (
    schema_id      TEXT    NOT NULL,
    schema_version TEXT    NOT NULL,
    model_type     TEXT    NOT NULL,
    status         TEXT    NOT NULL,
    content_digest TEXT    NOT NULL,
    definition     TEXT    NOT NULL,
    registered_at  TEXT    NOT NULL,
    PRIMARY KEY (schema_id, schema_version)
);

CREATE TABLE validation_results (
    validation_id  TEXT    NOT NULL PRIMARY KEY,
    model_id       TEXT    NOT NULL REFERENCES models(model_id),
    revision_id    TEXT    NOT NULL REFERENCES model_revisions(revision_id),
    status         TEXT    NOT NULL,
    error_count    INTEGER NOT NULL,
    started_at     TEXT    NOT NULL,
    completed_at   TEXT    NOT NULL,
    payload        TEXT    NOT NULL
);

-- 能力定义与注册状态（MLT-IMPL-08 §9 表清单；F6 的 Registry Adapter 使用本两表）。
-- 定义整体以 JSON 落 `definition` 列：IMPL-07 §4 的字段集会随阶段演进，逐列展开会把
-- 契约细节固化进库结构（§5 末段「实际表结构以 Repository 实现设计为准」）。
CREATE TABLE capability_definitions (
    capability_id  TEXT NOT NULL,
    version        TEXT NOT NULL,
    risk_level     TEXT NOT NULL,
    enabled        INTEGER NOT NULL DEFAULT 1,
    definition     TEXT NOT NULL,
    registered_at  TEXT NOT NULL,
    PRIMARY KEY (capability_id, version)
);

CREATE TABLE capability_registrations (
    capability_id  TEXT NOT NULL,
    version        TEXT NOT NULL,
    handler_id     TEXT NOT NULL,
    state          TEXT NOT NULL,
    registered_at  TEXT NOT NULL,
    updated_at     TEXT NOT NULL,
    PRIMARY KEY (capability_id, version)
);

CREATE TABLE executions (
    execution_id       TEXT    NOT NULL PRIMARY KEY,
    capability_id      TEXT    NOT NULL,
    capability_version TEXT    NOT NULL,
    actor_id           TEXT    NOT NULL,
    actor_type         TEXT    NOT NULL,
    workspace_id       TEXT    NOT NULL,
    project_id         TEXT,
    correlation_id     TEXT    NOT NULL,
    started_at         TEXT    NOT NULL,
    completed_at       TEXT,
    status             TEXT    NOT NULL,
    error_code         TEXT,
    input_digest       TEXT,
    output_digest      TEXT,
    idempotency_key    TEXT,
    trace_context      TEXT
);

CREATE TABLE execution_evidence (
    evidence_id         TEXT NOT NULL PRIMARY KEY,
    evidence_type       TEXT NOT NULL,
    execution_id        TEXT NOT NULL REFERENCES executions(execution_id),
    subject_id          TEXT NOT NULL,
    subject_revision_id TEXT REFERENCES model_revisions(revision_id),
    artifact_reference  TEXT NOT NULL,
    content_digest      TEXT NOT NULL,
    created_at          TEXT NOT NULL,
    created_by          TEXT NOT NULL
);

-- Outbox：与状态变更同事务写入（ADR-005），消费者按 event_id 去重。
CREATE TABLE outbox (
    event_id     TEXT    NOT NULL PRIMARY KEY,
    event_type   TEXT    NOT NULL,
    model_id     TEXT    NOT NULL REFERENCES models(model_id),
    revision_id  TEXT    NOT NULL REFERENCES model_revisions(revision_id),
    payload      TEXT    NOT NULL,
    created_at   TEXT    NOT NULL,
    delivered_at TEXT
);

-- 追溯边表（ADR-010）：内嵌数组会让「补一条追踪」变成一次内容修订，故独立成表。
CREATE TABLE traces (
    from_id    TEXT NOT NULL,
    to_id      TEXT NOT NULL,
    kind       TEXT NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (from_id, kind, to_id)
);

-- ===== §5.2 六条唯一索引（逐条对应，顺序与规范一致） =====
CREATE UNIQUE INDEX ux_models_model_id ON models(model_id);
CREATE UNIQUE INDEX ux_revisions_revision_id ON model_revisions(revision_id);
CREATE UNIQUE INDEX ux_revisions_model_number ON model_revisions(model_id, revision_number);
CREATE UNIQUE INDEX ux_versions_model_label ON model_versions(model_id, version_label);
CREATE UNIQUE INDEX ux_baseline_members ON model_baseline_members(baseline_id, model_id);
CREATE UNIQUE INDEX ux_schemas_version ON schemas(schema_id, schema_version);

-- ===== 查询支撑索引（§12 的八项查询各有对应，避免过度索引） =====
CREATE INDEX ix_models_type_status ON models(model_type, status);
CREATE INDEX ix_models_updated ON models(updated_at DESC, model_id);
CREATE INDEX ix_revisions_model_state ON model_revisions(model_id, write_state);
CREATE INDEX ix_validations_revision ON validation_results(revision_id, completed_at DESC);
CREATE INDEX ix_evidence_execution ON execution_evidence(execution_id, evidence_id);
CREATE INDEX ix_evidence_subject ON execution_evidence(subject_id, created_at DESC);
CREATE INDEX ix_executions_correlation ON executions(correlation_id, started_at);
CREATE INDEX ix_executions_capability ON executions(capability_id, started_at DESC);
CREATE INDEX ix_outbox_pending ON outbox(delivered_at, created_at);
CREATE INDEX ix_traces_to ON traces(to_id, kind, from_id);

-- 幂等键：允许为空（无幂等语义的调用），非空时全局唯一（IMPL-07 §9.1）。
CREATE UNIQUE INDEX ux_executions_idempotency ON executions(idempotency_key)
    WHERE idempotency_key IS NOT NULL;
