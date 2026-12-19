//! PRAGMA 矩阵基准（P0-0.4 选型测量维度）：
//! `journal_mode ∈ {WAL, DELETE}` × `synchronous ∈ {OFF, NORMAL, FULL}` 对提交吞吐的影响。
//!
//! 每次迭代测量一次完整两阶段写入（prepare(T1) → 内容落盘 → commit(T2)），
//! 作为 MLT-02-04 §4.1「模型写入 P95 ≤ 1s」的**相对**选型证据（阶段0 不写绝对 SLA 结论）。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use poc01_domain_core::identity::{ModelId, SchemaId};
use poc03_repo_port::{FsContentStore, NewModel, sha256_hex};
use poc03_repo_rusqlite::{Pragma, RusqliteRepo};
use std::cell::Cell;
use std::path::PathBuf;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("poc03-bench-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn model(seq: u64) -> NewModel {
    let content = format!(r#"{{"elements":[{{"id":"b{seq}","type":"Project"}}]}}"#);
    NewModel {
        model_id: ModelId::new(),
        schema_id: SchemaId::new(),
        schema_version: 1,
        content_hash: sha256_hex(&content),
        content,
    }
}

/// 固定 PRAGMA 组合下，单连接顺序提交的吞吐（一个仓库实例 = 一个客户端会话）。
fn bench_combo(c: &mut Criterion, journal: &'static str, sync: &'static str) {
    let dir = scratch(&format!(
        "{}-{}",
        journal.to_lowercase(),
        sync.to_lowercase()
    ));
    let mut repo = RusqliteRepo::open(
        dir.join("repo.db"),
        Pragma {
            journal_mode: journal,
            synchronous: sync,
            busy_timeout_ms: 5000,
        },
        FsContentStore::new(dir.join("content")),
    )
    .unwrap();
    // 前置断言：PRAGMA 真的生效（避免"配了没生效"的伪证据）。
    let applied: String = journal_effective(&repo);
    assert_eq!(
        applied.to_uppercase(),
        journal.to_uppercase(),
        "journal_mode 未按预期生效"
    );

    let seq = Cell::new(0u64);
    c.bench_function(&format!("write_model/{journal}/{sync}"), |bencher| {
        bencher.iter(|| {
            let n = seq.get() + 1;
            seq.set(n);
            repo.write_model(&criterion::black_box(model(n)), None)
                .unwrap()
        });
    });
    eprintln!("[poc03-bench] {journal}/{sync}: {} 次提交完成", seq.get());
}

/// 矩阵另有一维：崩溃安全。`synchronous=OFF` 在 SIGKILL/掉电下可能丢页，故仅作对照，
/// 结论段（报告 §5）标注「OFF 不作为产品默认」。
fn bench_reopen_cost(c: &mut Criterion) {
    let dir = scratch("reopen");
    let db = dir.join("repo.db");
    let content = dir.join("content");
    let p = Pragma {
        journal_mode: "WAL",
        synchronous: "NORMAL",
        busy_timeout_ms: 5000,
    };
    {
        let mut r = RusqliteRepo::open(&db, p, FsContentStore::new(&content)).unwrap();
        r.write_model(&model(0), None).unwrap();
    }
    // 打开+schema 幂等初始化成本（等价进程重启后的首次可用开销）。
    c.bench_function("open_with_init/WAL/NORMAL", |bencher| {
        bencher.iter_batched_ref(
            || FsContentStore::new(&content),
            |cs| {
                RusqliteRepo::open(&db, p, std::mem::replace(cs, FsContentStore::new(&content)))
                    .unwrap()
            },
            BatchSize::SmallInput,
        );
    });
}

fn journal_effective<C: poc03_repo_port::ContentStore>(repo: &RusqliteRepo<C>) -> String {
    repo.pragma_value("journal_mode")
}

fn matrix(c: &mut Criterion) {
    for journal in ["WAL", "DELETE"] {
        for sync in ["OFF", "NORMAL", "FULL"] {
            bench_combo(c, journal, sync);
        }
    }
    bench_reopen_cost(c);
}

criterion_group!(benches, matrix);
criterion_main!(benches);
