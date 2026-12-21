# FVP1 测试证据：FV-P1 验证引擎可行性探针

- execution_id：`EXEC-d868665-37038-190348`
- commit_id：`d868665`
- worktree_digest：`d145b40e3cd9824abc22430ad528a3faa7e56b60dd4ca3e7ffa23d5cbb9464fb`
- 原始日志 SHA-256：`07a4182a6fd4eddbc90ca45b8900b0bb2cea1758f3b140eade322780695343a5`
- 命令退出码：`0`
- test_status：PASSED
- timestamp：`2026-12-21T19:03:48Z`
- 工具链：`cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin`
- `cargo test --workspace` 汇总：137 passed / 0 failed

## 按 crate 汇总

| crate | test_suite | 用例数 | ok | FAILED | ignored | test_status |
|---|---|---:|---:|---:|---:|---|
| `poc-probe-common` | 全套件合计 | 4 | 4 | 0 | 0 | PASSED |
| `poc01-domain-core` | 全套件合计 | 14 | 14 | 0 | 0 | PASSED |
| `poc01-tracing-probe` | 全套件合计 | 1 | 1 | 0 | 0 | PASSED |
| `poc02-model-schema` | 全套件合计 | 17 | 17 | 0 | 0 | PASSED |
| `poc03-repo-diesel` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `poc03-repo-port` | 全套件合计 | 1 | 1 | 0 | 0 | PASSED |
| `poc03-repo-rusqlite` | 全套件合计 | 9 | 9 | 0 | 0 | PASSED |
| `poc03-repo-sqlx` | 全套件合计 | 1 | 1 | 0 | 0 | PASSED |
| `poc04-generation-spike` | 全套件合计 | 16 | 15 | 0 | 1 | PASSED |
| `poc05-agent-mcp-spike` | 全套件合计 | 14 | 12 | 0 | 2 | PASSED |
| `poc06-workspace-exec-spike` | 全套件合计 | 43 | 39 | 0 | 4 | PASSED |
| `poc07-z3-spike` | 全套件合计 | 4 | 4 | 0 | 0 | PASSED |
| `poc08-alloy-spike` | 全套件合计 | 8 | 8 | 0 | 0 | PASSED |
| `poc09-tlaplus-spike` | 全套件合计 | 5 | 5 | 0 | 0 | PASSED |
| `poc10-lean4-spike` | 全套件合计 | 5 | 5 | 0 | 0 | PASSED |

## 逐条用例

