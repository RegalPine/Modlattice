//! artifact_id 关联正确性（B06 第 4 条：拓扑顺序变化不改变 artifact 对应）。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::Path;

use modlattice_generation::engine::{GenerationEngine, GenerationOutput};
use modlattice_generation::io::RootedFs;
use modlattice_generation::planner::{GenerationPlan, PlannedArtifact};
use modlattice_generation::template::{MiniJinjaEngine, TemplateEngine};
use modlattice_generation::writer::{OverwritePolicy, WriteGrant};
use modlattice_prototype::PrototypeVersion;

fn artifact(id: &str, path: &str, deps: &[&str]) -> PlannedArtifact {
    PlannedArtifact {
        artifact_id: id.into(),
        target_path: path.into(),
        template_ref: format!("t-{id}"),
        ownership: "GENERATED".into(),
        depends_on: deps.iter().map(|s| (*s).to_string()).collect(),
    }
}

/// 声明顺序与拓扑顺序不同，渲染结果必须仍按 artifact_id 精确对应到各自文件。
#[test]
fn topological_reorder_keeps_artifact_content_binding() {
    // 声明顺序 A, B, C；但 A 依赖 C，故拓扑序把 C 排在 A 之前。
    let plan = GenerationPlan {
        plan_id: "plan-1".into(),
        request_id: "req-1".into(),
        prototype_version: PrototypeVersion::parse("1.0.0").unwrap(),
        artifacts: vec![
            artifact("A", "a.txt", &["C"]),
            artifact("B", "b.txt", &[]),
            artifact("C", "c.txt", &[]),
        ],
        plan_hash: "h".into(),
        created_at: modlattice_kernel::Timestamp::now_utc(),
    };

    let engine = MiniJinjaEngine::new();
    // 每个模板产出与 artifact 唯一绑定的内容。
    engine.add_template("t-A", "content-of-A").unwrap();
    engine.add_template("t-B", "content-of-B").unwrap();
    engine.add_template("t-C", "content-of-C").unwrap();

    // 校验拓扑序确实把 C 提前于 A（否则本测试无意义）。
    let order = plan.topological_order().unwrap();
    let pos = |id: &str| order.iter().position(|x| x == id).unwrap();
    assert!(
        pos("C") < pos("A"),
        "拓扑序应把被依赖的 C 排在 A 前: {order:?}"
    );

    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let grant = WriteGrant::generated(None);
    let out = GenerationOutput {
        fs: &fs,
        policy: OverwritePolicy::SafeUpdate,
        grant: &grant,
        dry_run: false,
    };
    let result = GenerationEngine::execute(&plan, &engine, &BTreeMap::new(), &out);
    assert!(result.success, "{:?}", result.errors);

    // 每个文件的内容必须来自自己 artifact_id 的模板，而不是按位置错配。
    assert_eq!(
        fs.read(Path::new("a.txt")).unwrap().unwrap(),
        b"content-of-A"
    );
    assert_eq!(
        fs.read(Path::new("b.txt")).unwrap().unwrap(),
        b"content-of-B"
    );
    assert_eq!(
        fs.read(Path::new("c.txt")).unwrap().unwrap(),
        b"content-of-C"
    );
}

/// 若某 artifact 缺渲染结果（映射缺失），不得把别的内容错配过去。
#[test]
fn missing_render_for_one_artifact_is_reported_not_misbound() {
    let plan = GenerationPlan {
        plan_id: "plan-2".into(),
        request_id: "req-2".into(),
        prototype_version: PrototypeVersion::parse("1.0.0").unwrap(),
        artifacts: vec![artifact("X", "x.txt", &[]), artifact("Y", "y.txt", &[])],
        plan_hash: "h".into(),
        created_at: modlattice_kernel::Timestamp::now_utc(),
    };
    let engine = MiniJinjaEngine::new();
    engine.add_template("t-X", "content-of-X").unwrap();
    // 故意不注册 t-Y：Y 渲染失败。

    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let grant = WriteGrant::generated(None);
    let out = GenerationOutput {
        fs: &fs,
        policy: OverwritePolicy::SafeUpdate,
        grant: &grant,
        dry_run: false,
    };
    let result = GenerationEngine::execute(&plan, &engine, &BTreeMap::new(), &out);
    assert!(!result.success, "Y 渲染失败应整体不成功");
    // X 应成功且内容正确；Y 不应把 X 的内容错配过去。
    assert_eq!(
        fs.read(Path::new("x.txt")).unwrap().unwrap(),
        b"content-of-X"
    );
    assert_eq!(
        fs.kind(Path::new("y.txt")).unwrap(),
        modlattice_generation::io::TargetKind::Missing
    );
}
