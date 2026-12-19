//! 类型系统可扩展性与核心边界（MLT-IMPL-05 §5.1 尾句 + §16 第 2 条）。
//!
//! 规范要「复杂领域类型可在基础类型上扩展，且扩展不需要改核心运行时」。
//! 这只在**行为**层面可证：注册一个核心从未见过的类型键，让解析、验证、契约
//! 往返三条链都跑通；再反向锁住「核心代码里没有按业务类型键的分支」。
//! 后者用源码扫描做，因为 `match` 掉进业务键是实现会随时间腐化的典型位置。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::sync::Arc;

use common::{model_id, revision_id, stamp};
use modlattice_kernel::error::code;
use modlattice_schema::{
    ConstraintDefinition, ConstraintKind, ConstraintTarget, EvaluationStrategy,
    ExtensionDefinition, ExtensionPayload, FieldDefinition, InMemorySchemaResolver,
    JsonSchemaValidator, MachineCheckable, PrimitiveType, ReferenceKind, SchemaDefinition,
    SchemaResolver, Severity, TypeDefinition, TypeKey, TypeRef, TypeResolver, ValidationEngine,
    ValidationLayer, ValidationRequest, ValidationStatus,
};

/// 核心代码里绝不该出现的业务类型键前缀。
const BUSINESS_PREFIXES: [&str; 4] = ["taskflow.", "inventory.", "crm.", "ext.acme."];

/// 收集一个「核心从未见过」的领域类型：具名 Object + 具名 Enum + 具名 Array。
fn unseen_types() -> Vec<TypeDefinition> {
    let batch = TypeDefinition::new(
        "ext.warehouse.batch",
        PrimitiveType::Enum,
        "批次状态",
        "核心不认识的三态",
        Vec::new(),
        vec!["RECEIVED".into(), "STORED".into(), "SHIPPED".into()],
        None,
        None,
        Vec::new(),
    )
    .unwrap();
    let lines = TypeDefinition::new(
        "ext.warehouse.lines",
        PrimitiveType::Array,
        "明细行",
        "",
        Vec::new(),
        Vec::new(),
        Some(TypeRef::base(PrimitiveType::String)),
        None,
        Vec::new(),
    )
    .unwrap();
    let inbound = TypeDefinition::new(
        "ext.warehouse.inbound",
        PrimitiveType::Object,
        "入库单",
        "",
        vec![
            FieldDefinition::new(
                common::schema_id(3),
                "ext.warehouse.inbound",
                "batch",
                "批次",
                TypeRef::named(TypeKey::new("ext.warehouse.batch").unwrap()),
                true,
                "",
                Vec::new(),
            )
            .unwrap(),
            FieldDefinition::new(
                common::schema_id(3),
                "ext.warehouse.inbound",
                "lines",
                "明细",
                TypeRef::named(TypeKey::new("ext.warehouse.lines").unwrap()),
                false,
                "",
                Vec::new(),
            )
            .unwrap(),
        ],
        Vec::new(),
        None,
        None,
        Vec::new(),
    )
    .unwrap();
    vec![inbound, batch, lines]
}

/// 与 [`unseen_types`] 配套的载体。
fn unseen_carrier() -> serde_json::Value {
    serde_json::json!({
        "$schema": modlattice_schema::JSON_SCHEMA_DIALECT,
        "type": "object",
        "properties": {
            "batch": {"type": "string", "enum": ["RECEIVED", "STORED", "SHIPPED"]},
            "lines": {"type": "array", "items": {"type": "string"}},
        },
        "required": ["batch"],
        "additionalProperties": false,
    })
}

