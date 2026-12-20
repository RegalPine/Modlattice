//! 端到端生成流水线（B06 验收：同一输入得到相同生成字节；全部覆盖策略真实落盘）。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::Path;

use modlattice_generation::engine::{GenerationEngine, GenerationOutput};
use modlattice_generation::io::RootedFs;
use modlattice_generation::mapping::{InputSelector, MappingRule, PrototypeMapping, TargetType};
use modlattice_generation::planner::{GenerationPlanner, GenerationRequest};
use modlattice_generation::template::{MiniJinjaEngine, TemplateEngine};
use modlattice_generation::writer::{OverwritePolicy, WriteGrant, WriteOwnership};
use modlattice_kernel::ContentDigest;

fn request() -> GenerationRequest {
    GenerationRequest {
        request_id: "req-pipe".into(),
        project_id: "proj-1".into(),
        prototype_id: "com.example.app".into(),
        prototype_version: "1.0.0".into(),
        model_baseline_ref: "baseline-1".into(),
        mapping_ref: "mapping-1".into(),
        output_root: "out/".into(),
        dry_run: false,
        overwrite_policy: "SAFE_UPDATE".into(),
        parameters: BTreeMap::new(),
    }
}

fn mapping() -> PrototypeMapping {
    PrototypeMapping {
        mapping_id: "mapping-1".into(),
        prototype_id: "com.example.app".into(),
        version: "1.0".into(),
        rules: vec![
            MappingRule {
                rule_id: "r-main".into(),
                name: "main".into(),
                input: InputSelector::ModelLayer {
                    layer: "impl".into(),
                },
                target_type: TargetType::SourceFile,
                target_pattern: "src/main.rs".into(),
                transformation: None,
                template_ref: Some("t-main".into()),
                priority: 10,
                optional: false,
                condition: None,
            },
            MappingRule {
                rule_id: "r-cfg".into(),
                name: "config".into(),
                input: InputSelector::ModelLayer {
                    layer: "impl".into(),
                },
                target_type: TargetType::ConfigurationFile,
                target_pattern: "config.toml".into(),
                transformation: None,
                template_ref: Some("t-cfg".into()),
                priority: 20,
                optional: false,
                condition: None,
            },
        ],
        template_refs: {
            let mut m = BTreeMap::new();
            m.insert("t-main".into(), "src/main.rs".into());
            m.insert("t-cfg".into(), "config.toml".into());
            m
        },
    }
}

fn engine() -> MiniJinjaEngine {
    let engine = MiniJinjaEngine::new();
    engine
        .add_template("t-main", "fn main() { run(); }")
        .unwrap();
    engine
        .add_template("t-cfg", "name = \"app\"\nversion = 1\n")
        .unwrap();
    engine
}

/// 同一模型/Mapping/Prototype/参数 → 两次生成字节完全一致。
#[test]
fn same_inputs_produce_identical_bytes() {
    let plan = GenerationPlanner::create_plan(&request(), &mapping()).unwrap();
    let ctx = BTreeMap::new();
    let grant = WriteGrant::generated(None);

    // 两次都用独立空根，验证确定性不依赖任何运行态残留。
    let run = || -> (Vec<(String, String)>, Vec<u8>) {
        let dir = tempfile::tempdir().unwrap();
        let fs = RootedFs::open(dir.path()).unwrap();
        let eng = engine();
        let out = GenerationOutput {
            fs: &fs,
            policy: OverwritePolicy::AlwaysCreateNew,
            grant: &grant,
            dry_run: false,
        };
        let r = GenerationEngine::execute(&plan, &eng, &ctx, &out);
        assert!(r.success, "{:?}", r.errors);
        let mut v: Vec<_> = r
            .written_files
            .into_iter()
            .map(|w| (w.path, w.content_hash))
            .collect();
        v.sort();
        (
            v,
            fs.read(std::path::Path::new("src/main.rs"))
                .unwrap()
                .unwrap(),
        )
    };

    let (a, main_bytes) = run();
    let (b, _) = run();
    assert_eq!(a, b, "同输入必须产出相同字节摘要");

    // 磁盘真实字节与 ContentDigest::of_bytes 对齐。
    assert_eq!(main_bytes, b"fn main() { run(); }");
    assert!(a
        .iter()
        .any(|(p, h)| p == "src/main.rs" && *h == ContentDigest::of_bytes(&main_bytes).to_hex()));
}