| commit_id | crate | test_suite | target | execution_id | test | test_status | timestamp | 失败详情 |
|---|---|---|---|---|---|---|---|---|
| `d868665` | `poc-probe-common` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc_probe_common-bc3feea2a14fa4fe)` | `EXEC-d868665-37038-190348` | `tests::quantile_matches_order_statistics` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc-probe-common` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc_probe_common-bc3feea2a14fa4fe)` | `EXEC-d868665-37038-190348` | `tests::runs_echo_and_captures_output` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc-probe-common` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc_probe_common-bc3feea2a14fa4fe)` | `EXEC-d868665-37038-190348` | `tests::missing_program_propagates_spawn_error` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc-probe-common` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc_probe_common-bc3feea2a14fa4fe)` | `EXEC-d868665-37038-190348` | `tests::timeout_is_enforced_on_sleep` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `application_service` | `tests/application_service.rs (poc/target/debug/deps/application_service-3a627e717784500c)` | `EXEC-d868665-37038-190348` | `create_model_rejects_invalid_before_persisting` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `application_service` | `tests/application_service.rs (poc/target/debug/deps/application_service-3a627e717784500c)` | `EXEC-d868665-37038-190348` | `create_model_composes_validation_identity_store_event` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `application_service` | `tests/application_service.rs (poc/target/debug/deps/application_service-3a627e717784500c)` | `EXEC-d868665-37038-190348` | `derived_identity_is_deterministic_across_calls` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `architecture` | `tests/architecture.rs (poc/target/debug/deps/architecture-9d3d36f4eafa1ec1)` | `EXEC-d868665-37038-190348` | `domain_core_has_no_infrastructure_dependencies` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `architecture` | `tests/architecture.rs (poc/target/debug/deps/architecture-9d3d36f4eafa1ec1)` | `EXEC-d868665-37038-190348` | `domain_core_source_does_not_reference_infrastructure` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `domain_rules` | `tests/domain_rules.rs (poc/target/debug/deps/domain_rules-e06f9e7df98e3d0f)` | `EXEC-d868665-37038-190348` | `empty_elements_is_locatable_validation_error` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `domain_rules` | `tests/domain_rules.rs (poc/target/debug/deps/domain_rules-e06f9e7df98e3d0f)` | `EXEC-d868665-37038-190348` | `duplicate_element_key_is_conflict_with_path` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `domain_rules` | `tests/domain_rules.rs (poc/target/debug/deps/domain_rules-e06f9e7df98e3d0f)` | `EXEC-d868665-37038-190348` | `empty_version_is_validation_error` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `domain_rules` | `tests/domain_rules.rs (poc/target/debug/deps/domain_rules-e06f9e7df98e3d0f)` | `EXEC-d868665-37038-190348` | `valid_model_passes` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `domain_rules` | `tests/domain_rules.rs (poc/target/debug/deps/domain_rules-e06f9e7df98e3d0f)` | `EXEC-d868665-37038-190348` | `identity_independent_of_element_insertion_order` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `error_taxonomy` | `tests/error_taxonomy.rs (poc/target/debug/deps/error_taxonomy-f71a67bd43a890f6)` | `EXEC-d868665-37038-190348` | `error_display_is_stable_and_locatable` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `error_taxonomy` | `tests/error_taxonomy.rs (poc/target/debug/deps/error_taxonomy-f71a67bd43a890f6)` | `EXEC-d868665-37038-190348` | `categories_are_exactly_eleven_matching_l1` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `event_serde` | `tests/event_serde.rs (poc/target/debug/deps/event_serde-80c2154e56d78467)` | `EXEC-d868665-37038-190348` | `event_tag_is_stable_screaming_snake` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-domain-core` | `event_serde` | `tests/event_serde.rs (poc/target/debug/deps/event_serde-80c2154e56d78467)` | `EXEC-d868665-37038-190348` | `event_roundtrip_serialization` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc01-tracing-probe` | `tracing_json` | `tests/tracing_json.rs (poc/target/debug/deps/tracing_json-359fb7234238f61c)` | `EXEC-d868665-37038-190348` | `emits_structured_json_with_fields` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `cross_reference` | `tests/cross_reference.rs (poc/target/debug/deps/cross_reference-0837b41e52a65c2e)` | `EXEC-d868665-37038-190348` | `malformed_reference_is_validation_error` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `cross_reference` | `tests/cross_reference.rs (poc/target/debug/deps/cross_reference-0837b41e52a65c2e)` | `EXEC-d868665-37038-190348` | `dangling_element_reference_is_not_found_with_path` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `cross_reference` | `tests/cross_reference.rs (poc/target/debug/deps/cross_reference-0837b41e52a65c2e)` | `EXEC-d868665-37038-190348` | `parse_and_resolve_cross_model_reference` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `cross_reference` | `tests/cross_reference.rs (poc/target/debug/deps/cross_reference-0837b41e52a65c2e)` | `EXEC-d868665-37038-190348` | `missing_target_model_reference_is_not_found` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `identity_content` | `tests/identity_content.rs (poc/target/debug/deps/identity_content-ed92ab18aa97702c)` | `EXEC-d868665-37038-190348` | `canonicalize_sorts_object_keys_recursively` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `identity_content` | `tests/identity_content.rs (poc/target/debug/deps/identity_content-ed92ab18aa97702c)` | `EXEC-d868665-37038-190348` | `id_is_not_derived_from_display_name` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `identity_content` | `tests/identity_content.rs (poc/target/debug/deps/identity_content-ed92ab18aa97702c)` | `EXEC-d868665-37038-190348` | `same_content_different_key_order_and_whitespace_yields_same_id` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `identity_content` | `tests/identity_content.rs (poc/target/debug/deps/identity_content-ed92ab18aa97702c)` | `EXEC-d868665-37038-190348` | `different_content_yields_different_id` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `schema_validation` | `tests/schema_validation.rs (poc/target/debug/deps/schema_validation-7e9803d9d81af1e4)` | `EXEC-d868665-37038-190348` | `engine_is_abstract_behind_trait` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `schema_validation` | `tests/schema_validation.rs (poc/target/debug/deps/schema_validation-7e9803d9d81af1e4)` | `EXEC-d868665-37038-190348` | `invalid_task_missing_status_yields_locatable_path` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `schema_validation` | `tests/schema_validation.rs (poc/target/debug/deps/schema_validation-7e9803d9d81af1e4)` | `EXEC-d868665-37038-190348` | `same_schema_validates_multiple_instances` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `schema_validation` | `tests/schema_validation.rs (poc/target/debug/deps/schema_validation-7e9803d9d81af1e4)` | `EXEC-d868665-37038-190348` | `unknown_element_type_rejected` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `version_compat` | `tests/version_compat.rs (poc/target/debug/deps/version_compat-93cd0c11597c4af8)` | `EXEC-d868665-37038-190348` | `binding_records_schema_id_and_version` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `version_compat` | `tests/version_compat.rs (poc/target/debug/deps/version_compat-93cd0c11597c4af8)` | `EXEC-d868665-37038-190348` | `compat_identical_schema_is_backward_compatible` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `version_compat` | `tests/version_compat.rs (poc/target/debug/deps/version_compat-93cd0c11597c4af8)` | `EXEC-d868665-37038-190348` | `compat_detects_new_required_field_as_breaking` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `version_compat` | `tests/version_compat.rs (poc/target/debug/deps/version_compat-93cd0c11597c4af8)` | `EXEC-d868665-37038-190348` | `unregistered_version_is_not_found_not_guessed` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc02-model-schema` | `version_compat` | `tests/version_compat.rs (poc/target/debug/deps/version_compat-93cd0c11597c4af8)` | `EXEC-d868665-37038-190348` | `historical_instance_keeps_its_own_version_semantics` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-diesel` | `conformance` | `tests/conformance.rs (poc/target/debug/deps/conformance-c0ba1a3c275cffdb)` | `EXEC-d868665-37038-190348` | `diesel_passes_conformance` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-diesel` | `conformance` | `tests/conformance.rs (poc/target/debug/deps/conformance-c0ba1a3c275cffdb)` | `EXEC-d868665-37038-190348` | `diesel_applies_pragmas_via_typed_options` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-port` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc03_repo_port-a6355be81e355bf3)` | `EXEC-d868665-37038-190348` | `hash::tests::stable_and_case_sensitive` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-rusqlite` | `backup` | `tests/backup.rs (poc/target/debug/deps/backup-65f40485fa68ab2b)` | `EXEC-d868665-37038-190348` | `snapshot_survives_primary_loss_and_restores_full_state` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-rusqlite` | `concurrency` | `tests/concurrency.rs (poc/target/debug/deps/concurrency-509fb67c08e05060)` | `EXEC-d868665-37038-190348` | `optimistic_contention_has_no_lost_update` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-rusqlite` | `concurrency` | `tests/concurrency.rs (poc/target/debug/deps/concurrency-509fb67c08e05060)` | `EXEC-d868665-37038-190348` | `concurrent_distinct_writes_succeed_under_wal` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-rusqlite` | `concurrency` | `tests/concurrency.rs (poc/target/debug/deps/concurrency-509fb67c08e05060)` | `EXEC-d868665-37038-190348` | `busy_timeout_controls_lock_waiting` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-rusqlite` | `conformance` | `tests/conformance.rs (poc/target/debug/deps/conformance-ae4e2ff2d032ddb4)` | `EXEC-d868665-37038-190348` | `rusqlite_passes_conformance` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-rusqlite` | `crash` | `tests/crash.rs (poc/target/debug/deps/crash-2d6f575329c60806)` | `EXEC-d868665-37038-190348` | `crash_after_t1_before_content_recovers_as_pending` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-rusqlite` | `crash` | `tests/crash.rs (poc/target/debug/deps/crash-2d6f575329c60806)` | `EXEC-d868665-37038-190348` | `crash_after_content_before_t2_recovers_idempotently` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-rusqlite` | `crash` | `tests/crash.rs (poc/target/debug/deps/crash-2d6f575329c60806)` | `EXEC-d868665-37038-190348` | `sigkill_after_t1_before_content_marks_pending_recovery` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-rusqlite` | `crash` | `tests/crash.rs (poc/target/debug/deps/crash-2d6f575329c60806)` | `EXEC-d868665-37038-190348` | `sigkill_after_content_before_t2_recovers_idempotently` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc03-repo-sqlx` | `conformance` | `tests/conformance.rs (poc/target/debug/deps/conformance-60b08bf56d0e9ca0)` | `EXEC-d868665-37038-190348` | `sqlx_passes_conformance` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `determinism` | `tests/determinism.rs (poc/target/debug/deps/determinism-00ca44fbf0bdeda4)` | `EXEC-d868665-37038-190348` | `minijinja_drops_trailing_newline_unless_configured` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `determinism` | `tests/determinism.rs (poc/target/debug/deps/determinism-00ca44fbf0bdeda4)` | `EXEC-d868665-37038-190348` | `render_failure_is_classified_as_dependency_error` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `determinism` | `tests/determinism.rs (poc/target/debug/deps/determinism-00ca44fbf0bdeda4)` | `EXEC-d868665-37038-190348` | `escaping_defaults_differ_and_must_be_pinned_per_candidate` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `determinism` | `tests/determinism.rs (poc/target/debug/deps/determinism-00ca44fbf0bdeda4)` | `EXEC-d868665-37038-190348` | `candidate_engines_agree_on_common_syntax_subset` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `determinism` | `tests/determinism.rs (poc/target/debug/deps/determinism-00ca44fbf0bdeda4)` | `EXEC-d868665-37038-190348` | `context_key_order_does_not_change_output` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `determinism` | `tests/determinism.rs (poc/target/debug/deps/determinism-00ca44fbf0bdeda4)` | `EXEC-d868665-37038-190348` | `every_candidate_engine_renders_identical_bytes_across_repeats` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `manifest_dry_run` | `tests/manifest_dry_run.rs (poc/target/debug/deps/manifest_dry_run-3eefc6e09d4e2ac3)` | `EXEC-d868665-37038-190348` | `manifest_parses_and_preserves_ownership` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `manifest_dry_run` | `tests/manifest_dry_run.rs (poc/target/debug/deps/manifest_dry_run-3eefc6e09d4e2ac3)` | `EXEC-d868665-37038-190348` | `manifest_rejects_unknown_field_zero_version_and_empty_outputs` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `manifest_dry_run` | `tests/manifest_dry_run.rs (poc/target/debug/deps/manifest_dry_run-3eefc6e09d4e2ac3)` | `EXEC-d868665-37038-190348` | `manifest_rejects_escaping_targets` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `manifest_dry_run` | `tests/manifest_dry_run.rs (poc/target/debug/deps/manifest_dry_run-3eefc6e09d4e2ac3)` | `EXEC-d868665-37038-190348` | `dry_run_plan_is_reproducible_and_user_owned_template_is_never_evaluated` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `manifest_dry_run` | `tests/manifest_dry_run.rs (poc/target/debug/deps/manifest_dry_run-3eefc6e09d4e2ac3)` | `EXEC-d868665-37038-190348` | `render_error_is_located_to_the_offending_output` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `manifest_dry_run` | `tests/manifest_dry_run.rs (poc/target/debug/deps/manifest_dry_run-3eefc6e09d4e2ac3)` | `EXEC-d868665-37038-190348` | `dry_run_produces_plan_without_touching_the_filesystem` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `model_driven` | `tests/model_driven.rs (poc/target/debug/deps/model_driven-5e73aa2c214b38df)` | `EXEC-d868665-37038-190348` | `handlebars_renders_the_same_model_without_jinja_filters` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `model_driven` | `tests/model_driven.rs (poc/target/debug/deps/model_driven-5e73aa2c214b38df)` | `EXEC-d868665-37038-190348` | `artifact_identity_is_content_addressed_and_model_sensitive` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `model_driven` | `tests/model_driven.rs (poc/target/debug/deps/model_driven-5e73aa2c214b38df)` | `EXEC-d868665-37038-190348` | `semantically_equal_models_produce_byte_identical_artifacts` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc04-generation-spike` | `perf_probe` | `tests/perf_probe.rs (poc/target/debug/deps/perf_probe-59f2962418a14404)` | `EXEC-d868665-37038-190348` | `rough_throughput_per_candidate_engine` | IGNORED | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `boundary` | `tests/boundary.rs (poc/target/debug/deps/boundary-df40878dcac263b8)` | `EXEC-d868665-37038-190348` | `upstream_crates_stay_protocol_free` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `boundary` | `tests/boundary.rs (poc/target/debug/deps/boundary-df40878dcac263b8)` | `EXEC-d868665-37038-190348` | `domain_projection_is_declared_without_sdk_types` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `boundary` | `tests/boundary.rs (poc/target/debug/deps/boundary-df40878dcac263b8)` | `EXEC-d868665-37038-190348` | `only_the_edge_crate_depends_on_rmcp` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `boundary` | `tests/boundary.rs (poc/target/debug/deps/boundary-df40878dcac263b8)` | `EXEC-d868665-37038-190348` | `domain_layer_source_never_mentions_the_sdk` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `error_mapping` | `tests/error_mapping.rs (poc/target/debug/deps/error_mapping-3dc97f94a93165e4)` | `EXEC-d868665-37038-190348` | `domain_trace_fields_survive_the_protocol_boundary` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `error_mapping` | `tests/error_mapping.rs (poc/target/debug/deps/error_mapping-3dc97f94a93165e4)` | `EXEC-d868665-37038-190348` | `missing_optional_path_is_serializable_as_null` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `error_mapping` | `tests/error_mapping.rs (poc/target/debug/deps/error_mapping-3dc97f94a93165e4)` | `EXEC-d868665-37038-190348` | `server_side_failures_are_not_downgraded_to_client_errors` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `error_mapping` | `tests/error_mapping.rs (poc/target/debug/deps/error_mapping-3dc97f94a93165e4)` | `EXEC-d868665-37038-190348` | `all_eleven_l1_categories_map_exclusively` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `perf_probe` | `tests/perf_probe.rs (poc/target/debug/deps/perf_probe-69adb0f4cafc1c2c)` | `EXEC-d868665-37038-190348` | `in_process_call_roundtrip_probe` | IGNORED | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `perf_probe` | `tests/perf_probe.rs (poc/target/debug/deps/perf_probe-69adb0f4cafc1c2c)` | `EXEC-d868665-37038-190348` | `list_tools_probe` | IGNORED | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `roundtrip` | `tests/roundtrip.rs (poc/target/debug/deps/roundtrip-31091b75a0adaefe)` | `EXEC-d868665-37038-190348` | `schema_is_generated_from_domain_param_type_in_one_direction` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `roundtrip` | `tests/roundtrip.rs (poc/target/debug/deps/roundtrip-31091b75a0adaefe)` | `EXEC-d868665-37038-190348` | `call_tool_returns_the_same_value_as_direct_domain_invocation` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `roundtrip` | `tests/roundtrip.rs (poc/target/debug/deps/roundtrip-31091b75a0adaefe)` | `EXEC-d868665-37038-190348` | `domain_not_found_surfaces_as_protocol_error_keeping_domain_code` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc05-agent-mcp-spike` | `roundtrip` | `tests/roundtrip.rs (poc/target/debug/deps/roundtrip-31091b75a0adaefe)` | `EXEC-d868665-37038-190348` | `tools_list_roundtrip_matches_domain_projection` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `exec_control` | `tests/exec_control.rs (poc/target/debug/deps/exec_control-e998ccb4dbb521b7)` | `EXEC-d868665-37038-190348` | `status_vocabulary_is_reused_not_invented` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `exec_control` | `tests/exec_control.rs (poc/target/debug/deps/exec_control-e998ccb4dbb521b7)` | `EXEC-d868665-37038-190348` | `missing_program_is_an_execution_error_not_a_panic` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `exec_control` | `tests/exec_control.rs (poc/target/debug/deps/exec_control-e998ccb4dbb521b7)` | `EXEC-d868665-37038-190348` | `dropping_the_cancel_sender_counts_as_cancel` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `exec_control` | `tests/exec_control.rs (poc/target/debug/deps/exec_control-e998ccb4dbb521b7)` | `EXEC-d868665-37038-190348` | `external_cancel_goes_through_cancel_requested_to_cancelled` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `exec_control` | `tests/exec_control.rs (poc/target/debug/deps/exec_control-e998ccb4dbb521b7)` | `EXEC-d868665-37038-190348` | `wall_clock_timeout_is_reported_as_timed_out_and_process_dies` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `exec_control` | `tests/exec_control.rs (poc/target/debug/deps/exec_control-e998ccb4dbb521b7)` | `EXEC-d868665-37038-190348` | `nonzero_exit_is_failed_and_keeps_stderr_for_diagnostics` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `exec_control` | `tests/exec_control.rs (poc/target/debug/deps/exec_control-e998ccb4dbb521b7)` | `EXEC-d868665-37038-190348` | `successful_run_reports_exit_zero_and_captures_stdout` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `isolation_candidates` | `tests/isolation_candidates.rs (poc/target/debug/deps/isolation_candidates-9ef09c0f171a89a3)` | `EXEC-d868665-37038-190348` | `the_spike_needs_no_privilege_to_enforce_controls` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `isolation_candidates` | `tests/isolation_candidates.rs (poc/target/debug/deps/isolation_candidates-9ef09c0f171a89a3)` | `EXEC-d868665-37038-190348` | `container_candidate_is_unavailable_on_this_fingerprint` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `isolation_candidates` | `tests/isolation_candidates.rs (poc/target/debug/deps/isolation_candidates-9ef09c0f171a89a3)` | `EXEC-d868665-37038-190348` | `platform_sandbox_can_deny_writes_outside_the_profile` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `journal_recovery` | `tests/journal_recovery.rs (poc/target/debug/deps/journal_recovery-4c0f533395b33206)` | `EXEC-d868665-37038-190348` | `missing_journal_file_reads_as_empty_instead_of_failing` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `journal_recovery` | `tests/journal_recovery.rs (poc/target/debug/deps/journal_recovery-4c0f533395b33206)` | `EXEC-d868665-37038-190348` | `fully_finished_operations_leave_a_clean_journal` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `journal_recovery` | `tests/journal_recovery.rs (poc/target/debug/deps/journal_recovery-4c0f533395b33206)` | `EXEC-d868665-37038-190348` | `non_terminal_entries_are_recognised_as_orphans` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `journal_recovery` | `tests/journal_recovery.rs (poc/target/debug/deps/journal_recovery-4c0f533395b33206)` | `EXEC-d868665-37038-190348` | `a_clean_journal_records_a_clean_recovery_verdict` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `journal_recovery` | `tests/journal_recovery.rs (poc/target/debug/deps/journal_recovery-4c0f533395b33206)` | `EXEC-d868665-37038-190348` | `untrusted_text_in_paths_cannot_forge_journal_lines` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `journal_recovery` | `tests/journal_recovery.rs (poc/target/debug/deps/journal_recovery-4c0f533395b33206)` | `EXEC-d868665-37038-190348` | `terminal_and_not_yet_started_states_are_not_orphans` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `journal_recovery` | `tests/journal_recovery.rs (poc/target/debug/deps/journal_recovery-4c0f533395b33206)` | `EXEC-d868665-37038-190348` | `a_real_crash_leaves_a_countable_torn_record_and_later_appends_survive_it` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `ownership` | `tests/ownership.rs (poc/target/debug/deps/ownership-3df030da53eba229)` | `EXEC-d868665-37038-190348` | `user_owned_targets_are_blocked_even_when_content_is_identical` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `ownership` | `tests/ownership.rs (poc/target/debug/deps/ownership-3df030da53eba229)` | `EXEC-d868665-37038-190348` | `generated_targets_get_create_overwrite_and_skip_decisions` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `ownership` | `tests/ownership.rs (poc/target/debug/deps/ownership-3df030da53eba229)` | `EXEC-d868665-37038-190348` | `stale_disk_snapshot_is_refused_instead_of_guessing` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `ownership` | `tests/ownership.rs (poc/target/debug/deps/ownership-3df030da53eba229)` | `EXEC-d868665-37038-190348` | `create_then_overwrite_round_trip_is_hash_consistent` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `ownership` | `tests/ownership.rs (poc/target/debug/deps/ownership-3df030da53eba229)` | `EXEC-d868665-37038-190348` | `external_edit_guard_keeps_the_scene_instead_of_rolling_back` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `path_escape` | `tests/path_escape.rs (poc/target/debug/deps/path_escape-b0179a066a51551f)` | `EXEC-d868665-37038-190348` | `symlink_staying_inside_the_workspace_is_allowed` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `path_escape` | `tests/path_escape.rs (poc/target/debug/deps/path_escape-b0179a066a51551f)` | `EXEC-d868665-37038-190348` | `creating_new_nested_paths_resolves_without_canonicalize_failure` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `path_escape` | `tests/path_escape.rs (poc/target/debug/deps/path_escape-b0179a066a51551f)` | `EXEC-d868665-37038-190348` | `dot_dot_traversal_is_rejected_before_touching_the_filesystem` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `path_escape` | `tests/path_escape.rs (poc/target/debug/deps/path_escape-b0179a066a51551f)` | `EXEC-d868665-37038-190348` | `workspace_root_open_validates_the_root_itself` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `path_escape` | `tests/path_escape.rs (poc/target/debug/deps/path_escape-b0179a066a51551f)` | `EXEC-d868665-37038-190348` | `unix_allows_backslash_in_names_so_it_is_treated_as_a_plain_name` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `path_escape` | `tests/path_escape.rs (poc/target/debug/deps/path_escape-b0179a066a51551f)` | `EXEC-d868665-37038-190348` | `absolute_paths_and_empty_paths_are_rejected` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `path_escape` | `tests/path_escape.rs (poc/target/debug/deps/path_escape-b0179a066a51551f)` | `EXEC-d868665-37038-190348` | `symlink_pointing_outside_the_workspace_is_rejected` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `perf_probe` | `tests/perf_probe.rs (poc/target/debug/deps/perf_probe-46ae4765e24b7385)` | `EXEC-d868665-37038-190348` | `cancel_latency` | IGNORED | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `perf_probe` | `tests/perf_probe.rs (poc/target/debug/deps/perf_probe-46ae4765e24b7385)` | `EXEC-d868665-37038-190348` | `path_resolve_throughput` | IGNORED | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `perf_probe` | `tests/perf_probe.rs (poc/target/debug/deps/perf_probe-46ae4765e24b7385)` | `EXEC-d868665-37038-190348` | `sandbox_launch_overhead` | IGNORED | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `perf_probe` | `tests/perf_probe.rs (poc/target/debug/deps/perf_probe-46ae4765e24b7385)` | `EXEC-d868665-37038-190348` | `watchdog_overshoot` | IGNORED | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `resource_exhaustion` | `tests/resource_exhaustion.rs (poc/target/debug/deps/resource_exhaustion-7395443d66e40920)` | `EXEC-d868665-37038-190348` | `unbounded_writer_is_stopped_by_the_kernel_not_by_trust` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `resource_exhaustion` | `tests/resource_exhaustion.rs (poc/target/debug/deps/resource_exhaustion-7395443d66e40920)` | `EXEC-d868665-37038-190348` | `invalid_utf8_output_is_lossy_not_fatal` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `resource_exhaustion` | `tests/resource_exhaustion.rs (poc/target/debug/deps/resource_exhaustion-7395443d66e40920)` | `EXEC-d868665-37038-190348` | `fsize_quota_propagates_across_exec_and_is_observed_by_the_child` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `resource_exhaustion` | `tests/resource_exhaustion.rs (poc/target/debug/deps/resource_exhaustion-7395443d66e40920)` | `EXEC-d868665-37038-190348` | `unknown_fixture_mode_is_a_plain_failure` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `resource_exhaustion` | `tests/resource_exhaustion.rs (poc/target/debug/deps/resource_exhaustion-7395443d66e40920)` | `EXEC-d868665-37038-190348` | `stdout_flood_is_capped_and_does_not_deadlock_the_parent` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `resource_exhaustion` | `tests/resource_exhaustion.rs (poc/target/debug/deps/resource_exhaustion-7395443d66e40920)` | `EXEC-d868665-37038-190348` | `darwin_rlimit_support_matrix_is_measured_not_assumed` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `resource_exhaustion` | `tests/resource_exhaustion.rs (poc/target/debug/deps/resource_exhaustion-7395443d66e40920)` | `EXEC-d868665-37038-190348` | `watchdog_does_not_fire_for_a_bounded_process` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `resource_exhaustion` | `tests/resource_exhaustion.rs (poc/target/debug/deps/resource_exhaustion-7395443d66e40920)` | `EXEC-d868665-37038-190348` | `memory_watchdog_contains_a_runaway_allocator` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `resource_exhaustion` | `tests/resource_exhaustion.rs (poc/target/debug/deps/resource_exhaustion-7395443d66e40920)` | `EXEC-d868665-37038-190348` | `cpu_burner_hits_rlimit_cpu_and_is_classified_as_timed_out` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc06-workspace-exec-spike` | `resource_exhaustion` | `tests/resource_exhaustion.rs (poc/target/debug/deps/resource_exhaustion-7395443d66e40920)` | `EXEC-d868665-37038-190348` | `address_space_quota_effect_is_measured_not_assumed` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc07-z3-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc07_z3_spike-847cb35eaf5c1847)` | `EXEC-d868665-37038-190348` | `tests::classify_maps_words` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc07-z3-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc07_z3_spike-847cb35eaf5c1847)` | `EXEC-d868665-37038-190348` | `tests::php_fixture_has_expected_shape` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc07-z3-spike` | `probe` | `tests/probe.rs (poc/target/debug/deps/probe-26024be8f1dd55bc)` | `EXEC-d868665-37038-190348` | `z3_basic_classification` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc07-z3-spike` | `probe` | `tests/probe.rs (poc/target/debug/deps/probe-26024be8f1dd55bc)` | `EXEC-d868665-37038-190348` | `z3_malformed_and_timeout_are_safe` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc08-alloy-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc08_alloy_spike-b98dcbeac51fc648)` | `EXEC-d868665-37038-190348` | `tests::classify_check_sat_is_counterexample` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc08-alloy-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc08_alloy_spike-b98dcbeac51fc648)` | `EXEC-d868665-37038-190348` | `tests::classify_check_unsat_is_no_counterexample` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc08-alloy-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc08_alloy_spike-b98dcbeac51fc648)` | `EXEC-d868665-37038-190348` | `tests::classify_run_sat_is_satisfied` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc08-alloy-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc08_alloy_spike-b98dcbeac51fc648)` | `EXEC-d868665-37038-190348` | `tests::classify_syntax_error_not_polluted` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc08-alloy-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc08_alloy_spike-b98dcbeac51fc648)` | `EXEC-d868665-37038-190348` | `tests::exec_args_shape` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc08-alloy-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc08_alloy_spike-b98dcbeac51fc648)` | `EXEC-d868665-37038-190348` | `tests::scope_embedded_in_model` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc08-alloy-spike` | `probe` | `tests/probe.rs (poc/target/debug/deps/probe-e9ca6bf17eeadf09)` | `EXEC-d868665-37038-190348` | `alloy_proven_fixture_yields_no_counterexample` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc08-alloy-spike` | `probe` | `tests/probe.rs (poc/target/debug/deps/probe-e9ca6bf17eeadf09)` | `EXEC-d868665-37038-190348` | `alloy_counterexample_fixture_yields_counterexample` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc09-tlaplus-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc09_tlaplus_spike-86e23777f4993d33)` | `EXEC-d868665-37038-190348` | `tests::spec_fixture_bounded` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc09-tlaplus-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc09_tlaplus_spike-86e23777f4993d33)` | `EXEC-d868665-37038-190348` | `tests::parse_stats_extracts_counts` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc09-tlaplus-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc09_tlaplus_spike-86e23777f4993d33)` | `EXEC-d868665-37038-190348` | `tests::tlc_args_shape` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc09-tlaplus-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc09_tlaplus_spike-86e23777f4993d33)` | `EXEC-d868665-37038-190348` | `tests::classify_maps_words` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc09-tlaplus-spike` | `probe` | `tests/probe.rs (poc/target/debug/deps/probe-48130d274d7ca5ce)` | `EXEC-d868665-37038-190348` | `tlc_simple_spec_completes_when_available` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc10-lean4-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc10_lean4_spike-6dc988c9e2871521)` | `EXEC-d868665-37038-190348` | `tests::sorry_fixture_requests_axioms` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc10-lean4-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc10_lean4_spike-6dc988c9e2871521)` | `EXEC-d868665-37038-190348` | `tests::classify_axioms_rules` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc10-lean4-spike` | `units` | `unittests src/lib.rs (poc/target/debug/deps/poc10_lean4_spike-6dc988c9e2871521)` | `EXEC-d868665-37038-190348` | `tests::parse_axioms_standard_form` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc10-lean4-spike` | `probe` | `tests/probe.rs (poc/target/debug/deps/probe-0d653362ee7e75d4)` | `EXEC-d868665-37038-190348` | `lean_proven_detected_when_available` | OK | 2026-12-21T19:03:48Z | — |
| `d868665` | `poc10-lean4-spike` | `probe` | `tests/probe.rs (poc/target/debug/deps/probe-0d653362ee7e75d4)` | `EXEC-d868665-37038-190348` | `lean_sorry_detected_when_available` | OK | 2026-12-21T19:03:48Z | — |

