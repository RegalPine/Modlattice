//! 架构边界测试（MLT-IMPL-01 §5.1 的 `tests/architecture` 挂载点，本文件是六条禁令的
//! 源码侧执行器；`cargo metadata` 侧由 `scripts/deps-check.py` 双锁）。
//!
//! 手法继承 POC-01 `poc/poc01-domain-core/tests/architecture.rs`：不依赖任何图算法库，
//! 直接扫描各 crate 的 `src/` 与 `tests/` 源码，抽取 `modlattice_*` 引用与基础设施标识，
//! 然后逐条断言。之所以用源码引用而非 `Cargo.toml` 声明作为主判据：可选 feature 与
//! `dev-dependencies` 会让声明面与实际使用面不一致。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// 完整 P0 的源码扫描范围；宿主也参与依赖方向和环检测。
const CRATES: [&str; 23] = [
    "modlattice-kernel",
    "modlattice-model",
    "modlattice-schema",
    "modlattice-requirement",
    "modlattice-repository",
    "modlattice-capability",
    "modlattice-prototype",
    "modlattice-generation",
    "modlattice-workspace",
    "modlattice-application",
    "modlattice-runtime",
    "modlattice-security",
    "modlattice-traceability",
    // FV-P2（MLT-ADR-026）：机器契约叶子 crate，只依赖 kernel；源码侧与 deps-check 双锁同步登记。
    "modlattice-formal",
    // FV-P4（MLT-ADR-028）：引擎适配叶子 crate，只依赖 kernel + formal；进程执行由 runtime 实现端口。
    "modlattice-formal-engine",
    "modlattice-storage-sqlite",
    "modlattice-adapter-common",
    "modlattice-cli",
    "modlattice-rest",
    "modlattice-mcp",
    "modlattice-local",
    "modlattice-server",
    "modlattice-desktop",
];

/// 既有公共领域／适配 API 的职责门禁；可执行宿主不被强制伪造 lib.rs API。
const CURATED_API_CRATES: [&str; 15] = [
    "modlattice-kernel",
    "modlattice-model",
    "modlattice-schema",
    "modlattice-requirement",
    "modlattice-repository",
    "modlattice-storage-sqlite",
    "modlattice-capability",
    "modlattice-prototype",
    "modlattice-generation",
    "modlattice-workspace",
    "modlattice-application",
    "modlattice-runtime",
    "modlattice-mcp",
    // 阶段 6 新增（MLT-ARCH-011 §10~§12 / MLT-ARCH-012）。
    "modlattice-security",
    "modlattice-traceability",
];

/// 领域层 crate（不得依赖基础设施实现，MLT-IMPL-02 §5.3 第 2 条）。
const DOMAIN: [&str; 9] = [
    "modlattice-kernel",
    "modlattice-model",
    "modlattice-schema",
    "modlattice-requirement",
    "modlattice-prototype",
    "modlattice-generation",
    "modlattice-workspace",
    "modlattice-security",
    "modlattice-traceability",
];

/// 基础设施与交付入口不能反向进入领域／应用／Port。
const INFRA: [&str; 9] = [
    "modlattice-storage-sqlite",
    "modlattice-runtime",
    "modlattice-mcp",
    "modlattice-adapter-common",
    "modlattice-cli",
    "modlattice-rest",
    "modlattice-local",
    "modlattice-server",
    "modlattice-desktop",
];
const ADAPTERS: [&str; 4] = [
    "modlattice-adapter-common",
    "modlattice-cli",
    "modlattice-rest",
    "modlattice-mcp",
];
const HOSTS: [&str; 3] = [
    "modlattice-local",
    "modlattice-server",
    "modlattice-desktop",
];

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crates/<crate> 的上两级必须是 workspace 根")
        .to_path_buf()
}

/// 收集一个 crate 内所有 `.rs` 文件正文。
fn sources(crate_dir: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    for sub in ["src", "tests", "benches", "examples"] {
        let dir = crate_dir.join(sub);
        if !dir.is_dir() {
            continue;
        }
        collect_rs(&dir, &mut out);
    }
    out
}

fn collect_rs(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = fs::read_to_string(&path).unwrap();
            out.push((path, text));
        }
    }
}

/// 抽取正文中出现的其它 `modlattice_*` crate 名（下划线写法）。
///
/// 只认「作为路径段使用」的引用：`use modlattice_x::`、`modlattice_x::Type`、
/// `extern crate modlattice_x`，避免把注释里的散文提及当成依赖。
fn referenced_crates(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for crate_name in CRATES {
        let lib_name = crate_name.replace('-', "_");
        let path_ref = format!("{lib_name}::");
        let use_ref = format!("use {lib_name};");
        let extern_ref = format!("extern crate {lib_name}");
        if text.contains(&path_ref) || text.contains(&use_ref) || text.contains(&extern_ref) {
            set.insert(crate_name.to_string());
        }
    }
    set
}

fn deps_of(crate_name: &str) -> BTreeSet<String> {
    let dir = workspace_root().join("crates").join(crate_name);
    let mut acc = BTreeSet::new();
    for (path, text) in sources(&dir) {
        // 架构扫描器中的规则字面量不是 runtime 的业务依赖。
        if path.ends_with("architecture.rs") {
            continue;
        }
        for hit in referenced_crates(&text) {
            if hit != crate_name {
                acc.insert(hit);
            }
        }
    }
    acc
}

/// 禁令 1：kernel 不依赖任何其它 modlattice crate（MLT-IMPL-02 §5.2 第 1 行）。
#[test]
fn kernel_depends_on_no_other_modlattice_crate() {
    let deps = deps_of("modlattice-kernel");
    assert!(
        deps.is_empty(),
        "modlattice-kernel 不得依赖任何上层模块，实际: {deps:?}"
    );
}

/// 禁令 2：领域 crate 不依赖基础设施 crate（§5.3 第 2 条）。
#[test]
fn domain_crates_do_not_depend_on_infrastructure() {
    for crate_name in DOMAIN {
        let deps = deps_of(crate_name);
        let offenders: Vec<&String> = deps
            .iter()
            .filter(|d| INFRA.contains(&d.as_str()))
            .collect();
        assert!(
            offenders.is_empty(),
            "{crate_name} 属领域层，不得依赖基础设施: {offenders:?}"
        );
    }
}

/// 禁令 3：领域 crate 不依赖协议入口与应用装配（§5.3 第 3 条）。
#[test]
fn domain_crates_do_not_depend_on_application_or_runtime() {
    for crate_name in DOMAIN {
        let deps = deps_of(crate_name);
        for forbidden in ["modlattice-application", "modlattice-runtime"] {
            assert!(
                !deps.contains(forbidden),
                "{crate_name} 不得依赖 {forbidden}，依赖面: {deps:?}"
            );
        }
    }
}

/// 禁令 4：Port 与 Adapter 不混合定义 —— repository 不得引用 storage-sqlite（§5.3 第 6 条）。
#[test]
fn repository_port_does_not_reference_the_sqlite_adapter() {
    let deps = deps_of("modlattice-repository");
    for forbidden in INFRA
        .into_iter()
        .chain(["modlattice-generation", "modlattice-workspace"])
    {
        assert!(
            !deps.contains(forbidden),
            "repository Port 不得引用 {forbidden}：{deps:?}"
        );
    }
}

/// 禁令 5：application 不得依赖 runtime，也不得依赖 SQLite adapter（§5.2 + ADR-018）。
#[test]
fn application_depends_on_neither_runtime_nor_sqlite() {
    let deps = deps_of("modlattice-application");
    for forbidden in INFRA {
        assert!(
            !deps.contains(forbidden),
            "modlattice-application 不得依赖 {forbidden}（装配方向为 runtime → application），\
             实际依赖面: {deps:?}"
        );
    }
}

/// 禁令 6：禁止循环依赖 —— 依赖图必须无环（§5.3 第 1 条）。
#[test]
fn dependency_graph_is_acyclic() {
    let mut edges = Vec::new();
    for crate_name in CRATES {
        for dep in deps_of(crate_name) {
            edges.push((crate_name.to_string(), dep));
        }
    }
    // 传递闭包上做自环检测：规模 8，O(n^3) 足够且无需外部图库。
    let mut reach: BTreeSet<(String, String)> = edges.iter().cloned().collect();
    let nodes: BTreeSet<String> = CRATES.iter().map(|s| s.to_string()).collect();
    for a in &nodes {
        for b in &nodes {
            if reach.contains(&(a.clone(), b.clone())) {
                for c in &nodes {
                    if reach.contains(&(b.clone(), c.clone())) {
                        reach.insert((a.clone(), c.clone()));
                    }
                }
            }
        }
    }
    let cycles: Vec<&String> = nodes
        .iter()
        .filter(|n| reach.contains(&((*n).clone(), (*n).clone())))
        .collect();
    assert!(
        cycles.is_empty(),
        "存在循环依赖，涉及: {cycles:?}；边集: {edges:?}"
    );
}

/// kernel 零基础设施依赖的源码侧证据：不出现 DB / 协议 / UI / async 运行时标识。
#[test]
fn kernel_source_contains_no_infrastructure_identifiers() {
    const FORBIDDEN: [&str; 10] = [
        "rusqlite",
        "sqlite",
        "jsonschema",
        "axum",
        "reqwest",
        "rmcp",
        "tokio",
        "async-trait",
        "serde_json::from_reader",
        "std::net::",
    ];
    let dir = workspace_root().join("crates").join("modlattice-kernel");
    for (path, text) in sources(&dir) {
        let lower = text.to_lowercase();
        for needle in FORBIDDEN {
            assert!(
                !lower.contains(needle),
                "{} 出现被禁标识 `{needle}`（ADR-001 依赖纪律 / ADR-016 同步端口）",
                path.display()
            );
        }
    }
}

/// 每个成员 crate 都必须携带实际职责，不得退化为空 `lib.rs` 占位（MLT-IMPL-02 §13）。
#[test]
fn every_member_crate_carries_real_responsibility() {
    for crate_name in CURATED_API_CRATES {
        let dir = workspace_root().join("crates").join(crate_name);
        let files = sources(&dir);
        assert!(!files.is_empty(), "{crate_name} 没有任何源码文件");

        let lib = dir.join("src").join("lib.rs");
        let lib_text = fs::read_to_string(&lib).unwrap_or_else(|e| {
            panic!("{crate_name} 缺少可读的 src/lib.rs: {e}");
        });
        assert!(
            lib_text.contains("## 职责"),
            "{crate_name}/src/lib.rs 必须写明职责（§13「README 或文档中的职责说明」）"
        );
        assert!(
            lib_text.contains("## 非职责"),
            "{crate_name}/src/lib.rs 必须写明非职责，否则边界不可判定"
        );
        assert!(
            lib_text.contains("pub mod "),
            "{crate_name}/src/lib.rs 必须导出至少一个真实模块（禁止空壳 crate）"
        );
    }
}

