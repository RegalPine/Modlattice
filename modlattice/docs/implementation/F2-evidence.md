# F2 测试证据：Domain Kernel 与基础领域类型

- execution_id：`EXEC-3c4dcd7-11552-062544`
- commit_id：`3c4dcd7`
- timestamp：`2026-12-19T06:25:44Z`
- 工具链：`cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin`
- `cargo test --workspace` 汇总：134 passed / 0 failed

## 按 crate 汇总

| crate | test_suite | 用例数 | ok | FAILED | ignored | test_status |
|---|---|---:|---:|---:|---:|---|
| `modlattice-application` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-capability` | 全套件合计 | 6 | 6 | 0 | 0 | PASSED |
| `modlattice-kernel` | 全套件合计 | 103 | 103 | 0 | 0 | PASSED |
| `modlattice-model` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-repository` | 全套件合计 | 3 | 3 | 0 | 0 | PASSED |
| `modlattice-runtime` | 全套件合计 | 13 | 13 | 0 | 0 | PASSED |
| `modlattice-schema` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-storage-sqlite` | 全套件合计 | 3 | 3 | 0 | 0 | PASSED |

## 逐条用例

| commit_id | crate | test_suite | execution_id | test | test_status | timestamp | 失败详情 |
|---|---|---|---|---|---|---|---|
| `3c4dcd7` | `modlattice-application` | `units` | `EXEC-3c4dcd7-11552-062544` | `error::tests::category_and_code_pass_through_unchanged` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-application` | `units` | `EXEC-3c4dcd7-11552-062544` | `error::tests::display_keeps_stable_pair_and_adds_context` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-capability` | `units` | `EXEC-3c4dcd7-11552-062544` | `status::tests::authorized_denied_never_becomes_handler_failure` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-capability` | `units` | `EXEC-3c4dcd7-11552-062544` | `status::tests::rejected_terminal_lock_reports_conflict` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-capability` | `units` | `EXEC-3c4dcd7-11552-062544` | `status::tests::status_vocabulary_is_reused_not_invented` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-capability` | `units` | `EXEC-3c4dcd7-11552-062544` | `status::tests::terminal_states_have_no_successors` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-capability` | `execution_status_contract` | `EXEC-3c4dcd7-11552-062544` | `illegal_transition_carries_locatable_code` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-capability` | `execution_status_contract` | `EXEC-3c4dcd7-11552-062544` | `public_vocabulary_exposes_exactly_eleven_states` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `context::execution_context::tests::actor_type_vocabulary_is_reused_not_invented` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `context::execution_context::tests::build_reports_every_missing_required_field` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `context::execution_context::tests::trace_context_shape_is_enforced` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `error::domain_error::tests::external_projection_ignores_human_text` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `error::domain_error::tests::category_vocabulary_is_reused_not_invented` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `context::execution_context::tests::derived_execution_keeps_correlation_but_switches_execution` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `context::execution_context::tests::start_and_builder_agree_on_shape` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `context::execution_context::tests::serde_rejects_unknown_fields_and_round_trips` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `error::domain_error::tests::stable_codes_do_not_collide` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `error::kernel_violation::tests::kernel_error_mapping_is_one_to_one` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `error::kernel_violation::tests::kernel_vocabulary_is_reused_not_invented` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `error::kernel_violation::tests::violation_carries_locatable_path_and_stable_pair` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `event::domain_event::tests::command_and_event_are_separate_vocabulary` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `event::domain_event::tests::envelope_carries_dedup_identity_and_subject` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `event::domain_event::tests::unstable_event_type_names_are_rejected` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `event::domain_event::tests::serde_round_trip_keeps_envelope_equal` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `identity::entity_id::tests::content_identity_is_deterministic_and_namespace_scoped` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `identity::entity_id::tests::generated_id_is_v7_and_orderable` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `identity::entity_id::tests::parse_accepts_canonical_text_and_rejects_variants` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `identity::entity_id::tests::serde_uses_stable_lowercase_text` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `identity::newtypes::tests::newtypes_are_distinct_types_at_runtime` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `identity::newtypes::tests::same_base_identity_wraps_to_equal_text_but_keeps_type` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::canonical::tests::escaping_matches_serde_json_minimal_set` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::canonical::tests::key_insertion_order_does_not_change_output` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::canonical::tests::nfc_colliding_keys_are_rejected` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::canonical::tests::numbers_follow_v1_rules` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::canonical::tests::non_finite_numbers_cannot_reach_canonical_layer` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::canonical::tests::object_keys_are_byte_sorted_and_arrays_keep_order` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::canonical::tests::unicode_is_nfc_normalized_but_non_ascii_is_raw` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::content_digest::tests::malformed_digest_text_is_rejected` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::canonical::tests::null_and_empty_containers_are_preserved` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::content_digest::tests::sha256_golden_vectors_from_independent_implementation` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::revision_number::tests::ordering_and_monotonic_progress` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::revision_number::tests::serializes_as_bare_number` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::content_digest::tests::hex_round_trip_is_lowercase_and_fixed_length` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::revision_number::tests::zero_and_overflow_are_rejected` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::timestamp::tests::canonical_text_always_has_six_fraction_digits` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::timestamp::tests::construction_normalizes_to_utc` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::timestamp::tests::out_of_range_is_rejected_not_wrapped` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::timestamp::tests::round_trip_is_stable_and_ordered` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::timestamp::tests::sub_microsecond_precision_is_dropped_at_construction` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `units` | `EXEC-3c4dcd7-11552-062544` | `value::canonical::tests::depth_beyond_limit_is_reported_as_invalid_value` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `canonical_digest` | `EXEC-3c4dcd7-11552-062544` | `nfc_equivalent_strings_cannot_be_distinguished_after_normalization` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `canonical_digest` | `EXEC-3c4dcd7-11552-062544` | `golden_content_identity_is_reproducible` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `canonical_digest` | `EXEC-3c4dcd7-11552-062544` | `golden_corpus_locks_the_v1_wording` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `canonical_digest` | `EXEC-3c4dcd7-11552-062544` | `deeply_nested_input_fails_as_error_not_crash` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `canonical_digest` | `EXEC-3c4dcd7-11552-062544` | `property_digest_matches_canonical_bytes_and_is_stable` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `canonical_digest` | `EXEC-3c4dcd7-11552-062544` | `property_key_order_never_changes_digest_or_identity` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-3c4dcd7-11552-062544` | `command_and_event_are_two_non_convertible_vocabularies` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-3c4dcd7-11552-062544` | `domain_modules_can_define_their_own_events` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-3c4dcd7-11552-062544` | `event_identity_is_the_dedup_key_and_is_independent_of_content` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-3c4dcd7-11552-062544` | `events_are_pure_data_without_infrastructure_handles` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-3c4dcd7-11552-062544` | `event_type_must_be_a_stable_matchable_key` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-3c4dcd7-11552-062544` | `envelope_is_the_persistable_outbox_row_shape` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `domain_event_expression` | `EXEC-3c4dcd7-11552-062544` | `one_user_intent_groups_multiple_facts` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-3c4dcd7-11552-062544` | `domain_error_is_usable_as_a_std_error` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-3c4dcd7-11552-062544` | `human_text_and_path_do_not_affect_the_contract_pair` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-3c4dcd7-11552-062544` | `violation_message_names_the_subject_type_for_localisation` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-3c4dcd7-11552-062544` | `internal_kinds_map_onto_l1_without_inventing_a_fifth_set` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-3c4dcd7-11552-062544` | `l1_vocabulary_equals_the_authoritative_eleven` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-3c4dcd7-11552-062544` | `every_error_category_the_kernel_needs_is_expressible_and_distinct` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-3c4dcd7-11552-062544` | `l2_codes_are_unique_screaming_snake` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `error_taxonomy` | `EXEC-3c4dcd7-11552-062544` | `real_public_api_failures_carry_the_documented_pair` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `execution_context` | `EXEC-3c4dcd7-11552-062544` | `actor_type_vocabulary_is_exact` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `execution_context` | `EXEC-3c4dcd7-11552-062544` | `empty_builder_lists_every_missing_field_at_once` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `execution_context` | `EXEC-3c4dcd7-11552-062544` | `trace_context_shape_is_enforced` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `execution_context` | `EXEC-3c4dcd7-11552-062544` | `each_missing_required_field_is_reported_by_name` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `execution_context` | `EXEC-3c4dcd7-11552-062544` | `seven_fields_are_mandatory_and_two_are_optional` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `execution_context` | `EXEC-3c4dcd7-11552-062544` | `context_carries_exactly_nine_fields_and_no_authorization_state` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `execution_context` | `EXEC-3c4dcd7-11552-062544` | `unknown_fields_cannot_smuggle_protocol_objects` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_format` | `EXEC-3c4dcd7-11552-062544` | `accepted_text_is_canonical_and_stable` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_format` | `EXEC-3c4dcd7-11552-062544` | `entity_id_rejects_every_non_canonical_spelling` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_format` | `EXEC-3c4dcd7-11552-062544` | `error_message_does_not_leak_sensitive_detail` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_format` | `EXEC-3c4dcd7-11552-062544` | `every_newtype_applies_the_same_validation` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_format` | `EXEC-3c4dcd7-11552-062544` | `try_from_is_the_same_gate_as_parse` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_isolation` | `EXEC-3c4dcd7-11552-062544` | `every_identity_type_is_distinct` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_isolation` | `EXEC-3c4dcd7-11552-062544` | `shared_underlying_value_does_not_imply_identity_equality` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_isolation` | `EXEC-3c4dcd7-11552-062544` | `nil_identity_is_detectable_and_never_generated` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_isolation` | `EXEC-3c4dcd7-11552-062544` | `only_the_documented_construction_entries_exist` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_isolation` | `EXEC-3c4dcd7-11552-062544` | `type_names_are_unique_and_usable_in_diagnostics` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_serde` | `EXEC-3c4dcd7-11552-062544` | `serde_error_text_is_actionable_not_a_panic` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_serde` | `EXEC-3c4dcd7-11552-062544` | `ids_survive_struct_and_map_round_trip` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_serde` | `EXEC-3c4dcd7-11552-062544` | `identity_serde_contract_holds_for_every_kind` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `identity_serde` | `EXEC-3c4dcd7-11552-062544` | `generated_ids_are_unique_across_many_draws` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `public_api_availability` | `EXEC-3c4dcd7-11552-062544` | `public_surface_is_value_semantic_and_thread_safe` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `public_api_availability` | `EXEC-3c4dcd7-11552-062544` | `published_vocabulary_sizes_are_locked` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `public_api_availability` | `EXEC-3c4dcd7-11552-062544` | `context_event_and_error_api_composes_end_to_end` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `public_api_availability` | `EXEC-3c4dcd7-11552-062544` | `value_objects_expose_the_documented_operations` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `public_api_availability` | `EXEC-3c4dcd7-11552-062544` | `all_identity_newtypes_expose_the_same_api` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-3c4dcd7-11552-062544` | `clock_readings_are_monotonic_enough_for_audit` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-3c4dcd7-11552-062544` | `unix_nanosecond_bridge_round_trips_within_the_microsecond_rule` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-3c4dcd7-11552-062544` | `ordering_is_absolute_and_independent_of_offset_spelling` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-3c4dcd7-11552-062544` | `canonical_text_is_the_only_storage_and_digest_form` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-3c4dcd7-11552-062544` | `sub_microsecond_input_cannot_produce_two_distinct_values` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-3c4dcd7-11552-062544` | `same_instant_written_differently_is_one_value` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-3c4dcd7-11552-062544` | `timestamps_feed_canonical_digest_stably` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `value_equality` | `EXEC-3c4dcd7-11552-062544` | `content_digest_and_identity_are_not_interchangeable` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `value_equality` | `EXEC-3c4dcd7-11552-062544` | `identical_content_under_different_representation_differs_by_design` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `value_equality` | `EXEC-3c4dcd7-11552-062544` | `entity_equality_is_identity_based_while_content_may_differ` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `value_equality` | `EXEC-3c4dcd7-11552-062544` | `namespace_participates_in_content_derived_identity` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `value_equality` | `EXEC-3c4dcd7-11552-062544` | `value_objects_compare_by_value_not_by_provenance` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-model` | `units` | `EXEC-3c4dcd7-11552-062544` | `layer::tests::layer_serde_round_trip_is_stable` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-model` | `units` | `EXEC-3c4dcd7-11552-062544` | `layer::tests::layer_vocabulary_is_four_and_stable` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-repository` | `units` | `EXEC-3c4dcd7-11552-062544` | `state::tests::only_prepared_can_commit` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-repository` | `units` | `EXEC-3c4dcd7-11552-062544` | `state::tests::rejected_revision_is_terminal` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-repository` | `units` | `EXEC-3c4dcd7-11552-062544` | `state::tests::state_vocabulary_is_stable` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `units` | `EXEC-3c4dcd7-11552-062544` | `config::tests::data_layout_follows_adr014` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `units` | `EXEC-3c4dcd7-11552-062544` | `config::tests::empty_data_dir_is_rejected` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `units` | `EXEC-3c4dcd7-11552-062544` | `config::tests::zero_busy_timeout_is_rejected_before_any_connection_attempt` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `architecture` | `EXEC-3c4dcd7-11552-062544` | `application_depends_on_neither_runtime_nor_sqlite` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `architecture` | `EXEC-3c4dcd7-11552-062544` | `public_api_is_curated_at_crate_root` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `architecture` | `EXEC-3c4dcd7-11552-062544` | `repository_port_does_not_reference_the_sqlite_adapter` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `architecture` | `EXEC-3c4dcd7-11552-062544` | `runtime_does_not_host_schema_execution_components` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `architecture` | `EXEC-3c4dcd7-11552-062544` | `every_member_crate_carries_real_responsibility` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `architecture` | `EXEC-3c4dcd7-11552-062544` | `kernel_source_contains_no_infrastructure_identifiers` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `architecture` | `EXEC-3c4dcd7-11552-062544` | `kernel_depends_on_no_other_modlattice_crate` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `architecture` | `EXEC-3c4dcd7-11552-062544` | `domain_crates_do_not_depend_on_infrastructure` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `architecture` | `EXEC-3c4dcd7-11552-062544` | `dependency_graph_is_acyclic` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-runtime` | `architecture` | `EXEC-3c4dcd7-11552-062544` | `domain_crates_do_not_depend_on_application_or_runtime` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-schema` | `units` | `EXEC-3c4dcd7-11552-062544` | `validation::tests::not_executed_is_never_reported_as_passed` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-schema` | `units` | `EXEC-3c4dcd7-11552-062544` | `validation::tests::status_vocabulary_is_stable` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-storage-sqlite` | `units` | `EXEC-3c4dcd7-11552-062544` | `pragma::tests::already_matching_pragmas_are_skipped` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-storage-sqlite` | `units` | `EXEC-3c4dcd7-11552-062544` | `pragma::tests::busy_timeout_is_issued_before_journal_mode` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-storage-sqlite` | `units` | `EXEC-3c4dcd7-11552-062544` | `pragma::tests::synchronous_off_is_only_available_via_the_test_baseline` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `doc` | `EXEC-3c4dcd7-11552-062544` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 24) - compile fail` | OK | 2026-12-19T06:25:44Z | — |
| `3c4dcd7` | `modlattice-kernel` | `doc` | `EXEC-3c4dcd7-11552-062544` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 11) - compile fail` | OK | 2026-12-19T06:25:44Z | — |

<!-- 以下为手工追加的出口对账；`evidence.py` 只生成上方逐条用例表，重跑会覆盖本块，须先备份 _raw/f2-acceptance.md。 -->
## F2 出口对账（MLT-IMPL-01 §7.2 五条 + MLT-IMPL-03 §14 十一条）

判定口径：只有「测试名 + 通过状态」或「可复跑命令输出」才算证据；文档写了但无证据的一律记为缺口。

### MLT-IMPL-01 §7.2（阶段 1 F2 出口，5 条）

| # | 验收项 | 证据 | 状态 |
|---|---|---|---|
| 1 | 核心身份类型具有明确语义 | `src/identity/newtypes.rs` 每个 newtype 带 `///` 语义注释 + `TYPE_NAME` 常量；测试 `all_identity_newtypes_expose_the_same_api`（17 类型逐个走四入口）与 `every_identity_type_is_distinct` / `type_names_are_unique_and_usable_in_diagnostics` → ok | 通过 |
| 2 | 错误类型可分类和传播 | `ErrorCategory` 十一类 = MLT-14-01 §9.3（`l1_vocabulary_equals_the_authoritative_eleven` → ok）；22 个稳定码唯一（`l2_codes_are_unique_screaming_snake` → ok）；传播链 `DomainError: std::error::Error`（`error_api_is_the_only_failure_carrier` → ok）；真实失败路径归因（`real_public_api_failures_carry_the_documented_pair` 8 例 → ok） | 通过 |
| 3 | 领域事件具有稳定结构 | `event_type` 构造期校验（`event_type_must_be_a_stable_matchable_key` 含 128 字节边界 → ok）；`EventEnvelope` 字段集恰为 7 项且 serde 往返相等（`envelope_is_the_persistable_outbox_row_shape` → ok） | 通过 |
| 4 | 不依赖数据库和协议框架 | `scripts/deps-check.py` 第 6 步：kernel 外部依赖 = `serde serde_json sha2 thiserror time unicode-normalization uuid`，命中 `KERNEL_WHITELIST`，无 async/DB/协议 → ✓；`architecture.rs::kernel_source_contains_no_infrastructure_identifiers`（10 个被禁标识 0 命中）→ ok | 通过 |
| 5 | 核心类型具备序列化和测试能力 | `identity_serde`（`identity_serde_contract_holds_for_every_kind` 覆盖 17 newtype + EntityId）→ ok；`Timestamp`/`ContentDigest`/`RevisionNumber`/`ActorType`/`EventEnvelope`/`ExecutionContext` 各有 serde 往返断言；`canonical_digest` 6 例（含 300×3 轮属性测试）→ ok | 通过 |

