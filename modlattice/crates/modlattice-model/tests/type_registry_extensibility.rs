//! 模型类型可扩展性（MLT-IMPL-04 §6 尾句 + §16 第 3 条 + 计划 F3「ModelType 走注册表
//! 而非硬编码 match」）。
//!
//! 出口要证明的是**行为**而不是形状：注册表里凭空多出一个核心从未见过的类型键时，
//! 模型资产链（建立 → 修订 → 版本 → 基线）必须原样走通，且不产生任何默认层级。
//! 为此这里刻意使用 `ext.*` 前缀的键——它们不在核心 crate 的生产代码里出现
//! （`core_code_holds_no_branch_on_the_model_type_key` 反向锁住这点）。
//!
//! 层级与类型分离另有一组断言：层级是**登记事实**，同一层级可挂多个类型，
//! 追加登记不得改写既有解析，Project Instance 不在层级词表内。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::collections::BTreeMap;

use common::{content_of, content_with, identity_of, model_id, stamp};
use modlattice_kernel::error::{ErrorCategory, code};
use modlattice_model::{
    BaselineMember, Model, ModelBaseline, ModelLayer, ModelName, ModelRevision, ModelStatus,
    ModelTypeDefinition, ModelTypeKey, ModelTypeRegistry, ModelVersion, VersionId,
};

fn key(text: &str) -> ModelTypeKey {
    ModelTypeKey::new(text).unwrap()
}

/// 一条完整资产链的产物，四个对象一并交出以便逐条断言钉定关系。
struct Chain {
    model: Model,
    revision: ModelRevision,
    version: ModelVersion,
    baseline: ModelBaseline,
}

/// 建立模型 → 首条修订 → 发布版本 → 冻结基线 → 基线自校验。
///
/// 该函数**按参数接收类型键**，正是「核心路径按参数而非按类型分支」的体现：
/// 换任何一个键，这里都调不到分支。
fn run_asset_chain(model_type: &ModelTypeKey, index: u32) -> Chain {
    let id = model_id(index);
    let model = Model::establish(
        identity_of(id),
        ModelName::new("可扩展性验证模型").unwrap(),
        model_type.clone(),
        content_of("1.0.0"),
        stamp(8),
    )
    .unwrap();
    assert_eq!(model.status(), ModelStatus::Draft);
    assert_eq!(model.metadata().model_type(), model_type);

    let revision = model.revise(None, "建立初始内容", stamp(9)).unwrap();
    let version = ModelVersion::publish(&revision, "1.0.0", Some("首个版本"), stamp(10)).unwrap();
    let baseline = ModelBaseline::create(
        ModelName::new("可扩展性基线").unwrap(),
        None,
        vec![BaselineMember::from_version(&version)],
        stamp(11),
    )
    .unwrap();
    baseline
        .verify_against(std::slice::from_ref(&revision))
        .unwrap();
    Chain {
        model,
        revision,
        version,
        baseline,
    }
}

#[test]
fn a_type_never_seen_in_the_core_runs_the_whole_asset_chain() {
    let mut registry = ModelTypeRegistry::new();
    // 运行期登记一个核心代码里完全不存在的类型。
    registry
        .register(ModelTypeDefinition::new(
            key("ext.inventory.batch"),
            ModelLayer::Implementation,
            "库存批次",
        ))
        .unwrap();

    let chain = run_asset_chain(&key("ext.inventory.batch"), 40);

    // 链路结果与核心已知类型的语义完全同构：身份、摘要、钉定关系都成立。
    assert_eq!(
        chain.model.metadata().model_type().as_str(),
        "ext.inventory.batch"
    );
    assert_eq!(chain.version.model_id(), chain.model.model_id());
    assert_eq!(
        chain.version.source_revision_id(),
        chain.revision.revision_id()
    );
    assert_eq!(chain.baseline.len(), 1);
    assert_eq!(
        chain.baseline.members()[0].content_digest(),
        chain.revision.content_digest()
    );
    assert_eq!(
        registry.layer_of(&key("ext.inventory.batch")).unwrap(),
        ModelLayer::Implementation
    );
    // 该模型可继续演进到 PUBLISHED，说明状态机没有把它当成特例拒绝。
    let mut model = chain.model;
    model
        .transition_to(ModelStatus::Validating, stamp(12))
        .unwrap();
    model.transition_to(ModelStatus::Valid, stamp(13)).unwrap();
    model
        .transition_to(ModelStatus::Published, stamp(14))
        .unwrap();
    assert_eq!(model.status(), ModelStatus::Published);
}