#[test]
fn a_domain_type_never_seen_in_the_core_passes_resolution_and_validation() {
    // 正向：核心不认识的类型键，解析与四层验证全程无分支也能走完。
    let mut definition =
        SchemaDefinition::draft("ext.warehouse.inbound", "入库单", "1.0.0").unwrap();
    definition.type_definitions = unseen_types();
    definition.extension_definitions = unseen_extension_declarations();
    definition.json_schema = unseen_carrier();
    assert_eq!(definition.model_type().to_string(), "ext.warehouse.inbound");

    let registry = definition.type_registry().unwrap();
    let resolver = TypeResolver::new(&registry, &definition.extension_definitions).unwrap();
    let batch = TypeRef::named(TypeKey::new("ext.warehouse.batch").unwrap());
    assert!(
        resolver
            .check(&batch, &serde_json::json!("STORED"), "$.batch")
            .is_empty()
    );
    assert_eq!(
        resolver
            .check(&batch, &serde_json::json!("UNKNOWN"), "$.batch")
            .len(),
        1
    );
    // 反向：把扩展声明抽掉，同一类型必须从「合法」翻成「不支持的类型扩展」——
    // 证明判定走的是登记表，不是硬编码名单。
    let bare = TypeResolver::new(&registry, &[]).unwrap();
    let issues = bare.check(&batch, &serde_json::json!("STORED"), "$.batch");
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert_eq!(issues[0].code, code::INCOMPATIBLE_ASSET);

    let instance = serde_json::json!({"batch": "SHIPPED", "lines": ["SKU-1"]});
    let engine = ValidationEngine::new(Arc::new(JsonSchemaValidator::new()));
    let result = engine
        .validate(
            &ValidationRequest::new(
                model_id(3),
                revision_id(3),
                &definition,
                &instance,
                stamp(0),
            )
            .with_root_type(TypeKey::new("ext.warehouse.inbound").unwrap()),
        )
        .unwrap();
    assert_eq!(
        result.layer(ValidationLayer::Structural).unwrap().status,
        ValidationStatus::Passed,
        "{:?}",
        result.issues
    );
    assert_eq!(result.schema_reference.version().as_str(), "1.0.0");
}

/// `ext.` 是保留命名空间：首段为 `ext` 的具名类型必须在 `extensionDefinitions`
/// 里同名登记，否则解析阶段报「不支持的类型扩展」（§7.2 第六类识别）。
fn unseen_extension_declarations() -> Vec<ExtensionDefinition> {
    [
        "ext.warehouse.inbound",
        "ext.warehouse.batch",
        "ext.warehouse.lines",
    ]
    .into_iter()
    .map(|key| {
        ExtensionDefinition::new(
            key,
            "登记同名扩展",
            None,
            ExtensionPayload::Attributes,
            serde_json::json!({}),
            "只为通过扩展承载判定",
        )
        .unwrap()
    })
    .collect()
}

#[test]
fn an_extension_type_can_carry_constraints_and_be_registered_as_a_schema() {
    // 扩展面：约束与声明式扩展都走注册表/列表，不靠核心内置枚举。
    let mut definition =
        SchemaDefinition::draft("ext.warehouse.inbound", "入库单", "1.0.0").unwrap();
    definition.type_definitions = unseen_types();
    definition.json_schema = unseen_carrier();
    definition.constraint_definitions.push(
        ConstraintDefinition::new(
            "lines.count",
            "明细条数",
            ConstraintTarget::Field {
                type_key: "ext.warehouse.inbound".to_string(),
                field_key: "lines".to_string(),
            },
            ConstraintKind::MachineCheckable(MachineCheckable::TextLength { min: 1, max: 200 }),
            "至少一条",
            Severity::Error,
            EvaluationStrategy::CollectAll,
            "rule.warehouse.lines.count",
            2,
        )
        .unwrap(),
    );
    // 两类扩展都登记：属性型可执行、表达式型阶段 1 只登记不求值。
    // 后者若被静默当成「通过」，F7 的验证结论就会比实际检查范围更乐观。
    definition.extension_definitions.push(
        ExtensionDefinition::new(
            "ext.warehouse.ui",
            "界面提示",
            Some(TypeKey::new("ext.warehouse.inbound").unwrap()),
            ExtensionPayload::Attributes,
            serde_json::json!({"hint": "readonly"}),
            "供 UI 读取，不影响判定",
        )
        .unwrap(),
    );
    definition.extension_definitions.push(
        ExtensionDefinition::new(
            "ext.warehouse.derive",
            "派生表达式",
            None,
            ExtensionPayload::Expression,
            serde_json::json!({"expr": "batch == 'SHIPPED'"}),
            "阶段 1 登记不求值",
        )
        .unwrap(),
    );
    let registry = definition.type_registry().unwrap();
    registry.assert_references_closed().unwrap();

    // 注册进解析器后可被正式引用（与核心类型走同一条路径）。
    let mut resolver = InMemorySchemaResolver::new();
    resolver.register(definition.clone()).unwrap();
    let resolved = resolver
        .resolve(&definition.reference())
        .expect("扩展类型定义的解析路径与核心类型一致");
    assert_eq!(resolved.constraint_definitions.len(), 1);
    assert_eq!(resolved.extension_definitions.len(), 2);
    let executable = resolved
        .extension_definitions
        .iter()
        .filter(|ext| ext.is_executable())
        .count();
    assert_eq!(executable, 1, "属性型可执行、表达式型不可执行");
    assert!(
        resolved
            .extension_definitions
            .iter()
            .find(|ext| ext.payload == ExtensionPayload::Expression)
            .is_some_and(|ext| !ext.is_executable()),
        "表达式扩展必须标记为阶段 1 不可求值"
    );
    // 挂载点也保留：Schema 级扩展与类型级扩展是两种不同声明。
    assert_eq!(
        resolved
            .extension_definitions
            .iter()
            .filter(|ext| ext.applies_to.is_some())
            .count(),
        1
    );
}