### MLT-IMPL-03 §14（Domain Kernel 验收，11 条）

| # | 验收项 | 证据 | 状态 |
|---|---|---|---|
| 1 | Domain Kernel 不依赖基础设施模块 | 同 §7.2 第 4 条双锁（声明侧 + 源码侧）+ `kernel_depends_on_no_other_modlattice_crate` → ok | 通过 |
| 2 | 核心身份类型具有强类型约束 | `src/identity/mod.rs` 两个 `compile_fail` 文档测试（把 `SchemaId` 传给收 `ModelId` 的函数、`ModelId::from(RevisionId)`）→ `Doc-tests` 2 passed；运行期负例 `shared_underlying_value_does_not_imply_identity_equality` → ok | 通过 |
| 3 | Entity Identity 与 Content Digest 分离 | `content_digest_and_identity_are_not_interchangeable`（两类型间无 `From/Into/TryFrom`，只能各自显式派生）+ `namespace_participates_in_content_derived_identity` + `identical_content_under_different_representation_differs_by_design` → ok；`from_content` 只接受 canonical 字节，不接受 `ContentDigest` | 通过 |
| 4 | Entity 与 Value Object 的语义明确 | §6.1/§6.2 语义写入各模块文档头；`value_equality` 的 `entity_equality_is_identity_based_while_content_may_differ`（身份相等即实体相等）与 `value_objects_compare_by_value_not_by_provenance`（值对象按值比较）→ ok。**有意不建** `Identifiable`/`Entity`/`ValueObject` 标记 trait，理由见下方「设计取舍」 | 通过 |
| 5 | 领域错误采用结构化表达 | `DomainError { category, code, message, path }` 四元结构；`human_text_and_path_do_not_affect_the_contract_pair`（`to_external()` 投影只取稳定二元组）→ ok；`violation_message_names_the_subject_type_for_localisation` 证明错误可定位到类型/字段 | 通过 |
| 6 | ExecutionContext 不混入协议和授权实现 | `context_carries_exactly_nine_fields_and_no_authorization_state`（九字段 + 6 个授权关键词与 5 个协议关键词零命中）与 `unknown_fields_cannot_smuggle_protocol_objects`（`deny_unknown_fields` 报 `unknown field`）→ ok | 通过 |
| 7 | 时间语义明确 | `timestamp_consistency` 7 例：同一时刻五种写法收敛为一个值、canonical 文本唯一且拒宽松写法、排序按绝对时刻、亚微秒输入不产生新值、纳秒桥接可回环 → ok | 通过 |
| 8 | 领域事件表达已发生事实 | `domain_event_expression::command_and_event_are_two_non_convertible_vocabularies`（`CreateModel` 与 `model.created` 不同名，两个 trait 互不 supertrait）+ 外部实现者视角的 `ModelCreated`（`domain_modules_can_define_their_own_events`）→ ok | 通过 |
| 9 | 公共 API 受到可见性控制 | `src/lib.rs` 显式收口（5 个 `pub mod` + 5 组类型 `pub use` + `code`/`canonical` 两条上浮）；`architecture.rs::public_api_is_curated_at_crate_root` → ok；`EventEnvelope` 字段为 `pub(crate)`，只经访问器暴露（F2 新增 `execution_id()` 读取器而不是开字段） | 通过 |
| 10 | 单元测试覆盖关键边界 | 42 内联单测 + 59 集成用例；关键边界含：ID 严格文本（大写/无连字符/花括号/urn/短串/空串）、数值 `-0.0`/大整数/最短往返、NFC 组合与分解形式、128 字节深度上限、`RevisionNumber` 0 与 `u64::MAX` 溢出、`Timestamp` 越界 | 通过 |
| 11 | Workspace 编译和质量门禁通过 | `bash modlattice/scripts/check.sh` → `门禁通过：fmt / clippy / test / check / doc / deps 六项全绿`；`cargo test --workspace` → 134 passed / 0 failed | 通过 |

