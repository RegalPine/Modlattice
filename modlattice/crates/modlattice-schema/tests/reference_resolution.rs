//! 引用解析（MLT-IMPL-05 §8）。
//!
//! §8 的验收面是「五问各有答案」+「NotFound 与权限拒绝是不同语义」+
//! 「阶段 1 只做 Model / Schema 两类」。三条都要拿可观察事实：
//! 五问必须映射到五个互不相同的失败码/分类，而不是统一成一句「解析失败」。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use modlattice_kernel::error::{ErrorCategory, code};
use modlattice_schema::{
    DirectoryEntry, DirectoryReferenceResolver, FORBIDDEN_LATEST, ReferenceKind, ReferenceOutcome,
    ReferenceProblem, ReferenceRequest, ReferenceResolver, ResolvedTarget, parse_reference,
};

fn uuid(tail: u8) -> String {
    // 末段必须恰好 12 个十六进制位（`tail` 占 2 位 + 10 个零）。
    format!("00000000-0000-4000-8000-{tail:02x}0000000000")
}

fn model_pin() -> String {
    format!("model://{}?revision={}", uuid(1), uuid(2))
}

fn schema_pin() -> String {
    format!("schema://{}?version=1.0.0", uuid(3))
}

fn resolve(text: &str, request: ReferenceRequest) -> ReferenceOutcome {
    let reference = parse_reference(text).unwrap();
    DirectoryReferenceResolver::new()
        .with_entry(&reference, DirectoryEntry::available(None))
        .resolve(&request)
}

#[test]
fn only_model_and_schema_references_are_supported_in_stage_one() {
    // §8 末段：首期只做两类；其余三类必须显式承认「未实现」，
    // 退化成 NotFound 会被读成「目标不存在」，那是错误的事实陈述。
    assert_eq!(
        ReferenceKind::ALL
            .iter()
            .map(|kind| (kind.as_str(), kind.is_supported()))
            .collect::<Vec<_>>(),
        vec![
            ("MODEL", true),
            ("REQUIREMENT", false),
            ("SCHEMA", true),
            ("PROTOTYPE", false),
            ("PROJECT", false),
        ]
    );
    for outside in ["requirement", "prototype", "project"] {
        let text = format!("{outside}://{}", uuid(4));
        let parsed = parse_reference(&text).unwrap();
        assert!(!parsed.kind().is_supported());
        let outcome = DirectoryReferenceResolver::new().resolve(&ReferenceRequest::new(parsed));
        assert_eq!(
            outcome,
            ReferenceOutcome::Unresolvable(ReferenceProblem::UnsupportedKind)
        );
        // 语义是「不实现」= 兼容性缺口，不是「找不到」。
        let error = ReferenceProblem::UnsupportedKind.error(&text);
        assert_eq!(error.category, ErrorCategory::Compatibility);
        assert_eq!(error.code, code::INCOMPATIBLE_ASSET);
    }
}

#[test]
fn a_pinned_reference_resolves_to_a_target_carrying_kind_and_identity() {
    // 问 1「引用是否指向正式元素」：基于稳定 ID，不依赖名称。
    let outcome = resolve(
        &model_pin(),
        ReferenceRequest::new(parse_reference(&model_pin()).unwrap()),
    );
    assert!(outcome.is_resolved());
    let target = outcome.target().unwrap();
    assert_eq!(target.kind, ReferenceKind::Model);
    assert_eq!(target.identity, uuid(1));
    // 成功路径的分类语义不得被复用：Resolved 与 Unresolvable 是两个分支，无第三种。
    let schema = parse_reference(&schema_pin()).unwrap();
    let resolved = DirectoryReferenceResolver::new()
        .with_entry(&schema, DirectoryEntry::available(None))
        .resolve(&ReferenceRequest::new(schema.clone()));
    assert_eq!(
        resolved,
        ReferenceOutcome::Resolved(ResolvedTarget {
            kind: ReferenceKind::Schema,
            identity: uuid(3),
            workspace_id: None,
        })
    );
}

