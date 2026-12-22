//! TaskFlow Golden Project E2E 验收二进制（阶段 8 / BASE-04 §9）。
//!
//! 串联 5 阶段工作流 + 18 类证据收集 + 全链路追踪 + 增量演进。

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use taskflow::e2e::GoldenProjectE2E;

fn main() {
    let data_dir = std::env::var("TASKFLOW_E2E_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            // 默认目录必须逐次唯一：CoreHost 不可在同一已装配的 repo.db 上重复注册
            // 能力契约（`requirement.model.create` v1.0.0 会 REVISION_CONFLICT 使宿主装配失败、
            // 全链短路）。带 pid 去重同进程，Unix epoch 去重同机并发门禁，与 C9 夹具唯一性同源。
            let mut dir = std::env::temp_dir();
            let epoch = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_secs())
                .unwrap_or(0);
            dir.push(format!("taskflow-e2e-{}-{epoch}", std::process::id()));
            dir
        });

    println!("=== TaskFlow Golden Project E2E (BASE-04 §9) ===");
    println!("Data directory: {}", data_dir.display());

    // 创建数据目录
    std::fs::create_dir_all(&data_dir).expect("创建数据目录");

    // 执行 5 阶段工作流 (GP-E01~E17)
    println!("\n--- 执行 5 阶段工作流 ---");
    let mut e2e = GoldenProjectE2E::new(&data_dir);
    let result = e2e.run();

    println!("Execution ID: {}", result.execution_id);
    println!("Project ID:   {}", result.project_id);
    println!("Timestamp:    {}", result.timestamp);
    println!("Success:      {}", result.success);
    println!("Evidence:     {} 条", result.evidence_count);

    for phase in &result.phases {
        let status = if phase.success { "✓" } else { "✗" };
        println!(
            "  {status} {} → {:?}，详情：{}",
            phase.phase, phase.evidence_ids, phase.details
        );
    }

    // 把本次运行的 GP 证据登记进平台 execution_evidence 表（阶段 8 C1 真实副作用）。
    // 失败必须上浮：golden 声称「证据已入平台台账」的结论只能由真实副作用支撑。
    println!("\n--- 登记平台证据台账（execution_evidence）---");
    match e2e.persist_evidence_ledger() {
        Ok(outcome) => {
            println!(
                "✓ 平台执行行 {}（golden {}）登记证据 {} 条",
                outcome.execution_id, outcome.golden_execution_ref, outcome.registered
            );
            println!("  落库类型：{:?}", outcome.evidence_types);
        }
        Err(error) => {
            eprintln!("✗ 平台证据台账登记失败：{error}");
            std::process::exit(1);
        }
    }

    // 汇总
    println!("\n=== 验收汇总 ===");
    println!(
        "阶段执行:    {}",
        if result.success {
            "全部通过"
        } else {
            "存在失败"
        }
    );
    println!("证据数量:    {} / 18", result.evidence_count);

    // 列出证据文件
    let evidence_dir = data_dir.join("evidence");
    if evidence_dir.exists() {
        let count = std::fs::read_dir(&evidence_dir)
            .expect("读取证据目录")
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "json"))
            .count();
        println!("证据文件:    {count} 个 (位于 {})", evidence_dir.display());
    }

    if !result.success {
        std::process::exit(1);
    }
}
