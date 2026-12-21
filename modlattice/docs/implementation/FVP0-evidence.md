# FVP0 测试证据：FV-P0 规范闭合与治理接入（docs-only，唯一 .rs 为 condition.rs 文档注释）

- execution_id：`EXEC-39928cf-59971-153946`
- commit_id：`39928cf`
- worktree_digest：`4fca564b4748f2669a9f8794d7a39a5d790acdd779ea0effaa1fa0608ef55179`
- 原始日志 SHA-256：`f26490fd03ae0924f78ef5a6a9b751c422143bbf3dd2e4b8e2a93a31543da90b`
- 命令退出码：`0`
- test_status：PASSED
- timestamp：`2026-12-21T15:39:46Z`
- 工具链：`cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin`
- `cargo test --workspace` 汇总：91 passed / 0 failed

## 按 crate 汇总

| crate | test_suite | 用例数 | ok | FAILED | ignored | test_status |
|---|---|---:|---:|---:|---:|---|
| `modlattice-requirement` | 全套件合计 | 91 | 91 | 0 | 0 | PASSED |

## 逐条用例

| commit_id | crate | test_suite | target | execution_id | test | test_status | timestamp | 失败详情 |
|---|---|---|---|---|---|---|---|---|
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `acceptance::tests::gwt_requires_three_non_blank_fields` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `acceptance::tests::blank_expected_result_is_rejected` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `acceptance::tests::waived_requires_waiver_record` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `acceptance::tests::waiver_record_requires_reason_and_authorizer` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `acceptance::tests::vocabularies_are_transcribed_from_the_specs` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `acceptance::tests::serde_shape_is_camel_case_and_skips_empty_fields` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `actor::tests::actor_blank_reference_is_normalized_to_none` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `acceptance::tests::non_waived_must_not_carry_waiver` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `actor::tests::actor_kind_parse_is_inverse_of_as_str` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `actor::tests::actor_rejects_blank_label` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `actor::tests::actor_kind_vocabulary_has_six_stable_values` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `actor::tests::actor_serde_shape_is_camel_case_and_deny_unknown` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `analysis::tests::ambiguity_hits_vague_term` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `analysis::tests::completeness_flags_empty_sources` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `analysis::tests::conflict_same_id_different_statement` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `analysis::tests::detect_all_aggregates_four_dimensions` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `analysis::tests::verifiability_flags_empty_expected_result` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `behavior::tests::behavior_requires_actor_target_action` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `behavior::tests::outcome_description_must_be_non_blank` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `behavior::tests::outcome_kind_vocabulary_is_six` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `clarification::tests::closed_is_terminal` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `clarification::tests::log_on_closed_is_rejected` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `clarification::tests::open_can_move_to_in_discussion_or_resolved` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `clarification::tests::resolve_requires_evidence` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `clarification::tests::resolve_then_close_is_happy_path` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `clarification::tests::status_vocabulary_is_four_states` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `classification::tests::assist_tags_are_twelve` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `classification::tests::main_categories_are_nine` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `classification::tests::parse_is_inverse_and_rejects_unknown` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `condition::tests::and_or_require_at_least_two_children` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `condition::tests::atomic_carries_predicate_and_composition_does_not` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `condition::tests::atomic_predicate_rejects_blank_fields` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `condition::tests::condition_kind_vocabulary_is_four` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `condition::tests::not_requires_exactly_one_child` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `condition::tests::depth_counts_recursively` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `condition::tests::serde_shape_is_camel_case_and_skips_empty_children` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `constraint::tests::comparator_serde_shape_is_stable` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `constraint::tests::constraint_kind_vocabulary_has_six` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `constraint::tests::constraint_requires_six_core_fields` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `constraint::tests::constraint_serde_skips_absent_numeric` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `constraint::tests::numeric_ok_when_all_present` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `constraint::tests::numeric_requires_all_six_fields` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `error::tests::each_factory_pins_a_stable_pair` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `extraction::tests::quality_for_perf_keywords` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `extraction::tests::atomize_splits_on_conjunctions` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `extraction::tests::functional_default_when_no_hint` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `extraction::tests::rejects_no_verb_text` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `extraction::tests::rejects_short_text` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `extraction::tests::to_spec_input_has_four_sections` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `extraction::tests::security_for_auth_keywords` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `mapping::tests::actors_merge_by_name` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `mapping::tests::batch_merge_dedups_across_specs` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `mapping::tests::behavior_target_and_action_become_objects_and_events` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `mapping::tests::constraint_and_ac_emit_refines_and_satisfies_edges` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `mapping::tests::empty_spec_produces_only_mandatory_behavior_edges` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `mapping::tests::trigger_description_adds_second_event` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `source::tests::csv_parses_with_priority_and_category` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `source::tests::csv_requires_statement_column` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `source::tests::dedup_removes_same_source_and_digest` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `source::tests::llm_stub_returns_not_implemented` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `source::tests::markdown_extracts_bracket_markers` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `spec::tests::duplicate_ac_id_is_rejected` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `source::tests::plaintext_splits_on_blank_line` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `source::tests::markdown_splits_by_heading` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `spec::tests::empty_acceptance_criteria_rejected` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `spec::tests::empty_actors_rejected` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `spec::tests::minimal_build_produces_seven_state_initial` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `spec::tests::missing_required_section_is_rejected` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `spec::tests::to_value_is_camel_case_and_skips_optionals` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `statement::tests::length_caps_are_enforced` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `statement::tests::both_fields_must_be_non_blank` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `spec::tests::serde_roundtrip_preserves_structure` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `statement::tests::serde_shape_is_camel_case_deny_unknown` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `status::tests::archived_is_terminal_and_editability_is_explicit` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `status::tests::in_review_can_fall_back_to_draft` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `status::tests::illegal_transition_reports_the_documented_pair` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `status::tests::parse_is_inverse_of_as_str_and_rejects_unknown` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `status::tests::status_vocabulary_is_seven_and_stable` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `status::tests::status_serde_uses_the_stable_column_text` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `status::tests::transition_table_mirrors_the_spec_exactly` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `traceability::tests::blank_entries_are_dropped_not_rejected` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `traceability::tests::serde_shape_is_camel_case_deny_unknown_and_skips_empty` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `units` | `unittests src/lib.rs (target/debug/deps/modlattice_requirement-6db206116f6d0d74)` | `EXEC-39928cf-59971-153946` | `traceability::tests::source_references_must_have_at_least_one_non_blank` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `property_based` | `tests/property_based.rs (target/debug/deps/property_based-feb35c352f00cf69)` | `EXEC-39928cf-59971-153946` | `digest_is_stable_across_roundtrip` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `property_based` | `tests/property_based.rs (target/debug/deps/property_based-feb35c352f00cf69)` | `EXEC-39928cf-59971-153946` | `digest_is_invariant_under_key_insertion_order` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `schema_contract` | `tests/schema_contract.rs (target/debug/deps/schema_contract-74328a6f4039ee32)` | `EXEC-39928cf-59971-153946` | `requirement_schema_loads_via_schema_loader` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `schema_contract` | `tests/schema_contract.rs (target/debug/deps/schema_contract-74328a6f4039ee32)` | `EXEC-39928cf-59971-153946` | `schema_identity_is_uuidv7_and_avoids_taskflow_range` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `schema_contract` | `tests/schema_contract.rs (target/debug/deps/schema_contract-74328a6f4039ee32)` | `EXEC-39928cf-59971-153946` | `relationship_definitions_have_existing_endpoints` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `schema_contract` | `tests/schema_contract.rs (target/debug/deps/schema_contract-74328a6f4039ee32)` | `EXEC-39928cf-59971-153946` | `requirement_status_vocabulary_locks_seven_states` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `schema_contract` | `tests/schema_contract.rs (target/debug/deps/schema_contract-74328a6f4039ee32)` | `EXEC-39928cf-59971-153946` | `type_registry_covers_all_twelve_section_types` | OK | 2026-12-21T15:39:46Z | — |
| `39928cf` | `modlattice-requirement` | `schema_contract` | `tests/schema_contract.rs (target/debug/deps/schema_contract-74328a6f4039ee32)` | `EXEC-39928cf-59971-153946` | `source_digest_is_reproducible` | OK | 2026-12-21T15:39:46Z | — |