#[test]
fn the_chain_behaves_identically_across_layers_and_for_synthetic_types() {
    // 四个既有层级各配一个合成键，再加一个语义上完全不同的键。
    let cases: Vec<(ModelTypeKey, ModelLayer)> = ModelLayer::ALL
        .iter()
        .enumerate()
        .map(|(index, layer)| (key(&format!("ext.layered.layer{index}")), *layer))
        .chain([(key("ext.mystery"), ModelLayer::Domain)])
        .collect();

    let mut registry = ModelTypeRegistry::new();
    for (typed, layer) in &cases {
        registry
            .register(ModelTypeDefinition::new(typed.clone(), *layer, "同构验证"))
            .unwrap();
    }

    for (index, (typed, layer)) in cases.iter().enumerate() {
        let chain = run_asset_chain(typed, 100 + index as u32);
        // 首条修订：序号 1、无前驱、摘要来自内容本身。
        assert_eq!(
            chain.revision.revision_number().get(),
            1,
            "{typed} 首条修订序号漂移"
        );
        assert_eq!(chain.revision.base_revision(), None);
        assert_eq!(
            chain.revision.content_digest(),
            chain.model.digest().unwrap(),
            "{typed} 模型摘要未等于内容摘要"
        );

        // 第二条修订沿用同一条序号与前驱规则，与类型无关。
        let second = chain
            .model
            .revise(Some(&chain.revision), "第二轮内容", stamp(15))
            .unwrap();
        assert_eq!(second.revision_number().get(), 2, "{typed} 序号规则漂移");
        assert_eq!(second.base_revision(), Some(chain.revision.revision_id()));
        assert_eq!(second.model_id(), chain.model.model_id());

        assert_eq!(registry.layer_of(typed).unwrap(), *layer);
    }
}

#[test]
fn layer_is_a_registry_fact_and_one_layer_may_host_many_types() {
    let mut registry = ModelTypeRegistry::new();
    for text in [
        "ext.ordering.order",
        "ext.ordering.line",
        "ext.billing.invoice",
    ] {
        let layer = if text.contains("billing") {
            ModelLayer::Software
        } else {
            ModelLayer::Domain
        };
        registry
            .register(ModelTypeDefinition::new(key(text), layer, text))
            .unwrap();
    }

    let domain: Vec<String> = registry
        .list_by_layer(ModelLayer::Domain)
        .into_iter()
        .map(|entry| entry.key.to_string())
        .collect();
    assert_eq!(
        domain,
        vec![
            "ext.ordering.line".to_string(),
            "ext.ordering.order".to_string()
        ],
        "同一层级需能容纳多个类型，且列出顺序确定"
    );
    // 同层的两个不同类型各自独立成链，互不串扰。
    let order = run_asset_chain(&key("ext.ordering.order"), 120);
    let line = run_asset_chain(&key("ext.ordering.line"), 121);
    assert_ne!(order.model.model_id(), line.model.model_id());
    assert_ne!(
        order.revision.revision_id(),
        line.revision.revision_id(),
        "同层不同类型各自产生独立的修订记录"
    );
    assert_eq!(
        order.revision.model_id(),
        order.model.model_id(),
        "修订必须归它自己的模型"
    );
    assert_eq!(
        registry.layer_of(&key("ext.ordering.order")).unwrap(),
        registry.layer_of(&key("ext.ordering.line")).unwrap(),
        "同层不同类型应解析到同一层级"
    );
    assert_eq!(
        registry.layer_of(&key("ext.billing.invoice")).unwrap(),
        ModelLayer::Software
    );
}

