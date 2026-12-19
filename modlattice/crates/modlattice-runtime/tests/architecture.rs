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

/// 阶段 1 的八个成员 crate（MLT-IMPL-02 §3 基线 + ADR-018 归属裁决）。
const CRATES: [&str; 8] = [
    "modlattice-kernel",
    "modlattice-model",
    "modlattice-schema",
    "modlattice-repository",
    "modlattice-storage-sqlite",
    "modlattice-capability",
    "modlattice-application",
    "modlattice-runtime",
];

/// 领域层 crate（不得依赖基础设施实现，MLT-IMPL-02 §5.3 第 2 条）。
const DOMAIN: [&str; 3] = ["modlattice-kernel", "modlattice-model", "modlattice-schema"];

/// 基础设施 crate。
const INFRA: [&str; 2] = ["modlattice-storage-sqlite", "modlattice-runtime"];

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
    for (_path, text) in sources(&dir) {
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
    assert!(
        !deps.contains("modlattice-storage-sqlite"),
        "modlattice-repository 只定义 Port，不得引用具体 Adapter（ADR-004 端口形状纪律）"
    );
}

/// 禁令 5：application 不得依赖 runtime，也不得依赖 SQLite adapter（§5.2 + ADR-018）。
#[test]
fn application_depends_on_neither_runtime_nor_sqlite() {
    let deps = deps_of("modlattice-application");
    for forbidden in ["modlattice-runtime", "modlattice-storage-sqlite"] {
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
    for crate_name in CRATES {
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

    assert_eq!(modlattice_model::ModelLayer::ALL.len(), 4);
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

    for crate_name in CRATES {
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