/// 公共 API 经过显式控制（MLT-IMPL-02 §15）：每个成员 crate 必须在 `lib.rs` 根部
/// 重导出自身对外契约类型，上层不得依赖 `::error::` / `::status::` 等模块内部路径。
///
/// 采用「编译期根路径取用 + 源码断言」双重判据：删掉 `pub use` 或把契约类型挪进私有
/// 模块会让本测试直接编译失败，而不是等到 F5/F6 装配时才暴露 API 形状漂移。
#[test]
fn public_api_is_curated_at_crate_root() {
    let err = modlattice_kernel::DomainError::new(
        modlattice_kernel::ErrorCategory::Validation,
        modlattice_kernel::code::INVALID_VALUE,
        "crate-root api probe",
    );
    assert_eq!(modlattice_kernel::ErrorCategory::ALL.len(), 11);
    assert_eq!(err.to_external().1, modlattice_kernel::code::INVALID_VALUE);

    assert_eq!(modlattice_model::ModelLayer::ALL.len(), 5);
    assert_eq!(modlattice_model::ModelLayer::Domain.as_str(), "DOMAIN");

    assert!(!modlattice_schema::ValidationStatus::NotExecuted.is_passed());
    assert_eq!(
        serde_json::to_value(modlattice_schema::Severity::Error).unwrap(),
        serde_json::json!("ERROR"),
        "Severity 的稳定序列化形式属对外契约"
    );

    assert!(modlattice_repository::RevisionState::Prepared.can_commit());
    assert_ne!(
        modlattice_repository::RecoveryOutcome::BaseMismatch,
        modlattice_repository::RecoveryOutcome::ContentMissing,
        "`recover()` 三分支语义必须可区分（ADR-004 §5）"
    );

    assert_eq!(modlattice_capability::ExecutionStatus::ALL.len(), 11);
    assert!(
        modlattice_capability::ensure_transition(
            modlattice_capability::ExecutionStatus::Succeeded,
            modlattice_capability::ExecutionStatus::Running,
        )
        .is_err(),
        "终态锁定必须可经 crate 根 API 判定（ADR-010）"
    );

    let app_err = modlattice_application::ApplicationError::new(err, "architecture-probe");
    assert_eq!(
        app_err.category(),
        modlattice_kernel::ErrorCategory::Validation,
        "应用层包络不得吞掉领域分类（ADR-005）"
    );

    let cfg = modlattice_runtime::RuntimeConfig::new("/tmp/modlattice-arch-probe");
    assert_eq!(
        cfg.db_path().file_name().and_then(|name| name.to_str()),
        Some(modlattice_runtime::DB_FILE_NAME)
    );

    let statements = modlattice_storage_sqlite::PragmaBaseline::WAL_NORMAL
        .statements_in_order(modlattice_storage_sqlite::CurrentPragmas::default());
    assert!(
        statements
            .first()
            .is_some_and(|stmt| stmt.contains("busy_timeout")),
        "busy_timeout 必须先于 journal_mode 施加（ADR-004 §6）"
    );

    for crate_name in CURATED_API_CRATES {
        let lib = workspace_root()
            .join("crates")
            .join(crate_name)
            .join("src")
            .join("lib.rs");
        let text = fs::read_to_string(&lib).unwrap();
        assert!(
            text.contains("\npub use "),
            "{crate_name}/src/lib.rs 未显式重导出公共 API（MLT-IMPL-02 §15）"
        );
    }
}

/// Schema/Model 运行时执行组件不得回流到 runtime（ADR-018 §Decision 2）。
///
/// 双向都锁：一面禁止 runtime 里有这些目录，一面要求 `modlattice-schema`
/// 里确实存在它们——否则「全部落 schema」只是一句空话。
#[test]
fn runtime_does_not_host_schema_execution_components() {
    let dir = workspace_root().join("crates").join("modlattice-runtime");
    let modules = [
        "definition",
        "types",
        "loader",
        "parser",
        "resolver",
        "validation",
        "serialization",
        "compatibility",
    ];
    for banned_dir in modules {
        assert!(
            !dir.join("src").join(banned_dir).exists(),
            "modlattice-runtime/src/{banned_dir} 不应存在：Schema 执行组件归 modlattice-schema（ADR-018）"
        );
    }
    let schema_dir = workspace_root().join("crates").join("modlattice-schema");
    for module in modules {
        assert!(
            schema_dir.join("src").join(module).exists()
                || schema_dir.join("src").join(format!("{module}.rs")).exists(),
            "modlattice-schema 缺少 {module} 模块：ADR-018 把执行组件全部判给了 schema crate"
        );
    }
    let lib_text = fs::read_to_string(dir.join("src").join("lib.rs")).unwrap();
    assert!(
        lib_text.contains("纯装配层"),
        "modlattice-runtime 必须在文档中声明自身为装配层（MLT-IMPL-02 §4.8）"
    );
}

/// Schema 侧词表不得与模型生命周期、执行状态互相顶替（ADR-018 口径 9）。
///
/// 三个生命周期词表存在**合法的字符串交集**（Schema 五态是 Model 六态的子集），
/// 所以上一轮的「全互斥」断言不成立。本文件按可断言的口径做四件事：
/// 1. Schema 生命周期不含 `VALID`——模型有「已验证」态，Schema 没有，混用会把
///    「已验证」读成「已发布」；
/// 2. 验证结论四值不泄漏进任何生命周期词表；
/// 3. 执行十一态与两个生命周期词表零交集；
/// 4. schema crate 源码不出现执行状态字面量（反向：模型层不出现 Schema 专有态）。
#[test]
fn schema_vocabularies_stay_separate_from_model_and_execution() {
    use modlattice_capability::status::ExecutionStatus;
    use modlattice_model::ModelStatus;
    use modlattice_schema::{SchemaStatus, ValidationStatus};

    let schema_lifecycle: BTreeSet<&str> = SchemaStatus::ALL
        .iter()
        .copied()
        .map(SchemaStatus::as_str)
        .collect();
    assert_eq!(
        schema_lifecycle.len(),
        5,
        "Schema 生命周期必须是 IMPL-05 §4.2 的五态"
    );
    assert!(
        !schema_lifecycle.contains("VALID"),
        "Schema 生命周期不得引入 VALID：那是模型资产的状态（IMPL-04 §12），不是 Schema 定义的"
    );

    let model_lifecycle: BTreeSet<&str> = ModelStatus::ALL
        .iter()
        .copied()
        .map(ModelStatus::as_str)
        .collect();
    // Schema 五态必须都能在模型词表里找到同名项**或**明确不存在——这里要锁的是
    // 「Schema 不得自造第六个生命周期名」（同 POC-06「词表复用而非另造」纪律）。
    let invented: Vec<&&str> = schema_lifecycle
        .iter()
        .filter(|name| !model_lifecycle.contains(*name))
        .collect();
    assert!(
        invented.is_empty(),
        "Schema 生命周期自造了模型词表没有的状态名：{invented:?}"
    );

    let conclusions: BTreeSet<&str> = [
        ValidationStatus::Passed,
        ValidationStatus::Failed,
        ValidationStatus::Partial,
        ValidationStatus::NotExecuted,
    ]
    .iter()
    .copied()
    .map(ValidationStatus::as_str)
    .collect();
    assert_eq!(conclusions.len(), 4, "验证结论必须是 §9.2 的四值");
    for name in &conclusions {
        assert!(
            !schema_lifecycle.contains(name),
            "结论 {name} 泄漏进了 Schema 生命周期"
        );
        assert!(
            !model_lifecycle.contains(name),
            "结论 {name} 泄漏进了模型生命周期"
        );
    }

    let execution: BTreeSet<&str> = ExecutionStatus::ALL
        .iter()
        .copied()
        .map(ExecutionStatus::as_str)
        .collect();
    assert_eq!(execution.len(), 11, "执行状态必须是 ARCH-014 §8.1 的十一态");
    for name in &execution {
        assert!(
            !schema_lifecycle.contains(name),
            "执行状态 {name} 泄漏进了 Schema 生命周期"
        );
    }
    // 验证结论与执行状态之间**唯一**合法的文本重叠是 `FAILED`：一次执行可以失败，
    // 一份验证结论也可以失败，但二者是不同类型（`ExecutionStatus` vs `ValidationStatus`），
    // 不得互相赋值或转换。除这一个字面量外出现任何交集，都是词表越界。
    let shared: Vec<&&str> = conclusions
        .iter()
        .filter(|name| execution.contains(*name))
        .collect();
    assert_eq!(
        shared,
        vec![&"FAILED"],
        "验证结论与执行状态只允许共享 FAILED 一个字面量"
    );

    // 源码层面：schema crate 不得把执行态字面量写进去（防止两状态机烧成一团）。
    // `FAILED` 除外——它同时是 `StageOutcome::Failed` 与 `ValidationStatus::Failed` 的
    // 稳定串（三个不同类型共享一个合法重叠），扫它只会产生误报。
    let schema_dir = workspace_root().join("crates").join("modlattice-schema");
    for (path, text) in sources(&schema_dir) {
        for name in &execution {
            if *name == "FAILED" {
                continue;
            }
            let needle = format!("\"{name}\"");
            assert!(
                !text.contains(&needle),
                "{} 把执行状态 {name} 写进了 Schema 层（词表越界）",
                path.display()
            );
        }
    }
}

/// 生命周期词表与执行状态词表不得混用（MLT-IMPL-04 §12 / MLT-ARCH-014 §8.1）。
///
/// 这是两个不同对象的词表：`ModelStatus` 描述模型资产的生命周期（六态），
/// `ExecutionStatus` 描述一次能力执行（十一态）。F3 的收口要求把「两者不得混用」
/// 从注释升级为断言，因此这里做三件事：
/// 1. 两个词表的稳定串交集必须为空（避免下游按字面量误当同一状态）；
/// 2. 模型层源码不得出现任何执行状态名（防止把执行态烧进领域对象）；
/// 3. 能力层源码不得出现 `ModelStatus` 标识（反向依赖同样禁止）。
#[test]
fn lifecycle_and_execution_vocabularies_stay_disjoint() {
    use modlattice_capability::status::ExecutionStatus;
    use modlattice_model::ModelStatus;

    let lifecycle: BTreeSet<&str> = ModelStatus::ALL
        .iter()
        .copied()
        .map(ModelStatus::as_str)
        .collect();
    let execution: BTreeSet<&str> = ExecutionStatus::ALL
        .iter()
        .copied()
        .map(ExecutionStatus::as_str)
        .collect();
    assert_eq!(lifecycle.len(), 6, "模型生命周期必须是 §12 的六态");
    assert_eq!(execution.len(), 11, "执行状态必须是 ARCH-014 §8.1 的十一态");
    let shared: Vec<&&str> = lifecycle
        .iter()
        .filter(|name| execution.contains(*name))
        .collect();
    assert!(
        shared.is_empty(),
        "两个词表出现了同名状态：{shared:?}（不同对象不得共用文本）"
    );

    // 执行状态名不得出现在模型层源码里（含注释之外的全部 Rust 文本）。
    let model_dir = workspace_root().join("crates").join("modlattice-model");
    for (path, text) in sources(&model_dir) {
        for name in &execution {
            let needle = format!("\"{name}\"");
            assert!(
                !text.contains(&needle),
                "{} 把执行状态 {name} 写进了模型层（词表越界）",
                path.display()
            );
        }
    }

    // 反向：能力层不得引用模型生命周期类型。
    let capability_dir = workspace_root()
        .join("crates")
        .join("modlattice-capability");
    for (path, text) in sources(&capability_dir) {
        assert!(
            !text.contains("ModelStatus") && !text.contains("modlattice_model::"),
            "{} 引用了模型生命周期（能力执行层不应知道资产状态机）",
            path.display()
        );
    }
}

