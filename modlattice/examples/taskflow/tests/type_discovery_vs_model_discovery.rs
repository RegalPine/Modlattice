//! B05 验收（能力入口侧）：模型实例 discover 与类型 discover 不得混用。
//!
//! 对应计划「完整 P0 收口」B05 出口判据末句：
//!
//! > 模型实例 discover 和类型 discover 的权限／返回形状不混用。
//!
//! 这条判据在 ADR-023 之前是无法满足的：`MLT-IMPL-08` §7.1 把「`model.discover` 到底是
//! 模型搜索还是类型发现」列为待裁决项，而当时的实现只有资产搜索一条路径。B05 的裁决是
//! **拆成两个能力**而不是给一个能力加参数：
//!
//! | 能力 | 矩阵编号 | 权限 | 数据来源 | 顶层键 |
//! |---|---|---|---|---|
//! | `model.discover` | CAP-MOD-03 | `model:discover` | `models` 表分页 | `items` / `total` |
//! | `schema.types.discover` | CAP-SCH-05 | `schema:types-discover` | 类型注册表 + 已装载契约 | `type_definitions` / `total` / `type_system` |
//!
//! 因此本文件断言的是三件事：**权限声明不同**、**返回字段集互斥**、**类型字典携带类型系统
//! 词表与引擎戳**（B05 第 8 条的可归因要求在发现面上的落点）。全部调用走真实 Executor。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use modlattice_capability::{ExecutionStatus, PolicyGate};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
};
use serde_json::{Value, json};
use taskflow::capabilities::{TaskFlowRuntime, catalogue};
use taskflow::support::{DataDir, invocation};

struct Host {
    /// 数据目录必须活得比宿主长：`DataDir` 的 `Drop` 会删掉整个目录（含库文件）。
    _dir: DataDir,
    runtime: TaskFlowRuntime,
    actor: ActorId,
    workspace: WorkspaceId,
    correlation: CorrelationId,
}

impl Host {
    fn new(tag: &str) -> Self {
        let dir = DataDir::new(tag);
        let actor = ActorId::new(EntityId::now_v7());
        let runtime = TaskFlowRuntime::build(dir.path(), actor, Arc::new(PolicyGate::new()))
            .expect("§7 能力 + B05 新增能力必然可装配并推进到 ACTIVE");
        Self {
            _dir: dir,
            runtime,
            actor,
            workspace: WorkspaceId::new(EntityId::now_v7()),
            correlation: CorrelationId::new(EntityId::now_v7()),
        }
    }

    fn context(&self) -> ExecutionContext {
        invocation(
            self.actor,
            ActorType::User,
            self.workspace,
            self.correlation,
            None,
        )
    }

    fn call(&self, capability: &str, input: Value, key: &str) -> Value {
        let result = self
            .runtime
            .execute(&self.context(), capability, input, Some(key.to_string()))
            .expect("能力入口不应在终态之外再返回 Err");
        assert_eq!(
            result.status,
            ExecutionStatus::Succeeded,
            "{capability} 期望 SUCCEEDED，实际 {}（错误 {:?}）",
            result.status.as_str(),
            result
                .error
                .as_ref()
                .map(modlattice_capability::CapabilityError::error_code)
        );
        result.output.expect("SUCCEEDED 必然带输出")
    }

    /// 期望被拒的调用：返回错误码与文本，供断言「拒在哪一层」。
    fn call_err(&self, capability: &str, input: Value, key: &str) -> String {
        let result = self
            .runtime
            .execute(&self.context(), capability, input, Some(key.to_string()))
            .expect("能力入口不应在终态之外再返回 Err");
        assert_ne!(
            result.status,
            ExecutionStatus::Succeeded,
            "{capability} 期望被拒，实际却成功了：{}",
            serde_json::to_string(&result.output).unwrap_or_default()
        );
        let error = result.error.expect("非成功终态必须带原因");
        format!("{}｜{}", error.error_code(), error.message())
    }

    /// 建一个项目，让资产侧的 `model.discover` 有真实条目可比（否则两侧都可能是空页，
    /// 字段集互斥的断言就退化成「两个空数组相等」）。
    fn create_project(&self, key: &str) -> Value {
        self.call(
            "taskflow.project.create",
            json!({"name": "类型发现对照", "description": "B05 验收夹具"}),
            key,
        )
    }
}