## FVP1-07 预算校准对照（代表档位，采集通道注明；对照 FV-005 §9.1 起步预算 `120s / 2048MB`）

| 引擎 | 代表档位 P50 | P95 | 峰值 RSS（采集通道） | 超时可否强制 | §7.3 保真度取值 | 对照 120s / 2048MB 判定 |
|---|---|---|---|---|---|---|
| Z3 5.5.0 | 轻档 sat×21：**29ms** | 34ms | 35MiB（`/usr/bin/time -l` 内核记账） | 是（外部 SIGTERM→SIGKILL，signal15 实测） | 见 poc07 §5（EXACT / 超时负例 INCOMPLETE_TRANSLATION） | 时间：轻档**过松**、PHP≥12 硬 UNSAT **偏紧**（120s 仍超时）；内存：**Darwin 不可内核强制**（观测下界，引 poc06 §4.4） |
| Alloy 6.2.0（openjdk 21.0.13.1） | scope≤10 check：**3742ms**（含 JVM 冷启动） | 4858ms | 90MiB（同上通道） | 是（同上；本轮未触发） | 见 poc08 §5（限定有界语义） | 时间：120s 对 scope≤10 **过松**（max 4.9s）；内存 2048MB 远未触及，同 **Darwin 不可强制** |
| TLA+/TLC | — | — | — | — | 见 poc09 §5 | **无实测**（因环境 No-Go / BLOCKED）：预算与八要素须 jar 可得环境补采 |
| Lean4 4.37.1（无 mathlib） | 冷编译 ok×21：**2855ms** | 10589ms（max 27940ms） | 229MiB（`/usr/bin/time -l`） | 是（`lean_ready` 零退出判定 + 外部强杀） | 见 poc10 §5（EXACT；超核心基座 UNSUPPORTED） | 时间：120s 对极小定理**过松**，但**冷编译长尾 max≈28s**（首调含库缓存）须分预热/冷启两档；内存 2048MB 未触及（peak≈229MiB），同 **Darwin 不可强制** |