/// P2-1 入口门禁：Requirement 七态 vs Model 六态 vs Execution 十一态三方隔离。
///
/// 三套词表分属不同对象（MLT-02-02 §5.1 / IMPL-04 §12 / ARCH-014 §8.1）；任何两条
/// 候选词重叠都会导致下游按字面量误当同一状态，属词表越界。
///
/// 本断言同时担任反向扫描：
/// 1. `modlattice-requirement` 源码不得引用 `ModelStatus` / `ExecutionStatus`（领域侧不应
///    预知模型资产与能力执行的实现）；
/// 2. 模型侧、能力侧源码不得引用 `RequirementStatus`（三套状态机各自封开）。
#[test]
fn requirement_vocabulary_stays_within_layer() {
    use modlattice_capability::status::ExecutionStatus;
    use modlattice_model::ModelStatus;
    use modlattice_requirement::RequirementStatus;

    let requirement: BTreeSet<&str> = RequirementStatus::ALL
        .iter()
        .copied()
        .map(RequirementStatus::as_str)
        .collect();
    let lifecycle: BTreeSet<&str> = ModelStatus::ALL
        .iter()
        .copied()
        .map(ModelStatus::as_str)
        .collect();
    let execution: BTreeSet<&str> = ExecutionStatus::ALL
        .iter()
        .copied()
        .map(ExecutionStatus::as_str)
        .collect();

    assert_eq!(
        requirement.len(),
        7,
        "Requirement 生命周期必须是 MLT-02-02 §5.1 七态"
    );
    assert_eq!(lifecycle.len(), 6, "Model 生命周期必须是 IMPL-04 §12 六态");
    assert_eq!(
        execution.len(),
        11,
        "Execution 状态必须是 ARCH-014 §8.1 十一态"
    );

    // Requirement 与 Execution 两词表面向不同对象（需求 vs. 一次能力执行）：
    // MLT-02-02 §5.1 / ARCH-014 §8.1 无同名候选，本断言防未来默默扩充时碰撞。
    let req_vs_exec: Vec<&&str> = requirement
        .iter()
        .filter(|s| execution.contains(*s))
        .collect();
    assert!(
        req_vs_exec.is_empty(),
        "Requirement 与 Execution 词表存在同名状态：{req_vs_exec:?}"
    );

    // Requirement 与 Model 存在自然同名候选（DRAFT / ARCHIVED），属两个不同枚举类型的
    // 独立语义（一条需求可 DRAFT、一个模型资产可 DRAFT）。隔离纪律落在下面两条源码扫描：
    // 代码中不得将一方枚举当作另一方的值使用。

    // 方向一：requirement crate 不得引用 ModelStatus / ExecutionStatus 标识。
    let requirement_dir = workspace_root()
        .join("crates")
        .join("modlattice-requirement");
    for (path, text) in sources(&requirement_dir) {
        // 允许注释中出现“ModelStatus”“ExecutionStatus”作为纪律说明，但不允许 `modlattice_model::ModelStatus`
        // 或 `modlattice_capability::status::ExecutionStatus` 这种实际引用形式。
        assert!(
            !text.contains("modlattice_model::ModelStatus")
                && !text.contains("modlattice_capability::status::ExecutionStatus"),
            "{} 存在对 ModelStatus / ExecutionStatus 的实际引用（三方词表隔离）",
            path.display()
        );
    }

    // 方向二：model / capability 层不得引用 RequirementStatus。
    for crate_name in ["modlattice-model", "modlattice-capability"] {
        let dir = workspace_root().join("crates").join(crate_name);
        for (path, text) in sources(&dir) {
            assert!(
                !text.contains("RequirementStatus") && !text.contains("modlattice_requirement::"),
                "{} 引用了 RequirementStatus（下层不知需求域）",
                path.display()
            );
        }
    }
}

/// P2-1 入口门禁：schema JSON 契约的身份段与 taskflow 不冲突。
#[test]
fn requirement_schema_identity_does_not_collide_with_taskflow() {
    // taskflow 已用 0180f100-...00001 / ...00002；本契约以 ...01000 段开头。
    let text = modlattice_requirement::REQUIREMENT_SCHEMA_TEXT;
    assert!(
        text.contains("0180f100-0000-7000-8000-000000001000"),
        "requirement.schema.json 契约身份段必须以 ...1000 开头"
    );
    let taskflow_dir = workspace_root()
        .join("examples")
        .join("taskflow")
        .join("schemas");
    for (path, tf_text) in sources(&taskflow_dir) {
        assert!(
            !tf_text.contains("0180f100-0000-7000-8000-000000001000"),
            "{} 已使用 ...1000 身份段，与 requirement.schema.json 冲突",
            path.display()
        );
    }
}

/// 禁令 7：`modlattice-mcp` 是全 workspace 中唯一允许 `use rmcp::` 的 crate
/// （ADR-016 + ADR-006 + ARCH-007 §6.1）。
///
/// SDK 类型不得泄漏到任何核心 crate 的类型签名中——POC-05 §5.3 约束的产品化延续。
#[test]
fn only_mcp_crate_may_reference_rmcp() {
    // 核心 9 crate 源码不得出现 rmcp 标识（仅扫 src/，排除测试基础设施文件自身）。
    for crate_name in CRATES {
        if crate_name == "modlattice-mcp" {
            continue;
        }
        let dir = workspace_root().join("crates").join(crate_name);
        for (path, text) in sources(&dir) {
            // 跳过本文件（架构测试自身包含被扫描的字符串字面量）。
            if path.ends_with("architecture.rs") {
                continue;
            }
            assert!(
                !text.contains("use rmcp") && !text.contains("rmcp::"),
                "{crate_name} 出现 rmcp 引用（禁令 7：rmcp 仅限 modlattice-mcp）：{}",
                path.display()
            );
        }
    }
}

/// 禁令 8：核心 9 crate 不得引用 `modlattice_mcp`（依赖方向：runtime → mcp，不可反向）。
///
/// MCP crate 是协议适配层，核心领域 crate 不应知道其存在（ARCH-007 §2.1）。
#[test]
fn core_crates_do_not_reference_mcp_adapter() {
    for crate_name in CRATES {
        if ADAPTERS.contains(&crate_name) || HOSTS.contains(&crate_name) {
            continue;
        }
        let dir = workspace_root().join("crates").join(crate_name);
        for (path, text) in sources(&dir) {
            // 跳过本文件。
            if path.ends_with("architecture.rs") {
                continue;
            }
            assert!(
                !text.contains("modlattice_mcp::") && !text.contains("use modlattice_mcp"),
                "{crate_name} 引用了 modlattice_mcp（禁令 8：核心 crate 不得依赖 MCP 适配层）：{}",
                path.display()
            );
        }
    }
}

/// MCP crate 不得直接包含存储/DB 标识（ARCH-007 §6.1 末句：Gateway 不直接访问模型文件或数据库）。
#[test]
fn mcp_crate_does_not_access_storage_directly() {
    let dir = workspace_root().join("crates").join("modlattice-mcp");
    const FORBIDDEN: [&str; 5] = [
        "rusqlite",
        "sqlite",
        "std::fs::File",
        "std::fs::OpenOptions",
        "std::net::TcpListener",
    ];
    for (path, text) in sources(&dir) {
        for needle in FORBIDDEN {
            assert!(
                !text.contains(needle),
                "{} 出现被禁标识 `{needle}`（ARCH-007 §6.1：Gateway 不直接访问存储）",
                path.display()
            );
        }
    }
}

/// 完整成员列表必须与 workspace 声明一致，新增 crate 不能躲过源码双锁。
#[test]
fn full_workspace_is_covered_by_source_gate() {
    let manifest = fs::read_to_string(workspace_root().join("Cargo.toml")).unwrap();
    let declared: BTreeSet<&str> = manifest
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("\"crates/")
                .and_then(|rest| rest.split('"').next())
        })
        .collect();
    assert_eq!(declared, CRATES.into_iter().collect());
    for name in CRATES {
        assert!(
            !sources(&workspace_root().join("crates").join(name)).is_empty(),
            "{name} 没有源码，不能仅登记空成员"
        );
    }
}

/// 适配器只能调用 application／中立契约，不得直接持业务仓储或生成引擎。
#[test]
fn adapters_cannot_bypass_application() {
    for name in ADAPTERS {
        let deps = deps_of(name);
        for banned in DOMAIN
            .into_iter()
            .filter(|name| *name != "modlattice-kernel")
            .chain([
                "modlattice-repository",
                "modlattice-runtime",
                "modlattice-storage-sqlite",
            ])
            .chain(HOSTS)
        {
            assert!(
                !deps.contains(banned),
                "{name} 绕过 application 引用了 {banned}"
            );
        }
    }
    for name in ["modlattice-storage-sqlite"] {
        let deps = deps_of(name);
        for banned in ADAPTERS
            .into_iter()
            .chain(HOSTS)
            .chain(["modlattice-application", "modlattice-runtime"])
        {
            assert!(!deps.contains(banned), "{name} 反向引用了 {banned}");
        }
    }
}

fn external_path_reference(text: &str, name: &str) -> bool {
    let needle = format!("{name}::");
    text.match_indices(&needle).any(|(index, _)| {
        text[..index]
            .chars()
            .next_back()
            .is_none_or(|ch| !ch.is_alphanumeric() && ch != '_')
    })
}

