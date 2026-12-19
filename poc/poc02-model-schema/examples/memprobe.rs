//! 大文档内存峰值对比夹具（POC-02 性能证据：全量 DOM vs 逐元素流式）。
//!
//! 对应计划 §B2「性能证据：大文档流式 vs 全量内存峰值对比」与 MLT-02-04 负载维度。
//! 两种策略读的是**同一份字节**（同一临时文件），差别只在解析/校验策略：
//!
//! - `full`：`serde_json::from_reader` 一次性建整棵 DOM，再用**顶层文档 schema** 校验一次。
//! - `stream`：`Deserializer::from_reader(BufReader)` + 自定义 `Visitor`，推进到 `elements`
//!   时逐元素 `next_element::<Value>()` → 用 **`elements.items` 子 schema** 校验 → 立即 drop，
//!   任一时刻内存里只有单个元素；顶层标量约束下沉到「壳 schema」（仅已流式读到的
//!   `kind`/`name` 两个标量），`minItems` 由元素计数器判定。
//! - `floor`：只写盘不解析，给出两种模式共有的基线（逐元素文本生成）。
//! - `parity`：等价性断言——含 1 个非法元素的文档，两种策略都必须且只报 1 处错误，
//!   且定位到同一元素下标。
//!
//! **等价性前提**（夹具满足；真实 schema 若拟采用流式策略须逐条复核）：
//! `elements` 仅有 `minItems` + `items` 约束，无 `uniqueItems` / `maxItems` / 跨元素
//! `contains` / 依赖多元素聚合的 `if-then`。存在跨元素约束时流式**不等价**，必须回退全量。
//!
//! 用法：`cargo run --release -p poc02-model-schema --example memprobe -- <模式> [元素数]`
//! 内存取 `getrusage(RUSAGE_SELF).ru_maxrss`（macOS 字节 / Linux KB）。
//! ⚠ 每种模式必须**各自独立进程**运行：`ru_maxrss` 是进程生命周期内的单调峰值，
//! 同进程内先跑 full 再跑 stream 会让 stream 的峰值被 full 污染。见 `scripts/memprobe.sh`。

use poc02_model_schema::runtime::{JsonSchemaValidator, SchemaValidator};
use poc02_model_schema::schema_def::{elements_v1, taskflow_schema_v1};
use serde::de::{
    DeserializeSeed, Deserializer as SerdeDeserializer, IgnoredAny, MapAccess, SeqAccess, Visitor,
};
use serde_json::{Value, json};
use std::fmt;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// 峰值内存（归一化为字节）。
fn peak_rss_bytes() -> u64 {
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: ru 已零初始化；RUSAGE_SELF 指向本进程；getrusage 只写入该结构。
    let rc = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut ru) };
    if rc != 0 {
        return 0;
    }
    let raw = ru.ru_maxrss.max(0) as u64;
    if cfg!(target_os = "macos") {
        raw
    } else {
        raw * 1024
    }
}

/// 顶层标量「壳」schema：只保留非 `elements` 的约束（`required` 取子集）。
/// 流式路径用 2 标量的极小 Value 校验它，等价于全量路径对顶层标量约束的判定。
fn shell_schema_v1() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "required": ["kind", "name"],
        "additionalProperties": false,
        "properties": {
            "kind": { "const": "TaskFlow" },
            "name": { "type": "string", "minLength": 1 }
        }
    })
}

/// 流式扫描累计结果。
#[derive(Default)]
struct Scan {
    kind: Option<String>,
    name: Option<String>,
    total: usize,
    bad: usize,
    bad_at: Option<usize>,
    skipped_keys: usize,
    shell_err: usize,
    min_items_err: usize,
}

impl Scan {
    /// 流式路径检出的错误总数（应等于全量路径的错误数）。
    fn errors(&self) -> usize {
        self.bad + self.shell_err + self.min_items_err
    }
}

/// 对 `elements` 数组逐元素解析 + 校验 + 丢弃。
struct ElementSeed<'a>(&'a dyn SchemaValidator);

struct ElementsVisitor<'a> {
    items: &'a dyn SchemaValidator,
}