> 采集方法学：墙钟 = 父进程 `Instant` spawn→reap（Java/JIT 冷启动计入）；峰值 RSS 取 `/usr/bin/time -l` 内核记账（权威通道），被强杀样本无 time 输出记为观测缺口（退化轮询下界见 poc-probe-common）。轻档 n=21 最近秩（P50=第 11、P95=第 20）；重档 n=5 仅报 min/median/max，**小样本禁 SLA 措辞**。

## T 级上限映射（结论格 → 最高可达 T 级；分级定义以 FV-009 §5.1 为准，此处不复述）

| 引擎 | 探针结论格 | 最高可达 T 级（红线约束） |
|---|---|---|
| Z3 | Go（SAT/UNSAT/UNKNOWN 三值均可产出） | UNSAT **≠** 原始属性已证明（红线）；仅编码忠实性另证时方够高档，否则封顶须引 FV-009 §5.1 判定，超时负例禁当 UNSAT 正证 |
| Alloy | Go（限定有界语义） | 某 scope 无反例 = BOUNDED_PASS，须附 CORE-002 §5.4 八项边界元数据方合法，**不得**升为无界结论 |
| TLA+/TLC | 因环境 BLOCKED | 有限检查完成（`-success`）**≠** 无限/一般性质证明；超限一律 BOUNDED_PASS + 边界元数据 |
| Lean4 | Go（无 mathlib 限定） | 证成=`EXACT` 可达高档；但无 mathlib **不得以 UNKNOWN 冒充**能力；`sorryAx` 出现即未证；本轨道**不支持 FV-001 §6.6 V3** |

