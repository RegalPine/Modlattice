//! diesel `table!` 声明：与 `lib.rs` 的 DDL 一一对应。
//!
//! 这是 diesel 相对 rusqlite/sqlx 的关键成本/收益点：**列名与类型进入类型系统**，
//! 拼错的列名或 `Text` 与 `Nullable<Text>` 混用在编译期即失败（无 `schema.rs` 代码生成，手写）。

diesel::table! {
    models (model_id) {
        model_id -> Text,
        current_revision -> Nullable<Text>,
    }
}

diesel::table! {
    revisions (revision_id) {
        revision_id -> Text,
        model_id -> Text,
        schema_id -> Text,
        schema_version -> BigInt,
        content_hash -> Text,
        state -> Text,
        base_revision -> Nullable<Text>,
    }
}

diesel::table! {
    outbox (event_id) {
        event_id -> Text,
        revision_id -> Text,
        payload -> Text,
        delivered -> BigInt,
    }
}

diesel::table! {
    traces (id) {
        id -> Integer,
        from_id -> Text,
        to_id -> Text,
        kind -> Text,
    }
}

diesel::table! {
    executions (execution_id) {
        execution_id -> Text,
        model_id -> Text,
        status -> Text,
        evidence -> Nullable<Text>,
    }
}

diesel::table! {
    evidence (evidence_id) {
        evidence_id -> Text,
        execution_id -> Text,
        content_hash -> Text,
        uri -> Text,
    }
}