impl<'de, 'a> Visitor<'de> for ElementsVisitor<'a> {
    type Value = (usize, usize, Option<usize>);

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("TaskFlow 元素数组")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut total = 0usize;
        let mut bad = 0usize;
        let mut bad_at = None;
        // 关键：`el` 在下一轮覆盖前被 drop，故 DOM 峰值 = 单元素规模。
        while let Some(el) = seq.next_element::<Value>()? {
            if self.items.validate(&el).is_err() {
                bad += 1;
                bad_at.get_or_insert(total);
            }
            total += 1;
        }
        Ok((total, bad, bad_at))
    }
}

impl<'de, 'a> DeserializeSeed<'de> for ElementSeed<'a> {
    type Value = (usize, usize, Option<usize>);

    fn deserialize<D: SerdeDeserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_seq(ElementsVisitor { items: self.0 })
    }
}

/// 顶层对象 visitor：标量留在内存（2 个），数组交棒给 ElementSeed 流式消耗。
struct DocVisitor<'a> {
    items: &'a dyn SchemaValidator,
    shell: &'a dyn SchemaValidator,
}

impl<'de, 'a> Visitor<'de> for DocVisitor<'a> {
    type Value = Scan;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("TaskFlow 文档对象")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut s = Scan::default();
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "kind" => s.kind = Some(map.next_value::<String>()?),
                "name" => s.name = Some(map.next_value::<String>()?),
                "elements" => {
                    let (total, bad, bad_at) = map.next_value_seed(ElementSeed(self.items))?;
                    s.total = total;
                    s.bad = bad;
                    s.bad_at = bad_at;
                }
                _ => {
                    // 顶层未知键：对应 `additionalProperties: false` 的拒绝；
                    // 用 IgnoredAny 吞掉其值，不建 DOM。
                    s.skipped_keys += 1;
                    map.next_value::<IgnoredAny>()?;
                    s.shell_err += 1;
                }
            }
        }
        let shell_doc = json!({
            "kind": s.kind.clone().unwrap_or_default(),
            "name": s.name.clone().unwrap_or_default(),
        });
        if self.shell.validate(&shell_doc).is_err() {
            s.shell_err += 1;
        }
        if s.total < 1 {
            s.min_items_err += 1;
        }
        Ok(s)
    }
}

/// 逐行产出一个元素（Task 为主，每 10 个插 1 个 Project）。
fn element_line(i: usize, bad_index: Option<usize>) -> String {
    if bad_index == Some(i) {
        // 强制注入一个非法 Task：status 取值不在 enum 内（其余字段仍合法）。
        return json!({
            "id": format!("t{i}"),
            "type": "Task",
            "name": format!("任务 {i}"),
            "status": "archived",
        })
        .to_string();
    }
    let v = match i % 10 {
        0 => json!({"id": format!("p{i}"), "type": "Project", "name": format!("项目 {i}")}),
        _ => json!({
            "id": format!("t{i}"),
            "type": "Task",
            "name": format!("任务 {i}"),
            "status": "todo",
        }),
    };
    v.to_string()
}

/// 写盘：顶层外壳 + 每元素一行。不整体建 DOM，故 `floor` 基线只含逐元素文本生成。
fn write_doc(path: &Path, count: usize, bad_index: Option<usize>) -> u64 {
    let mut w = BufWriter::new(File::create(path).expect("夹具写入失败"));
    let mut bytes = 0u64;
    let head = "{\"kind\":\"TaskFlow\",\"name\":\"内存夹具\",\"elements\":[\n";
    w.write_all(head.as_bytes()).expect("夹具写入失败");
    bytes += head.len() as u64;
    for i in 0..count {
        let sep = if i + 1 < count { "," } else { "" };
        let chunk = format!("{}{sep}\n", element_line(i, bad_index));
        w.write_all(chunk.as_bytes()).expect("夹具写入失败");
        bytes += chunk.len() as u64;
    }
    let tail = "]}\n";
    w.write_all(tail.as_bytes()).expect("夹具写入失败");
    bytes += tail.len() as u64;
    w.flush().expect("夹具刷新失败");
    bytes
}

fn doc_path() -> PathBuf {
    std::env::temp_dir().join(format!("poc02-memprobe-{}.json", std::process::id()))
}

