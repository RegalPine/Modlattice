-- B06 §1/§3：Prototype Registry 权威化 + Model/Prototype Mapping 分开持久化。
-- 目标（历史阻塞 R-003 / R-006）：Prototype 注册表与两类 Mapping 以数据库为唯一事实来源，
-- 内存结构最多作可重建缓存；Model Mapping 与 Prototype Mapping 分表存放、各自校验。
-- 口径与既有迁移一致：身份 TEXT（UUID / 稳定字符串），时间 TEXT（RFC 3339）。

-- Prototype 定义：definition 列存 PrototypeDefinition 的 JSON 全文（ADR-017：单一形态事实来源）。
-- status / category / latest_version 是查询投影列，读回时与定义体逐项对账，不符即 IntegrityViolation。
CREATE TABLE prototype_definitions (
    prototype_id   TEXT    NOT NULL PRIMARY KEY,
    definition     TEXT    NOT NULL,
    status         TEXT    NOT NULL,
    category       TEXT    NOT NULL,
    latest_version TEXT    NOT NULL DEFAULT '',
    created_at     TEXT    NOT NULL,
    updated_at     TEXT    NOT NULL
);

CREATE INDEX idx_prototype_definitions_status ON prototype_definitions(status);

-- Prototype 版本记录：已发布版本不可原位修改（ARCH-008 §6.2 规则 1），主键即拦住覆盖。
CREATE TABLE prototype_versions (
    prototype_id   TEXT    NOT NULL REFERENCES prototype_definitions(prototype_id),
    version        TEXT    NOT NULL,
    manifest_ref   TEXT    NOT NULL,
    package_ref    TEXT    NOT NULL,
    package_hash   TEXT    NOT NULL,
    release_status TEXT    NOT NULL,
    published_at   TEXT,
    created_at     TEXT    NOT NULL,
    PRIMARY KEY (prototype_id, version)
);

-- Prototype Mapping：mapping 列存 generation 侧 PrototypeMapping 的 JSON 全文，
-- content_digest 为其 canonical 摘要（ContentDigest::of_bytes），供可复现性核对。
CREATE TABLE prototype_mappings (
    mapping_id     TEXT    NOT NULL PRIMARY KEY,
    prototype_id   TEXT    NOT NULL,
    version        TEXT    NOT NULL,
    mapping        TEXT    NOT NULL,
    content_digest TEXT    NOT NULL,
    created_at     TEXT    NOT NULL
);

CREATE INDEX idx_prototype_mappings_prototype ON prototype_mappings(prototype_id);

-- Model Mapping：与 Prototype Mapping 严格分表（§3 分开持久化、校验）。
CREATE TABLE model_mappings (
    mapping_id      TEXT    NOT NULL PRIMARY KEY,
    source_model_id TEXT    NOT NULL,
    target_model_id TEXT    NOT NULL,
    mapping         TEXT    NOT NULL,
    content_digest  TEXT    NOT NULL,
    created_at      TEXT    NOT NULL
);

CREATE INDEX idx_model_mappings_source ON model_mappings(source_model_id);