fn spec(id: &str) -> &'static taskflow::capabilities::CapabilitySpec {
    catalogue()
        .iter()
        .find(|item| item.id == id)
        .unwrap_or_else(|| panic!("能力 {id} 必须已登记"))
}

/// 条目的字段名集合（用于「两侧字段集互斥」这一硬断言）。
fn keys_of(entry: &Value) -> Vec<String> {
    entry
        .as_object()
        .expect("条目必须是对象")
        .keys()
        .cloned()
        .collect()
}

/// 顶层键集合（升序）：把「形状」与「序列化顺序」分开断言。
fn sorted_keys(output: &Value) -> Vec<String> {
    let mut keys = keys_of(output);
    keys.sort();
    keys
}

// ─────────────────────── 判据 1：权限与分类声明不同 ───────────────────────

#[test]
fn the_two_discovery_entries_declare_different_permissions_and_categories() {
    let assets = spec("model.discover");
    let types = spec("schema.types.discover");
    assert_eq!(assets.permission, "model:discover");
    assert_eq!(types.permission, "schema:types-discover");
    assert_ne!(
        assets.permission, types.permission,
        "两个发现入口共用权限串就等于把「能搜资产」当成「能读类型字典」（CAP-MOD-03 vs CAP-SCH-05）"
    );
    // 命名空间与分类必须互相印证：`schema.*` 归 Schema 分类，`model.*` 归 Model 分类。
    assert_eq!(
        types.category,
        modlattice_capability::CapabilityCategory::Schema
    );
    assert_eq!(
        assets.category,
        modlattice_capability::CapabilityCategory::Model
    );
    // 两者都是只读 R0：分离能力面不等于给类型字典加副作用。
    for item in [assets, types] {
        assert_eq!(
            item.risk,
            modlattice_capability::RiskLevel::R0,
            "{}",
            item.id
        );
        assert_eq!(
            item.side_effect,
            modlattice_capability::SideEffect::ReadOnly,
            "{}",
            item.id
        );
    }
}

// ─────────────────────── 判据 2：返回形状不共用 ───────────────────────

#[test]
fn type_dictionary_shape_is_disjoint_from_asset_search_shape() {
    let host = Host::new("b05-shape");
    host.create_project("b05-shape-project");

    let assets = host.call("model.discover", json!({}), "b05-shape-model-discover");
    let types = host.call(
        "schema.types.discover",
        json!({}),
        "b05-shape-type-discover",
    );

    // 顶层键：资产侧是 items／total，类型侧是 type_definitions／total／type_system。
    //
    // 比排序后的键集合而不是声明顺序：`serde_json::Value` 的 Map 无序（索引默认按
    // 键序输出），断言顺序等于在断言序列化器的内部实现。这里要锁的是**面**——
    // 键的集合必须精确相等，多一个少一个都算形状漂移。
    let asset_top = sorted_keys(&assets);
    let type_top = sorted_keys(&types);
    assert_eq!(
        asset_top,
        vec!["items".to_string(), "total".to_string()],
        "资产搜索的顶层形状只能有这两项"
    );
    assert_eq!(
        type_top,
        vec![
            "total".to_string(),
            "type_definitions".to_string(),
            "type_system".to_string()
        ],
        "类型字典的顶层形状是契约声明的面，多出或少一个键都是形状漂移"
    );
    assert!(
        !types.get("items").is_some(),
        "类型字典不得复用资产页的 `items` 键名"
    );

    // 条目字段集互斥：类型条目里没有 model_id／current_revision，反之亦然。
    let asset_item = &assets["items"].as_array().unwrap()[0];
    let asset_fields = keys_of(asset_item);
    for leaked in ["type_key", "declared_types", "display_name"] {
        assert!(
            !asset_fields.iter().any(|field| field == leaked),
            "资产条目泄漏了类型字段 {leaked}：{asset_fields:?}"
        );
    }
    let type_item = &types["type_definitions"].as_array().unwrap()[0];
    let type_fields = keys_of(type_item);
    for leaked in ["model_id", "current_revision", "revision_count", "payload"] {
        assert!(
            !type_fields.iter().any(|field| field == leaked),
            "类型条目泄漏了资产字段 {leaked}：{type_fields:?}"
        );
    }
}