/// 全部覆盖策略都有真实磁盘断言。
#[test]
fn every_overwrite_policy_has_real_disk_effect() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let eng = engine();
    let ctx = BTreeMap::new();
    let plan = GenerationPlanner::create_plan(&request(), &mapping()).unwrap();

    // SAFE_UPDATE 新建
    let grant = WriteGrant::generated(None);
    let out = GenerationOutput {
        fs: &fs,
        policy: OverwritePolicy::SafeUpdate,
        grant: &grant,
        dry_run: false,
    };
    let r = GenerationEngine::execute(&plan, &eng, &ctx, &out);
    assert!(r.success, "{:?}", r.errors);
    assert_eq!(r.written_files.len(), 2);

    // ALWAYS_CREATE_NEW 在已存在时全部失败（不覆盖），保留现场
    let out_new = GenerationOutput {
        fs: &fs,
        policy: OverwritePolicy::AlwaysCreateNew,
        grant: &grant,
        dry_run: false,
    };
    let r2 = GenerationEngine::execute(&plan, &eng, &ctx, &out_new);
    assert!(!r2.success, "已存在时新建策略应失败");
    assert_eq!(
        fs.read(Path::new("src/main.rs")).unwrap().unwrap(),
        b"fn main() { run(); }"
    );

    // SKIP_EXISTING：目标已存在 → 跳过，无写入
    let out_skip = GenerationOutput {
        fs: &fs,
        policy: OverwritePolicy::SkipExisting,
        grant: &grant,
        dry_run: false,
    };
    let r3 = GenerationEngine::execute(&plan, &eng, &ctx, &out_skip);
    assert!(r3.written_files.is_empty());
    assert_eq!(r3.skipped_files.len(), 2);
}

/// 缺失 Mapping（空规则）不会静默产出成功结果。
#[test]
fn empty_mapping_produces_no_files() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let eng = engine();
    let ctx = BTreeMap::new();
    let mut empty = mapping();
    empty.rules.clear();
    let plan = GenerationPlanner::create_plan(&request(), &empty).unwrap();
    let grant = WriteGrant::generated(None);
    let out = GenerationOutput {
        fs: &fs,
        policy: OverwritePolicy::SafeUpdate,
        grant: &grant,
        dry_run: false,
    };
    let r = GenerationEngine::execute(&plan, &eng, &ctx, &out);
    assert!(r.written_files.is_empty());
    // 目录里不应有任何被创建的文件
    assert_eq!(
        fs.kind(Path::new("src/main.rs")).unwrap(),
        modlattice_generation::io::TargetKind::Missing
    );
}

/// 用户拥有区在流水线里绝不被覆盖（默认策略 + 未审批）。
#[test]
fn user_owned_never_written_without_approval() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    fs.create_dir_all(Path::new("src")).unwrap();
    fs.create_new(Path::new("src/main.rs"), b"USER CODE KEEP")
        .unwrap();
    fs.create_new(Path::new("config.toml"), b"USER CFG")
        .unwrap();
    let eng = engine();
    let ctx = BTreeMap::new();
    let plan = GenerationPlanner::create_plan(&request(), &mapping()).unwrap();
    let grant = WriteGrant {
        ownership: WriteOwnership::UserOwned,
        trusted_digest: None,
        approved: false,
        region: None,
    };
    let out = GenerationOutput {
        fs: &fs,
        policy: OverwritePolicy::SafeUpdate,
        grant: &grant,
        dry_run: false,
    };
    let r = GenerationEngine::execute(&plan, &eng, &ctx, &out);
    assert!(!r.success, "覆盖用户区应失败");
    assert_eq!(
        fs.read(Path::new("src/main.rs")).unwrap().unwrap(),
        b"USER CODE KEEP"
    );
    assert_eq!(
        fs.read(Path::new("config.toml")).unwrap().unwrap(),
        b"USER CFG"
    );
}