### IMPL-03 §12 十项测试要求 → 文件映射

| §12 项 | 要求 | 落点 | 用例数 |
|---|---|---|---:|
| 1 | 不同领域 ID 类型不能混用 | `tests/identity_isolation.rs` + `src/identity/mod.rs` compile_fail | 5 + 2 doc |
| 2 | ID 格式验证 | `tests/identity_format.rs` | 5 |
| 3 | ID 序列化与反序列化一致性 | `tests/identity_serde.rs` | 4 |
| 4 | 值对象相等性 | `tests/value_equality.rs` | 5 |
| 5 | ExecutionContext 必填字段验证 | `tests/execution_context.rs` | 7 |
| 6 | 时间表达的一致性 | `tests/timestamp_consistency.rs` | 7 |
| 7 | ContentDigest 的确定性 | `tests/canonical_digest.rs` | 6 |
| 8 | 领域错误分类 | `tests/error_taxonomy.rs` | 8 |
| 9 | 领域事件类型表达 | `tests/domain_event_expression.rs` | 7 |
| 10 | 公共 API 可用性 | `tests/public_api_availability.rs` | 5 |

合计 59 例集成测试 + 42 例内联单测 + 2 例 compile_fail 文档测试 = kernel 103 例；
加其余 7 个 crate 的 31 例，`cargo test --workspace` = 134 passed / 0 failed。