/// 类型字典给出的是登记事实：三个 TaskFlow 类型 + 各自的钉定 Schema 坐标。
#[test]
fn type_dictionary_returns_registered_declarations_with_pinned_schema() {
    let host = Host::new("b05-dict");
    let out = host.call("schema.types.discover", json!({}), "b05-dict-all");
    let items = out["type_definitions"].as_array().unwrap();
    let keys: Vec<&str> = items
        .iter()
        .map(|item| item["type_key"].as_str().unwrap())
        .collect();
    assert_eq!(
        keys,
        vec!["taskflow.project", "taskflow.requirement", "taskflow.task"],
        "字典必须按类型键升序，且覆盖注册表全部条目"
    );
    assert_eq!(out["total"].as_u64().unwrap(), 3);
    for item in items {
        let schema = &item["schema"];
        assert!(
            !schema["schema_id"].as_str().unwrap().is_empty(),
            "类型条目必须携带钉定 Schema 身份：{item}"
        );
        assert_eq!(schema["version"].as_str().unwrap(), "1.0.0");
        let declared = item["declared_types"]
            .as_array()
            .expect("declared_types 必须是数组");
        assert!(
            !declared.is_empty(),
            "已装载契约至少登记一个具名类型：{}",
            item["type_key"]
        );
        for specified in declared {
            // base 取值必须落在 PrimitiveType 词表内（B05 第 3 条：十类基础保留）。
            let base = specified["base"].as_str().unwrap();
            assert!(PRIMITIVES.contains(&base), "未知基础类型 {base:?}");
            assert!(
                specified["fields"].is_array(),
                "字段清单缺省会被读成「该类型没有字段」，必须显式给出数组"
            );
        }
    }
    // 层级来自注册表而不是类型键前缀猜测。
    let layers: Vec<&str> = items
        .iter()
        .map(|item| item["layer"].as_str().unwrap())
        .collect();
    assert_eq!(
        layers,
        vec!["DOMAIN", "REQUIREMENT", "DOMAIN"],
        "taskflow.requirement 属 Requirement 层（P2-5 层级划分）"
    );
}

// ─────────────────── 判据 3：类型系统词表与引擎戳（第 8 条） ───────────────────

/// 基础类型十类、扩展类型八类，与 `modlattice-schema` 的词表同源。
const PRIMITIVES: [&str; 10] = [
    "string",
    "integer",
    "decimal",
    "boolean",
    "date",
    "datetime",
    "object",
    "array",
    "enum",
    "reference",
];