#[test]
fn missing_target_and_denied_access_are_different_facts() {
    // §8 明写：NotFound 与权限拒绝保持不同语义。合成一个码会让上层无法判断
    // 「该提示用户资源不存在」还是「该提示无权访问」。
    let model = parse_reference(&model_pin()).unwrap();
    let not_found =
        DirectoryReferenceResolver::new().resolve(&ReferenceRequest::new(model.clone()));
    assert_eq!(
        not_found,
        ReferenceOutcome::Unresolvable(ReferenceProblem::Missing)
    );

    let forbidden = DirectoryEntry {
        workspace_id: None,
        accessible: false,
        version_available: true,
    };
    let denied = DirectoryReferenceResolver::new()
        .with_entry(&model, forbidden)
        .resolve(&ReferenceRequest::new(model.clone()));
    assert_eq!(
        denied,
        ReferenceOutcome::Unresolvable(ReferenceProblem::Inaccessible)
    );

    let missing_error = ReferenceProblem::Missing.error(&model_pin());
    let denied_error = ReferenceProblem::Inaccessible.error(&model_pin());
    assert_eq!(missing_error.category, ErrorCategory::NotFound);
    assert_eq!(missing_error.code, code::RESOURCE_NOT_FOUND);
    assert_eq!(denied_error.category, ErrorCategory::Authorization);
    assert_eq!(denied_error.code, code::AUTHORIZATION_DENIED);
    assert_ne!(missing_error.category, denied_error.category);
}

#[test]
fn the_five_questions_have_five_distinct_answers() {
    // 五问 → 五个不同问题项，且各自的分类/码互不撞车（除 §8 有意合并的两项外）。
    let problems = [
        ReferenceProblem::Missing,
        ReferenceProblem::Inaccessible,
        ReferenceProblem::VersionMismatch,
        ReferenceProblem::CrossWorkspaceDenied,
        ReferenceProblem::Cyclic,
        ReferenceProblem::UnsupportedKind,
    ];
    let categories: Vec<ErrorCategory> = problems.iter().map(|p| p.failure().category()).collect();
    assert_eq!(
        categories,
        vec![
            ErrorCategory::NotFound,
            ErrorCategory::Authorization,
            ErrorCategory::NotFound,
            ErrorCategory::Authorization,
            ErrorCategory::Compatibility,
            ErrorCategory::Compatibility,
        ]
    );
    // 每个问题都回指 §8 的一条具体提问，不存在「未知原因」。
    for problem in problems {
        assert!(!problem.question().is_empty(), "{problem:?} 缺少五问对照");
    }
    // 版本不匹配与目标不存在虽同属 NotFound 分类，但稳定码场景不同，
    // 消息里必须点出「版本」，否则调用方会以为整件资产缺失。
    let version = ReferenceProblem::VersionMismatch.error(&schema_pin());
    let missing = ReferenceProblem::Missing.error(&schema_pin());
    assert_eq!(version.code, missing.code);
    assert_ne!(version.message, missing.message);
}

#[test]
fn unpinned_or_unparsable_references_are_refused_at_parse_time() {
    // 引用语法本身就把「未钉定」挡在解析阶段：没有 revision/version 就构造不出引用。
    for bad in [
        format!("model://{}", uuid(1)),
        format!("model://{}?revision={}", uuid(1), FORBIDDEN_LATEST),
        format!("model://{}?version={}", uuid(1), FORBIDDEN_LATEST),
        format!("schema://{}?version={}", uuid(3), FORBIDDEN_LATEST),
        format!("schema://{}", uuid(3)),
        "model://不是UUID?revision=00000000-0000-4000-8000-000000000002".to_string(),
        "scheme://x".to_string(),
        "随便一段文本".to_string(),
    ] {
        let error = parse_reference(&bad).expect_err("未钉定或非法引用必须被拒");
        assert_eq!(error.category, ErrorCategory::Validation, "{bad}");
        assert_eq!(error.code, code::INVALID_ARGUMENT, "{bad}");
    }
    // 反向确认：钉定形态可解析。
    assert!(parse_reference(&model_pin()).is_ok());
    assert!(parse_reference(&schema_pin()).is_ok());
}