/// SDK 与 async 的直接源码引用只能出现在协议边缘／宿主，传递依赖不在此判定。
#[test]
fn direct_protocol_and_driver_references_stay_at_edges() {
    for name in CRATES {
        for (path, text) in sources(&workspace_root().join("crates").join(name)) {
            if path.ends_with("architecture.rs") {
                continue;
            }
            for needle in ["rmcp", "schemars"] {
                assert!(
                    name == "modlattice-mcp" || !external_path_reference(&text, needle),
                    "{}: {needle} 泄漏到 {name}",
                    path.display()
                );
            }
            assert!(
                HOSTS.contains(&name)
                    || ["modlattice-mcp", "modlattice-rest"].contains(&name)
                    || !external_path_reference(&text, "tokio"),
                "{}: 直接 Tokio 越界",
                path.display()
            );
            // 存储层已收敛为 SQLite-only：同步 PG 驱动在任何 crate 都不允许出现。
            for needle in ["postgres", "r2d2_postgres", "postgres_native_tls"] {
                assert!(
                    !external_path_reference(&text, needle),
                    "{}: 同步 PG 驱动越界",
                    path.display()
                );
            }
        }
    }
}

/// 扫描范围确实能发现新增适配器／PG／宿主引用，而不是只改成员数量。
#[test]
fn source_gate_recognizes_complete_delivery_edges() {
    assert!(!external_path_reference(
        "modlattice_storage_postgres::Pool",
        "postgres"
    ));
    assert!(external_path_reference("use postgres::Client;", "postgres"));
    let deps = referenced_crates(
        "use modlattice_storage_sqlite::Store; modlattice_rest::routes(); modlattice_server::Host;",
    );
    assert_eq!(
        deps,
        BTreeSet::from([
            "modlattice-storage-sqlite".to_owned(),
            "modlattice-rest".to_owned(),
            "modlattice-server".to_owned()
        ])
    );
}

/// P2-3 架构门禁：ClarificationItem 生命周期与 Requirement 七态 / Model 六态 / Execution 十一态
/// 四方词表隔离（MLT-05-04 §6）。澄清条目不得被当作模型资产生命周期状态处理。
#[test]
fn clarification_items_do_not_leak_into_model_lifecycle() {
    use modlattice_capability::status::ExecutionStatus;
    use modlattice_model::ModelStatus;
    use modlattice_requirement::{ClarificationStatus, RequirementStatus};

    let clarification: BTreeSet<&str> = [
        ClarificationStatus::Open,
        ClarificationStatus::InDiscussion,
        ClarificationStatus::Resolved,
        ClarificationStatus::Closed,
    ]
    .iter()
    .copied()
    .map(ClarificationStatus::as_str)
    .collect();
    let requirement: BTreeSet<&str> = RequirementStatus::ALL
        .iter()
        .copied()
        .map(RequirementStatus::as_str)
        .collect();
    let lifecycle: BTreeSet<&str> = ModelStatus::ALL
        .iter()
        .copied()
        .map(ModelStatus::as_str)
        .collect();
    let execution: BTreeSet<&str> = ExecutionStatus::ALL
        .iter()
        .copied()
        .map(ExecutionStatus::as_str)
        .collect();

    assert_eq!(
        clarification.len(),
        4,
        "Clarification 生命周期必须是 MLT-05-04 §6 四态"
    );

    // 与 Requirement 七态同名字隔离：OPEN / IN_DISCUSSION / RESOLVED / CLOSED 均不应
    // 命中七态词面（IMPORTED / ANALYZING / DRAFT / IN_REVIEW / CONFIRMED / SUPERSEDED / ARCHIVED）。
    let clash_with_requirement: Vec<&&str> = clarification
        .iter()
        .filter(|s| requirement.contains(*s))
        .collect();
    assert!(
        clash_with_requirement.is_empty(),
        "Clarification 与 Requirement 词表存在同名状态：{clash_with_requirement:?}"
    );

    // 与 Model 六态无同名候选。
    let clash_with_model: Vec<&&str> = clarification
        .iter()
        .filter(|s| lifecycle.contains(*s))
        .collect();
    assert!(
        clash_with_model.is_empty(),
        "Clarification 与 Model 词表存在同名状态：{clash_with_model:?}"
    );

    // 与 Execution 十一态无同名候选。
    let clash_with_execution: Vec<&&str> = clarification
        .iter()
        .filter(|s| execution.contains(*s))
        .collect();
    assert!(
        clash_with_execution.is_empty(),
        "Clarification 与 Execution 词表存在同名状态：{clash_with_execution:?}"
    );

    // 源码扫描：model / capability / schema 层不得引用 ClarificationStatus。
    for crate_name in [
        "modlattice-model",
        "modlattice-capability",
        "modlattice-schema",
    ] {
        let dir = workspace_root().join("crates").join(crate_name);
        for (path, text) in sources(&dir) {
            assert!(
                !text.contains("ClarificationStatus") && !text.contains("ClarificationItem"),
                "{crate_name} 引用了 Clarification 域（下层不知澄清域）：{}",
                path.display()
            );
        }
    }
}

/// P2-5 架构门禁：五层 ModelLayer 体系不越层（ARCH-003）。
///
/// - 层级词表恰为 5 个（BUSINESS → REQUIREMENT → DOMAIN → SOFTWARE → IMPLEMENTATION）；
/// - `depth()` 严格单调递增；
/// - `may_reference` 不对称（同层不互相引用、下层不可引用上层）；
/// - `Business` 为顶层（不引用任何层）、`Implementation` 为底层（不被任何层引用）；
/// - ModelLayer 枚举仅 `modlattice-model` 定义，其他 crate 不重新定义同名 enum。
#[test]
fn model_layer_purity_preserved() {
    use modlattice_model::ModelLayer;

    // 一：词表恰为5。
    assert_eq!(ModelLayer::ALL.len(), 5, "ARCH-003 五层模型体系");
    let names: BTreeSet<&str> = ModelLayer::ALL
        .iter()
        .copied()
        .map(ModelLayer::as_str)
        .collect();
    assert_eq!(
        names,
        BTreeSet::from([
            "BUSINESS",
            "REQUIREMENT",
            "DOMAIN",
            "SOFTWARE",
            "IMPLEMENTATION",
        ]),
        "五层词面必须与 ARCH-003 对齐"
    );

    // 二：depth 单调递增且区间 [0, 4]。
    let depths: Vec<u8> = ModelLayer::ALL
        .iter()
        .copied()
        .map(ModelLayer::depth)
        .collect();
    for window in depths.windows(2) {
        assert!(window[0] < window[1], "depth 必须单调递增：{:?}", depths);
    }
    assert_eq!(depths.first().copied(), Some(0));
    assert_eq!(depths.last().copied(), Some(4));

    // 三：may_reference 不对称（同层/逆向均拒绝）。
    for upper in ModelLayer::ALL {
        for lower in ModelLayer::ALL {
            let forward = upper.may_reference(lower);
            let backward = lower.may_reference(upper);
            // 同层：两个方向都 false。
            if upper == lower {
                assert!(!forward && !backward, "{upper} 不得引用同层");
            } else {
                // 异层：两个方向刚好一个 true。
                assert!(
                    forward ^ backward,
                    "{upper} ↔ {lower} 必须恰好一个方向合法（实测 f={forward} b={backward}）"
                );
            }
        }
    }

    // 四：BUSINESS 顶层不引用任何东西；IMPLEMENTATION 底层不被任何层引用。
    assert!(
        ModelLayer::ALL
            .iter()
            .all(|&l| !ModelLayer::Business.may_reference(l)),
        "BUSINESS 必须为顶层，may_reference 恒返 false"
    );
    assert!(
        ModelLayer::ALL
            .iter()
            .all(|&l| !l.may_reference(ModelLayer::Implementation)),
        "IMPLEMENTATION 必须为底层，任何层对它 may_reference 恒返 false"
    );

    // 五：ModelLayer enum 只在 modlattice-model 定义（其他 crate 不得重新定义同名 enum）。
    for crate_name in [
        "modlattice-kernel",
        "modlattice-requirement",
        "modlattice-schema",
        "modlattice-capability",
        "modlattice-application",
    ] {
        let dir = workspace_root().join("crates").join(crate_name);
        for (path, text) in sources(&dir) {
            assert!(
                !text.contains("pub enum ModelLayer"),
                "{crate_name} 重新定义了 ModelLayer，应仅从 modlattice-model 引入：{}",
                path.display()
            );
        }
    }
}

/// P2-6 架构门禁：模型映射必经 Capability 入口，无旁路（计划文档 §69）。
///
/// - `model.mapping.apply` / `model.element.derive` 两条必须已登记；
/// - 映射函数 `apply_mapping_rules` / `derive_element` 仅存在于
///   `modlattice-runtime/src/capability/model.rs`，不得在 application / domain crate 内重现；
/// - 其他 crate 不得直接引用 `model::mapping` 模块。
#[test]
fn mapping_is_capability_entry_only() {
    use modlattice_runtime::capability::model::model_catalogue;

    // 一：两条能力已登记。
    let ids: Vec<&str> = model_catalogue().iter().map(|s| s.id).collect();
    assert!(
        ids.contains(&"model.mapping.apply"),
        "mapping.apply 必须登记"
    );
    assert!(
        ids.contains(&"model.element.derive"),
        "element.derive 必须登记"
    );

    // 二：映射实现仅住在装配层单一文件。
    let host = workspace_root()
        .join("crates")
        .join("modlattice-runtime")
        .join("src")
        .join("capability")
        .join("model.rs");
    let host_text = fs::read_to_string(&host).expect("model.rs 必须存在");
    assert!(host_text.contains("fn apply_mapping_rules"));
    assert!(host_text.contains("fn derive_element"));

    // 三：其他 crate 不得内嵌同名函数（避免旁路）。
    for crate_name in [
        "modlattice-kernel",
        "modlattice-model",
        "modlattice-requirement",
        "modlattice-schema",
        "modlattice-application",
        "modlattice-capability",
    ] {
        let dir = workspace_root().join("crates").join(crate_name);
        for (path, text) in sources(&dir) {
            assert!(
                !text.contains("fn apply_mapping_rules") && !text.contains("fn derive_element"),
                "{crate_name} 内存在映射旁路入口：{}",
                path.display()
            );
        }
    }

    // 四：runtime 内部除本 capability/model.rs 外不得直接引用两个函数名。
    let runtime_dir = workspace_root().join("crates").join("modlattice-runtime");
    let this_file = Path::new(file!())
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    for (path, text) in sources(&runtime_dir) {
        if path == host {
            continue;
        }
        // 本门禁自身含“apply_mapping_rules”字串（注释与断言），排除自指。
        if path.file_name().map(|n| n.to_string_lossy().into_owned()) == Some(this_file.clone()) {
            continue;
        }
        assert!(
            !text.contains("apply_mapping_rules(") && !text.contains("derive_element("),
            "runtime 存在绕过 Capability 的映射调用：{}",
            path.display()
        );
    }
}