#[test]
fn appending_types_never_rewrites_existing_resolutions() {
    let mut registry = ModelTypeRegistry::new();
    registry
        .register(ModelTypeDefinition::new(
            key("ext.stable.first"),
            ModelLayer::Requirement,
            "首个",
        ))
        .unwrap();
    let before: BTreeMap<String, ModelLayer> = [("ext.stable.first")]
        .into_iter()
        .map(|text| (text.to_string(), registry.layer_of(&key(text)).unwrap()))
        .collect();

    // 追加 20 个类型后再查同一个键，结果必须逐字不变。
    for index in 0..20 {
        registry
            .register(ModelTypeDefinition::new(
                key(&format!("ext.stable.extra.x{index}")),
                ModelLayer::ALL[index % 4],
                "追加",
            ))
            .unwrap();
    }

    for (text, layer) in &before {
        assert_eq!(
            registry.layer_of(&key(text)).unwrap(),
            *layer,
            "追加登记改写了既有类型 {text} 的层级"
        );
    }
    assert_eq!(registry.len(), 21);
}

#[test]
fn an_unregistered_type_is_not_silently_given_a_layer() {
    let registry = ModelTypeRegistry::new();
    let error = registry.layer_of(&key("ext.never.registered")).unwrap_err();
    assert_eq!(error.category, ErrorCategory::Compatibility);
    assert_eq!(error.code, code::INCOMPATIBLE_ASSET);
    // 「未登记」不等于「默认成 Domain」：注册表不提供任何默认层级入口。
    assert!(!registry.contains(&key("ext.never.registered")));
    assert!(registry.list_by_layer(ModelLayer::Domain).is_empty());
}

#[test]
fn duplicate_registration_cannot_move_a_type_to_another_layer() {
    let mut registry = ModelTypeRegistry::new();
    registry
        .register(ModelTypeDefinition::new(
            key("ext.immutable.layer"),
            ModelLayer::Domain,
            "领域期",
        ))
        .unwrap();
    let error = registry
        .register(ModelTypeDefinition::new(
            key("ext.immutable.layer"),
            ModelLayer::Implementation,
            "实现期",
        ))
        .unwrap_err();
    // 归 Conflict / INVALID_STATE：注册表当前状态不允许该操作。
    assert_eq!(error.category, ErrorCategory::Conflict);
    assert_eq!(error.code, code::INVALID_STATE);
    assert_eq!(
        registry.layer_of(&key("ext.immutable.layer")).unwrap(),
        ModelLayer::Domain,
        "被拒登记不得改变已入库模型的层级归属"
    );
    assert_eq!(registry.len(), 1);
}

#[test]
fn project_instance_is_not_a_model_layer() {
    // §6：Project Instance 与层级分离，由领域侧以模型类型表达（F7 TaskFlow 承接）。
    let words: Vec<&str> = ModelLayer::ALL
        .iter()
        .copied()
        .map(ModelLayer::as_str)
        .collect();
    assert_eq!(
        words,
        vec![
            "BUSINESS",
            "REQUIREMENT",
            "DOMAIN",
            "SOFTWARE",
            "IMPLEMENTATION"
        ]
    );
    for forbidden in ["PROJECT", "INSTANCE"] {
        assert!(
            !words.iter().any(|word| word.contains(forbidden)),
            "层级词表混入了实例概念 {forbidden}"
        );
    }
    // 实例可以作为模型类型存在，且这不改变层级词表。
    let chain = run_asset_chain(&key("taskflow.project.instance"), 140);
    assert_eq!(
        chain.model.metadata().model_type().as_str(),
        "taskflow.project.instance"
    );
    assert_eq!(ModelLayer::ALL.len(), 5);
}