## 降级路线（§4 Exit 写死，供 FV-P4/P5 直接引用）

- **Z3（唯一 P0）**：不允许 No-Go 后跳过；若某域超预算则**收窄支持域**并对越界样本显式标 `UNSUPPORTED`，禁静默丢弃。
- **Alloy**：主用于小边界实例检查；不可解时 **FALLBACK** 到 Z3 有界展开（同一边界语义，附边界元数据）。
- **TLA+/TLC**：状态空间超限一律降级为 BOUNDED_PASS + CORE-002 §5.4 边界元数据；liveness 一般性质不纳入其证成能力。
- **Lean4**：本轨道可用但**无 mathlib**；允许域内 No-Go，但须**显式声明不支持 FV-001 §6.6 V3**；补 mathlib 前不主张超越核心基座的定理能力；冷/热编译两档预算分开。

## 表述纪律与门禁事实

- 本证据仅陈述**本地**门禁事实：`bash poc/scripts/check.sh`（fmt + clippy `-D warnings` + `cargo test --workspace` + xref）exit=0，及 `poc/scripts/xref-check.py` 对 10 份报告三向一致（报告↔POC-RESULTS↔README）通过。
- 门禁自变异留痕（§12 道闸）：删 poc07/poc10 报告 → xref 变红「有行无报告」，还原 → 复绿；红/绿日志见仓外 `_raw/`（gitignore，commit 字段哈希以真实提交为准）。
- 不写入任何 CI 结论；commit_id / execution_id 见本文件头部由 evidence.py 生成。