#[test]
fn cross_workspace_references_need_an_explicit_grant() {
    // 跨域许可由上层授权决策给出，解析器不得自行放宽（否则 §8 的判定形同虚设）。
    let here = common::workspace_id(1);
    let there = common::workspace_id(2);
    let model = parse_reference(&model_pin()).unwrap();
    let entry = DirectoryEntry::available(Some(there));

    let denied = DirectoryReferenceResolver::new()
        .with_entry(&model, entry.clone())
        .resolve(&ReferenceRequest::new(model.clone()).in_workspace(here));
    assert_eq!(
        denied,
        ReferenceOutcome::Unresolvable(ReferenceProblem::CrossWorkspaceDenied)
    );

    let allowed = DirectoryReferenceResolver::new()
        .with_entry(&model, entry)
        .resolve(
            &ReferenceRequest::new(model.clone())
                .in_workspace(here)
                .allow_cross_workspace(true),
        );
    assert!(allowed.is_resolved());
    assert_eq!(allowed.target().unwrap().workspace_id, Some(there));

    // 全局资产（workspace 为 None）不受跨域闸门约束。
    let global = DirectoryReferenceResolver::new()
        .with_entry(&model, DirectoryEntry::available(None))
        .resolve(&ReferenceRequest::new(model).in_workspace(here));
    assert!(global.is_resolved());
}

#[test]
fn a_cycle_in_the_reference_chain_is_detected_before_existence() {
    // 成环时不再报告存在性：把环伪装成「找不到」会误导排查方向。
    let text = model_pin();
    let reference = parse_reference(&text).unwrap();
    let resolver =
        DirectoryReferenceResolver::new().with_entry(&reference, DirectoryEntry::available(None));
    let outcome =
        resolver.resolve(&ReferenceRequest::new(reference.clone()).visited(vec![text.clone()]));
    assert_eq!(
        outcome,
        ReferenceOutcome::Unresolvable(ReferenceProblem::Cyclic)
    );
    assert_eq!(
        ReferenceProblem::Cyclic.error(&text).code,
        code::INCOMPATIBLE_ASSET
    );
    // 空链时同一引用可以正常解析，证明拦截来自环检测而非目录缺失。
    let fresh = DirectoryReferenceResolver::new()
        .with_entry(&reference, DirectoryEntry::available(None))
        .resolve(&ReferenceRequest::new(parse_reference(&text).unwrap()));
    assert!(fresh.is_resolved());
}

#[test]
fn a_missing_pinned_revision_is_reported_as_version_unavailable() {
    // 问 3「钉定的版本/修订是否可用」：目标存在但钉的版本已撤回，不能报成「没有这个模型」。
    let model = parse_reference(&model_pin()).unwrap();
    let entry = DirectoryEntry {
        workspace_id: None,
        accessible: true,
        version_available: false,
    };
    let outcome = DirectoryReferenceResolver::new()
        .with_entry(&model, entry)
        .resolve(&ReferenceRequest::new(model));
    assert_eq!(
        outcome,
        ReferenceOutcome::Unresolvable(ReferenceProblem::VersionMismatch)
    );
    let error = ReferenceProblem::VersionMismatch.error(&model_pin());
    assert_eq!(error.code, code::RESOURCE_NOT_FOUND);
    assert_eq!(error.path.as_deref(), Some("$.reference"));
}

#[test]
fn the_empty_directory_resolves_nothing_yet_reports_no_panic() {
    // 端口空实现必须可用作 F5 的对照基线（同形状、不同数据来源）。
    let resolver = DirectoryReferenceResolver::new();
    assert!(resolver.is_empty());
    assert_eq!(resolver.len(), 0);
    for text in [model_pin(), schema_pin()] {
        let reference = parse_reference(&text).unwrap();
        assert!(
            !resolver
                .resolve(&ReferenceRequest::new(reference))
                .is_resolved()
        );
    }
}
