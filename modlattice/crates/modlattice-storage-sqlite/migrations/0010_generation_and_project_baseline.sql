-- B06：Generation 计划/执行记录持久化 + B07 Project Baseline 预留表（MLT-ARCH-009 §7~§8、B06 §10）。
-- 新增表：generation_plans / generation_artifacts / generation_records（生成 DB 索引，JSONL 为主记录）。
-- 预留表：project_baselines（B07 真实冻结基线，本批只建结构不接入业务写入）。
-- 口径与 0002_workspace.sql 一致：身份 TEXT（UUID），时间 TEXT（RFC 3339）。

CREATE TABLE generation_plans (
    request_id         TEXT    NOT NULL PRIMARY KEY,
    project_id         TEXT    NOT NULL REFERENCES projects(project_id),
    prototype_id       TEXT    NOT NULL,
    prototype_version  TEXT    NOT NULL,
    baseline_ref       TEXT    NOT NULL,
    mapping_ref        TEXT    NOT NULL,
    plan_hash          TEXT    NOT NULL,
    overwrite_policy   TEXT    NOT NULL,
    created_at         TEXT    NOT NULL
);

CREATE INDEX idx_generation_plans_project ON generation_plans(project_id);
CREATE INDEX idx_generation_plans_hash ON generation_plans(plan_hash);

CREATE TABLE generation_artifacts (
    request_id   TEXT    NOT NULL REFERENCES generation_plans(request_id),
    artifact_id  TEXT    NOT NULL,
    target_path  TEXT    NOT NULL,
    ownership    TEXT    NOT NULL CHECK (ownership IN ('GENERATED', 'USER_OWNED', 'HYBRID')),
    template_ref TEXT    NOT NULL DEFAULT '',
    depends_on   TEXT    NOT NULL DEFAULT '[]',
    PRIMARY KEY (request_id, artifact_id)
);

-- 唯一索引：同一 request 下 artifact_id 唯一（防止按 artifact_id 关联出现二义）。
CREATE UNIQUE INDEX ux_generation_artifact_key ON generation_artifacts(request_id, artifact_id);

CREATE TABLE generation_records (
    record_id      INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    request_id     TEXT    NOT NULL,
    project_id     TEXT    NOT NULL REFERENCES projects(project_id),
    plan_hash      TEXT    NOT NULL,
    success        INTEGER NOT NULL CHECK (success IN (0, 1)),
    written_paths  TEXT    NOT NULL DEFAULT '[]',
    skipped_paths  TEXT    NOT NULL DEFAULT '[]',
    errors         TEXT    NOT NULL DEFAULT '[]',
    journal_ref    TEXT,
    recorded_at    TEXT    NOT NULL
);

CREATE INDEX idx_generation_records_request ON generation_records(request_id, recorded_at);
CREATE INDEX idx_generation_records_project ON generation_records(project_id);

-- B07 预留：Project Baseline 冻结的需求/模型基线、Prototype 版本与生成记录引用。
-- 本批只建结构，B07 再接入真实冻结语义与写入路径；不是一个随机 PRJ-BL 字符串。
CREATE TABLE project_baselines (
    baseline_id            TEXT    NOT NULL PRIMARY KEY,
    project_id             TEXT    NOT NULL REFERENCES projects(project_id),
    name                   TEXT    NOT NULL,
    requirement_baseline_id TEXT,
    model_baseline_id      TEXT,
    prototype_version_ref  TEXT,
    generation_record_id   INTEGER REFERENCES generation_records(record_id),
    created_at             TEXT    NOT NULL
);

CREATE INDEX idx_project_baselines_project ON project_baselines(project_id);