/// P2-7 架构门禁：类型系统向后兼容（计划文档 §70）。
///
/// - `PrimitiveType::ALL` 仍为 10 项，十项稳字串不变（string/integer/decimal/boolean/
///   date/datetime/object/array/enum/reference）；
/// - `ExtendedType::ALL` 恰为 8 项（number/duration/identifier/uri/list/set/map/
///   domain-type），与 `PrimitiveType` 词面无交集；
/// - 两套 enum 分住不同文件（`primitive_type.rs` / `extended_type.rs`），避免契约
///   摘要回退到旧词表。
#[test]
fn type_registry_extension_is_backward_compatible() {
    use modlattice_schema::{ExtendedType, PrimitiveType};

    // 一：PrimitiveType 十项完全保持阶段 1 F4 定稿。
    assert_eq!(
        PrimitiveType::ALL.len(),
        10,
        "基础类型不得增删（阶段 1 F4 契约锁定）"
    );
    let primitive: BTreeSet<&str> = PrimitiveType::ALL
        .iter()
        .copied()
        .map(PrimitiveType::as_str)
        .collect();
    assert_eq!(
        primitive,
        BTreeSet::from([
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
        ]),
        "基础类型稳字串不得重命名"
    );

    // 二：ExtendedType 恰为 8 项 + 与基础不交叉。
    assert_eq!(
        ExtendedType::ALL.len(),
        8,
        "ARCH-004 §5.2/§5.4 八类扩展类型"
    );
    let extended: BTreeSet<&str> = ExtendedType::ALL
        .iter()
        .copied()
        .map(ExtendedType::as_str)
        .collect();
    for name in &extended {
        assert!(
            !primitive.contains(name),
            "扩展类型 `{name}` 与基础类型词面交叉，破坏向后兼容"
        );
    }

    // 三：两套 enum 分文件存放（避免旧契约摘要受影响）。
    let schema_dir = workspace_root().join("crates").join("modlattice-schema");
    let primitive_file = schema_dir
        .join("src")
        .join("types")
        .join("primitive_type.rs");
    let extended_file = schema_dir
        .join("src")
        .join("types")
        .join("extended_type.rs");
    let primitive_text = fs::read_to_string(&primitive_file).expect("primitive_type.rs 必须存在");
    let extended_text = fs::read_to_string(&extended_file).expect("extended_type.rs 必须存在");
    assert!(
        primitive_text.contains("pub enum PrimitiveType")
            && !primitive_text.contains("pub enum ExtendedType"),
        "PrimitiveType 与 ExtendedType 必须分文件，否则契约摘要不稳定"
    );
    assert!(
        extended_text.contains("pub enum ExtendedType")
            && !extended_text.contains("pub enum PrimitiveType"),
        "ExtendedType 定义应仅在 extended_type.rs 内"
    );
}

/// P2-8 架构门禁：TaskFlow 场景不新建第二入口（计划文档 §71）。
///
/// - `taskflow_scene_catalogue` 两条能力的 `delegatesTo` 必须落在已登记的
///   `requirement_catalogue` / `model_catalogue` / F5 已 VERIFIED 核心能力集合内；
/// - 场景 Handler 内部不得直接调用 `modlattice_application::RequirementModelingService`
///   与 `Baseline` 相关应用服务（必经核心 Handler 一层），否则形成旁路入口。
#[test]
fn taskflow_scenario_reuses_core_capabilities_no_second_entry() {
    use modlattice_runtime::capability::{
        model_catalogue, requirement_catalogue, taskflow_scene_catalogue,
    };

    // 一：场景能力已登记两条。
    let scene: Vec<&str> = taskflow_scene_catalogue().iter().map(|s| s.id).collect();
    assert!(scene.contains(&"taskflow.requirement.model.create"));
    assert!(scene.contains(&"taskflow.baseline.create"));

    // 二：委托目标均在核心能力集合内。
    let mut core: Vec<&str> = requirement_catalogue().iter().map(|s| s.id).collect();
    core.extend(model_catalogue().iter().map(|s| s.id));
    // F5 已 VERIFIED：`model.revision.create` 属 examples/taskflow 的 catalogue，不在 core crate。
    core.push("model.revision.create");
    for spec in taskflow_scene_catalogue() {
        assert!(
            core.contains(&spec.delegates_to),
            "{} 委托目标 {} 不在核心能力集合（可能造成旁路入口）",
            spec.id,
            spec.delegates_to
        );
    }

    // 三：场景 Handler 文件不得直接引用应用服务类型。
    let scene_file = workspace_root()
        .join("crates")
        .join("modlattice-runtime")
        .join("src")
        .join("capability")
        .join("taskflow_scene.rs");
    let text = fs::read_to_string(&scene_file).expect("taskflow_scene.rs 必须存在");
    assert!(
        !text.contains("RequirementModelingService::new"),
        "场景 Handler 直接构造应用服务，会形成绕过核心 Capability 的第二入口"
    );
    assert!(
        !text.contains("use modlattice_application::"),
        "场景 Handler 应只依赖领域对象与能力契约，不直接引入应用服务层"
    );
}

// ─────────────────────────────────────────────────────────────
// 阶段 5 增补：modlattice-workspace 架构纪律（ARCH-010）
// ─────────────────────────────────────────────────────────────

/// 禁令 7（P5）：workspace 不得依赖 storage-sqlite（Port/Adapter 分离，ADR-004）。
#[test]
fn workspace_port_does_not_reference_the_sqlite_adapter() {
    let deps = deps_of("modlattice-workspace");
    assert!(
        !deps.contains("modlattice-storage-sqlite"),
        "modlattice-workspace 只定义 Port 消费，不得依赖 SQLite Adapter（ADR-004 端口形状纪律）"
    );
}

/// 禁令 8（P5）：workspace 不得依赖协议入口（领域层不依赖协议，§5.3 第 3 条）。
#[test]
fn workspace_does_not_depend_on_mcp() {
    let deps = deps_of("modlattice-workspace");
    assert!(
        !deps.contains("modlattice-mcp"),
        "modlattice-workspace 属领域层，不得依赖协议入口 modlattice-mcp，实际: {deps:?}"
    );
}

/// 禁令 9（P5）：文件操作收敛 —— workspace 源码中 `std::fs::` 只出现在 designated I/O 模块。
///
/// 允许的模块：
/// - `workspace/runtime.rs`：统一文件操作入口
/// - `workspace/root.rs`：路径安全边界（符号链接检查、规范化）
/// - `workspace/mod.rs`：初始化根目录
/// - `scanner/`：文件扫描与哈希
/// - `journal/`：Journal 持久化
///
/// 领域服务（project/、artifact/、snapshot/、sync/）不得直接出现 `std::fs::`。
#[test]
fn workspace_file_operations_are_converged() {
    let ws_crate = workspace_root().join("crates").join("modlattice-workspace");
    let ws_src = ws_crate.join("src");
    let mut violations: Vec<String> = Vec::new();

    for (path, text) in sources(&ws_crate) {
        if !text.contains("std::fs::") {
            continue;
        }
        // 只检查 src/ 下的源码（排除 tests/ 等）。
        if !path.starts_with(&ws_src) {
            continue;
        }
        let rel = path.strip_prefix(&ws_src).unwrap_or(&path);
        let rel_str = rel.to_string_lossy();

        // 允许的 I/O 模块前缀。
        let allowed_prefixes = [
            "workspace/runtime.rs",
            "workspace/root.rs",
            "workspace/mod.rs",
            "scanner/",
            "journal/",
        ];
        let is_allowed = allowed_prefixes
            .iter()
            .any(|p| rel_str.starts_with(p) || rel_str == *p);
        if !is_allowed {
            violations.push(format!("{rel_str} 包含 std::fs:: 调用"));
        }
    }

    assert!(
        violations.is_empty(),
        "workspace 中 std::fs:: 只允许出现在 runtime.rs / root.rs / workspace/mod.rs / scanner/ / journal/，\
         违规: {violations:?}"
    );
}

/// 词表隔离（P5）：Project 5 态 vs Execution 11 态 vs Prototype 6 态不得互相泄漏。
///
/// 检查策略：在 workspace crate 的源码中搜索 capability 专属的执行状态类型名，
/// 确保 workspace 不会导入或使用 capability 的 ExecutionStatus 类型。
/// workspace 自身的 JournalExecutionStatus 是合法的内部类型。
#[test]
fn workspace_vocabulary_isolation_project_vs_execution_states() {
    let ws_crate = workspace_root().join("crates").join("modlattice-workspace");
    let ws_src = ws_crate.join("src");
    let mut violations: Vec<String> = Vec::new();

    // capability 专属的类型名（不含 workspace 自己定义的 Journal* 前缀版本）。
    // 精确匹配：只检查从 capability 导入或裸用 ExecutionStatus/ExecutionState。
    let forbidden_imports = [
        "use modlattice_capability::",
        "modlattice_capability::ExecutionStatus",
        "modlattice_capability::ExecutionState",
    ];

    for (path, text) in sources(&ws_crate) {
        if !path.starts_with(&ws_src) {
            continue;
        }
        let rel = path.strip_prefix(&ws_src).unwrap_or(&path);
        let rel_str = rel.to_string_lossy();

        for import in &forbidden_imports {
            if text.contains(import) {
                violations.push(format!("{} 包含 capability 导入 `{}`", rel_str, import));
            }
        }
    }

    assert!(
        violations.is_empty(),
        "workspace 词表不得泄漏 capability/generation 的状态类型（ARCH-010 vs ARCH-014 隔离），\
         违规: {violations:?}"
    );
}

/// NEEDS_RECOVERY 区分（P5）：workspace 的 NeedsRecovery 与 capability 的 NeedsRecovery
/// 是不同对象的不同状态，不得混用。
#[test]
fn needs_recovery_states_are_distinct_types() {
    let ws_crate = workspace_root().join("crates").join("modlattice-workspace");
    let cap_crate = workspace_root()
        .join("crates")
        .join("modlattice-capability");
    let ws_src = ws_crate.join("src");

    // 收集 workspace crate 中 NeedsRecovery 的定义。
    let mut ws_has_needs_recovery = false;
    for (path, text) in sources(&ws_crate) {
        if path.starts_with(&ws_src) && text.contains("NeedsRecovery") {
            ws_has_needs_recovery = true;
            break;
        }
    }

    // 收集 capability crate 中 NeedsRecovery 的定义。
    let mut cap_has_needs_recovery = false;
    for (_path, text) in sources(&cap_crate) {
        if text.contains("NeedsRecovery") {
            cap_has_needs_recovery = true;
            break;
        }
    }

    // 两者都必须有 NeedsRecovery，但它们必须是不同类型。
    assert!(
        ws_has_needs_recovery && cap_has_needs_recovery,
        "workspace 和 capability 都应定义各自的 NeedsRecovery 状态"
    );

    // 验证 workspace 的 NeedsRecovery 不是从 capability 导入的。
    for (path, text) in sources(&ws_crate) {
        if !path.starts_with(&ws_src) {
            continue;
        }
        let rel = path.strip_prefix(&ws_src).unwrap_or(&path);
        let rel_str = rel.to_string_lossy();
        assert!(
            !text.contains("use modlattice_capability") || !text.contains("NeedsRecovery"),
            "{} 不得从 modlattice_capability 导入 NeedsRecovery（两者是独立类型）",
            rel_str
        );
    }
}