#[test]
fn core_code_holds_no_branch_on_business_type_keys() {
    // 「扩展不改核心运行时」的反向证据：src 里既不出现业务类型键字面量，
    // 也没有按类型键变量的 `match`。
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut offenders = Vec::new();
    let mut scanned = 0usize;
    for entry in walk(&root) {
        let text = std::fs::read_to_string(&entry).unwrap();
        scanned += 1;
        let code = production_code(&text);
        for prefix in BUSINESS_PREFIXES {
            if code.contains(&format!("\"{prefix}")) {
                offenders.push(format!(
                    "{} 硬编码了业务类型键 {prefix}",
                    relative(&root, &entry)
                ));
            }
        }
        // 按类型键匹配的分支是腐化的起点：`match *_type_key` / `match key.as_str()`。
        for needle in [
            "match type_key",
            "match *_type_key",
            "match definition.key()",
        ] {
            if code.contains(needle) {
                offenders.push(format!("{} 含 {needle}", relative(&root, &entry)));
            }
        }
    }
    assert!(scanned > 25, "扫描文件数异常：{scanned}");
    assert!(offenders.is_empty(), "{offenders:?}");
}

#[test]
fn the_primitive_type_vocabulary_is_not_extended_by_special_cases() {
    // 十类是封闭枚举：新增类型必须走 ADR，不能在 `parse` 里塞特例。
    // 这里锁住「按名字解析」与「词表」始终一一对应，没有隐藏别名。
    for alias in ["str", "int", "bool", "number", "text", "decimal64", "ID"] {
        assert!(
            PrimitiveType::parse(alias).is_err(),
            "`{alias}` 不应被当成基础类型别名"
        );
    }
    assert_eq!(PrimitiveType::ALL.len(), 10);
    // 引用类别同样封闭：新增可解析类别需要显式改词表（§8 末段）。
    assert_eq!(
        ReferenceKind::ALL
            .iter()
            .filter(|kind| kind.is_supported())
            .count(),
        2
    );
}

fn relative(root: &std::path::Path, entry: &str) -> String {
    entry.replace(&root.to_string_lossy().to_string(), "")
}

/// 只保留生产代码：去掉注释与 `#[cfg(test)]` 之后的内联测试模块。
///
/// 内联测试拿 `taskflow.task` 当夹具是正常的，但它会污染「核心不认识业务类型」
/// 这条扫描，所以必须先剔除。
fn production_code(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        if line.trim_start().starts_with("#[cfg(test)]") {
            break;
        }
        // 去掉 `//` 行注释（含 `///` 文档注释），避免把文档里的举例当成代码事实。
        let cut = line.split("//").next().unwrap_or("");
        out.push_str(cut);
        out.push('\n');
    }
    out
}

fn walk(root: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("目录可读").flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path.to_string_lossy().to_string());
            }
        }
    }
    out
}