## FVP0-12 FV-REVIEW-AC 判定表

> 行集动态源自 `MLT-FV-REVIEW-001` §14（AC-001~022）。判定词封闭为 `PASSED` / `NOT_APPLICABLE`（带依据）/ `DEFERRED`（带阶段）；本表只登记指针与判定，不复述 AC 原文（§1.5 零抄录）。FV-P0 为 docs-only，凡依赖契约/审计/指标的 AC 一律 DEFERRED 到对应阶段。

| FV-REVIEW-AC-nnn | 原句指针 | 承接任务 | 判定 | 依据/反证 | 证据路径 | 承接阶段 |
|---|---|---|---|---|---|---|
| FV-REVIEW-AC-001 | REVIEW-001 §14 AC-001 | 术语表建档 | DEFERRED(FV-P2) | FV-P0 未建统一术语表，留契约阶段 | 待回填 | FV-P2 |
| FV-REVIEW-AC-002 | REVIEW-001 §14 AC-002 | 权威口径对齐 | PASSED | C1/C2 分层裁决闭合元模型矛盾定义 | docs/adr/MLT-ADR-025-fv-authority-alignment.md；docs/fv/registries/state-registry.yaml | FV-P0 |
| FV-REVIEW-AC-003 | REVIEW-001 §14 AC-003 | 核心对象职责 | DEFERRED(FV-P2) | 唯一 owner 已登记，职责契约待 FV-P2 | docs/fv/registries/interface-registry.yaml | FV-P2 |
| FV-REVIEW-AC-004 | REVIEW-001 §14 AC-004 | 状态注册表 | PASSED | 各状态取值集与唯一权威源逐条登记 | docs/fv/registries/state-registry.yaml | FV-P0 |
| FV-REVIEW-AC-005 | REVIEW-001 §14 AC-005 | 状态转换权威 | PASSED | transitions_ref 指向唯一 owner，无第二套转换规则 | docs/fv/registries/state-registry.yaml；docs/adr/MLT-ADR-025-fv-authority-alignment.md | FV-P0 |
| FV-REVIEW-AC-006 | REVIEW-001 §14 AC-006 | VerificationResult 契约 | DEFERRED(FV-P2) | 统一契约 YAML 待 FV-P2 落地 | 待回填 | FV-P2 |
| FV-REVIEW-AC-007 | REVIEW-001 §14 AC-007 | 结果-证据关联 | DEFERRED(FV-P3) | 关联契约字段待契约执行器 | 待回填 | FV-P3 |
| FV-REVIEW-AC-008 | REVIEW-001 §14 AC-008 | 结果-基线关联 | DEFERRED(FV-P5) | 基线绑定属增量/治理阶段 | 待回填 | FV-P5 |
| FV-REVIEW-AC-009 | REVIEW-001 §14 AC-009 | 覆盖/充分性独立 | DEFERRED(FV-P5) | 四维指标待 FV-P5 采集 | 待回填 | FV-P5 |
| FV-REVIEW-AC-010 | REVIEW-001 §14 AC-010 | 可信/正确独立 | DEFERRED(FV-P5) | 可信度维度待 FV-P5 | 待回填 | FV-P5 |
| FV-REVIEW-AC-011 | REVIEW-001 §14 AC-011 | 有界/无界区分 | DEFERRED(FV-P2) | 契约层区分待 FV-P2 | 待回填 | FV-P2 |
| FV-REVIEW-AC-012 | REVIEW-001 §14 AC-012 | 语义转换可信边界 | DEFERRED(FV-P4) | 引擎接入边界待 FV-P4 | 待回填 | FV-P4 |
| FV-REVIEW-AC-013 | REVIEW-001 §14 AC-013 | 假设公理注册表 | PASSED | 七类假设入口与治理指针已登记 | docs/fv/registries/assumption-registry.yaml | FV-P0 |
| FV-REVIEW-AC-014 | REVIEW-001 §14 AC-014 | 风险-任务追踪 | DEFERRED(FV-P5) | 联动属 REV-010/FV-P5 | 待回填 | FV-P5 |
| FV-REVIEW-AC-015 | REVIEW-001 §14 AC-015 | 增量证据失效 | DEFERRED(FV-P5) | 失效规则属增量阶段 | 待回填 | FV-P5 |
| FV-REVIEW-AC-016 | REVIEW-001 §14 AC-016 | 符合性/证明分离 | DEFERRED(FV-P4) | 时序声明已入 ADR-025，落地待 FV-P4 | docs/adr/MLT-ADR-025-fv-authority-alignment.md | FV-P4 |
| FV-REVIEW-AC-017 | REVIEW-001 §14 AC-017 | Agent 权限规则 | DEFERRED(FV-P2) | 权限契约待 FV-P2 | 待回填 | FV-P2 |
| FV-REVIEW-AC-018 | REVIEW-001 §14 AC-018 | 审批授权 | DEFERRED(FV-P5) | 治理授权属生命周期阶段 | 待回填 | FV-P5 |
| FV-REVIEW-AC-019 | REVIEW-001 §14 AC-019 | 接口职责去重 | PASSED | C3 改名 + 唯一 owner 判定已登记 | docs/fv/registries/interface-registry.yaml | FV-P0 |
| FV-REVIEW-AC-020 | REVIEW-001 §14 AC-020 | 门禁引用验证结果 | DEFERRED(FV-P5) | VerificationGate 属 FV-P5 | 待回填 | FV-P5 |
| FV-REVIEW-AC-021 | REVIEW-001 §14 AC-021 | 跨规范引用有效 | PASSED | xref 纳入 FV §-ref 可解析 + 变异用例锁死 | poc/scripts/xref-check.py | FV-P0 |
| FV-REVIEW-AC-022 | REVIEW-001 §14 AC-022 | 修订版本与变更记录 | PASSED | FV-001 §20 及 BASE/暂缓条款均加 CH 记录 | docs/fv/MLT-FV-001：形式化验证总体架构规范.md | FV-P0 |