§12 尾句「对身份、摘要和序列化等关键基础类型，应增加属性测试或边界测试」→
`property_key_order_never_changes_digest_or_identity`（300 轮 × shift 1..3）、
`property_digest_matches_canonical_bytes_and_is_stable`（200 轮）、固定种子的
`Rng`（xorshift64*）保证可复现；边界见 §14 第 10 条。

### 设计取舍（有据可查，非静默省略）

1. **`DomainEvent::event_type()` 取 `&str` 而非 §11 示例的 `&'static str`**。
   §11 首句已声明示例「仅用于说明接口风格」。`EventEnvelope` 要落 Outbox 文本列
   （IMPL-06 §5.1），从库里读回的名字不可能满足 `'static`；稳定性由构造期校验
   （非空 / ≤128 / 无空白与控制字符）+ 事件名取自领域常量来保证。理由写进模块文档头。
2. **不引入 `Identifiable` / `Entity` / `ValueObject` 标记 trait**。§11 约束 4 明令
   「不预先设计没有真实调用场景的复杂继承式抽象」；F2 内无实现者，`From<T> for EntityId`
   已覆盖「取基础身份」这一唯一真实需求。F3 的 `Model`/`Schema` 若出现按身份比较的泛型需求再引入。
3. **`Timestamp` 构造即截断到微秒**。这是 F2 实测发现的真实缺陷修正：截断前
   `2026-06-30T23:59:59.123456789+02:00` 与 `2026-06-30T21:59:59.123456Z` 的 canonical
   文本相等但值不等，会击穿 `HashSet<Timestamp>` 去重、幂等键与仓库「写文本再读回」路径。
   截断不可恢复，阶段 1 无亚微秒场景；由 `sub_microsecond_input_cannot_produce_two_distinct_values`
   与 `sub_microsecond_precision_is_dropped_at_construction` 双向锁定。