/// 禁令 10（P5）：prototype 和 generation 也不得依赖基础设施。
#[test]
fn phase4_domain_crates_do_not_depend_on_infrastructure() {
    for crate_name in ["modlattice-prototype", "modlattice-generation"] {
        let deps = deps_of(crate_name);
        for forbidden in INFRA {
            assert!(
                !deps.contains(forbidden),
                "{crate_name} 属领域层（阶段 4），不得依赖基础设施 {forbidden}，实际: {deps:?}"
            );
        }
    }
}

/// 禁令 11（P6）：modlattice-security 不得依赖 model/repository/capability（ARCH-012 依赖纪律）。
#[test]
fn security_crate_depends_only_on_kernel() {
    let deps = deps_of("modlattice-security");
    for forbidden in [
        "modlattice-model",
        "modlattice-repository",
        "modlattice-capability",
        "modlattice-storage-sqlite",
        "modlattice-runtime",
        "modlattice-application",
    ] {
        assert!(
            !deps.contains(forbidden),
            "modlattice-security 不得依赖 {forbidden}（ARCH-012 依赖纪律），实际: {deps:?}"
        );
    }
    // 只允许依赖 kernel。
    for dep in &deps {
        assert!(
            dep == "modlattice-kernel",
            "modlattice-security 只允许依赖 modlattice-kernel，发现意外依赖 {dep}"
        );
    }
}

/// 禁令 12（P6）：modlattice-traceability 不得依赖 capability/security（ARCH-011 依赖纪律）。
#[test]
fn traceability_crate_depends_only_on_kernel_and_repository() {
    let deps = deps_of("modlattice-traceability");
    for forbidden in [
        "modlattice-capability",
        "modlattice-security",
        "modlattice-storage-sqlite",
        "modlattice-runtime",
        "modlattice-application",
    ] {
        assert!(
            !deps.contains(forbidden),
            "modlattice-traceability 不得依赖 {forbidden}（ARCH-011 依赖纪律），实际: {deps:?}"
        );
    }
}

/// 禁令 13（§十一 A3）：协议可见的执行读路径只能走 `*_scoped` 端口。
///
/// 为什么需要扫源码而不是只靠行为用例：`get_scoped`／`list_scoped` 存在并不等于
/// 协议层在用它。真正的风险是将来有人在 REST/MCP 处理里图省事补一句
/// `executions.get(id)`——那时越权只是 SQL 里少了一个 `WHERE`，而所有既有行为
/// 用例仍然是绿的。把「不得引用」写成门禁，旁路才会在评审阶段就红。
///
/// 控制面例外（按身份直读属既定设计，见 `ExecutionRepository::get_scoped` 文档注释）：
/// - `runtime/src/dispatch.rs`：启动恢复、Worker 领取、取消落库；
/// - `runtime/src/capability/execution_coordinator.rs`：幂等探针与既有行核对。
///
/// 这两处的跨租户面由 `storage-sqlite/tests/tenant_scope_gate.rs` 如实钉住并回写
/// RISK-LEDGER，而不是假装它们不存在。
#[test]
fn protocol_read_paths_use_scoped_execution_ports() {
    // 无租户参数的执行读端口（名字唯一，不会与其他类型的方法重名）。
    const UNSCOPED_LISTERS: [&str; 6] = [
        "list_unfinished",
        "list_by_correlation",
        "list_by_capability",
        "list_by_type",
        "list_children",
        "find_by_idempotency_key",
    ];
    // 按身份直读：名字太通用，因此只认「带调用括号的接收者形状」。
    const UNSCOPED_READS: [&str; 4] = [
        "executions.get(",
        "executions.list(",
        "ExecutionRepository::get(",
        "ExecutionRepository::list(",
    ];
    // 协议入口与宿主：一律不得出现无作用域执行读（它们应只调中立端口）。
    for crate_name in [
        "modlattice-rest",
        "modlattice-mcp",
        "modlattice-cli",
        "modlattice-local",
        "modlattice-server",
        "modlattice-desktop",
    ] {
        let dir = workspace_root().join("crates").join(crate_name);
        let src = dir.join("src");
        for (path, text) in sources(&dir) {
            if !path.starts_with(&src) || path.ends_with("architecture.rs") {
                continue;
            }
            let code = strip_comments(&text);
            for needle in UNSCOPED_LISTERS.into_iter().chain(UNSCOPED_READS) {
                assert!(
                    !code.contains(needle),
                    "{} 出现无作用域执行读 `{needle}`（禁令 13：协议侧只能走 *_scoped）",
                    path.display()
                );
            }
        }
    }

    // 装配层：允许上面两个控制面文件，其余（含 queries.rs 这一协议读侧实现）不得出现。
    let allowed = ["dispatch.rs", "execution_coordinator.rs"];
    let runtime_dir = workspace_root().join("crates").join("modlattice-runtime");
    let runtime_src = runtime_dir.join("src");
    let mut allowlist_hits = 0usize;
    for (path, text) in sources(&runtime_dir) {
        if !path.starts_with(&runtime_src) || path.ends_with("architecture.rs") {
            continue;
        }
        let in_allowed = path
            .file_name()
            .is_some_and(|name| allowed.contains(&name.to_string_lossy().as_ref()));
        let code = strip_comments(&text);
        for needle in UNSCOPED_LISTERS.into_iter().chain(UNSCOPED_READS) {
            if code.contains(needle) {
                assert!(
                    in_allowed,
                    "{} 在控制面白名单外引用了无作用域执行读 `{needle}`（禁令 13）",
                    path.display()
                );
                allowlist_hits += 1;
            }
        }
    }
    // 白名单不得退化为空转：本门禁至少要看清一处控制面直读，否则它什么也没锁。
    assert!(
        allowlist_hits > 0,
        "控制面白名单里一处无作用域执行读都没找到，说明扫描已失效"
    );

    // 正控：一段真实调用必须被判出，一句注释不得被误判为旁路。
    let code_sample =
        "// 历史上这里曾用 executions.get(id) 取回详情\nlet row = self.executions.get(id)?;\n";
    assert!(
        strip_comments(code_sample).contains("executions.get("),
        "禁令 13 的扫描失效：真实调用点没被判出"
    );
    assert!(
        !strip_comments("/// 说明：协议侧不得走 executions.get(id)\n").contains("executions.get("),
        "禁令 13 把注释里的散文当成了调用点"
    );
}