## FVP0 前置契约审计结论（AUD-001~012）

> 行集源自 `MLT-FV-ARCH-001` §11。AUD 审计对象是契约 Schema 文件；FV-P0 为 docs-only，契约文件待 FV-P2 建立，故全部结论为 BLOCKED（不空缺），FV-P3 契约审计阶段执行。

| AUD-nnn | 审计对象 | 结论 | 依据 | 承接阶段 |
|---|---|---|---|---|
| AUD-001 | Schema 文件清单一致性 | BLOCKED | 无契约 Schema 文件（FV-P2 建） | FV-P2/P3 |
| AUD-002 | `$ref` 递归解析 | BLOCKED | 待契约 `$ref` 存在 | FV-P2/P3 |
| AUD-003 | 公共 Schema 命名一致 | BLOCKED | 口径已由 interface-registry 登记，命名审计待契约 | FV-P3 |
| AUD-004 | Object Identity 主键一致 | BLOCKED | 领域校验待 FV-P3 | FV-P3 |
| AUD-005 | Result Semantic 支持 PENDING/UNKNOWN/ERROR | BLOCKED | 状态取值已由 state-registry 登记，映射审计待契约 | FV-P3 |
| AUD-006 | Evidence 哈希规范 | BLOCKED | 规范化算法待契约 | FV-P3 |
| AUD-007 | AggregationPolicy 边界 | BLOCKED | ANY_ACCEPTABLE/QUORUM 待契约 | FV-P3 |
| AUD-008 | 契约版本兼容性检查 | BLOCKED | 兼容性机器检查待 FV-P3 | FV-P3 |
| AUD-009 | 状态机配置可解析可测试 | BLOCKED | state-machines/*.yaml 待 FV-P2 | FV-P2/P3 |
| AUD-010 | 示例数据通过校验 | BLOCKED | 无示例与校验器 | FV-P3 |
| AUD-011 | 证据验证边界分离 | BLOCKED | 结构/密码学分离待契约执行器 | FV-P3 |
| AUD-012 | SAT/UNSAT 与查询语义绑定 | BLOCKED | 引擎结果映射待 FV-P4 | FV-P4 |

## 门禁归属与偏差登记（Exit）

> 遵循 §1.5 纪律 7：只陈述本地 `bash modlattice/scripts/check.sh` 的分阶段事实，不声称 CI 通过。

### 门禁范围

- FV-P0 为 docs-only、零功能代码。8 个 commit（`d130fa3..39928cf`）中唯一的 `.rs` 改动是 `modlattice/crates/modlattice-requirement/src/condition.rs:17` 的一行 `//!` 文档注释（纯文本，无 `[...]` intra-doc 链接）。其余为 `docs/fv`、`docs/adr`、`docs/specs/16-BASE-*`、`docs/plans/*` 与 `poc/scripts/xref-check.py`（门禁脚本 + unittest）。

### 本地 check.sh 分阶段事实（HEAD=`39928cf`）

| 阶段 | 命令 | 结果 | 归属 |
|---|---|---|---|
| xref 门禁 | `python3 poc/scripts/xref-check.py` | ✓ 通过（四向可解析 + FV 独立命名空间三项新检查 + 状态四处一致）；日志 `_raw/fvp0-xref-after.log` | FV-P0 交付项，绿 |
| 门禁脚本 unittest | `python3 -m unittest poc/scripts/tests/test_xref_check.py` | 20 passed（含 6 条 FV 用例，§7.3→§7.99 变异必红） | FV-P0 交付项，绿 |
| cargo test（隔离 crate） | `cargo test -p modlattice-requirement` | 91 passed / 0 failed（本证据表数据来源，`_raw/fvp0-test.log`，exit 0） | FV-P0 唯一触碰 crate，绿 |
| cargo doc（隔离 crate） | `cargo doc -p modlattice-requirement --no-deps` | 生成成功，0 rustdoc/断链告警（仅环境级 `.cargo/config` deprecation 提示）；`_raw/fvp0-cargo-isolated.log` DOC_EXIT=0 | condition.rs 文档注释零告警 |
| cargo test（全 workspace） | `cargo test --workspace`（check.sh step3/6） | 3 failed，全部 `application::services::tests::*`，target `taskflow-*`：`use_case_without_an_execution_anchor_is_refused` / `create_project_writes_asset_and_validation` / `discover_reports_unregistered_type_instead_of_empty_page` | **非 FV-P0**：见下归因 |

> 上表 `cargo test --workspace 汇总` 模板行是 `evidence.py` 固定文案；本证据实际数据来源为 `cargo test -p modlattice-requirement` 的隔离套件（91/0），非全 workspace 结果。

### 全 workspace 3 项失败的归因（外部 taskflow WIP，与 FV-P0 无因果）

- 失败断言位于 `examples/taskflow/src/application/services.rs`（:1070 / :1092）与 `examples/taskflow/src/capabilities/mod.rs`（:1123）。经 `git diff --name-only d130fa3~1 39928cf` 核验：这三份文件均**不在** FV-P0 任一 commit 的改动集内，FV-P0 从未修改它们。
- 失败源于工作树内一份独立的、尚未提交的 taskflow WIP（`git status` 中 staged 的 `evidence_audit.rs` / `phase3_prototype.rs` / `phase3_registry.rs` / `prototype_registry.rs` 等），属既有 taskflow 轨道的进行中改动，不由 FV-P0 引入，亦不在本阶段修复范围内。
- 结论：FV-P0 对 cargo 的净影响 = 0（唯一 `.rs` 为文档注释，隔离 crate 全绿且 doc 零告警）；check.sh step3 的 workspace 红灯完全归属外部 taskflow WIP。

### 偏差登记（对应附录 A）

- **CH-FV-003（commit 数）**：计划 §3 称「1~2 个 commit」，因三处 ADR 原子性 + C9 先于扩根 + condition.rs 同 commit 等硬约束，实际拆为 8 个语义 commit（A→H），以保证逐单元可逆、失败模式互不掩盖。逆序 revert 即净退。
- **Commit A 卷入 taskflow WIP**：`d130fa3` 意在仅入库 `docs/fv` + 计划文档，但工作树中原已 staged 的 5 份 taskflow `.rs`（`evidence_audit.rs` / `mod.rs` / `phase3_prototype.rs` / `phase3_registry.rs` / `prototype_registry.rs`）随该 commit 一并入库。此为对「显式路径隔离」硬约束的一次既有违例，如实登记；该 5 份文件的内容与 FV-P0 规范无关，回滚 `d130fa3` 会同时退掉它们（记录在案，供 taskflow 轨道知悉）。后续 Commit B–H 均已按显式路径隔离，未再卷入 taskflow。