#[test]
fn core_code_holds_no_branch_on_the_model_type_key() {
    // 「新增类型不改核心运行时」的反向证据：生产代码里既没有按模型类型变量的 `match`，
    // 也没有硬编码的类型键字面量。测试模块（`#[cfg(test)]` 之后）不参与本检查，
    // 因为示例键写在测试里正是「测试可用任意键」的一部分。
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let prefixes = [
        "\"domain.",
        "\"taskflow.",
        "\"software.",
        "\"requirement.",
        "\"implementation.",
    ];
    let mut scanned = 0usize;
    let mut offenders: Vec<String> = Vec::new();

    for path in walk(&root) {
        let relative = path.display().to_string();
        // 注册表模块本身是层级的唯一决定处，允许持有键字面量与穷举分支。
        if relative.contains("/model_type/") {
            continue;
        }
        let raw = std::fs::read_to_string(&path).unwrap();
        let production = match raw.find("#[cfg(test)]") {
            Some(cut) => &raw[..cut],
            None => &raw[..],
        };
        scanned += 1;
        for line in production.lines() {
            let trimmed = line.trim();
            let mentions_type = trimmed.contains("model_type") || trimmed.contains("type_key");
            if trimmed.starts_with("match ") && mentions_type {
                offenders.push(format!("{relative}: {trimmed}"));
            }
            if prefixes.iter().any(|literal| trimmed.contains(literal)) {
                offenders.push(format!("{relative}: {trimmed}"));
            }
        }
    }

    assert!(
        scanned >= 20,
        "扫描文件过少（{scanned}），检查本身可能已失效"
    );
    assert!(
        offenders.is_empty(),
        "核心路径出现了按模型类型分支的代码：\n{}",
        offenders.join("\n")
    );
}

/// 递归列出目录下的 `.rs` 文件（按路径升序，保证失败信息确定）。
fn walk(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for item in std::fs::read_dir(&dir).unwrap() {
            let path = item.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// 显式版本身份的发布路径同样不依赖类型注册（两阶段写入需要先拿到确定 id）。
#[test]
fn pinned_version_identity_works_for_a_runtime_registered_type() {
    let mut registry = ModelTypeRegistry::new();
    registry
        .register(ModelTypeDefinition::new(
            key("ext.pinned.target"),
            ModelLayer::Implementation,
            "钉定验证",
        ))
        .unwrap();

    let chain = run_asset_chain(&key("ext.pinned.target"), 150);
    let second = chain
        .model
        .revise(Some(&chain.revision), "第二轮", stamp(16))
        .unwrap();
    let version = ModelVersion::publish_with_id(
        VersionId::parse("00000064-0000-4000-8000-000000000000").unwrap(),
        &second,
        "1.0.1",
        None,
        stamp(17),
    )
    .unwrap();
    version.verify_against(&second).unwrap();
    assert_eq!(version.source_revision_id(), second.revision_id());
    assert_eq!(version.content_digest(), second.content_digest());

    // 下一条修订是不同的修订记录，已发布版本对它的校验必须失败。
    let third = chain
        .model
        .revise(Some(&second), "第三轮", stamp(18))
        .unwrap();
    assert_eq!(third.revision_number().get(), 3);
    // 内容未变时摘要相同但修订身份不同：「同一内容」≠「同一条修订」（§8）。
    assert_eq!(third.content_digest(), second.content_digest());
    assert_ne!(third.revision_id(), second.revision_id());
    let error = version.verify_against(&third).unwrap_err();
    assert_eq!(error.category, ErrorCategory::Validation);
    assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
    assert_eq!(error.path.as_deref(), Some("$.source_revision_id"));

    // 真正的摘要漂移：复用同一修订身份但换内容，必须被第三个分支拦下。
    let forged = ModelRevision::assigning(
        second.revision_id(),
        chain.model.model_id(),
        Some(&chain.revision),
        content_with(
            "1.0.0",
            serde_json::json!({ "elements": [{ "name": "改动" }] }),
        ),
        "改写已发布修订的内容",
        stamp(19),
    )
    .unwrap();
    assert_eq!(forged.revision_id(), second.revision_id());
    assert_ne!(forged.content_digest(), second.content_digest());
    let drift = version.verify_against(&forged).unwrap_err();
    assert_eq!(drift.path.as_deref(), Some("$.content_digest"));
}
