# F5 测试证据：Model Repository 与 SQLite Adapter（IMPL-06）

- execution_id：`EXEC-5da6ef7-58576-115318`
- commit_id：`5da6ef7`
- timestamp：`2026-12-19T11:53:18Z`
- 工具链：`cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin`
- `cargo test --workspace` 汇总：616 passed / 0 failed

## 按 crate 汇总

| crate | test_suite | 用例数 | ok | FAILED | ignored | test_status |
|---|---|---:|---:|---:|---:|---|
| `modlattice-application` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-capability` | 全套件合计 | 6 | 6 | 0 | 0 | PASSED |
| `modlattice-kernel` | 全套件合计 | 103 | 103 | 0 | 0 | PASSED |
| `modlattice-model` | 全套件合计 | 160 | 160 | 0 | 0 | PASSED |
| `modlattice-repository` | 全套件合计 | 34 | 34 | 0 | 0 | PASSED |
| `modlattice-runtime` | 全套件合计 | 15 | 15 | 0 | 0 | PASSED |
| `modlattice-schema` | 全套件合计 | 250 | 250 | 0 | 0 | PASSED |
| `modlattice-storage-sqlite` | 全套件合计 | 46 | 46 | 0 | 0 | PASSED |

## 逐条用例

| commit_id | crate | test_suite | execution_id | test | test_status | timestamp | 失败详情 |
|---|---|---|---|---|---|---|---|
| `5da6ef7` | `modlattice-application` | `units` | `EXEC-5da6ef7-58576-115318` | `error::tests::category_and_code_pass_through_unchanged` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-application` | `units` | `EXEC-5da6ef7-58576-115318` | `error::tests::display_keeps_stable_pair_and_adds_context` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-capability` | `units` | `EXEC-5da6ef7-58576-115318` | `status::tests::authorized_denied_never_becomes_handler_failure` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-capability` | `units` | `EXEC-5da6ef7-58576-115318` | `status::tests::rejected_terminal_lock_reports_conflict` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-capability` | `units` | `EXEC-5da6ef7-58576-115318` | `status::tests::status_vocabulary_is_reused_not_invented` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-capability` | `units` | `EXEC-5da6ef7-58576-115318` | `status::tests::terminal_states_have_no_successors` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-capability` | `execution_status_contract` | `EXEC-5da6ef7-58576-115318` | `illegal_transition_carries_locatable_code` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-capability` | `execution_status_contract` | `EXEC-5da6ef7-58576-115318` | `public_vocabulary_exposes_exactly_eleven_states` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `context::execution_context::tests::actor_type_vocabulary_is_reused_not_invented` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `context::execution_context::tests::derived_execution_keeps_correlation_but_switches_execution` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `context::execution_context::tests::build_reports_every_missing_required_field` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `error::domain_error::tests::external_projection_ignores_human_text` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `context::execution_context::tests::trace_context_shape_is_enforced` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `error::domain_error::tests::stable_codes_do_not_collide` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `error::domain_error::tests::category_vocabulary_is_reused_not_invented` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `context::execution_context::tests::start_and_builder_agree_on_shape` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `error::kernel_violation::tests::kernel_vocabulary_is_reused_not_invented` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `error::kernel_violation::tests::kernel_error_mapping_is_one_to_one` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `error::kernel_violation::tests::violation_carries_locatable_path_and_stable_pair` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `context::execution_context::tests::serde_rejects_unknown_fields_and_round_trips` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `event::domain_event::tests::command_and_event_are_separate_vocabulary` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `event::domain_event::tests::envelope_carries_dedup_identity_and_subject` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `event::domain_event::tests::serde_round_trip_keeps_envelope_equal` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `event::domain_event::tests::unstable_event_type_names_are_rejected` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::entity_id::tests::generated_id_is_v7_and_orderable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::entity_id::tests::content_identity_is_deterministic_and_namespace_scoped` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::entity_id::tests::parse_accepts_canonical_text_and_rejects_variants` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::entity_id::tests::serde_uses_stable_lowercase_text` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::newtypes::tests::newtypes_are_distinct_types_at_runtime` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::newtypes::tests::same_base_identity_wraps_to_equal_text_but_keeps_type` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::canonical::tests::escaping_matches_serde_json_minimal_set` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::canonical::tests::nfc_colliding_keys_are_rejected` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::canonical::tests::key_insertion_order_does_not_change_output` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::canonical::tests::non_finite_numbers_cannot_reach_canonical_layer` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::canonical::tests::null_and_empty_containers_are_preserved` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::canonical::tests::numbers_follow_v1_rules` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::canonical::tests::object_keys_are_byte_sorted_and_arrays_keep_order` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::canonical::tests::unicode_is_nfc_normalized_but_non_ascii_is_raw` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::content_digest::tests::malformed_digest_text_is_rejected` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::revision_number::tests::ordering_and_monotonic_progress` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::content_digest::tests::sha256_golden_vectors_from_independent_implementation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::revision_number::tests::serializes_as_bare_number` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::content_digest::tests::hex_round_trip_is_lowercase_and_fixed_length` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::revision_number::tests::zero_and_overflow_are_rejected` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::timestamp::tests::canonical_text_always_has_six_fraction_digits` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::timestamp::tests::construction_normalizes_to_utc` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::timestamp::tests::out_of_range_is_rejected_not_wrapped` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::timestamp::tests::round_trip_is_stable_and_ordered` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::timestamp::tests::sub_microsecond_precision_is_dropped_at_construction` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `units` | `EXEC-5da6ef7-58576-115318` | `value::canonical::tests::depth_beyond_limit_is_reported_as_invalid_value` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `canonical_digest` | `EXEC-5da6ef7-58576-115318` | `golden_content_identity_is_reproducible` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `canonical_digest` | `EXEC-5da6ef7-58576-115318` | `nfc_equivalent_strings_cannot_be_distinguished_after_normalization` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `canonical_digest` | `EXEC-5da6ef7-58576-115318` | `golden_corpus_locks_the_v1_wording` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `canonical_digest` | `EXEC-5da6ef7-58576-115318` | `deeply_nested_input_fails_as_error_not_crash` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `canonical_digest` | `EXEC-5da6ef7-58576-115318` | `property_digest_matches_canonical_bytes_and_is_stable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `canonical_digest` | `EXEC-5da6ef7-58576-115318` | `property_key_order_never_changes_digest_or_identity` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-5da6ef7-58576-115318` | `command_and_event_are_two_non_convertible_vocabularies` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-5da6ef7-58576-115318` | `domain_modules_can_define_their_own_events` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-5da6ef7-58576-115318` | `one_user_intent_groups_multiple_facts` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-5da6ef7-58576-115318` | `event_identity_is_the_dedup_key_and_is_independent_of_content` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-5da6ef7-58576-115318` | `events_are_pure_data_without_infrastructure_handles` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-5da6ef7-58576-115318` | `event_type_must_be_a_stable_matchable_key` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-5da6ef7-58576-115318` | `envelope_is_the_persistable_outbox_row_shape` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-5da6ef7-58576-115318` | `domain_error_is_usable_as_a_std_error` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-5da6ef7-58576-115318` | `violation_message_names_the_subject_type_for_localisation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-5da6ef7-58576-115318` | `human_text_and_path_do_not_affect_the_contract_pair` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-5da6ef7-58576-115318` | `every_error_category_the_kernel_needs_is_expressible_and_distinct` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-5da6ef7-58576-115318` | `internal_kinds_map_onto_l1_without_inventing_a_fifth_set` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-5da6ef7-58576-115318` | `l1_vocabulary_equals_the_authoritative_eleven` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-5da6ef7-58576-115318` | `l2_codes_are_unique_screaming_snake` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-5da6ef7-58576-115318` | `real_public_api_failures_carry_the_documented_pair` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `execution_context` | `EXEC-5da6ef7-58576-115318` | `actor_type_vocabulary_is_exact` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `execution_context` | `EXEC-5da6ef7-58576-115318` | `trace_context_shape_is_enforced` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `execution_context` | `EXEC-5da6ef7-58576-115318` | `empty_builder_lists_every_missing_field_at_once` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `execution_context` | `EXEC-5da6ef7-58576-115318` | `seven_fields_are_mandatory_and_two_are_optional` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `execution_context` | `EXEC-5da6ef7-58576-115318` | `context_carries_exactly_nine_fields_and_no_authorization_state` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `execution_context` | `EXEC-5da6ef7-58576-115318` | `each_missing_required_field_is_reported_by_name` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `execution_context` | `EXEC-5da6ef7-58576-115318` | `unknown_fields_cannot_smuggle_protocol_objects` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_format` | `EXEC-5da6ef7-58576-115318` | `accepted_text_is_canonical_and_stable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_format` | `EXEC-5da6ef7-58576-115318` | `error_message_does_not_leak_sensitive_detail` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_format` | `EXEC-5da6ef7-58576-115318` | `entity_id_rejects_every_non_canonical_spelling` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_format` | `EXEC-5da6ef7-58576-115318` | `every_newtype_applies_the_same_validation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_format` | `EXEC-5da6ef7-58576-115318` | `try_from_is_the_same_gate_as_parse` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_isolation` | `EXEC-5da6ef7-58576-115318` | `every_identity_type_is_distinct` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_isolation` | `EXEC-5da6ef7-58576-115318` | `nil_identity_is_detectable_and_never_generated` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_isolation` | `EXEC-5da6ef7-58576-115318` | `type_names_are_unique_and_usable_in_diagnostics` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_isolation` | `EXEC-5da6ef7-58576-115318` | `shared_underlying_value_does_not_imply_identity_equality` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_isolation` | `EXEC-5da6ef7-58576-115318` | `only_the_documented_construction_entries_exist` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_serde` | `EXEC-5da6ef7-58576-115318` | `serde_error_text_is_actionable_not_a_panic` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_serde` | `EXEC-5da6ef7-58576-115318` | `ids_survive_struct_and_map_round_trip` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_serde` | `EXEC-5da6ef7-58576-115318` | `identity_serde_contract_holds_for_every_kind` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `identity_serde` | `EXEC-5da6ef7-58576-115318` | `generated_ids_are_unique_across_many_draws` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `public_api_availability` | `EXEC-5da6ef7-58576-115318` | `published_vocabulary_sizes_are_locked` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `public_api_availability` | `EXEC-5da6ef7-58576-115318` | `public_surface_is_value_semantic_and_thread_safe` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `public_api_availability` | `EXEC-5da6ef7-58576-115318` | `value_objects_expose_the_documented_operations` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `public_api_availability` | `EXEC-5da6ef7-58576-115318` | `context_event_and_error_api_composes_end_to_end` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `public_api_availability` | `EXEC-5da6ef7-58576-115318` | `all_identity_newtypes_expose_the_same_api` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-5da6ef7-58576-115318` | `clock_readings_are_monotonic_enough_for_audit` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-5da6ef7-58576-115318` | `ordering_is_absolute_and_independent_of_offset_spelling` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-5da6ef7-58576-115318` | `canonical_text_is_the_only_storage_and_digest_form` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-5da6ef7-58576-115318` | `unix_nanosecond_bridge_round_trips_within_the_microsecond_rule` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-5da6ef7-58576-115318` | `sub_microsecond_input_cannot_produce_two_distinct_values` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-5da6ef7-58576-115318` | `same_instant_written_differently_is_one_value` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-5da6ef7-58576-115318` | `timestamps_feed_canonical_digest_stably` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `value_equality` | `EXEC-5da6ef7-58576-115318` | `content_digest_and_identity_are_not_interchangeable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `value_equality` | `EXEC-5da6ef7-58576-115318` | `namespace_participates_in_content_derived_identity` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `value_equality` | `EXEC-5da6ef7-58576-115318` | `identical_content_under_different_representation_differs_by_design` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `value_equality` | `EXEC-5da6ef7-58576-115318` | `entity_equality_is_identity_based_while_content_may_differ` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `value_equality` | `EXEC-5da6ef7-58576-115318` | `value_objects_compare_by_value_not_by_provenance` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `baseline::baseline_member::tests::member_serde_is_a_closed_four_field_object` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `baseline::baseline_member::tests::nil_and_mismatched_states_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `baseline::baseline_member::tests::both_freeze_forms_are_constructible_and_verifiable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `baseline::model_baseline::tests::empty_and_duplicated_membership_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `content::content_digest::tests::the_model_layer_alias_is_the_kernel_type_itself` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `baseline::model_baseline::tests::verification_names_the_missing_state` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `content::model_content::tests::null_payload_and_reserved_keys_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `baseline::model_baseline::tests::baseline_freese_several_model_states` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `content::model_content::tests::canonical_form_round_trips_and_refuses_the_wire_form` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `content::model_content::tests::digest_covers_schema_version` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `content::model_content::tests::serde_round_trip_revalidates` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `content::schema_reference::tests::canonical_form_round_trips_and_refuses_the_wire_form` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `content::schema_reference::tests::serde_carries_both_identity_and_version` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `content::schema_reference::tests::value_shape_is_stable_for_digesting` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `content::schema_reference::tests::version_is_mandatory_and_blanks_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::element_id::tests::assigned_ids_do_not_collide_with_derived_ids` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::element_id::tests::empty_semantic_key_is_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `baseline::model_baseline::tests::membership_order_does_not_change_the_baseline_digest` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_document::tests::removal_keeps_referential_integrity` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_document::tests::duplicate_and_foreign_ids_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `content::model_content::tests::document_bridge_projects_the_same_payload` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_document::tests::value_shape_exposes_three_fixed_sections` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_document::tests::relationship_endpoints_must_be_registered_elements` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_element::tests::construction_rejects_non_object_properties_and_bad_names` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_element::tests::kind_key_grammar_is_shared_with_model_type_key` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_element::tests::rename_and_property_change_never_change_the_id` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::element_id::tests::semantic_key_derivation_is_deterministic_and_scoped` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_relationship::tests::endpoints_are_ids_not_names` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_relationship::tests::kind_grammar_matches_element_kind` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_relationship::tests::self_loop_and_non_object_properties_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::audit_stamp::tests::now_uses_the_current_utc_moment_and_keeps_the_given_actor` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::audit_stamp::tests::stamp_carries_both_halves_and_round_trips` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `baseline::model_baseline::tests::serde_round_trip_recomputes_and_compares_the_digest` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_element::tests::value_shape_is_fixed_for_digesting` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model::tests::content_upgrade_follows_the_schema_binding` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model::tests::assemble_rejects_the_three_cross_section_contradictions` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model::tests::establishing_binds_schema_and_starts_from_draft` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model::tests::published_assets_refuse_in_place_edits` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model::tests::associations_may_not_point_at_the_model_itself` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model::tests::renaming_keeps_identity_and_digest_of_assets_untouched` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model::tests::illegal_transition_leaves_the_asset_untouched` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `element::model_document::tests::digest_ignores_insertion_order` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model_metadata::tests::invalid_text_and_timeline_are_refused_at_construction` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model::tests::revise_uses_current_content_and_rejects_foreign_base` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model_metadata::tests::name_and_slug_never_enter_identity_derivation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model_metadata::tests::serde_round_trip_revalidates_and_rejects_unknown_fields` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model_metadata::tests::slug_derivation_prefers_ascii_and_falls_back_to_id_prefix` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `error::model_error::tests::every_model_failure_uses_a_registered_category_and_code` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model::tests::serde_round_trip_revalidates_the_four_sections` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `entity::model_metadata::tests::ten_metadata_fields_are_all_readable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `error::model_error::tests::pairs_that_kernel_already_decided_are_not_re_decided_here` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `error::model_error::tests::message_names_the_subject_and_keeps_the_contract_pair` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::model_id::tests::assigned_identity_is_stable_under_text_round_trip` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::model_id::tests::content_derived_identity_is_deterministic_and_namespace_sensitive` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::model_id::tests::identity_equality_ignores_provenance_time` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::model_id::tests::malformed_external_input_is_rejected_not_silently_nil` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `identity::model_id::tests::serde_round_trip_keeps_the_text_form` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `layer::tests::layer_serde_round_trip_is_stable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `layer::tests::layer_vocabulary_is_four_and_stable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `lifecycle::model_status::tests::archived_is_terminal_and_editability_is_explicit` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `lifecycle::model_status::tests::illegal_transition_reports_the_documented_pair` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `lifecycle::model_status::tests::parse_is_inverse_of_as_str_and_rejects_unknown` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `lifecycle::model_status::tests::status_serde_uses_the_stable_column_text` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `lifecycle::model_status::tests::status_vocabulary_is_six_and_stable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `model_type::registry::tests::listing_is_order_independent` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `model_type::registry::tests::registry_is_the_only_place_layer_is_decided_and_overwrite_is_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `lifecycle::model_status::tests::transition_table_covers_every_pair_exactly_once` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `model_type::registry::tests::type_key_serde_uses_the_plain_text_form` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `model_type::registry::tests::type_key_rejects_forms_that_cannot_be_persisted_stably` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `model_type::registry::tests::unregistered_key_is_not_found_not_silently_defaulted` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `naming::tests::display_text_rules_are_the_documented_four` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `naming::tests::key_rules_reject_every_form_that_cannot_be_compared` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `reference::association::tests::duplicate_edges_collapse_and_nil_targets_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `naming::tests::long_text_allows_line_breaks_but_not_other_controls` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `reference::association::tests::self_reference_is_refused_by_the_owner_side_check` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `reference::association::tests::five_kinds_are_the_documented_set` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `reference::model_reference::tests::a_reference_always_names_one_concrete_state` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `reference::model_reference::tests::references_to_different_states_are_distinguishable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `reference::association::tests::value_shape_has_three_fixed_sections` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `reference::model_reference::tests::value_and_serde_agree_on_three_keys` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `revision::model_revision::tests::cross_model_base_and_empty_summary_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `revision::model_revision::tests::restore_rechecks_digest_and_number_base_pairing` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `revision::model_revision::tests::serde_round_trip_and_unknown_field_rejection` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `revision::model_revision::tests::first_revision_has_no_base_and_number_one` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `version::model_version::tests::a_version_cannot_be_authored_without_a_revision` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `version::model_version::tests::restore_rejects_a_forked_digest_or_wrong_revision` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `version::model_version::tests::value_shape_is_the_eight_documented_fields` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `version::model_version::tests::label_and_notes_rules_match_the_documented_bounds` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `version::version_label::tests::blank_and_oversized_labels_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `version::version_label::tests::semver_is_accepted_but_not_required` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `units` | `EXEC-5da6ef7-58576-115318` | `revision::model_revision::tests::successors_number_up_and_point_at_their_base` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `baseline_membership` | `EXEC-5da6ef7-58576-115318` | `an_empty_membership_is_not_a_baseline` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `baseline_membership` | `EXEC-5da6ef7-58576-115318` | `members_carry_the_four_frozen_coordinates` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `baseline_membership` | `EXEC-5da6ef7-58576-115318` | `baseline_membership_does_not_reach_into_the_models` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `baseline_membership` | `EXEC-5da6ef7-58576-115318` | `nil_identity_and_nil_membership_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `baseline_membership` | `EXEC-5da6ef7-58576-115318` | `one_model_contributes_at_most_one_member` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `baseline_membership` | `EXEC-5da6ef7-58576-115318` | `a_baseline_verifies_against_the_revisions_it_pins` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `baseline_membership` | `EXEC-5da6ef7-58576-115318` | `membership_can_never_be_edited_in_place` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `canonical_content_digest` | `EXEC-5da6ef7-58576-115318` | `content_rejects_the_fields_that_belong_to_the_asset_itself` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `canonical_content_digest` | `EXEC-5da6ef7-58576-115318` | `schema_reference_is_part_of_the_content_identity` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `canonical_content_digest` | `EXEC-5da6ef7-58576-115318` | `payload_key_order_does_not_change_the_content_digest` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `canonical_content_digest` | `EXEC-5da6ef7-58576-115318` | `the_same_payload_under_two_models_is_addressed_by_two_digests` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `canonical_content_digest` | `EXEC-5da6ef7-58576-115318` | `the_model_digest_is_exactly_the_content_digest` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `canonical_content_digest` | `EXEC-5da6ef7-58576-115318` | `document_digest_ignores_registration_order` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `element_identity` | `EXEC-5da6ef7-58576-115318` | `element_identity_text_is_the_canonical_uuid_form` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `element_identity` | `EXEC-5da6ef7-58576-115318` | `elements_of_another_model_cannot_be_registered` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `element_identity` | `EXEC-5da6ef7-58576-115318` | `element_and_relationship_ids_share_one_scope` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `element_identity` | `EXEC-5da6ef7-58576-115318` | `semantic_key_identity_is_deterministic_and_model_scoped` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `element_identity` | `EXEC-5da6ef7-58576-115318` | `element_ids_survive_the_document_round_trip` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `element_identity` | `EXEC-5da6ef7-58576-115318` | `element_identity_survives_rename_and_property_edit` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `identity_stability` | `EXEC-5da6ef7-58576-115318` | `readable_labels_are_carried_outside_the_identity` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `identity_stability` | `EXEC-5da6ef7-58576-115318` | `content_replacement_keeps_identity_and_moves_the_digest` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `identity_stability` | `EXEC-5da6ef7-58576-115318` | `nil_identity_is_refused_when_loading_a_model` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `identity_stability` | `EXEC-5da6ef7-58576-115318` | `serde_round_trip_preserves_identity_and_refuses_extra_columns` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `identity_stability` | `EXEC-5da6ef7-58576-115318` | `renaming_a_model_never_changes_identity_or_content_digest` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `identity_stability` | `EXEC-5da6ef7-58576-115318` | `rebinding_a_schema_version_keeps_identity_and_revision_of_the_old_state` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `lifecycle_matrix` | `EXEC-5da6ef7-58576-115318` | `the_allowed_edge_set_matches_the_documented_diagram` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `lifecycle_matrix` | `EXEC-5da6ef7-58576-115318` | `the_vocabulary_is_exactly_the_six_documented_states` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `lifecycle_matrix` | `EXEC-5da6ef7-58576-115318` | `every_pair_is_either_allowed_or_refused_with_one_voice` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `lifecycle_matrix` | `EXEC-5da6ef7-58576-115318` | `an_illegal_transition_leaves_the_model_completely_untouched` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `lifecycle_matrix` | `EXEC-5da6ef7-58576-115318` | `frozen_states_refuse_every_content_bearing_operation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `lifecycle_matrix` | `EXEC-5da6ef7-58576-115318` | `the_only_way_to_move_state_is_a_domain_operation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `lifecycle_matrix` | `EXEC-5da6ef7-58576-115318` | `state_is_persisted_and_reread_through_the_domain_operation_only` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `relationship_reference` | `EXEC-5da6ef7-58576-115318` | `associations_only_point_at_pinned_states` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `relationship_reference` | `EXEC-5da6ef7-58576-115318` | `cross_model_edge_is_reported_before_existence` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `relationship_reference` | `EXEC-5da6ef7-58576-115318` | `self_referencing_association_is_refused_by_the_owner_model` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `relationship_reference` | `EXEC-5da6ef7-58576-115318` | `unpinned_and_nil_targets_cannot_be_expressed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `relationship_reference` | `EXEC-5da6ef7-58576-115318` | `relationship_endpoints_are_never_equal` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `relationship_reference` | `EXEC-5da6ef7-58576-115318` | `a_referenced_element_cannot_disappear_before_its_edges` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `relationship_reference` | `EXEC-5da6ef7-58576-115318` | `relationship_endpoints_must_be_formal_elements` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `relationship_reference` | `EXEC-5da6ef7-58576-115318` | `a_model_carries_its_traceability_edges_through_the_lifecycle` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `revision_immutability` | `EXEC-5da6ef7-58576-115318` | `frozen_states_cannot_produce_new_revisions` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `revision_immutability` | `EXEC-5da6ef7-58576-115318` | `a_stale_digest_is_detected_before_the_row_is_used` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `revision_immutability` | `EXEC-5da6ef7-58576-115318` | `a_base_revision_from_another_model_is_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `revision_immutability` | `EXEC-5da6ef7-58576-115318` | `the_audit_clock_is_recorded_as_given_and_the_model_timeline_is_guarded` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `revision_immutability` | `EXEC-5da6ef7-58576-115318` | `a_revision_is_a_snapshot_that_later_edits_cannot_reach` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `revision_immutability` | `EXEC-5da6ef7-58576-115318` | `number_and_base_pairing_is_rechecked_on_the_load_path` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `revision_immutability` | `EXEC-5da6ef7-58576-115318` | `successors_number_up_and_keep_the_base_chain` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `revision_immutability` | `EXEC-5da6ef7-58576-115318` | `revision_serde_round_trip_refuses_extra_columns_and_missing_summary` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `type_registry_extensibility` | `EXEC-5da6ef7-58576-115318` | `an_unregistered_type_is_not_silently_given_a_layer` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `type_registry_extensibility` | `EXEC-5da6ef7-58576-115318` | `duplicate_registration_cannot_move_a_type_to_another_layer` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `type_registry_extensibility` | `EXEC-5da6ef7-58576-115318` | `appending_types_never_rewrites_existing_resolutions` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `type_registry_extensibility` | `EXEC-5da6ef7-58576-115318` | `project_instance_is_not_a_model_layer` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `type_registry_extensibility` | `EXEC-5da6ef7-58576-115318` | `a_type_never_seen_in_the_core_runs_the_whole_asset_chain` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `type_registry_extensibility` | `EXEC-5da6ef7-58576-115318` | `pinned_version_identity_works_for_a_runtime_registered_type` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `type_registry_extensibility` | `EXEC-5da6ef7-58576-115318` | `layer_is_a_registry_fact_and_one_layer_may_host_many_types` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `type_registry_extensibility` | `EXEC-5da6ef7-58576-115318` | `the_chain_behaves_identically_across_layers_and_for_synthetic_types` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `type_registry_extensibility` | `EXEC-5da6ef7-58576-115318` | `core_code_holds_no_branch_on_the_model_type_key` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `version_reference` | `EXEC-5da6ef7-58576-115318` | `a_version_can_be_published_for_a_model_the_registry_knows` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `version_reference` | `EXEC-5da6ef7-58576-115318` | `a_version_cannot_be_fabricated_from_a_number_or_a_label` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `version_reference` | `EXEC-5da6ef7-58576-115318` | `release_notes_are_long_text_but_still_bounded` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `version_reference` | `EXEC-5da6ef7-58576-115318` | `blank_and_oversized_labels_are_refused_at_the_type_level` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `version_reference` | `EXEC-5da6ef7-58576-115318` | `restore_refuses_every_way_the_pair_can_stop_holding` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `version_reference` | `EXEC-5da6ef7-58576-115318` | `a_version_always_names_the_revision_it_came_from` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `version_reference` | `EXEC-5da6ef7-58576-115318` | `nil_version_identity_is_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `backup_repository::tests::port_is_object_safe` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `backup_repository::tests::recoverability_requires_both_checks` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `error::tests::conflict_carries_the_four_required_elements` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `error::tests::conflict_kind_codes_are_distinct_per_semantics` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `error::tests::domain_projection_keeps_category_and_code` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `error::tests::mapping_uses_only_registered_codes` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `error::tests::seven_categories_are_the_spec_vocabulary` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `execution_repository::tests::failed_terminal_without_reason_is_detectable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `content_store::tests::canonical_text_is_digest_source` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `execution_repository::tests::ports_are_object_safe` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `execution_repository::tests::status_and_actor_vocabularies_come_from_single_definition` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `model_repository::tests::port_never_returns_sql_shapes` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `content_store::tests::canonical_text_is_key_order_insensitive` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `query::tests::empty_filter_reports_itself` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `model_repository::tests::port_is_object_safe` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `query::tests::every_sort_carries_a_tiebreaker` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `model_repository::tests::revision_state_and_status_vocabularies_do_not_merge` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `query::tests::page_new_rejects_zero_limit` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `query::tests::page_rejects_zero_and_oversized_limit` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `query::tests::sort_vocabulary_is_stable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `query::tests::window_determines_has_more_without_leaking_the_probe_row` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `record::tests::recovery_report_clean_means_nothing_pending` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `record::tests::trace_kind_round_trips_and_rejects_unknown` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `schema_repository::tests::both_ports_are_object_safe` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `schema_repository::tests::published_schema_conflict_projects_to_compatibility` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `state::tests::only_prepared_can_commit` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `record::tests::pending_revision_carries_cas_and_content_bytes` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `state::tests::rejected_revision_is_terminal` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `state::tests::state_vocabulary_is_stable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `state::tests::storage_text_round_trips_and_rejects_unknown` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `trace_repository::tests::endpoint_identity_is_validated_before_write` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `trace_repository::tests::port_is_object_safe` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `version_repository::tests::baseline_members_are_frozen_by_revision_identity_not_version_text` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-repository` | `units` | `EXEC-5da6ef7-58576-115318` | `version_repository::tests::both_ports_are_object_safe` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `units` | `EXEC-5da6ef7-58576-115318` | `config::tests::data_layout_follows_adr014` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `units` | `EXEC-5da6ef7-58576-115318` | `config::tests::empty_data_dir_is_rejected` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `units` | `EXEC-5da6ef7-58576-115318` | `config::tests::zero_busy_timeout_is_rejected_before_any_connection_attempt` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `application_depends_on_neither_runtime_nor_sqlite` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `public_api_is_curated_at_crate_root` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `repository_port_does_not_reference_the_sqlite_adapter` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `runtime_does_not_host_schema_execution_components` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `every_member_crate_carries_real_responsibility` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `kernel_source_contains_no_infrastructure_identifiers` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `lifecycle_and_execution_vocabularies_stay_disjoint` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `kernel_depends_on_no_other_modlattice_crate` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `schema_vocabularies_stay_separate_from_model_and_execution` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `domain_crates_do_not_depend_on_infrastructure` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `domain_crates_do_not_depend_on_application_or_runtime` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-runtime` | `architecture` | `EXEC-5da6ef7-58576-115318` | `dependency_graph_is_acyclic` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `compatibility::tests::adding_an_optional_field_is_backward_only` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `compatibility::tests::plan_requires_same_identity_and_a_real_version_bump` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `compatibility::tests::identical_contracts_are_bidirectionally_compatible` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `compatibility::tests::removing_a_field_and_its_required_is_breaking` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `compatibility::tests::undecidable_changes_are_unknown_and_not_compatible` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_definition::tests::duplicate_keys_within_a_schema_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `compatibility::tests::tightening_a_numeric_range_breaks_backward_only` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_definition::tests::empty_shell_definition_cannot_be_used_for_validation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `compatibility::tests::different_schema_identities_are_never_inferred` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_definition::tests::json_schema_carrier_must_declare_the_2020_12_dialect` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_definition::tests::eight_sections_are_all_present` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `compatibility::tests::making_a_field_required_breaks_backward` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_definition::tests::reference_carries_the_pinned_version` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_definition::tests::published_requires_going_through_validating_and_a_positive_verdict` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_definition::tests::silent_overwrite_of_a_published_version_is_impossible` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_definition::tests::revising_keeps_identity_and_produces_a_new_version` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_identity::tests::assigned_identities_are_distinct_and_never_nil` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_definition::tests::type_registry_is_built_from_the_definition` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_identity::tests::nil_identity_is_refused_before_persistence` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_identity::tests::malformed_external_text_is_not_silently_accepted` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_identity::tests::serde_round_trip_preserves_identity` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_metadata::tests::empty_description_is_stored_as_empty_not_placeholder` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_metadata::tests::metadata_starts_as_draft_only` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_metadata::tests::published_cannot_be_claimed_directly` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_metadata::tests::transition_delegates_to_the_state_table` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_status::tests::archived_is_terminal_and_only_published_backs_official_validation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_metadata::tests::bad_text_is_located_by_field_path` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_status::tests::published_state_has_no_way_back_to_draft` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_status::tests::serde_uses_the_stable_uppercase_form` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_status::tests::every_transition_in_the_table_is_accepted_and_the_rest_are_illegal_state` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `definition::schema_status::tests::vocabulary_is_exactly_the_five_published_states` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `error::schema_failure::tests::engine_failure_is_not_blamed_on_the_content` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `error::schema_failure::tests::every_schema_failure_uses_a_registered_pair` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `error::schema_failure::tests::message_names_the_subject_and_path_is_carried` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `error::schema_failure::tests::not_found_and_access_denied_are_distinguishable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `error::schema_failure::tests::version_unavailable_shares_the_not_found_code_by_design` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `error::schema_failure::tests::vocabulary_has_no_duplicates` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `loader::tests::rejects_empty_text` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `loader::tests::loads_a_minimal_definition` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `loader::tests::rejects_unknown_fields_including_status` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `parser::model_parser::tests::five_stages_are_always_recorded` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `parser::model_parser::tests::halting_point_is_reported_for_the_caller` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `loader::tests::loaded_definition_projects_back_to_the_same_wire_shape` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `parser::model_parser::tests::stage_vocabulary_is_stable_and_ordered` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `parser::model_parser::tests::missing_root_type_records_type_resolution_as_unexecuted` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `parser::model_parser::tests::non_object_root_fails_the_structure_stage` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `parser::model_parser::tests::syntax_failure_stops_the_pipeline_and_names_the_reason` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `parser::model_parser::tests::unbound_parsing_leaves_binding_type_and_reference_stages_unexecuted` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `parser::model_parser::tests::type_problems_are_collected_but_not_turned_into_a_verdict` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `loader::tests::source_digest_is_deterministic` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `parser::model_parser::tests::bound_parsing_binds_reference_and_collects_candidates` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::reference_resolver::tests::every_unpinned_or_latest_form_is_a_syntax_error` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::reference_resolver::tests::both_supported_kinds_round_trip_through_the_grammar` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::reference_resolver::tests::resolved_target_reports_kind_identity_and_workspace` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::reference_resolver::tests::the_other_three_kinds_are_named_but_unsupported` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::reference_resolver::tests::missing_and_inaccessible_are_different_answers` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::reference_resolver::tests::version_and_workspace_and_cycle_are_answered_separately` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::schema_resolver::tests::empty_resolver_resolves_nothing` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::schema_resolver::tests::overwriting_a_registered_version_is_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::schema_resolver::tests::a_missing_version_is_an_error_not_a_fallback` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::type_resolver::tests::calendar_dates_are_astronomically_correct` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::schema_resolver::tests::resolution_is_exact_and_carries_the_pinned_version` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `loader::tests::rejects_oversized_source` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::type_resolver::tests::illegal_enum_value_is_listed_against_declared_candidates` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::type_resolver::tests::date_and_datetime_formats_are_checked_by_value_not_by_shape` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::type_resolver::tests::unknown_type_is_named_not_guessed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::type_resolver::tests::anonymous_object_only_gets_a_shape_verdict` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::type_resolver::tests::undeclared_extension_backed_type_is_incompatible` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::type_resolver::tests::type_mismatch_keeps_the_field_path` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::type_resolver::tests::array_element_errors_point_at_the_offending_index` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `serialization::tests::contract_carries_no_status_field_in_the_wire_document` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `resolver::type_resolver::tests::missing_required_field_is_reported_and_optional_is_not` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `text::tests::key_rules_reject_every_form_that_cannot_be_compared` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `serialization::tests::contract_round_trips_through_the_loader_shape` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `text::tests::display_text_rules_are_the_documented_four` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `text::tests::long_text_allows_line_breaks_but_not_other_controls` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `serialization::tests::instance_digest_matches_the_kernel_canonical_rule` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `text::tests::property_keys_are_single_ascii_identifiers_not_dotted_keys` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `serialization::tests::canonical_text_is_key_order_independent` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `text::tests::text_failures_stay_inside_the_schema_failure_vocabulary` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::constraint_definition::tests::bad_text_and_unknown_rule_forms_are_caught` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::constraint_definition::tests::delegated_constraints_are_not_run_by_the_engine` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::constraint_definition::tests::inconsistent_ranges_and_empty_allow_lists_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::constraint_definition::tests::six_rule_elements_are_present` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::constraint_definition::tests::serde_round_trip_keeps_the_target_discriminant` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::extension_definition::tests::payload_vocabulary_is_three_and_only_two_are_executable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::extension_definition::tests::keys_and_names_follow_the_two_text_grammars` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::extension_definition::tests::serde_round_trip_and_unknown_field_rejection` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `serialization::tests::digest_is_stable_and_changes_only_with_content` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::field_definition::tests::all_six_declared_elements_are_present` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::extension_definition::tests::undeclared_extension_use_is_incompatible_not_ignored` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::field_definition::tests::identity_round_trips_as_text_and_rejects_nil` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::field_definition::tests::malformed_inputs_are_refused_with_paths` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::field_definition::tests::key_length_cap_is_the_documented_one` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::primitive_type::tests::serde_form_is_the_lowercase_contract_string` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::primitive_type::tests::four_types_cannot_stand_alone_without_declaration` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::field_definition::tests::renaming_the_label_keeps_identity` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::primitive_type::tests::shape_check_separates_the_four_json_discriminants` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::primitive_type::tests::uncovered_arch_types_are_rejected_not_approximated` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::primitive_type::tests::vocabulary_is_exactly_the_ten_p0_types` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::relationship_definition::tests::cardinality_is_a_range_not_a_string` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::field_definition::tests::derivation_is_deterministic_and_scoped` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::relationship_definition::tests::every_endpoint_and_carrier_must_be_well_formed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::relationship_definition::tests::relationship_kind_vocabulary_is_closed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_definition::tests::array_ref_cannot_lose_its_element_type` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::relationship_definition::tests::well_formed_relationship_round_trips` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_definition::tests::duplicate_enum_values_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_definition::tests::type_key_uses_the_dotted_key_grammar` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_definition::tests::base_and_declaration_must_be_consistent` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_definition::tests::duplicate_property_keys_inside_one_type_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_registry::tests::empty_registry_is_explicitly_empty` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_registry::tests::duplicate_and_shadowing_registration_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_definition::tests::type_ref_serde_rejects_ambiguous_shapes` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_registry::tests::field_references_must_close_over_the_registry` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_registry::tests::unregistered_named_type_is_not_fallback_guessed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_registry::tests::registration_is_additive_and_order_independent` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `types::type_registry::tests::ownership_cycles_are_caught_but_plain_association_may_loop` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::engine::tests::fail_fast_stops_the_layer_and_records_what_was_left` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::engine::tests::structural_pass_alone_never_claims_model_valid` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::engine::tests::reference_layer_answers_the_five_questions` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::rule::tests::rule_set_dispatch_is_order_preserving` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::rule::tests::duplicate_rule_ids_are_not_silently_overwritten` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::rule::tests::rule_types_map_onto_the_four_layers_only` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::engine::tests::missing_root_type_leaves_the_declared_type_check_unexecuted` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::engine::tests::syntax_layer_rejects_non_object_and_bad_keys` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::rule::tests::six_elements_are_carried_and_traceable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::tests::not_executed_is_never_reported_as_passed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::tests::status_vocabulary_is_stable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_issue::tests::codes_come_from_the_kernel_table` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::engine::tests::type_level_issues_carry_the_field_identity_into_structural` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_issue::tests::describe_is_human_readable_and_located` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::rule::tests::zero_version_and_bad_id_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_issue::tests::only_error_severity_blocks` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_issue::tests::location_can_carry_all_three_coordinates` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::engine::tests::machine_constraints_are_executed_and_located` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_result::tests::aggregation_follows_the_documented_four_rules` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_issue::tests::serde_shape_is_stable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_result::tests::backward_clock_is_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_result::tests::all_four_layers_are_always_present` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_result::tests::duplicate_layer_is_not_appended_twice` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_result::tests::explicit_validation_id_is_honoured_for_replay` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::engine::tests::every_layer_is_reported_even_when_nothing_was_declared` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_result::tests::timestamps_are_ordered_and_issues_keep_layer_order` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validator::tests::carrier_key_is_independent_of_member_order` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_result::tests::result_is_bound_to_a_revision_not_a_model` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validation_result::tests::serde_round_trip_keeps_layer_results` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::engine::tests::unexecutable_checks_are_recorded_not_passed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validator::tests::instance_paths_are_normalized_into_the_crate_vocabulary` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validator::tests::compiling_is_eager_and_reports_engine_failure_not_validation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validator::tests::prepare_exposes_carrier_problems_before_validating` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validator::tests::valid_and_invalid_instances_are_separated` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validator::tests::failure_carries_a_schema_side_pointer_when_available` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `units` | `EXEC-5da6ef7-58576-115318` | `validation::validator::tests::a_different_carrier_is_not_silently_reused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `canonical_serialization` | `EXEC-5da6ef7-58576-115318` | `numeric_forms_keep_their_representation_and_only_the_sign_bit_of_zero_is_normalized` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `canonical_serialization` | `EXEC-5da6ef7-58576-115318` | `an_unserializable_input_is_reported_instead_of_panicking` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `canonical_serialization` | `EXEC-5da6ef7-58576-115318` | `the_contract_deliberately_omits_the_lifecycle_status` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `canonical_serialization` | `EXEC-5da6ef7-58576-115318` | `null_is_kept_as_an_explicit_value_rather_than_dropped` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `canonical_serialization` | `EXEC-5da6ef7-58576-115318` | `key_order_does_not_change_the_canonical_text_or_digest` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `canonical_serialization` | `EXEC-5da6ef7-58576-115318` | `the_contract_projects_and_reads_back_without_losing_a_section` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `canonical_serialization` | `EXEC-5da6ef7-58576-115318` | `the_canonical_text_is_stable_json_that_reads_back_identically` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `canonical_serialization` | `EXEC-5da6ef7-58576-115318` | `unicode_and_escapes_survive_the_digest_without_normalization_drift` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `canonical_serialization` | `EXEC-5da6ef7-58576-115318` | `digesting_a_fifty_thousand_element_document_stays_well_inside_the_budget` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `a_migration_plan_carries_all_five_elements` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `identical_definitions_are_compatible_and_produce_no_changes` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `a_type_replacement_breaks_both_directions` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `dropping_an_enum_candidate_is_a_tightening_not_a_neutral_edit` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `adding_an_optional_property_is_backward_compatible` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `definitions_of_different_identity_are_never_judged_compatible` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `a_plan_never_crosses_schema_identities_or_repeats_a_version` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `the_level_vocabulary_is_exactly_the_four_documented_values` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `an_unjudgeable_change_accumulates_into_unknown` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `making_an_optional_field_required_breaks_backward_readers_only` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `migration_refuses_to_run_on_breaking_or_unknown_assessments` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `migration_checks_that_the_revision_matches_the_planned_source` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-5da6ef7-58576-115318` | `migration_produces_a_new_revision_and_leaves_the_source_untouched` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `a_non_object_root_fails_the_basic_structure_stage` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `a_broken_document_halts_at_syntax_and_the_rest_are_marked_not_executed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `a_carrier_of_the_wrong_dialect_cannot_be_constructed_let_alone_loaded` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `reference_candidates_are_collected_without_being_resolved` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `parsing_success_is_never_validation_success` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `without_a_binding_the_later_stages_are_not_executed_rather_than_passed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `malformed_sources_are_all_reported_as_definition_problems` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `the_five_parse_stages_are_recorded_in_order_each_with_an_outcome` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `the_loaded_contract_round_trips_to_the_same_wire_shape` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `external_input_cannot_claim_a_published_status` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `loader_and_parser` | `EXEC-5da6ef7-58576-115318` | `loading_keeps_the_digest_and_byte_count_of_the_exact_input` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `reference_resolution` | `EXEC-5da6ef7-58576-115318` | `a_missing_pinned_revision_is_reported_as_version_unavailable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `reference_resolution` | `EXEC-5da6ef7-58576-115318` | `missing_target_and_denied_access_are_different_facts` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `reference_resolution` | `EXEC-5da6ef7-58576-115318` | `a_pinned_reference_resolves_to_a_target_carrying_kind_and_identity` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `reference_resolution` | `EXEC-5da6ef7-58576-115318` | `a_cycle_in_the_reference_chain_is_detected_before_existence` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `reference_resolution` | `EXEC-5da6ef7-58576-115318` | `the_empty_directory_resolves_nothing_yet_reports_no_panic` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `reference_resolution` | `EXEC-5da6ef7-58576-115318` | `only_model_and_schema_references_are_supported_in_stage_one` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `reference_resolution` | `EXEC-5da6ef7-58576-115318` | `the_five_questions_have_five_distinct_answers` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `reference_resolution` | `EXEC-5da6ef7-58576-115318` | `cross_workspace_references_need_an_explicit_grant` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `reference_resolution` | `EXEC-5da6ef7-58576-115318` | `unpinned_or_unparsable_references_are_refused_at_parse_time` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-5da6ef7-58576-115318` | `name_length_and_shape_are_enforced_at_construction` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-5da6ef7-58576-115318` | `every_illegal_transition_is_refused_and_leaves_the_state_untouched` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-5da6ef7-58576-115318` | `published_definitions_are_reachable_only_through_the_documented_path` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-5da6ef7-58576-115318` | `duplicate_keys_across_the_four_sections_are_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-5da6ef7-58576-115318` | `a_carrier_declaring_the_wrong_dialect_is_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-5da6ef7-58576-115318` | `the_status_vocabulary_is_exactly_the_five_documented_states` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-5da6ef7-58576-115318` | `an_empty_carrier_is_refused_as_a_definition_not_as_a_validation_issue` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-5da6ef7-58576-115318` | `publishing_guards_mutation_and_revise_keeps_the_old_version_resolvable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-5da6ef7-58576-115318` | `a_published_definition_still_validates_the_same_instance_after_revise` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-5da6ef7-58576-115318` | `renaming_and_version_bump_never_change_the_schema_identity` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-5da6ef7-58576-115318` | `an_empty_resolver_reports_the_same_shape_as_a_missing_version` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-5da6ef7-58576-115318` | `a_draft_definition_can_be_resolved_but_is_flagged_as_not_publishable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-5da6ef7-58576-115318` | `a_missing_version_fails_loudly_instead_of_falling_back` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-5da6ef7-58576-115318` | `the_resolver_never_makes_compatibility_claims` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-5da6ef7-58576-115318` | `resolution_is_a_pure_function_of_the_pinned_coordinate` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-5da6ef7-58576-115318` | `latest_is_not_a_version_label_and_never_selects_the_newest` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-5da6ef7-58576-115318` | `an_unregistered_schema_identity_is_distinct_from_an_unusable_version` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-5da6ef7-58576-115318` | `republishing_over_an_existing_coordinate_is_refused` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-5da6ef7-58576-115318` | `display_text_rules_agree_on_every_probe` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-5da6ef7-58576-115318` | `dotted_key_rules_agree_on_every_probe` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-5da6ef7-58576-115318` | `long_text_rules_agree_except_for_the_documented_trim` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_extensibility` | `EXEC-5da6ef7-58576-115318` | `the_primitive_type_vocabulary_is_not_extended_by_special_cases` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_extensibility` | `EXEC-5da6ef7-58576-115318` | `an_extension_type_can_carry_constraints_and_be_registered_as_a_schema` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_extensibility` | `EXEC-5da6ef7-58576-115318` | `core_code_holds_no_branch_on_business_type_keys` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_extensibility` | `EXEC-5da6ef7-58576-115318` | `a_domain_type_never_seen_in_the_core_passes_resolution_and_validation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_system_p0` | `EXEC-5da6ef7-58576-115318` | `every_primitive_type_declares_its_own_shape_rule` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_system_p0` | `EXEC-5da6ef7-58576-115318` | `shape_matching_respects_the_ten_types_without_judging_content` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_system_p0` | `EXEC-5da6ef7-58576-115318` | `a_named_type_must_carry_the_declaration_its_base_requires` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_system_p0` | `EXEC-5da6ef7-58576-115318` | `a_registry_key_never_collides_with_a_primitive_type_name` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_system_p0` | `EXEC-5da6ef7-58576-115318` | `the_uncovered_type_vocabularies_are_rejected_not_approximated` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_system_p0` | `EXEC-5da6ef7-58576-115318` | `the_vocabulary_is_exactly_the_ten_p0_types` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_system_p0` | `EXEC-5da6ef7-58576-115318` | `all_ten_types_resolve_a_matching_instance_without_issues` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_system_p0` | `EXEC-5da6ef7-58576-115318` | `unresolved_named_references_are_closed_out_at_the_registry` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_system_p0` | `EXEC-5da6ef7-58576-115318` | `the_six_recognitions_of_section_7_2_each_produce_a_located_issue` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `type_system_p0` | `EXEC-5da6ef7-58576-115318` | `field_identity_survives_a_rename_inside_the_same_schema` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `a_bad_carrier_degrades_the_structural_layer_instead_of_falsifying_it` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `every_issue_carries_the_six_documented_rule_elements` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `an_unexecuted_layer_is_never_reported_as_passed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `parsing_and_validation_stay_separate_concerns` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `all_four_layers_are_always_reported_and_each_has_an_explicit_status` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `fail_fast_stops_the_remaining_rules_and_records_them_as_skipped` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `a_missing_root_type_marks_the_declared_type_check_unexecuted_not_passed` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `machine_constraints_are_counted_as_executed_checks_and_located` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `the_engine_records_which_engine_decided_the_structural_layer` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `structural_failure_wins_over_an_unexecuted_layer` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `the_reference_layer_executes_only_when_a_resolver_is_wired_in` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `pattern_constraints_are_declared_unexecutable_instead_of_passing` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validation_engine_layers` | `EXEC-5da6ef7-58576-115318` | `the_result_is_bound_to_a_revision_and_keeps_timestamp_order` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-5da6ef7-58576-115318` | `an_unusable_carrier_degrades_to_not_executed_through_the_prepare_channel` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-5da6ef7-58576-115318` | `a_second_implementation_can_be_injected_without_touching_the_crate` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-5da6ef7-58576-115318` | `other_layers_keep_running_when_the_structural_engine_is_swapped` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-5da6ef7-58576-115318` | `the_engine_type_never_leaks_into_the_domain_vocabulary` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-5da6ef7-58576-115318` | `the_same_instance_can_pass_one_engine_and_fail_another` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `content::tests::digest_mismatch_is_refused_before_write` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `content::tests::missing_object_is_none_not_error` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `migrations::tests::checksum_is_stable_and_sixty_four_hex_chars` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `migrations::tests::migration_table_is_strictly_increasing_and_starts_at_one` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `pragma::tests::already_matching_pragmas_are_skipped` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `pragma::tests::busy_timeout_is_issued_before_journal_mode` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `pragma::tests::synchronous_off_is_only_available_via_the_test_baseline` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `content::tests::two_char_bucket_and_round_trip` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `migrations::tests::applying_to_fresh_database_reaches_latest_version` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `store::tests::unparsable_column_values_become_integrity_errors` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `migrations::tests::init_script_creates_every_specified_table_and_six_unique_indexes` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `migrations::tests::reapplication_is_idempotent` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `migrations::tests::tampered_script_is_rejected` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `content::tests::same_digest_different_bytes_is_integrity_violation` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `store::tests::opening_creates_layout_and_applies_baseline` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `store::tests::test_off_baseline_is_the_only_way_to_get_synchronous_off` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `units` | `EXEC-5da6ef7-58576-115318` | `store::tests::reopening_an_existing_database_does_not_reapply_migrations` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `conformance` | `EXEC-5da6ef7-58576-115318` | `sqlite_conforms_row_version_cas` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `conformance` | `EXEC-5da6ef7-58576-115318` | `sqlite_conforms_revision_immutability` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `conformance` | `EXEC-5da6ef7-58576-115318` | `sqlite_conforms_create_and_read` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `conformance` | `EXEC-5da6ef7-58576-115318` | `sqlite_conforms_revision_atomicity` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `conformance` | `EXEC-5da6ef7-58576-115318` | `sqlite_conforms_outbox_per_commit` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `conformance` | `EXEC-5da6ef7-58576-115318` | `sqlite_conforms_recover_is_noop_when_clean` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `conformance` | `EXEC-5da6ef7-58576-115318` | `sqlite_conforms_digest_verified_on_read` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `conformance` | `EXEC-5da6ef7-58576-115318` | `sqlite_store_is_usable_through_the_port_only` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `conformance` | `EXEC-5da6ef7-58576-115318` | `sqlite_conforms_pagination_contract` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `conformance` | `EXEC-5da6ef7-58576-115318` | `sqlite_conforms_stale_cas_rejected` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-5da6ef7-58576-115318` | `execution_records_are_queryable_by_key_correlation_and_capability` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-5da6ef7-58576-115318` | `migration_ledger_is_idempotent_and_separated_from_business_versions` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-5da6ef7-58576-115318` | `execution_records_lock_after_terminal` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-5da6ef7-58576-115318` | `evidence_registry_verifies_digest_and_links_subject` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-5da6ef7-58576-115318` | `reopen_reads_back_committed_facts` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-5da6ef7-58576-115318` | `backup_snapshot_is_self_consistent_and_refuses_overwrite` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-5da6ef7-58576-115318` | `recover_classifies_the_three_crash_windows` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `pragma_baseline_is_applied_and_reported` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `crud_round_trip_and_filtered_query` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `schema_repository_guards_published_versions` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `stale_writer_loses_under_contention` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `revision_creation_leaves_no_half_done_asset` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `baseline_freezes_member_revisions` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `committed_revision_cannot_be_rewritten` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `failed_transaction_rolls_back_completely` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `trace_edges_are_idempotent_and_order_stable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `tampered_content_is_detected_not_silently_accepted` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `validation_results_are_revision_bound_and_immutable` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-5da6ef7-58576-115318` | `version_publish_rules_hold` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `doc` | `EXEC-5da6ef7-58576-115318` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 11) - compile fail` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-kernel` | `doc` | `EXEC-5da6ef7-58576-115318` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 24) - compile fail` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `doc` | `EXEC-5da6ef7-58576-115318` | `crates/modlattice-model/src/baseline/model_baseline.rs - baseline::model_baseline::ModelBaseline (line 30) - compile fail` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `doc` | `EXEC-5da6ef7-58576-115318` | `crates/modlattice-model/src/revision/model_revision.rs - revision::model_revision::ModelRevision (line 40) - compile fail` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `doc` | `EXEC-5da6ef7-58576-115318` | `crates/modlattice-model/src/reference/model_reference.rs - reference::model_reference::ModelReference (line 66) - compile fail` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `doc` | `EXEC-5da6ef7-58576-115318` | `crates/modlattice-model/src/identity/model_id.rs - identity::model_id::ModelIdentity (line 46) - compile fail` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-model` | `doc` | `EXEC-5da6ef7-58576-115318` | `crates/modlattice-model/src/identity/model_id.rs - identity::model_id::ModelIdentity (line 36) - compile fail` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `doc` | `EXEC-5da6ef7-58576-115318` | `crates/modlattice-schema/src/definition/schema_identity.rs - definition::schema_identity (line 17) - compile fail` | OK | 2026-12-19T11:53:18Z | — |
| `5da6ef7` | `modlattice-schema` | `doc` | `EXEC-5da6ef7-58576-115318` | `crates/modlattice-schema/src/definition/schema_identity.rs - definition::schema_identity (line 25) - compile fail` | OK | 2026-12-19T11:53:18Z | — |

<!-- 以下为手工追加的出口对账；`evidence.py` 只生成上方逐条用例表，重跑会覆盖本块，须先备份 _raw/f5-acceptance.md。 -->
## F5 出口对账（MLT-IMPL-01 §7.5 六条 + MLT-IMPL-06 §17 十三条）

判定口径：只有「测试名 + 通过状态」或「可复跑命令输出」才算证据；文档写了但无证据的一律记为缺口。

证据规模：`modlattice-repository` = 34 内联单测（十个端口 + 错误词表 + 查询/状态值对象）；
`modlattice-storage-sqlite` = 17 内联单测（migration / pragma / content / store）+ 12 §15 主链集成
+ 7 恢复与备份集成 + 10 端口一致性用例 = **46 例，全部跑真实 SQLite 文件库，零 Mock**；
`modlattice-model` 本轮新增 2 例钉住 canonical 与线形态的键名口径；
`cargo test --workspace` = **616 passed / 0 failed**（F4 收口时 539 → +77）；`bash scripts/check.sh` 六项全绿，`cargo doc` 零告警。

### MLT-IMPL-01 §7.5（阶段 1 F5 出口，6 条）

| # | 验收项 | 证据 | 状态 |
|---|---|---|---|
| 1 | 模型可以创建、读取和更新 | `sqlite_repository.rs::crud_round_trip_and_filtered_query` → ok（insert → get → 按类型/状态/分页过滤检索 → update_metadata 走 row_version）；`conformance.rs::sqlite_conforms_create_and_read`、`sqlite_conforms_row_version_cas` → ok；`reopen_reads_back_committed_facts` 证明读路径跨重启成立 | 通过 |
| 2 | 更新能够产生 Revision | `revision_creation_leaves_no_half_done_asset`（prepare 后内容目录**无对象**、未 prepare 直接 write_content → `NotFound(Revision)`）、`committed_revision_cannot_be_rewritten`（对已提交修订重放 → `Conflict{kind:RevisionPointer}`）、`sqlite_conforms_revision_atomicity` / `sqlite_conforms_revision_immutability` → ok；`history` 两条序号 1→2 且状态均 COMMITTED | 通过 |
| 3 | Version 能够引用指定 Revision | `version_publish_rules_hold` → ok（发布必须携带确定 `SourceRevisionId`，未提交的修订不得发布；凭版本号字符串造不出 Version；同标签二次发布 → `Conflict(VersionLabel)`；`VersionRepository::get/list/find_by_label` 均在该用例内真实走了一遍）；内联 `version_repository::tests::both_ports_are_object_safe` → ok | 通过 |
| 4 | Baseline 能够固定模型及其依赖 | `baseline_freezes_member_revisions` → ok（成员按 `(model_id, revision_id, digest)` 冻结；同模型两条修订被领域拒绝；成员指向不存在模型 → `NotFound`，事务整体回滚）；内联 `version_repository::tests::baseline_members_are_frozen_by_revision_identity_not_version_text` → ok | 通过 |
| 5 | 并发冲突可以检测 | `stale_writer_loses_under_contention` → ok（6 线程同基线竞争 + `std::sync::Barrier` 同刻起跑：成功恰 1、冲突恰 5、冲突 kind ∈ {RevisionPointer, RevisionNumber}、指针等于胜者修订、序号 2 且 PREPARED 的行数为 0）；`sqlite_conforms_stale_cas_rejected`、`sqlite_conforms_pagination_does_not_leak_probe_row` → ok | 通过 |
| 6 | 数据库和文件资产不一致可以发现 | `tampered_content_is_detected_not_silently_accepted`（改内容字节 → 巡检恰 1 条 `DigestMismatch` + `load_committed` 报错 + `recover().committed==0`）、`recover_classifies_the_three_crash_windows`（三窗口分别落三个库：ContentMissing / BaseMismatch→FAILED / IdempotentCommit）、`backup_snapshot_is_self_consistent_and_refuses_overwrite`（快照内内容腐烂被 `verify_backup` 指出）→ ok | 通过 |

### MLT-IMPL-06 §17（十三条）

| # | 验收标准 | 证据 | 状态 |
|---|---|---|---|
| 1 | Repository Port 与 SQLite Adapter 分离 | `repository/tests/conformance.rs` 只 use `modlattice_repository::*`（签名 `&dyn ModelRepository`）；`sqlite_store_is_usable_through_the_port_only` 把 `SqliteStore` 装箱为 `Box<dyn ModelRepository>` 后语义不变；内联 `model_repository::tests::port_never_returns_sql_shapes`（签名不含 Connection/SQL/自增主键）+ 六处 `*_is_object_safe` 用例（覆盖九个仓储端口 trait 的装箱可用性）→ ok | 通过 |
| 2 | 领域模块不依赖 SQLite | `scripts/deps-check.py`：`modlattice-kernel/model/schema/repository/capability/application` 的外部依赖清单里均无 `rusqlite`；`rusqlite` 在整个 workspace 的**声明侧只有一处** = `crates/modlattice-storage-sqlite/Cargo.toml`（装配根 `modlattice-runtime` 也不直接依赖它，只经端口装箱持有 adapter），源码侧命中仅 storage-sqlite 的 10 个 src 模块 + `tests/sqlite_recovery.rs`，另加 `architecture.rs` 里把它列为禁用标识的断言本身；`runtime/tests/architecture.rs` 12 例 → ok | 通过 |
| 3 | Model 与 Revision 可以可靠持久化 | `crud_round_trip_and_filtered_query` + `reopen_reads_back_committed_facts`（`row_version==2`、history 全 COMMITTED、`load_committed` 摘要一致、Outbox 投递状态跨重启可见）→ ok | 通过 |
| 4 | Revision 不可被原地覆盖 | `committed_revision_cannot_be_rewritten` → ok；`sqlite_conforms_revision_immutability` → ok；FAILED 为终态（`state::tests::rejected_revision_is_terminal`、`only_prepared_can_commit`）→ ok | 通过 |
| 5 | Revision 创建具有事务原子性 | `revision_creation_leaves_no_half_done_asset`、`failed_transaction_rolls_back_completely`（基线成员模型不存在 → `NotFound`，头行与成员行均无残留，同 store 后续仍可写）→ ok；内联 `pending_revision_carries_cas_and_content_bytes` | 通过 |
| 6 | Version 明确引用 Revision | `version_publish_rules_hold` + `a_version_always_names_the_revision_it_came_from`（model crate 集成）→ ok | 通过 |
| 7 | Baseline 固定确定的模型状态集合 | `baseline_freezes_member_revisions` + `baseline_membership.rs`（7 例，F3 建）→ ok | 通过 |
| 8 | 并发更新具有明确冲突处理 | `stale_writer_loses_under_contention` → ok；`error::tests::conflict_carries_the_four_required_elements`（ModelId/Expected/Actual/Kind 四要素，§10）+ `conflict_kind_codes_are_distinct_per_semantics` → ok | 通过 |
| 9 | 内容摘要可以独立校验 | `case_digest_is_verified_on_read`（摘要由 `canonical_content_text` 算出，跨实现可比对）、`content::tests::digest_mismatch_is_refused_before_write`、`same_digest_different_bytes_is_integrity_violation`、`two_char_bucket_and_round_trip` → ok | 通过 |
| 10 | 数据库 Migration 可追踪 | `migration_ledger_is_idempotent_and_separated_from_business_versions`（账本逐条对齐脚本 checksum、重复执行 `is_noop`、篡改账本摘要 → `MigrationFailure`、业务 Schema 版本不推进结构版本）+ 内联 `migrations::tests` 6 例（含 `init_script_creates_every_specified_table_and_six_unique_indexes`）→ ok | 通过 |
| 11 | 数据库重启后资产能够恢复 | `reopen_reads_back_committed_facts` → ok（drop 连接后重开同一数据目录，模型/修订/内容对象/投递状态/巡检结论全部读回） | 通过 |
| 12 | 事务失败不会留下不完整记录 | `failed_transaction_rolls_back_completely`、`recover_classifies_the_three_crash_windows`②（判死后指针不动、二次 recover 不重复处置）、`store::tests::opening_creates_layout_and_applies_baseline` → ok | 通过 |
| 13 | SQLite 集成测试通过 | `cargo test -p modlattice-storage-sqlite` = **46 passed / 0 failed**（17 内联 + 12 + 7 + 10），见上方逐条用例表与 `_raw/f5-check.log` | 通过 |

### MLT-IMPL-06 §15 十二项 → 用例落点

| §15 项 | 用例（真实 SQLite） |
|---|---|
| 1 Model 创建和读取 | `crud_round_trip_and_filtered_query`、`sqlite_conforms_create_and_read` |
| 2 Revision 原子创建 | `revision_creation_leaves_no_half_done_asset`、`sqlite_conforms_revision_atomicity` |
| 3 Revision 不可变性 | `committed_revision_cannot_be_rewritten`、`sqlite_conforms_revision_immutability` |
| 4 Version 发布规则 | `version_publish_rules_hold` |
| 5 Baseline 完整性 | `baseline_freezes_member_revisions` |
| 6 并发更新冲突 | `stale_writer_loses_under_contention`（6 线程 Barrier）、`sqlite_conforms_stale_cas_rejected` |
| 7 内容摘要校验 | `sqlite_conforms_digest_verified_on_read`、`tampered_content_is_detected_not_silently_accepted` |
| 8 事务回滚 | `failed_transaction_rolls_back_completely`、`sqlite_conforms_recover_is_noop_when_clean` |
| 9 数据库 Migration | `migration_ledger_is_idempotent_and_separated_from_business_versions` + 内联 `migrations::tests` 6 例 |
| 10 重启后资产恢复 | `reopen_reads_back_committed_facts` |
| 11 损坏或缺失内容识别 | 损坏半边：`tampered_content_is_detected_not_silently_accepted`；缺失半边：`recover_classifies_the_three_crash_windows`①（已提交修订内容对象被删 → 巡检恰 1 条 `ContentMissing`，读路径 `IntegrityViolation`，recover 不伪造成功）；快照半边：`backup_snapshot_...` |
| 12 Repository 接口一致性 | `storage-sqlite/tests/conformance.rs` 10 例（把 `repository/tests/conformance.rs` 的 9 个 `case_*` 挂到真实 `SqliteStore` + 端口装箱） |

除 §15 十二项外，F5 另落地：PRAGMA 基线（`pragma_baseline_is_applied_and_reported`）、Schema 仓储（`schema_repository_guards_published_versions`）、验证结果仓储（`validation_results_are_revision_bound_and_immutable`）、Trace 边表（`trace_edges_are_idempotent_and_order_stable`）、执行记录十一态终态锁定（`execution_records_lock_after_terminal`）、执行检索面（`execution_records_are_queryable_by_key_correlation_and_capability`）、证据登记（`evidence_registry_verifies_digest_and_links_subject`）、备份（`backup_snapshot_is_self_consistent_and_refuses_overwrite`）。

### 计划 §F5 交付清单 → 落点

| 计划项 | 落点 | 证据 |
|---|---|---|
| 十个 Port（形状继承 poc03 并按 IMPL-06 扩展） | `modlattice-repository/src/` 十个 trait 分 8 个文件：`model_repository`、`schema_repository`（`SchemaRepository` + `ValidationResultRepository`）、`version_repository`（`VersionRepository` + `BaselineRepository`）、`execution_repository`（`ExecutionRepository` + `EvidenceRepository`）、`trace_repository`、`backup_repository`、`content_store`，外加 `error/record/query/state` 四个值对象与错误词表模块 | 内联 34 例（八个端口对象安全 + 词表不合并 + 签名不泄漏 SQL 形态） |
| 14 张表（13 张业务表 + `schema_migrations` 账本）+ §5.2 六条唯一索引（另加 `ux_executions_idempotency`，共 7 条） | `storage-sqlite/migrations/0001_init.sql`（`include_str!` 内嵌） | `init_script_creates_every_specified_table_and_six_unique_indexes` |
| 两阶段写入 prepare/write_content/commit | `model_store.rs` | `revision_creation_leaves_no_half_done_asset`、`state::tests::only_prepared_can_commit` |
| `base_revision` 必备列 + CAS | 同上（`models.current_revision_id IS ?` + `row_version`） | `stale_writer_loses_under_contention`、`sqlite_conforms_row_version_cas` |
| 回滚后立即置 FAILED、被拒修订不得复活 | `commit_prepared` 失败分支 + `commit` 的 `RevisionState::Failed` 分支 | `recover_classifies_the_three_crash_windows`② |
| `recover()` 三分支 | `model_store.rs::recover` | 同上①②③ |
| PRAGMA 基线（busy_timeout 先于 journal_mode、已符合则跳过、OFF 仅测试对照） | `pragma.rs` + `store.rs` | `busy_timeout_is_issued_before_journal_mode`、`already_matching_pragmas_are_skipped`、`synchronous_off_is_only_available_via_the_test_baseline` |
| 存储布局 `repo.db` + `content/`（两位前缀 + tmp→rename） | `store.rs::open`、`content.rs` | `opening_creates_layout_and_applies_baseline`、`two_char_bucket_and_round_trip` |
| `VACUUM INTO` 在线快照 + `integrity_check` + 复跑巡检 | `backup_store.rs` | `backup_snapshot_is_self_consistent_and_refuses_overwrite` |
| Migration 表 `(version, applied_at, checksum)` | `migrations.rs` | `migration_ledger_is_idempotent_and_separated_from_business_versions` |
| 数据库结构版本与业务 Schema 版本分离 | `schema_version()` vs `schemas` 表 | 同上（登记 `9.9.9` 后结构版本不变） |

### 设计取舍与本轮事实修正（有据可查，非静默省略）

1. **canonical 形态与 serde 线形态是两套键名，读回必须走 `from_value`**（本轮逼出的真实缺陷）：`ModelContent::to_value()` 按 ADR-017 产出 `schemaReference`/`schemaId`，而 `impl Serialize` 产出 `schema_reference`/`schema_id`；适配器写前者、读时用 `from_str::<ModelContent>` 会导致**每条已提交修订都读不回来**。修法是在 model crate 新增对称还原入口 `SchemaReference::from_value` / `ModelContent::from_value`（缺键、非文本值一律 `Validation`+`BUSINESS_RULE_VIOLATION`），并把口径钉在两条新单测 `canonical_form_round_trips_and_refuses_the_wire_form` 上——不是放宽测试。
2. **`detect_inconsistency()` 只把「已提交修订的内容异常」算作损坏**（照 ADR-004 §7 字面）：在途 `PREPARED` 行内容缺失是 prepare→write_content→commit 之间的**正常状态**，若一并报出，任何并发写入都会被巡检误判为损坏。因此 §15 第 11 项的「缺失」半边改用「正常提交后删对象」构造，`recover_classifies_the_three_crash_windows`① 显式断言在途窗口巡检为 0 条、恢复计数为 1，两条判定各自独立留痕。
3. **BaseMismatch 窗口无法用合法调用序列复现**：`prepare` 强制 `base_revision == expected_current`，且 `(model_id, revision_number)` 唯一索引会拦住同基线竞争者（这正是 §15 第 6 项要证的语义）。真实成因是崩溃/并发交织后的落盘状态，故用例②直接 `UPDATE model_revisions SET base_revision` 复现现场再验 `recover()` 分支——测试内已写明该理由，不是绕约束。
4. **终态锁定必须先于完整性检查**（改实现）：`update_status` 原先先查「终态必须带 completed_at」，导致改写已终态的记录收到误导性的 `IntegrityViolation`，ADR-010 要求的 `Conflict{kind:ExecutionState}` + `EXECUTION_TERMINAL_LOCKED` 永远读不到。现顺序为：状态机判定 → completed_at 判定；`execution_records_lock_after_terminal` 同时锁住两条（终态改写 → Conflict；Running→Succeeded 缺时间 → IntegrityViolation）。
5. **`rusqlite::Row::get::<_, String>` 不做 INTEGER→文本隐式转换**：`store.rs::window()`（供 trace/outbox 等自由文本列复用）改为经 `rusqlite::types::Value` 逐类型转文本；此前 `error_count`（INTEGER）直接触发 `Invalid column type Integer`。这是测试逼出的适配器缺陷，非测试口径问题。
6. **两处 SQL 笔误 `SELECT COUNT FROM …`**（SQLite 语法错）→ `COUNT(*)`：分别在 `model_store.rs::update_metadata` 失败分支与 `store.rs` 内联测试。原路径只在错误分支上，故此前从未被触发——说明「错误分支也需要测试」这条纪律成立。
7. **十个端口由单个 `SqliteStore` 全实现**带来的副作用：同名方法（`get`/`list`/`insert`）在测试侧必须写成 `ModelRepository::get(&store, ..)` 等限定形式；这是端口设计的正常代价，不改端口。
8. **conformance 用例经 `#[path]` 而非 dev-dependency 复用**：`deps-check.py` 禁令 6 禁止 `modlattice-repository` 依赖任何 adapter，加 dev 依赖同样会把依赖边写进 `cargo metadata`；把用例做成 lib 导出又会让测试专用代码进入公共 API。故 `storage-sqlite/tests/conformance.rs` 用 `#[path = "../../modlattice-repository/tests/conformance.rs"] mod cases;` 并入同一份源码。副作用：`cargo test -p modlattice-repository --test conformance` 显示 0 例（用例本体是 `pub fn`，执行发生在 adapter 侧，10 例）。
9. **`CurrentPragmas.journal_mode` 归一为大写常量文本**（`"WAL"`/`"MEMORY"`/…），`synchronous` 由整数映射为 `"OFF"/"NORMAL"/"FULL"`：SQLite 实测返回小写 `wal`，测试原以字面小写断言，现按归一口径断言（归一发生在 `read_pragmas`，是刻意的稳定形态）。
10. **内容落文件而非 §9.3 建议的库内 BLOB**：继承 ADR-014 的「SHA-256 内容寻址目录 + tmp→rename」，与两阶段写入协议天然对齐。
11. **`ExecutionRecord` 落 16 字段**（计划文字写「十五字段」）：多出 `trace_context`，为 IMPL-07 §6.2 的执行链关联预留；全部字段可查询，未缩减。
12. **`models` 增 `associations`/`slug` 列**，不建 `model_layer` 列（层由 `ModelTypeRegistry` 决定，冗余落库会漂移）；`current_revision_id` 不声明外键（两阶段写入期间指针必须先于修订行存在，外键会把合法中间态判成违约）。
13. **`PRAGMA foreign_keys=ON` + `capability_definitions/registrations` 用 JSON payload 列**：阶段 1 能力定义尚未进入 F6 契约细化，先把结构约束留给领域侧构造校验，避免第二套 Schema 表。
14. **端口错误词表的三处补齐**（均为 F5 需要而非扩张）：`ConflictKind` 增 `ExecutionState`（终态锁定有独立稳定码，不复用修订/版本冲突码）；`AssetKind` 增 `Backup`；`SchemaStatus::parse` / `ModelStatus::parse` 为仓储读回补齐；`Page` 越界复用 `IntegrityViolation`；storage-sqlite 引入 `uuid`（VACUUM 回执与内容寻址需要）。

