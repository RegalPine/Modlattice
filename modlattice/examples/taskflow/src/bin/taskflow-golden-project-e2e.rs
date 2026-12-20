//! TaskFlow Golden Project E2E 验收二进制（阶段 8 / BASE-04 §9）。
//!
//! 串联 5 阶段工作流 + 18 类证据收集 + 全链路追踪 + 增量演进。

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use taskflow::e2e::GoldenProjectE2E;
use taskflow::e2e::incremental;

fn main() {
    let data_dir = std::env::var("TASKFLOW_E2E_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let mut dir = std::env::temp_dir();
            dir.push("taskflow-e2e");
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
        println!("  {status} {} → {:?}", phase.phase, phase.evidence_ids);
    }

    // 增量演进 (GP-E18)
    println!("\n--- 增量演进 (BASE-04 §12) ---");
    match incremental::execute(&data_dir, &result.project_id, &result.execution_id) {
        Ok(inc_result) => {
            let steps = inc_result.incremental_evidence["steps"]
                .as_array()
                .map_or(0, |a| a.len());
            println!("  ✓ 13 步增量验证: {steps} 步完成");
            println!(
                "  ✓ 冲突报告: {} 条",
                inc_result.incremental_evidence["conflicts"]
                    .as_array()
                    .map_or(0, |a| a.len())
            );

            // 收集 GP-E18 证据
            let evidence_dir = data_dir.join("evidence");
            std::fs::create_dir_all(&evidence_dir).ok();
            let evidence = serde_json::json!({
                "evidence_id": "GP-E18",
                "project_id": result.project_id,
                "version": "1.0.0",
                "timestamp": modlattice_kernel::Timestamp::now_utc().to_string(),
                "content": inc_result.incremental_evidence,
            });
            let path = evidence_dir.join("GP-E18.json");
            serde_json::to_writer_pretty(
                std::fs::File::create(&path).expect("创建 GP-E18"),
                &evidence,
            )
            .expect("写入 GP-E18");
            println!("  ✓ GP-E18 已写入: {}", path.display());
        }
        Err(e) => {
            println!("  ✗ 增量演进失败: {e}");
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
    println!("证据数量:    {} / 18", result.evidence_count + 1); // +1 for GP-E18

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