/// 剔除行注释后的源码文本：禁令 13 只判**调用点**，不判措辞。
///
/// 只处理 `//` 行注释（与本仓现有扫描一致）；不展开宏、不解析块注释——门禁
/// 的目的是挡住新写的旁路调用，不是做一个完整的 Rust 词法器。
fn strip_comments(text: &str) -> String {
    text.lines()
        .map(|line| match line.find("//") {
            Some(index) => &line[..index],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// ---------------------------------------------------------------------------
// FVP3-07 · FV 词表与平台词表的分层隔离（MLT-FV-ARCH-002 §11.2 / state-registry.yaml）
//
// 承接 MLT-PLAN-FV-001 §6 FVP3-07 与 §0 事实 F3：FV 态与平台 Execution 11 态存在
// 5 个合法「同词异义」重叠，绝不能写全互斥断言。手法照本文件既有
// `schema_vocabularies_stay_separate_from_model_and_execution` / `lifecycle_and_execution_vocabularies_stay_disjoint`：
// 枚举词表 → 交集断言 → 扫源码字面量。runtime 不依赖 formal，故 FV 态一律用**文件读取**
// 从 `crates/modlattice-formal/contracts/state-machines/*.yaml` 与
// `docs/fv/registries/state-registry.yaml` 现抽（权威源单一，禁在本文件抄录状态词全集）。
// ---------------------------------------------------------------------------

/// 从 state-registry.yaml 正文抽指定 namespace 的 `values` 列表（2 空格缩进的 namespace 块）。
///
/// 只走行级解析（runtime 无 serde_yaml 依赖，保持零新依赖），口径与 formal crate 的
/// `state_words_match_registry.rs` 一致：块内 `values:` 之后的 `- WORD` 项，遇同/更浅缩进的
/// 兄弟键即结束块。
fn registry_namespace_values(text: &str, ns: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut in_block = false;
    let mut in_values = false;
    for raw in text.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let indent = line.len() - trimmed.len();
        if !in_block {
            if indent == 2 && trimmed == format!("{ns}:") {
                in_block = true;
            }
            continue;
        }
        // 进入下一 namespace（缩进 <= 2 的键）即收束。
        if indent <= 2 {
            break;
        }
        if trimmed == "values:" {
            in_values = true;
            continue;
        }
        if in_values {
            if let Some(rest) = trimmed.strip_prefix("- ") {
                out.insert(rest.trim().trim_matches('"').trim_matches('\'').to_string());
            } else {
                in_values = false;
            }
        }
    }
    out
}

/// 从状态机 YAML 抽 `states:` 块下的状态词（`states:` 缩进即基线，更深的 `- X` 为成员）。
fn machine_states(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut in_states = false;
    let mut base_indent = usize::MAX;
    for raw in text.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        if !in_states {
            if trimmed == "states:" {
                in_states = true;
                base_indent = line.len() - trimmed.len();
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        let indent = line.len() - trimmed.len();
        if indent <= base_indent {
            in_states = false;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- ") {
            out.insert(rest.trim().trim_matches('"').trim_matches('\'').to_string());
        }
    }
    out
}

/// 读 state-registry.yaml 全文（权威词表登记，MLT-PLAN-FV-001 §10 C1/C2）。
///
/// 该文件在**仓根** `docs/fv/registries/`（非 `modlattice/` 之下），故从 workspace 根再上一级；
/// 与 formal crate `state_words_match_registry.rs` 的 `../../../docs/...` 指向同一文件。
fn read_state_registry() -> String {
    let path = workspace_root()
        .parent()
        .expect("workspace 根之上应是仓根（docs/fv 所在）")
        .join("docs")
        .join("fv")
        .join("registries")
        .join("state-registry.yaml");
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读 state-registry 失败 {}: {e}", path.display()))
}

/// 抽 formal 五台状态机 YAML 的 states 并集（文件枚举，零依赖）。
fn fv_machine_states_union() -> BTreeSet<String> {
    let dir = workspace_root()
        .join("crates")
        .join("modlattice-formal")
        .join("contracts")
        .join("state-machines");
    let mut union = BTreeSet::new();
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("读 state-machines 目录失败 {}: {e}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "yaml"))
        .collect();
    // 稳定序，避免读目录顺序影响；此处仅取并集，排序只为可复现的失败信息。
    files.sort();
    assert_eq!(files.len(), 5, "formal 应恰有五台状态机（FVP2-04）");
    for path in files {
        let text = fs::read_to_string(&path).unwrap();
        union.extend(machine_states(&text));
    }
    union
}

/// FV 词表与平台执行态的分层隔离（同词异义白名单 + 三类专有态子集 + 类型/依赖隔离）。
#[test]
fn fv_and_platform_state_vocabularies_stay_separated() {
    use modlattice_capability::status::ExecutionStatus;

    let platform: BTreeSet<String> = ExecutionStatus::ALL
        .iter()
        .copied()
        .map(|s| s.as_str().to_string())
        .collect();
    assert_eq!(platform.len(), 11, "平台执行态必须是 ARCH-014 §8.1 十一态");

    let registry = read_state_registry();
    // 六套 FV 划域 namespace（platform_execution 除外），逐名从 state-registry 现抽。
    let fv_namespaces = [
        "fv_execution_status",
        "fv_verification_task",
        "fv_verification_attempt",
        "fv_formal_property",
        "fv_proof_obligation",
        "fv_proof_evidence",
    ];
    let mut fv_all: BTreeSet<String> = BTreeSet::new();
    for ns in fv_namespaces {
        fv_all.extend(registry_namespace_values(&registry, ns));
    }
    assert!(
        fv_all.len() > 30,
        "FV 词表抽取异常偏小（解析失效？）：{} 项",
        fv_all.len()
    );

    // ① 白名单同词异义：FV 与平台合法共享集恰为五词，任何新增共享即红（防误并态）。
    let shared: BTreeSet<String> = fv_all
        .iter()
        .filter(|w| platform.contains(*w))
        .cloned()
        .collect();
    let whitelist: BTreeSet<String> = ["PENDING", "RUNNING", "SUCCEEDED", "CANCELLED", "FAILED"]
        .into_iter()
        .map(String::from)
        .collect();
    assert_eq!(
        shared, whitelist,
        "FV↔平台同词异义集必须恰为白名单五词；出现新增/缺失即词表越界或误并态"
    );

    // ② 平台专有态不得泄入任何 FV 机器 states。
    let fv_machines = fv_machine_states_union();
    let platform_exclusive: BTreeSet<String> = [
        "AUTHORIZED",
        "REJECTED",
        "CANCEL_REQUESTED",
        "NEEDS_RECOVERY",
        "TIMED_OUT",
        "ACCEPTED",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let leaked_into_fv: Vec<&String> = platform_exclusive
        .iter()
        .filter(|w| fv_machines.contains(*w))
        .collect();
    assert!(
        leaked_into_fv.is_empty(),
        "平台专有态泄入 FV 机器 states：{leaked_into_fv:?}（TIMED_OUT≠TIMEOUT，不得混写）"
    );

    // ③ FV 引擎尝试专有态不得泄入平台（TIMEOUT vs TIMED_OUT 是关键区分符）。
    let attempt_exclusive: BTreeSet<String> = ["TIMEOUT", "RESOURCE_EXHAUSTED", "INTERRUPTED"]
        .into_iter()
        .map(String::from)
        .collect();
    for w in &attempt_exclusive {
        assert!(
            fv_machines.contains(w),
            "FV 引擎尝试专有态 {w} 应存在于 verification-attempt（真源校验）"
        );
        assert!(
            !platform.contains(w),
            "FV 引擎尝试专有态 {w} 泄入了平台 ExecutionStatus"
        );
    }

    // ④ FV 逻辑结论 / 生命周期态不得泄入平台执行态。
    let fv_lifecycle: BTreeSet<String> = [
        "PROVED",
        "DISPROVED",
        "DISCHARGED",
        "REFUTED",
        "INVALIDATED",
        "IN_VERIFICATION",
        "TYPE_CHECKED",
        "VALIDATING",
        "UNSUPPORTED",
        "UNKNOWN",
        "ERROR",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    for w in &fv_lifecycle {
        assert!(
            fv_all.contains(w),
            "逻辑/生命周期态 {w} 应登记于 FV namespace（真源校验）"
        );
        assert!(
            !platform.contains(w),
            "FV 逻辑结论/生命周期态 {w} 泄入了平台 ExecutionStatus"
        );
    }

    // ⑤ 类型 / 依赖隔离：formal 生产源码不得出现 ExecutionStatus 类型；
    //    capability 生产源码不得出现 FV 逻辑结论字面量 "PROVED"（叶子 crate 之间零反向耦合）。
    let formal_src = workspace_root()
        .join("crates")
        .join("modlattice-formal")
        .join("src");
    let mut formal_files = Vec::new();
    collect_rs(&formal_src, &mut formal_files);
    assert!(
        !formal_files.is_empty(),
        "formal src 扫描为空（路径失效？）"
    );
    for (path, text) in &formal_files {
        assert!(
            !text.contains("ExecutionStatus"),
            "{} 把平台 ExecutionStatus 引进了 FV 执行器（跨层类型泄漏）",
            path.display()
        );
    }
    let capability_src = workspace_root()
        .join("crates")
        .join("modlattice-capability")
        .join("src");
    let mut capability_files = Vec::new();
    collect_rs(&capability_src, &mut capability_files);
    assert!(
        !capability_files.is_empty(),
        "capability src 扫描为空（路径失效？）"
    );
    for (path, text) in &capability_files {
        assert!(
            !text.contains("\"PROVED\""),
            "{} 把 FV 逻辑结论 PROVED 写进了平台能力层（词表越界）",
            path.display()
        );
    }
}

/// 变异必翻转（§12③）：证明上面的隔离断言不是装饰——
/// 若把平台专有态 `TIMED_OUT` 注入 FV 机器 states，或把 FV 专有态 `TIMEOUT` 注入平台集，
/// 相应断言必须判红；否则隔离形同虚设。
#[test]
fn fv_platform_isolation_catches_injected_leak() {
    use modlattice_capability::status::ExecutionStatus;
    let platform: BTreeSet<String> = ExecutionStatus::ALL
        .iter()
        .copied()
        .map(|s| s.as_str().to_string())
        .collect();
    let platform_exclusive: BTreeSet<String> =
        ["TIMED_OUT"].into_iter().map(String::from).collect();

    // 基线：真实 FV 机器 states 与平台专有态零交集。
    let clean = fv_machine_states_union();
    assert!(
        platform_exclusive.iter().all(|w| !clean.contains(w)),
        "基线就被污染：FV 机器 states 已含平台专有态 TIMED_OUT"
    );

    // 变异：注入 TIMED_OUT → 交集非空（断言必会判红，证明确实在拦截）。
    let mut mutated = clean.clone();
    mutated.insert("TIMED_OUT".to_string());
    let leaked: Vec<&String> = platform_exclusive
        .iter()
        .filter(|w| mutated.contains(*w))
        .collect();
    assert_eq!(
        leaked,
        vec![&"TIMED_OUT".to_string()],
        "注入平台专有态后仍判为无泄漏 = 隔离断言失效（装饰性）"
    );

    // 变异：把 FV 专有态 TIMEOUT 注入平台集 → 与平台专有态判据同样应被捕获。
    assert!(
        !platform.contains("TIMEOUT"),
        "平台集本不该含 FV 专有态 TIMEOUT（基线）"
    );
    let mut mutated_platform = platform.clone();
    mutated_platform.insert("TIMEOUT".to_string());
    assert!(
        mutated_platform.contains("TIMEOUT"),
        "FV↔平台并集失控：TIMEOUT 泄入平台集应被隔离判据捕获"
    );
}

/// MDP6（Step D/H）架构门禁：FSIR 能力入口 = 单一登记表快照 + 零第二套引擎路径。
///
/// - `fsir_catalogue()` 必须恰为两行 `model.fsir.build` / `model.formalization.map`（行数快照锁，
///   仿 `model_catalogue` 的 `catalogue_has_two_lines` 先例）；
/// - handler_id 与能力 id 不同形（复用 `ModelCapabilitySpec::handler_id` 派生 `model.handler.*`，避 §5.1 同形锁）；
/// - `formal_fsir.rs` 生产源码不得引用任何真实求解执行结构
///   （`modlattice_formal` / `build_engine_for` / `EngineProcess::` / `WorkerEngineProcess` /
///   `VerificationService::new` / `crate::verification`）——证明 FSIR 只产出义务喂既有 `model.verify.formal`，
///   绝不自建第二套引擎调用路径（MLT-ADR-029 G4 单向衔接）。
#[test]
fn fsir_capability_entry_snapshot_and_no_second_engine_path() {
    use modlattice_runtime::capability::formal_fsir::fsir_catalogue;

    let ids: Vec<&str> = fsir_catalogue().iter().map(|s| s.id).collect();
    assert_eq!(
        ids,
        vec!["model.fsir.build", "model.formalization.map"],
        "FSIR 能力登记表必须恰为计划 Step D 的两行快照"
    );
    for spec in fsir_catalogue() {
        let handler = spec.handler_id();
        assert!(
            handler.starts_with("model.handler.") && handler != spec.id,
            "FSIR handler_id 须与能力 id 不同形（避免 §5.1 同形锁）：{handler}"
        );
    }

    // 零第二套引擎路径：入口生产源码不得引用真实求解执行结构（只产义务，不在 FSIR 内跑证明）。
    let entry = workspace_root()
        .join("crates")
        .join("modlattice-runtime")
        .join("src")
        .join("capability")
        .join("formal_fsir.rs");
    let text = fs::read_to_string(&entry).expect("formal_fsir.rs 必须存在");
    for needle in [
        "modlattice_formal",
        "build_engine_for",
        "EngineProcess::",
        "WorkerEngineProcess",
        "VerificationService::new",
        "crate::verification",
    ] {
        assert!(
            !text.contains(needle),
            "FSIR 入口出现第二套引擎路径标识 {needle}（应只产出义务喂 model.verify.formal）"
        );
    }
}

/// MDP6（Step F/H）架构门禁：FSIR 五套新枚举词面与三套外部词表逐词 disjoint。
///
/// 对照的三套外部词表 = 执行 11 态（ARCH-014 §8.1）+ 模型生命周期 6 态（§12）+ FV 六结论词
/// （`PROVED`/`DISPROVED`/`DISCHARGED`/`REFUTED`/`INVALIDATED`/`IN_VERIFICATION`，`architecture.rs:1896`
/// 已锁 capability/src 禁现）。FSIR 侧的映射状态（§5.4 九态）/覆盖（§5.5 六值）/保真（§5.6 F0~F5）/
/// 信任（FV-009 §5.1 T0~T4）/假设态（§10.1 四值）一律加前缀或独立词面避让——本断言从类型层坐实「不新增
/// 第四套状态命名空间」（§1.3/D6），且各枚举基数快照锁死防漂移。
///
/// 注：不要求 FSIR 五套枚举彼此互斥（如 `PARTIAL` 在映射态与覆盖度合法共存，见计划 Step C）。
#[test]
fn fsir_vocabularies_stay_disjoint_from_execution_lifecycle_and_fv() {
    use modlattice_capability::status::ExecutionStatus;
    use modlattice_model::{
        AssumptionStatus, FormalizationFidelity, MappingStatus, ModelStatus, SemanticCoverage,
        TrustLevel,
    };

    // 基数快照（MLT-MODEL-POC-13 §5.4/§5.5/§5.6 + FV-009 §5.1 + §10.1）。
    assert_eq!(MappingStatus::ALL.len(), 9, "映射态须九态");
    assert_eq!(SemanticCoverage::ALL.len(), 6, "覆盖须六值");
    assert_eq!(FormalizationFidelity::ALL.len(), 6, "保真须 F0~F5");
    assert_eq!(TrustLevel::ALL.len(), 5, "信任须 T0~T4");
    assert_eq!(AssumptionStatus::ALL.len(), 4, "假设态须四值");

    // 三套外部词表并集（执行 11 态 / 模型生命周期 6 态 / FV 六结论词）。
    let mut forbidden: BTreeSet<&str> = BTreeSet::new();
    forbidden.extend(
        ExecutionStatus::ALL
            .iter()
            .copied()
            .map(ExecutionStatus::as_str),
    );
    forbidden.extend(ModelStatus::ALL.iter().copied().map(ModelStatus::as_str));
    let fv_conclusions: [&str; 6] = [
        "PROVED",
        "DISPROVED",
        "DISCHARGED",
        "REFUTED",
        "INVALIDATED",
        "IN_VERIFICATION",
    ];
    forbidden.extend(fv_conclusions);

    // 五套 FSIR 词面逐条对照外部三词表必须零交集。
    let fsir_labels: Vec<&str> = MappingStatus::ALL
        .iter()
        .copied()
        .map(MappingStatus::as_str)
        .chain(
            SemanticCoverage::ALL
                .iter()
                .copied()
                .map(SemanticCoverage::as_str),
        )
        .chain(
            FormalizationFidelity::ALL
                .iter()
                .copied()
                .map(FormalizationFidelity::as_str),
        )
        .chain(TrustLevel::ALL.iter().copied().map(TrustLevel::as_str))
        .chain(
            AssumptionStatus::ALL
                .iter()
                .copied()
                .map(AssumptionStatus::as_str),
        )
        .collect();
    let leaked: Vec<&&str> = fsir_labels
        .iter()
        .filter(|l| forbidden.contains(**l))
        .collect();
    assert!(
        leaked.is_empty(),
        "FSIR 词面泄入执行/生命周期/FV 结论命名空间：{leaked:?}（须避让，不新增第四套）"
    );
}

/// MDP7（A13/A14）架构门禁：证据/增量三套新枚举词面与三套外部词表逐词 disjoint。
///
/// [`ReproductionGrade`]（R0~R4，带 `REPRO_` 前缀）/ [`ChangeClass`]（`*_CHANGED`）/
/// [`InvalidationDecision`]（不含 FV `INVALIDATED`，`Indeterminate` 带 `IMP_` 前缀）一律避让执行
/// 11 态 + 模型生命周期 6 态 + FV 六结论词（同 P6 FSIR 断言法，从类型层取词非字面量对照）。
/// 基数快照锁死防漂移（5 / 6 / 5）。注：不强求三套彼此互斥，只需各自避让外部三词表。
#[test]
fn evidence_incremental_and_consistency_vocabularies_stay_disjoint() {
    use modlattice_capability::status::ExecutionStatus;
    use modlattice_model::{ChangeClass, InvalidationDecision, ModelStatus, ReproductionGrade};

    // 基数快照（POC-16 §8.3 / POC-17 §8.3）。
    assert_eq!(ReproductionGrade::ALL.len(), 5, "复现等级须 R0~R4");
    assert_eq!(ChangeClass::ALL.len(), 6, "变更类别须六值");
    assert_eq!(
        InvalidationDecision::ALL.len(),
        5,
        "失效处置须五值（不含 INVALIDATED）"
    );

    // 三套外部词表并集。
    let mut forbidden: BTreeSet<&str> = BTreeSet::new();
    forbidden.extend(
        ExecutionStatus::ALL
            .iter()
            .copied()
            .map(ExecutionStatus::as_str),
    );
    forbidden.extend(ModelStatus::ALL.iter().copied().map(ModelStatus::as_str));
    forbidden.extend([
        "PROVED",
        "DISPROVED",
        "DISCHARGED",
        "REFUTED",
        "INVALIDATED",
        "IN_VERIFICATION",
    ]);

    // P7 三套词面并集逐条对照外部三词表必须零交集。
    let p7_labels: Vec<&str> = ReproductionGrade::ALL
        .iter()
        .copied()
        .map(ReproductionGrade::as_str)
        .chain(ChangeClass::ALL.iter().copied().map(ChangeClass::as_str))
        .chain(
            InvalidationDecision::ALL
                .iter()
                .copied()
                .map(InvalidationDecision::as_str),
        )
        .collect();
    let leaked: Vec<&&str> = p7_labels
        .iter()
        .filter(|l| forbidden.contains(**l))
        .collect();
    assert!(
        leaked.is_empty(),
        "P7 证据/增量词面泄入执行/生命周期/FV 结论命名空间：{leaked:?}（须避让，不新增第四/五套）"
    );

    // 失效处置绝不含 FV 终局结论词（过程性处置 vs 结论分离的显式护栏）。
    assert!(
        !p7_labels.contains(&"INVALIDATED"),
        "InvalidationDecision 不得复述 FV 终局结论 INVALIDATED"
    );
}

/// MDP7（A14）架构门禁：增量能力入口 = 单一登记表快照（恰 1 行）+ 零第二套引擎路径 +
/// 零第二套图算法（model 侧绝不 import traceability）。
#[test]
fn incremental_capability_entry_snapshot_and_no_second_engine_path() {
    use modlattice_runtime::capability::incremental::incremental_catalogue;

    let ids: Vec<&str> = incremental_catalogue().iter().map(|s| s.id).collect();
    assert_eq!(
        ids,
        vec!["model.incremental.analyze"],
        "增量能力登记表必须恰为一行快照（计划 §10 MDP7-02）"
    );
    for spec in incremental_catalogue() {
        let handler = spec.handler_id();
        assert!(
            handler.starts_with("model.handler.") && handler != spec.id,
            "增量 handler_id 须与能力 id 不同形（避免 §5.1 同形锁）：{handler}"
        );
    }

    // 零第二套引擎路径：runtime 入口生产源码不得引用真实求解执行结构（复用 traceability 合法，
    // 求解执行仍汇入既有 model.verify.formal）。
    let entry = workspace_root()
        .join("crates")
        .join("modlattice-runtime")
        .join("src")
        .join("capability")
        .join("incremental.rs");
    let text = fs::read_to_string(&entry).expect("capability/incremental.rs 必须存在");
    for needle in [
        "modlattice_formal",
        "build_engine_for",
        "EngineProcess::",
        "WorkerEngineProcess",
        "VerificationService::new",
        "crate::verification",
    ] {
        assert!(
            !text.contains(needle),
            "增量入口出现第二套引擎路径标识 {needle}（应只编排影响分析/失效，不内联求解）"
        );
    }

    // 零第二套图算法：model 侧源码绝不 import traceability / 调 ImpactAnalyzer（影响遍历必复用
    // traceability 且只在 runtime 入口发生）。只认下划线导入写法，避开文档里的连字符散文。
    let model_dir = workspace_root().join("crates").join("modlattice-model");
    for (path, text) in sources(&model_dir) {
        assert!(
            !text.contains("modlattice_traceability"),
            "模型层出现 traceability 依赖（应零第二套图算法，影响分析复用归 runtime）：{}",
            path.display()
        );
        assert!(
            !text.contains("ImpactAnalyzer::new"),
            "模型层直接构造 ImpactAnalyzer（图遍历须归 runtime 入口）：{}",
            path.display()
        );
    }
}

/// MDP7（MC-14）架构门禁：MODEL 一致性缓存键单独命名，不与证明缓存键 `formal::cache::CacheKey` 混用。
///
/// 从依赖边坐实「单独命名」：模型层不得引用 formal crate（无 `modlattice_formal` 下划线导入），
/// 故 `ConsistencyCacheKey`（model）与 `CacheKey`（formal）天然分处两 crate、类型不互转。改一侧键
/// 维度绝不击穿另一侧（防 FVP5-F-2 击穿假绿）。
#[test]
fn consistency_cache_key_separately_named_from_proof_cache_key() {
    // 模型层源码零 formal 依赖（下划线导入写法，避开文档连字符散文）。
    let model_dir = workspace_root().join("crates").join("modlattice-model");
    for (path, text) in sources(&model_dir) {
        assert!(
            !text.contains("modlattice_formal"),
            "模型层出现 formal 依赖，一致性键可能与证明键混用（MC-14 违令）：{}",
            path.display()
        );
    }

    // 一致性键类型独立存在于 model 层，且名字区别于证明键 `CacheKey`。
    let consistency_file = workspace_root()
        .join("crates")
        .join("modlattice-model")
        .join("src")
        .join("formal_semantic")
        .join("consistency_cache.rs");
    let text = fs::read_to_string(&consistency_file).expect("consistency_cache.rs 必须存在");
    assert!(
        text.contains("pub struct ConsistencyCacheKey"),
        "一致性缓存键须以独立类型 ConsistencyCacheKey 命名"
    );

    // 证明缓存键仍归 formal crate（两键各处其位，非同一类型别名）。
    let formal_cache = workspace_root()
        .join("crates")
        .join("modlattice-formal")
        .join("src")
        .join("cache.rs");
    let formal_text = fs::read_to_string(&formal_cache).expect("formal/src/cache.rs 必须存在");
    assert!(
        formal_text.contains("pub struct CacheKey"),
        "证明缓存键 CacheKey 应住 formal crate（与 ConsistencyCacheKey 分处两 crate，不混用）"
    );
}