4. **属性测试用手写 PRNG 而非 `proptest`**。kernel 依赖白名单（ADR-001/R-004 纪律，
   `deps-check.py::KERNEL_WHITELIST` 强制）不含 property-testing 框架；固定种子同时满足
   「失败可复现」与「不引依赖」两个要求。

### 已知缺口（不在 F2 关闭）

1. **IMPL-01 §7.2 重点对象列出的 `Domain Validation Result` 未在 F2 落类型**：
   IMPL-03 §5 的核心值对象表不含它，其结构由 IMPL-05 §9.2 定义（`validation_id /
   model_id / revision_id / schema_reference / status / issues / started_at / completed_at`）
   → F2 只提供 `ValidationId` newtype，`ValidationResult` 落 F4。属 IMPL-01 与
   IMPL-03/IMPL-05 的口径重叠，已在此显式登记，不静默视为已完成。
2. **`Timestamp` 未实现 `Serialize` 的带偏移写法兼容层**：读路径若遇到
   `2026-01-01T00:00:00+08:00` 这类历史文本会被 `parse_rfc3339` 接受并归一，
   但 `parse_canonical` 会拒；仓库读路径应在 F5 决定用哪一条（倾向严格口径）。
3. **`canonical` 的 128 层深度上限是工程值**，非规范给定；真实模型语料的深度分布在
   F7 Golden Project 跑通后回看是否需要上调。
4. **`unicode-normalization` 的 NFC 口径依赖其内置 Unicode 版本**：跨版本升级可能改变
   罕见组合序列的归一结果，进而改变摘要。升级该依赖时须重跑 `golden_corpus_locks_the_v1_wording`
   与 `golden_content_identity_is_reproducible`（已在 ADR-017 §Consequences 登记为触发条件）。
5. **无并发/压力证据**：F2 全是单线程确定性断言；`Timestamp::now_utc()` 在高并发下的
   微秒碰撞（同微秒两次调用得到相等值）未测，属 F6/F7 执行记录场景。