#[test]
fn type_system_section_carries_the_vocabularies_and_the_engine_stamp() {
    let host = Host::new("b05-vocab");
    let out = host.call("schema.types.discover", json!({}), "b05-vocab-all");
    let system = &out["type_system"];
    let primitives = system["primitiveTypes"].as_array().unwrap();
    let extended = system["extendedTypes"].as_array().unwrap();
    assert_eq!(primitives.len(), 10, "PrimitiveType 十类必须原样对外可见");
    assert_eq!(extended.len(), 8, "ExtendedType 八类必须原样对外可见");
    for expected in PRIMITIVES {
        assert!(
            primitives.iter().any(|item| item == expected),
            "基础类型词表缺少 {expected}"
        );
    }
    for expected in [
        "number",
        "duration",
        "identifier",
        "uri",
        "list",
        "set",
        "map",
        "domain-type",
    ] {
        assert!(
            extended.iter().any(|item| item == expected),
            "扩展类型词表缺少 {expected}"
        );
    }
    // 两套词表不得互相包含（架构门禁同一纪律，这里从对外投影侧再锁一次）。
    for item in extended {
        assert!(
            !primitives.contains(item),
            "扩展类型 {item} 不应出现在基础词表里"
        );
    }
    let engine = &system["engine"];
    assert_eq!(
        engine["dialect"].as_str().unwrap(),
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert!(
        !engine["engineVersion"].as_str().unwrap().is_empty(),
        "判定来源版本不能为空，否则发现面无法核对「谁判的」"
    );
    let rules = engine["rules"].as_array().unwrap();
    assert_eq!(
        rules.len(),
        13,
        "规则清单必须从 TypeRules 实取（13 条），不是文档里的常数"
    );
    for rule in rules {
        assert!(
            rule["ruleId"].as_str().unwrap().starts_with("rule.schema."),
            "规则标识形态回归：{rule}"
        );
    }
}

// ─────────────────── 判据 4：层级过滤是精确词表 ───────────────────

#[test]
fn layer_filter_uses_the_exact_vocabulary_and_refuses_guesses() {
    let host = Host::new("b05-layer");
    let domain = host.call(
        "schema.types.discover",
        json!({"layer": "DOMAIN"}),
        "b05-layer-domain",
    );
    let keys: Vec<&str> = domain["type_definitions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["type_key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, vec!["taskflow.project", "taskflow.task"]);
    assert_eq!(domain["total"].as_u64().unwrap(), 2);

    let requirement = host.call(
        "schema.types.discover",
        json!({"layer": "REQUIREMENT"}),
        "b05-layer-requirement",
    );
    assert_eq!(requirement["total"].as_u64().unwrap(), 1);
    assert_eq!(
        requirement["type_definitions"][0]["type_key"]
            .as_str()
            .unwrap(),
        "taskflow.requirement"
    );

    // 大小写、别名与未知层级一律拒：返回「该层零条」会把拼错的过滤条件伪装成事实。
    //
    // 幂等键必须与上面成功调用的 `b05-layer-domain` 区分开（此处刻意加 `reject-` 段）：
    // 同键会先撞幂等护栏，得到的是 Conflict／REVISION_CONFLICT 而不是契约拒绝，
    // 断言就会测到另一条链路上去——形似通过，实则没验证过滤词表。
    for bad in ["domain", "Domain", "NOT_A_LAYER", "ALL"] {
        let text = host.call_err(
            "schema.types.discover",
            json!({"layer": bad}),
            &format!("b05-layer-reject-{bad}"),
        );
        assert!(
            text.contains("layer") || text.contains("层级"),
            "{bad:?} 的拒绝理由应指向 layer 字段，实际：{text}"
        );
    }
    // 契约里没声明的入参不接受：防止「类型发现」被悄悄加上资产搜索的参数（如 model_type）。
    let mixed = host.call_err(
        "schema.types.discover",
        json!({"model_type": "taskflow.task"}),
        "b05-layer-mixed",
    );
    assert!(
        mixed.contains("model_type"),
        "把资产搜索的参数带进类型字典入口必须被拒，实际：{mixed}"
    );
}

// ─────────────────── 判据 5：两侧数据源不同 ───────────────────

/// 类型字典与资产数量无关：一个资产都没建时，字典仍是三项；
/// 反向不成立——建了资产也不会让字典多出条目。这条断言证明两者不是同一查询的两种投影。
#[test]
fn type_dictionary_is_independent_of_asset_population() {
    let host = Host::new("b05-independent");
    let before = host.call("schema.types.discover", json!({}), "b05-independent-types");
    let empty_assets = host.call("model.discover", json!({}), "b05-independent-assets");
    assert_eq!(before["total"].as_u64().unwrap(), 3);
    assert_eq!(
        empty_assets["total"].as_u64().unwrap(),
        0,
        "新库里不该有资产；有则本用例的前提（两侧解耦）不成立"
    );

    host.create_project("b05-independent-project");
    let after = host.call(
        "schema.types.discover",
        json!({}),
        "b05-independent-types-2",
    );
    let populated = host.call("model.discover", json!({}), "b05-independent-assets-2");
    assert_eq!(
        after["total"].as_u64().unwrap(),
        3,
        "资产增量不得改变类型字典条目数"
    );
    assert!(
        populated["total"].as_u64().unwrap() >= 1,
        "资产侧应看到刚建的模型"
    );
}

/// 未登记类型在两侧的行为不同：资产侧按类型过滤时拒未知键，类型侧不存在「过滤到未知类型」
/// 这条路（它只能按层级过滤），因此这里核对的是「未知键不会伪装成空结果」。
#[test]
fn unknown_model_type_never_looks_like_an_empty_page() {
    let host = Host::new("b05-unknown-type");
    let text = host.call_err(
        "model.discover",
        json!({"model_type": "taskflow.nonexistent"}),
        "b05-unknown-type",
    );
    assert!(
        text.contains("taskflow.nonexistent"),
        "未登记类型键的拒绝理由必须点名该键，实际：{text}"
    );
}