### 已知缺口（不在 F5 关闭）

1. **多进程真实并发未测**：现有并发用例是单进程 6 线程共享同一 `SqliteStore`；跨进程写争用、掉电/`fsync` 失败窗口未测（计划 §范围外与风险已登记）。
2. **`detect_inconsistency()` 全表扫描开销未测**：无规模基线用例，大库性能未知（ADR-004 §Consequences 同样登记）。
3. **内容目录无 GC**：`ContentDir` 刻意不提供 `delete`（否则「已提交修订内容被删」从异常变成可编程常规操作），孤儿对象清理属存储治理，留后续阶段。
4. **Repository 尚无应用服务/装配接线**：`modlattice-application`、`modlattice-runtime` 只在本阶段保证了端口可装箱与依赖禁令，真实用例编排（含 `SchemaResolver` 走 `schemas` 表替代 `InMemorySchemaResolver`）在 F6/F7 落地。
5. **Validation 结果的规则内容仍由调用方提供**：F4 缺口 4 延续——F5 只保证「按 Revision 绑定、不可改写、可分页查询」，七条 TaskFlow 领域规则在 F7 落。
6. **Outbox 只有投递标记，没有投递器**：`mark_delivered` 幂等已被 `sqlite_conforms_outbox_per_commit` 锁定，但重试策略/死信/退避属 F6 之后的运行时议题。
7. **快照只做「自洽 + 拒绝覆盖」，未做「从快照整库重开」**：`verify_backup` 与 `BackupReceipt::is_recoverable` 已可判定可用性，真正把快照目录交给 `SqliteStore::open` 重跑业务读路径的演练留 F7 Golden Project 一并做（ADR-014 §Consequences 要求恢复后复跑 `detect_inconsistency()`，本阶段已在同库路径上验证）。
