//! FVP3-08 · 本轨道首个基准（MLT-PLAN-FV-001 §6 FVP3-08 / 结清 modlattice/Cargo.toml 无 `[[bench]]` 挂账）。
//!
//! 量化契约执行器「编译一次、进程内不可变复用」的性能证据（计划 §1 原则）：
//! 1. `registry_compile`：19 份 Schema 冷编译的一次性成本（被缓存掉的那部分）。
//! 2. `validate_cached/{valid,invalid}`：`Arc<Validator>` 热路径吞吐，证明复用增益。
//! 3. `result_map`：结果语义引擎单次映射延迟。
//! 4. `aggregate/{10,100,1000}`：不同义务规模下的聚合 + 三色 DFS 拓扑成本。
//!
//! CI 语义（§1.5⑥）：本阶段**不把 `cargo bench` 塞进 check.sh 自动门禁**（基准 diff 属 FV-P5），
//! 只本地真跑产出 baseline，聚合到 `target/gate/bench.json` 供 FVP3-10 引用。

// 基准不是生产 lib：`criterion_group!` 宏生成的入口项无文档，且基准里 fail-fast 的
// expect/unwrap 是有意为之（夹具缺失就该崩）。照既有测试文件首行纪律豁免这三项 lint。
#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use criterion::{Criterion, Throughput, black_box, criterion_group, criterion_main};
use modlattice_formal::aggregation::{AggregationEngine, AggregationInput};
use modlattice_formal::result_semantics::{RawInput, ResultSemanticEngine};
use modlattice_formal::validation::CompiledContracts;
use serde_json::Value;

/// 读一份契约夹具（相对 crate 根 `contracts/examples/...`）。
fn load_example(rel: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读夹具失败 {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("夹具非法 JSON {}: {e}", path.display()))
}

/// 冷编译 19 份 Schema（一次性成本，验证「预编译」不是免费的）。
fn bench_registry_compile(c: &mut Criterion) {
    c.bench_function("registry_compile", |b| {
        b.iter(|| black_box(CompiledContracts::compile().map(|cc| cc.len())))
    });
}

/// 预编译后热路径校验吞吐（valid / invalid 各一档，`Throughput::Elements`）。
fn bench_validate_cached(c: &mut Criterion) {
    // 编译成本落在闭包外——这里测的是「编译一次多处用」被缓存后的稳态吞吐。
    let compiled = CompiledContracts::compile().expect("契约预编译应成功");
    let valid = load_example("contracts/examples/formal-property/valid/basic.json");
    let invalid =
        load_example("contracts/examples/formal-property/invalid/bad-property-type-enum.json");

    let mut group = c.benchmark_group("validate_cached");
    group.throughput(Throughput::Elements(1));
    group.bench_function("valid", |b| {
        b.iter(|| {
            black_box(
                compiled
                    .validate("formal-property", black_box(&valid))
                    .map(|r| r.is_valid()),
            )
        })
    });
    group.bench_function("invalid", |b| {
        // 负例同样热路径：诊断收集（含 JSON-Pointer 字段路径）不得显著劣于正例。
        b.iter(|| {
            black_box(
                compiled
                    .validate("formal-property", black_box(&invalid))
                    .map(|r| r.diagnostics.len()),
            )
        })
    });
    group.finish();
}

/// 结果语义引擎单次映射延迟（引擎加载在计时外）。
fn bench_result_map(c: &mut Criterion) {
    let engine = ResultSemanticEngine::load().expect("结果映射规则加载应成功");
    let attested: BTreeSet<String> = BTreeSet::new();
    let input = RawInput {
        query_semantics: "FULL_PROOF",
        raw_engine_result: "THEOREM",
        completeness: "COMPLETE",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &attested,
    };
    c.bench_function("result_map", |b| {
        b.iter(|| black_box(engine.map(black_box(&input))))
    });
}

/// 构造 n 个 PROVED 子结果 + 链式依赖（覆盖三色 DFS 拓扑成本）的聚合输入。
fn synth_input(n: usize) -> AggregationInput<'static> {
    // 生命周期技巧：child_results/dependencies/flags 需拥有所有权，target_type 借 'static 字面量。
    let mut child_results: BTreeMap<String, String> = BTreeMap::new();
    let mut dependencies: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for i in 0..n {
        child_results.insert(format!("obligation-{i:05}"), "PROVED".to_string());
        if i > 0 {
            dependencies.insert(
                format!("obligation-{i:05}"),
                vec![format!("obligation-{:05}", i - 1)],
            );
        }
    }
    AggregationInput {
        target_type: Box::leak("ProofObligation".to_string().into_boxed_str()),
        child_results,
        dependencies,
        flags: BTreeSet::new(),
        version_stale: false,
        engine_conflict: false,
    }
}

/// 聚合延迟随义务规模变化（10 / 100 / 1000），含拓扑判环成本。
fn bench_aggregate(c: &mut Criterion) {
    let engine = AggregationEngine::load().expect("聚合策略加载应成功");
    let mut group = c.benchmark_group("aggregate");
    for n in [10usize, 100, 1_000] {
        let input = synth_input(n);
        group.throughput(Throughput::Elements(n as u64));
        group.bench_function(format!("n{n}"), |b| {
            b.iter(|| {
                black_box(
                    engine
                        .aggregate(black_box(&input))
                        .map(|d| d.logical_result),
                )
            })
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_registry_compile,
    bench_validate_cached,
    bench_result_map,
    bench_aggregate
);
criterion_main!(benches);