/// 全量：整棵 DOM + 顶层 schema 一次校验。返回（错误数, 首个错误 instance path）。
/// 输入同样经 `BufReader`（与 stream 模式对齐读取带宽，否则差异来自 IO 而非策略）。
fn run_full(path: &Path) -> (usize, String) {
    let reader = BufReader::with_capacity(64 * 1024, File::open(path).expect("夹具读取失败"));
    let doc: Value = serde_json::from_reader(reader).expect("夹具必须是合法 JSON");
    let validator = jsonschema::validator_for(&taskflow_schema_v1()).expect("夹具 schema 可编译");
    let mut errs = 0usize;
    let mut first = String::new();
    for e in validator.iter_errors(&doc) {
        if first.is_empty() {
            first = e.instance_path().to_string();
        }
        errs += 1;
    }
    (errs, first)
}

/// 流式：逐元素解析 + 校验 + 丢弃，输入仍是同一份字节。
fn run_stream(path: &Path, items: &dyn SchemaValidator, shell: &dyn SchemaValidator) -> Scan {
    let reader = BufReader::with_capacity(64 * 1024, File::open(path).expect("夹具读取失败"));
    let mut de = serde_json::Deserializer::from_reader(reader);
    let scan: Scan = de
        .deserialize_map(DocVisitor { items, shell })
        .expect("夹具必须可流式解析");
    de.end().expect("夹具必须被完整消费");
    scan
}

fn report(label: &str, doc_bytes: u64, started: Instant) {
    let peak = peak_rss_bytes();
    println!(
        "{label:<7} doc_bytes={doc_bytes} peak_rss={peak}B ({} MiB) elapsed={:.1}ms",
        peak / (1024 * 1024),
        started.elapsed().as_secs_f64() * 1000.0
    );
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "full".to_string());
    let count: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(50_000);

    let path = doc_path();
    let bad_index = if mode == "parity" {
        Some(count / 2)
    } else {
        None
    };
    let t0 = Instant::now();
    let doc_bytes = write_doc(&path, count, bad_index);

    match mode.as_str() {
        "floor" => report("floor", doc_bytes, t0),
        "full" => {
            let t = Instant::now();
            let (errs, first) = run_full(&path);
            report("full", doc_bytes, t);
            println!("        元素数={count} 错误数={errs} 首个错误 path={first}");
        }
        "stream" => {
            let items = elements_v1().get("items").cloned().expect("夹具须有 items");
            let iv = JsonSchemaValidator::compile(&items).expect("items schema 可编译");
            let sv = JsonSchemaValidator::compile(&shell_schema_v1()).expect("壳 schema 可编译");
            let t = Instant::now();
            let scan = run_stream(&path, &iv, &sv);
            report("stream", doc_bytes, t);
            println!(
                "        引擎={} 已扫描={} 非法元素={} 首个非法下标={:?} 跳过键={} 错误数={}",
                iv.engine(),
                scan.total,
                scan.bad,
                scan.bad_at,
                scan.skipped_keys,
                scan.errors()
            );
        }
        "parity" => {
            let target = count / 2;
            let (fe, fpath) = run_full(&path);
            let items = elements_v1().get("items").cloned().expect("夹具须有 items");
            let iv = JsonSchemaValidator::compile(&items).expect("items schema 可编译");
            let sv = JsonSchemaValidator::compile(&shell_schema_v1()).expect("壳 schema 可编译");
            let scan = run_stream(&path, &iv, &sv);
            // 同进程内先后跑两种策略：此模式只判等价性，不用于内存读数。
            println!("parity  {count} 元素文档，注入非法元素下标={target}");
            println!("        full  : 错误数={fe} 首个错误 path={fpath}");
            println!(
                "        stream: 错误数={} 非法={} 已扫描={} 首个非法下标={:?}",
                scan.errors(),
                scan.bad,
                scan.total,
                scan.bad_at
            );
            let ok = fe == 1
                && fpath.contains(&target.to_string())
                && scan.errors() == 1
                && scan.bad == 1
                && scan.total == count
                && scan.bad_at == Some(target);
            println!("parity  等价性判定 = {}", if ok { "PASS" } else { "FAIL" });
            if !ok {
                eprintln!("流式与全量校验结果不等价");
                let _ = fs::remove_file(&path);
                std::process::exit(1);
            }
        }
        other => {
            eprintln!("未知模式：{other}（可用：floor | full | stream | parity）");
            std::process::exit(2);
        }
    }
    let _ = fs::remove_file(&path);
}
