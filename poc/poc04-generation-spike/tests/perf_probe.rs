//! 候选渲染吞吐粗测（预研证据，非基准套件）。
//!
//! 默认 `#[ignore]`：不进常规门禁，报告采集时显式运行
//! `cargo test -p poc04-generation-spike --release -- --ignored --nocapture`。
//! 定位为「量级对比」而非 SLA 承诺（绝对性能基线属 CONS-012，阶段 1+ 承接）。
#![allow(clippy::unwrap_used)]

use poc04_generation_spike::{
    Context, HandlebarsEngine, MiniJinjaEngine, TemplateEngine, TeraEngine,
};
use std::time::Instant;

/// 贴近真实工程产物的模板：插值 + 循环 + 条件。
const TPL: &str = "// {{ header }}\n{{#each tasks}}\n- {{ this.id }}: {{ this.title }}{{#if this.done}} [x]{{/if}}\n{{/each}}\n";
const TPL_JINJA: &str = "// {{ header }}\n{% for t in tasks %}\n- {{ t.id }}: {{ t.title }}{% if t.done %} [x]{% endif %}\n{% endfor %}\n";

fn ctx(n: usize) -> Context {
    let mut tasks = Vec::with_capacity(n);
    for i in 0..n {
        tasks.push(serde_json::json!({
            "id": format!("task-{i:04}"),
            "title": format!("任务 {i}"),
            "done": i % 3 == 0,
        }));
    }
    let mut c = Context::new();
    c.insert("header".into(), serde_json::json!("generated index"));
    c.insert("tasks".into(), serde_json::Value::Array(tasks));
    c
}

#[test]
#[ignore]
fn rough_throughput_per_candidate_engine() {
    for n in [10usize, 100, 1000] {
        let c = ctx(n);
        let candidates: Vec<(&str, Box<dyn TemplateEngine>, &str)> = vec![
            ("handlebars", Box::new(HandlebarsEngine::default()), TPL),
            ("minijinja", Box::new(MiniJinjaEngine), TPL_JINJA),
            ("tera", Box::new(TeraEngine), TPL_JINJA),
        ];
        for (name, engine, tpl) in candidates {
            // 预热一次，排除首次编译/初始化成本。
            let first = engine.render(tpl, &c).unwrap();
            const REPS: u32 = 200;
            let start = Instant::now();
            for _ in 0..REPS {
                let out = engine.render(tpl, &c).unwrap();
                assert_eq!(out, first, "{name} 输出漂移");
            }
            let total = start.elapsed();
            println!(
                "[poc04-perf] engine={name} items={n} reps={REPS} \
                 total={total:?} per_render={:?}",
                total / REPS
            );
        }
    }
}
