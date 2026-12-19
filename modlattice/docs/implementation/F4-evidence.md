# F4 测试证据：Schema 与 Model Runtime（IMPL-05）

- execution_id：`EXEC-60c4faf-44702-103607`
- commit_id：`60c4faf`
- timestamp：`2026-12-19T10:36:07Z`
- 工具链：`cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin`
- `cargo test --workspace` 汇总：539 passed / 0 failed

## 按 crate 汇总

| crate | test_suite | 用例数 | ok | FAILED | ignored | test_status |
|---|---|---:|---:|---:|---:|---|
| `modlattice-application` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-capability` | 全套件合计 | 6 | 6 | 0 | 0 | PASSED |
| `modlattice-kernel` | 全套件合计 | 103 | 103 | 0 | 0 | PASSED |
| `modlattice-model` | 全套件合计 | 157 | 157 | 0 | 0 | PASSED |
| `modlattice-repository` | 全套件合计 | 3 | 3 | 0 | 0 | PASSED |
| `modlattice-runtime` | 全套件合计 | 15 | 15 | 0 | 0 | PASSED |
| `modlattice-schema` | 全套件合计 | 250 | 250 | 0 | 0 | PASSED |
| `modlattice-storage-sqlite` | 全套件合计 | 3 | 3 | 0 | 0 | PASSED |

## 逐条用例

| commit_id | crate | test_suite | execution_id | test | test_status | timestamp | 失败详情 |
|---|---|---|---|---|---|---|---|
| `60c4faf` | `modlattice-application` | `units` | `EXEC-60c4faf-44702-103607` | `error::tests::category_and_code_pass_through_unchanged` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-application` | `units` | `EXEC-60c4faf-44702-103607` | `error::tests::display_keeps_stable_pair_and_adds_context` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-capability` | `units` | `EXEC-60c4faf-44702-103607` | `status::tests::terminal_states_have_no_successors` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-capability` | `units` | `EXEC-60c4faf-44702-103607` | `status::tests::authorized_denied_never_becomes_handler_failure` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-capability` | `units` | `EXEC-60c4faf-44702-103607` | `status::tests::rejected_terminal_lock_reports_conflict` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-capability` | `units` | `EXEC-60c4faf-44702-103607` | `status::tests::status_vocabulary_is_reused_not_invented` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-capability` | `execution_status_contract` | `EXEC-60c4faf-44702-103607` | `illegal_transition_carries_locatable_code` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-capability` | `execution_status_contract` | `EXEC-60c4faf-44702-103607` | `public_vocabulary_exposes_exactly_eleven_states` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `context::execution_context::tests::actor_type_vocabulary_is_reused_not_invented` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `error::domain_error::tests::category_vocabulary_is_reused_not_invented` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `error::domain_error::tests::external_projection_ignores_human_text` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `context::execution_context::tests::build_reports_every_missing_required_field` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `context::execution_context::tests::derived_execution_keeps_correlation_but_switches_execution` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `context::execution_context::tests::start_and_builder_agree_on_shape` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `context::execution_context::tests::trace_context_shape_is_enforced` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `error::domain_error::tests::stable_codes_do_not_collide` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `error::kernel_violation::tests::kernel_error_mapping_is_one_to_one` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `context::execution_context::tests::serde_rejects_unknown_fields_and_round_trips` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `error::kernel_violation::tests::kernel_vocabulary_is_reused_not_invented` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `error::kernel_violation::tests::violation_carries_locatable_path_and_stable_pair` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `event::domain_event::tests::command_and_event_are_separate_vocabulary` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `event::domain_event::tests::envelope_carries_dedup_identity_and_subject` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `event::domain_event::tests::unstable_event_type_names_are_rejected` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `event::domain_event::tests::serde_round_trip_keeps_envelope_equal` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `identity::entity_id::tests::content_identity_is_deterministic_and_namespace_scoped` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `identity::entity_id::tests::generated_id_is_v7_and_orderable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `identity::entity_id::tests::parse_accepts_canonical_text_and_rejects_variants` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `identity::entity_id::tests::serde_uses_stable_lowercase_text` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `identity::newtypes::tests::newtypes_are_distinct_types_at_runtime` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `identity::newtypes::tests::same_base_identity_wraps_to_equal_text_but_keeps_type` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::canonical::tests::escaping_matches_serde_json_minimal_set` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::canonical::tests::key_insertion_order_does_not_change_output` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::canonical::tests::non_finite_numbers_cannot_reach_canonical_layer` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::canonical::tests::nfc_colliding_keys_are_rejected` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::canonical::tests::null_and_empty_containers_are_preserved` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::canonical::tests::numbers_follow_v1_rules` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::canonical::tests::object_keys_are_byte_sorted_and_arrays_keep_order` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::canonical::tests::unicode_is_nfc_normalized_but_non_ascii_is_raw` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::content_digest::tests::hex_round_trip_is_lowercase_and_fixed_length` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::content_digest::tests::malformed_digest_text_is_rejected` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::revision_number::tests::ordering_and_monotonic_progress` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::content_digest::tests::sha256_golden_vectors_from_independent_implementation` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::revision_number::tests::serializes_as_bare_number` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::revision_number::tests::zero_and_overflow_are_rejected` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::timestamp::tests::canonical_text_always_has_six_fraction_digits` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::timestamp::tests::construction_normalizes_to_utc` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::timestamp::tests::out_of_range_is_rejected_not_wrapped` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::timestamp::tests::round_trip_is_stable_and_ordered` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::timestamp::tests::sub_microsecond_precision_is_dropped_at_construction` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `units` | `EXEC-60c4faf-44702-103607` | `value::canonical::tests::depth_beyond_limit_is_reported_as_invalid_value` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `canonical_digest` | `EXEC-60c4faf-44702-103607` | `golden_content_identity_is_reproducible` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `canonical_digest` | `EXEC-60c4faf-44702-103607` | `nfc_equivalent_strings_cannot_be_distinguished_after_normalization` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `canonical_digest` | `EXEC-60c4faf-44702-103607` | `golden_corpus_locks_the_v1_wording` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `canonical_digest` | `EXEC-60c4faf-44702-103607` | `deeply_nested_input_fails_as_error_not_crash` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `canonical_digest` | `EXEC-60c4faf-44702-103607` | `property_digest_matches_canonical_bytes_and_is_stable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `canonical_digest` | `EXEC-60c4faf-44702-103607` | `property_key_order_never_changes_digest_or_identity` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `domain_event_expression` | `EXEC-60c4faf-44702-103607` | `domain_modules_can_define_their_own_events` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `domain_event_expression` | `EXEC-60c4faf-44702-103607` | `event_type_must_be_a_stable_matchable_key` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `domain_event_expression` | `EXEC-60c4faf-44702-103607` | `event_identity_is_the_dedup_key_and_is_independent_of_content` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `domain_event_expression` | `EXEC-60c4faf-44702-103607` | `one_user_intent_groups_multiple_facts` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `domain_event_expression` | `EXEC-60c4faf-44702-103607` | `events_are_pure_data_without_infrastructure_handles` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `domain_event_expression` | `EXEC-60c4faf-44702-103607` | `command_and_event_are_two_non_convertible_vocabularies` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `domain_event_expression` | `EXEC-60c4faf-44702-103607` | `envelope_is_the_persistable_outbox_row_shape` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `error_taxonomy` | `EXEC-60c4faf-44702-103607` | `every_error_category_the_kernel_needs_is_expressible_and_distinct` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `error_taxonomy` | `EXEC-60c4faf-44702-103607` | `domain_error_is_usable_as_a_std_error` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `error_taxonomy` | `EXEC-60c4faf-44702-103607` | `violation_message_names_the_subject_type_for_localisation` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `error_taxonomy` | `EXEC-60c4faf-44702-103607` | `human_text_and_path_do_not_affect_the_contract_pair` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `error_taxonomy` | `EXEC-60c4faf-44702-103607` | `l1_vocabulary_equals_the_authoritative_eleven` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `error_taxonomy` | `EXEC-60c4faf-44702-103607` | `internal_kinds_map_onto_l1_without_inventing_a_fifth_set` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `error_taxonomy` | `EXEC-60c4faf-44702-103607` | `l2_codes_are_unique_screaming_snake` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `error_taxonomy` | `EXEC-60c4faf-44702-103607` | `real_public_api_failures_carry_the_documented_pair` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `execution_context` | `EXEC-60c4faf-44702-103607` | `actor_type_vocabulary_is_exact` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `execution_context` | `EXEC-60c4faf-44702-103607` | `empty_builder_lists_every_missing_field_at_once` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `execution_context` | `EXEC-60c4faf-44702-103607` | `trace_context_shape_is_enforced` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `execution_context` | `EXEC-60c4faf-44702-103607` | `seven_fields_are_mandatory_and_two_are_optional` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `execution_context` | `EXEC-60c4faf-44702-103607` | `context_carries_exactly_nine_fields_and_no_authorization_state` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `execution_context` | `EXEC-60c4faf-44702-103607` | `each_missing_required_field_is_reported_by_name` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `execution_context` | `EXEC-60c4faf-44702-103607` | `unknown_fields_cannot_smuggle_protocol_objects` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_format` | `EXEC-60c4faf-44702-103607` | `accepted_text_is_canonical_and_stable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_format` | `EXEC-60c4faf-44702-103607` | `error_message_does_not_leak_sensitive_detail` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_format` | `EXEC-60c4faf-44702-103607` | `entity_id_rejects_every_non_canonical_spelling` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_format` | `EXEC-60c4faf-44702-103607` | `every_newtype_applies_the_same_validation` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_format` | `EXEC-60c4faf-44702-103607` | `try_from_is_the_same_gate_as_parse` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_isolation` | `EXEC-60c4faf-44702-103607` | `every_identity_type_is_distinct` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_isolation` | `EXEC-60c4faf-44702-103607` | `shared_underlying_value_does_not_imply_identity_equality` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_isolation` | `EXEC-60c4faf-44702-103607` | `nil_identity_is_detectable_and_never_generated` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_isolation` | `EXEC-60c4faf-44702-103607` | `type_names_are_unique_and_usable_in_diagnostics` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_isolation` | `EXEC-60c4faf-44702-103607` | `only_the_documented_construction_entries_exist` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_serde` | `EXEC-60c4faf-44702-103607` | `serde_error_text_is_actionable_not_a_panic` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_serde` | `EXEC-60c4faf-44702-103607` | `ids_survive_struct_and_map_round_trip` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_serde` | `EXEC-60c4faf-44702-103607` | `identity_serde_contract_holds_for_every_kind` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `identity_serde` | `EXEC-60c4faf-44702-103607` | `generated_ids_are_unique_across_many_draws` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `public_api_availability` | `EXEC-60c4faf-44702-103607` | `published_vocabulary_sizes_are_locked` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `public_api_availability` | `EXEC-60c4faf-44702-103607` | `public_surface_is_value_semantic_and_thread_safe` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `public_api_availability` | `EXEC-60c4faf-44702-103607` | `value_objects_expose_the_documented_operations` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `public_api_availability` | `EXEC-60c4faf-44702-103607` | `context_event_and_error_api_composes_end_to_end` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `public_api_availability` | `EXEC-60c4faf-44702-103607` | `all_identity_newtypes_expose_the_same_api` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-60c4faf-44702-103607` | `clock_readings_are_monotonic_enough_for_audit` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-60c4faf-44702-103607` | `ordering_is_absolute_and_independent_of_offset_spelling` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-60c4faf-44702-103607` | `canonical_text_is_the_only_storage_and_digest_form` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-60c4faf-44702-103607` | `unix_nanosecond_bridge_round_trips_within_the_microsecond_rule` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-60c4faf-44702-103607` | `sub_microsecond_input_cannot_produce_two_distinct_values` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-60c4faf-44702-103607` | `same_instant_written_differently_is_one_value` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-60c4faf-44702-103607` | `timestamps_feed_canonical_digest_stably` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `value_equality` | `EXEC-60c4faf-44702-103607` | `content_digest_and_identity_are_not_interchangeable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `value_equality` | `EXEC-60c4faf-44702-103607` | `identical_content_under_different_representation_differs_by_design` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `value_equality` | `EXEC-60c4faf-44702-103607` | `value_objects_compare_by_value_not_by_provenance` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `value_equality` | `EXEC-60c4faf-44702-103607` | `entity_equality_is_identity_based_while_content_may_differ` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `value_equality` | `EXEC-60c4faf-44702-103607` | `namespace_participates_in_content_derived_identity` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `baseline::baseline_member::tests::member_serde_is_a_closed_four_field_object` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `baseline::baseline_member::tests::both_freeze_forms_are_constructible_and_verifiable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `baseline::baseline_member::tests::nil_and_mismatched_states_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `baseline::model_baseline::tests::empty_and_duplicated_membership_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `baseline::model_baseline::tests::baseline_freese_several_model_states` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `content::content_digest::tests::the_model_layer_alias_is_the_kernel_type_itself` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `baseline::model_baseline::tests::verification_names_the_missing_state` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `baseline::model_baseline::tests::serde_round_trip_recomputes_and_compares_the_digest` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `baseline::model_baseline::tests::membership_order_does_not_change_the_baseline_digest` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `content::model_content::tests::null_payload_and_reserved_keys_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `content::model_content::tests::digest_covers_schema_version` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `content::schema_reference::tests::value_shape_is_stable_for_digesting` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `content::model_content::tests::serde_round_trip_revalidates` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `content::schema_reference::tests::version_is_mandatory_and_blanks_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::element_id::tests::assigned_ids_do_not_collide_with_derived_ids` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `content::schema_reference::tests::serde_carries_both_identity_and_version` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::element_id::tests::empty_semantic_key_is_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::element_id::tests::semantic_key_derivation_is_deterministic_and_scoped` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_document::tests::duplicate_and_foreign_ids_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_document::tests::relationship_endpoints_must_be_registered_elements` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_element::tests::kind_key_grammar_is_shared_with_model_type_key` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_element::tests::construction_rejects_non_object_properties_and_bad_names` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `content::model_content::tests::document_bridge_projects_the_same_payload` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_document::tests::removal_keeps_referential_integrity` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_element::tests::rename_and_property_change_never_change_the_id` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_document::tests::value_shape_exposes_three_fixed_sections` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_relationship::tests::endpoints_are_ids_not_names` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_relationship::tests::kind_grammar_matches_element_kind` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_relationship::tests::self_loop_and_non_object_properties_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_element::tests::value_shape_is_fixed_for_digesting` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::audit_stamp::tests::stamp_carries_both_halves_and_round_trips` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::audit_stamp::tests::now_uses_the_current_utc_moment_and_keeps_the_given_actor` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model::tests::assemble_rejects_the_three_cross_section_contradictions` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model::tests::associations_may_not_point_at_the_model_itself` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model::tests::establishing_binds_schema_and_starts_from_draft` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model::tests::illegal_transition_leaves_the_asset_untouched` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model::tests::renaming_keeps_identity_and_digest_of_assets_untouched` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model::tests::content_upgrade_follows_the_schema_binding` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `element::model_document::tests::digest_ignores_insertion_order` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model::tests::published_assets_refuse_in_place_edits` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model_metadata::tests::name_and_slug_never_enter_identity_derivation` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model_metadata::tests::slug_derivation_prefers_ascii_and_falls_back_to_id_prefix` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model_metadata::tests::invalid_text_and_timeline_are_refused_at_construction` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model::tests::revise_uses_current_content_and_rejects_foreign_base` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model_metadata::tests::ten_metadata_fields_are_all_readable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `error::model_error::tests::every_model_failure_uses_a_registered_category_and_code` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `error::model_error::tests::message_names_the_subject_and_keeps_the_contract_pair` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `error::model_error::tests::pairs_that_kernel_already_decided_are_not_re_decided_here` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model_metadata::tests::serde_round_trip_revalidates_and_rejects_unknown_fields` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `identity::model_id::tests::assigned_identity_is_stable_under_text_round_trip` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `entity::model::tests::serde_round_trip_revalidates_the_four_sections` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `identity::model_id::tests::content_derived_identity_is_deterministic_and_namespace_sensitive` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `identity::model_id::tests::identity_equality_ignores_provenance_time` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `identity::model_id::tests::malformed_external_input_is_rejected_not_silently_nil` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `identity::model_id::tests::serde_round_trip_keeps_the_text_form` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `layer::tests::layer_serde_round_trip_is_stable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `layer::tests::layer_vocabulary_is_four_and_stable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `lifecycle::model_status::tests::archived_is_terminal_and_editability_is_explicit` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `lifecycle::model_status::tests::illegal_transition_reports_the_documented_pair` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `lifecycle::model_status::tests::status_serde_uses_the_stable_column_text` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `lifecycle::model_status::tests::status_vocabulary_is_six_and_stable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `lifecycle::model_status::tests::transition_table_covers_every_pair_exactly_once` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `model_type::registry::tests::registry_is_the_only_place_layer_is_decided_and_overwrite_is_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `model_type::registry::tests::listing_is_order_independent` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `model_type::registry::tests::type_key_serde_uses_the_plain_text_form` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `model_type::registry::tests::type_key_rejects_forms_that_cannot_be_persisted_stably` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `model_type::registry::tests::unregistered_key_is_not_found_not_silently_defaulted` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `naming::tests::display_text_rules_are_the_documented_four` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `naming::tests::key_rules_reject_every_form_that_cannot_be_compared` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `naming::tests::long_text_allows_line_breaks_but_not_other_controls` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `reference::association::tests::duplicate_edges_collapse_and_nil_targets_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `reference::association::tests::five_kinds_are_the_documented_set` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `reference::association::tests::self_reference_is_refused_by_the_owner_side_check` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `reference::model_reference::tests::a_reference_always_names_one_concrete_state` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `reference::model_reference::tests::references_to_different_states_are_distinguishable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `reference::association::tests::value_shape_has_three_fixed_sections` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `reference::model_reference::tests::value_and_serde_agree_on_three_keys` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `revision::model_revision::tests::cross_model_base_and_empty_summary_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `revision::model_revision::tests::first_revision_has_no_base_and_number_one` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `version::model_version::tests::a_version_cannot_be_authored_without_a_revision` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `version::version_label::tests::blank_and_oversized_labels_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `revision::model_revision::tests::serde_round_trip_and_unknown_field_rejection` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `version::model_version::tests::value_shape_is_the_eight_documented_fields` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `version::version_label::tests::semver_is_accepted_but_not_required` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `version::model_version::tests::restore_rejects_a_forked_digest_or_wrong_revision` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `version::model_version::tests::label_and_notes_rules_match_the_documented_bounds` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `revision::model_revision::tests::restore_rechecks_digest_and_number_base_pairing` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `units` | `EXEC-60c4faf-44702-103607` | `revision::model_revision::tests::successors_number_up_and_point_at_their_base` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `baseline_membership` | `EXEC-60c4faf-44702-103607` | `an_empty_membership_is_not_a_baseline` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `baseline_membership` | `EXEC-60c4faf-44702-103607` | `nil_identity_and_nil_membership_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `baseline_membership` | `EXEC-60c4faf-44702-103607` | `members_carry_the_four_frozen_coordinates` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `baseline_membership` | `EXEC-60c4faf-44702-103607` | `baseline_membership_does_not_reach_into_the_models` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `baseline_membership` | `EXEC-60c4faf-44702-103607` | `one_model_contributes_at_most_one_member` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `baseline_membership` | `EXEC-60c4faf-44702-103607` | `a_baseline_verifies_against_the_revisions_it_pins` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `baseline_membership` | `EXEC-60c4faf-44702-103607` | `membership_can_never_be_edited_in_place` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `canonical_content_digest` | `EXEC-60c4faf-44702-103607` | `payload_key_order_does_not_change_the_content_digest` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `canonical_content_digest` | `EXEC-60c4faf-44702-103607` | `schema_reference_is_part_of_the_content_identity` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `canonical_content_digest` | `EXEC-60c4faf-44702-103607` | `content_rejects_the_fields_that_belong_to_the_asset_itself` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `canonical_content_digest` | `EXEC-60c4faf-44702-103607` | `the_same_payload_under_two_models_is_addressed_by_two_digests` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `canonical_content_digest` | `EXEC-60c4faf-44702-103607` | `the_model_digest_is_exactly_the_content_digest` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `canonical_content_digest` | `EXEC-60c4faf-44702-103607` | `document_digest_ignores_registration_order` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `element_identity` | `EXEC-60c4faf-44702-103607` | `element_identity_text_is_the_canonical_uuid_form` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `element_identity` | `EXEC-60c4faf-44702-103607` | `elements_of_another_model_cannot_be_registered` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `element_identity` | `EXEC-60c4faf-44702-103607` | `element_and_relationship_ids_share_one_scope` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `element_identity` | `EXEC-60c4faf-44702-103607` | `element_ids_survive_the_document_round_trip` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `element_identity` | `EXEC-60c4faf-44702-103607` | `semantic_key_identity_is_deterministic_and_model_scoped` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `element_identity` | `EXEC-60c4faf-44702-103607` | `element_identity_survives_rename_and_property_edit` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `identity_stability` | `EXEC-60c4faf-44702-103607` | `readable_labels_are_carried_outside_the_identity` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `identity_stability` | `EXEC-60c4faf-44702-103607` | `renaming_a_model_never_changes_identity_or_content_digest` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `identity_stability` | `EXEC-60c4faf-44702-103607` | `content_replacement_keeps_identity_and_moves_the_digest` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `identity_stability` | `EXEC-60c4faf-44702-103607` | `nil_identity_is_refused_when_loading_a_model` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `identity_stability` | `EXEC-60c4faf-44702-103607` | `rebinding_a_schema_version_keeps_identity_and_revision_of_the_old_state` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `identity_stability` | `EXEC-60c4faf-44702-103607` | `serde_round_trip_preserves_identity_and_refuses_extra_columns` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `lifecycle_matrix` | `EXEC-60c4faf-44702-103607` | `the_vocabulary_is_exactly_the_six_documented_states` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `lifecycle_matrix` | `EXEC-60c4faf-44702-103607` | `the_allowed_edge_set_matches_the_documented_diagram` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `lifecycle_matrix` | `EXEC-60c4faf-44702-103607` | `every_pair_is_either_allowed_or_refused_with_one_voice` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `lifecycle_matrix` | `EXEC-60c4faf-44702-103607` | `an_illegal_transition_leaves_the_model_completely_untouched` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `lifecycle_matrix` | `EXEC-60c4faf-44702-103607` | `frozen_states_refuse_every_content_bearing_operation` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `lifecycle_matrix` | `EXEC-60c4faf-44702-103607` | `the_only_way_to_move_state_is_a_domain_operation` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `lifecycle_matrix` | `EXEC-60c4faf-44702-103607` | `state_is_persisted_and_reread_through_the_domain_operation_only` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `relationship_reference` | `EXEC-60c4faf-44702-103607` | `associations_only_point_at_pinned_states` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `relationship_reference` | `EXEC-60c4faf-44702-103607` | `unpinned_and_nil_targets_cannot_be_expressed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `relationship_reference` | `EXEC-60c4faf-44702-103607` | `a_referenced_element_cannot_disappear_before_its_edges` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `relationship_reference` | `EXEC-60c4faf-44702-103607` | `relationship_endpoints_are_never_equal` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `relationship_reference` | `EXEC-60c4faf-44702-103607` | `self_referencing_association_is_refused_by_the_owner_model` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `relationship_reference` | `EXEC-60c4faf-44702-103607` | `cross_model_edge_is_reported_before_existence` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `relationship_reference` | `EXEC-60c4faf-44702-103607` | `relationship_endpoints_must_be_formal_elements` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `relationship_reference` | `EXEC-60c4faf-44702-103607` | `a_model_carries_its_traceability_edges_through_the_lifecycle` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `revision_immutability` | `EXEC-60c4faf-44702-103607` | `a_base_revision_from_another_model_is_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `revision_immutability` | `EXEC-60c4faf-44702-103607` | `the_audit_clock_is_recorded_as_given_and_the_model_timeline_is_guarded` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `revision_immutability` | `EXEC-60c4faf-44702-103607` | `a_revision_is_a_snapshot_that_later_edits_cannot_reach` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `revision_immutability` | `EXEC-60c4faf-44702-103607` | `frozen_states_cannot_produce_new_revisions` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `revision_immutability` | `EXEC-60c4faf-44702-103607` | `number_and_base_pairing_is_rechecked_on_the_load_path` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `revision_immutability` | `EXEC-60c4faf-44702-103607` | `successors_number_up_and_keep_the_base_chain` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `revision_immutability` | `EXEC-60c4faf-44702-103607` | `a_stale_digest_is_detected_before_the_row_is_used` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `revision_immutability` | `EXEC-60c4faf-44702-103607` | `revision_serde_round_trip_refuses_extra_columns_and_missing_summary` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `type_registry_extensibility` | `EXEC-60c4faf-44702-103607` | `duplicate_registration_cannot_move_a_type_to_another_layer` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `type_registry_extensibility` | `EXEC-60c4faf-44702-103607` | `an_unregistered_type_is_not_silently_given_a_layer` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `type_registry_extensibility` | `EXEC-60c4faf-44702-103607` | `appending_types_never_rewrites_existing_resolutions` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `type_registry_extensibility` | `EXEC-60c4faf-44702-103607` | `project_instance_is_not_a_model_layer` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `type_registry_extensibility` | `EXEC-60c4faf-44702-103607` | `a_type_never_seen_in_the_core_runs_the_whole_asset_chain` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `type_registry_extensibility` | `EXEC-60c4faf-44702-103607` | `pinned_version_identity_works_for_a_runtime_registered_type` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `type_registry_extensibility` | `EXEC-60c4faf-44702-103607` | `layer_is_a_registry_fact_and_one_layer_may_host_many_types` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `type_registry_extensibility` | `EXEC-60c4faf-44702-103607` | `the_chain_behaves_identically_across_layers_and_for_synthetic_types` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `type_registry_extensibility` | `EXEC-60c4faf-44702-103607` | `core_code_holds_no_branch_on_the_model_type_key` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `version_reference` | `EXEC-60c4faf-44702-103607` | `a_version_can_be_published_for_a_model_the_registry_knows` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `version_reference` | `EXEC-60c4faf-44702-103607` | `nil_version_identity_is_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `version_reference` | `EXEC-60c4faf-44702-103607` | `release_notes_are_long_text_but_still_bounded` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `version_reference` | `EXEC-60c4faf-44702-103607` | `blank_and_oversized_labels_are_refused_at_the_type_level` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `version_reference` | `EXEC-60c4faf-44702-103607` | `a_version_cannot_be_fabricated_from_a_number_or_a_label` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `version_reference` | `EXEC-60c4faf-44702-103607` | `a_version_always_names_the_revision_it_came_from` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `version_reference` | `EXEC-60c4faf-44702-103607` | `restore_refuses_every_way_the_pair_can_stop_holding` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-repository` | `units` | `EXEC-60c4faf-44702-103607` | `state::tests::only_prepared_can_commit` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-repository` | `units` | `EXEC-60c4faf-44702-103607` | `state::tests::rejected_revision_is_terminal` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-repository` | `units` | `EXEC-60c4faf-44702-103607` | `state::tests::state_vocabulary_is_stable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `units` | `EXEC-60c4faf-44702-103607` | `config::tests::data_layout_follows_adr014` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `units` | `EXEC-60c4faf-44702-103607` | `config::tests::empty_data_dir_is_rejected` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `units` | `EXEC-60c4faf-44702-103607` | `config::tests::zero_busy_timeout_is_rejected_before_any_connection_attempt` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `application_depends_on_neither_runtime_nor_sqlite` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `public_api_is_curated_at_crate_root` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `repository_port_does_not_reference_the_sqlite_adapter` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `runtime_does_not_host_schema_execution_components` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `kernel_source_contains_no_infrastructure_identifiers` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `every_member_crate_carries_real_responsibility` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `lifecycle_and_execution_vocabularies_stay_disjoint` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `kernel_depends_on_no_other_modlattice_crate` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `schema_vocabularies_stay_separate_from_model_and_execution` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `domain_crates_do_not_depend_on_infrastructure` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `dependency_graph_is_acyclic` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-runtime` | `architecture` | `EXEC-60c4faf-44702-103607` | `domain_crates_do_not_depend_on_application_or_runtime` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `compatibility::tests::different_schema_identities_are_never_inferred` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `compatibility::tests::adding_an_optional_field_is_backward_only` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `compatibility::tests::undecidable_changes_are_unknown_and_not_compatible` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `compatibility::tests::identical_contracts_are_bidirectionally_compatible` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_definition::tests::duplicate_keys_within_a_schema_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `compatibility::tests::making_a_field_required_breaks_backward` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `compatibility::tests::plan_requires_same_identity_and_a_real_version_bump` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `compatibility::tests::removing_a_field_and_its_required_is_breaking` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_definition::tests::eight_sections_are_all_present` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_definition::tests::empty_shell_definition_cannot_be_used_for_validation` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `compatibility::tests::tightening_a_numeric_range_breaks_backward_only` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_definition::tests::json_schema_carrier_must_declare_the_2020_12_dialect` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_definition::tests::published_requires_going_through_validating_and_a_positive_verdict` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_definition::tests::reference_carries_the_pinned_version` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_definition::tests::revising_keeps_identity_and_produces_a_new_version` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_definition::tests::silent_overwrite_of_a_published_version_is_impossible` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_identity::tests::assigned_identities_are_distinct_and_never_nil` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_identity::tests::malformed_external_text_is_not_silently_accepted` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_definition::tests::type_registry_is_built_from_the_definition` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_identity::tests::nil_identity_is_refused_before_persistence` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_identity::tests::serde_round_trip_preserves_identity` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_metadata::tests::bad_text_is_located_by_field_path` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_metadata::tests::empty_description_is_stored_as_empty_not_placeholder` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_metadata::tests::metadata_starts_as_draft_only` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_metadata::tests::published_cannot_be_claimed_directly` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_metadata::tests::transition_delegates_to_the_state_table` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_status::tests::archived_is_terminal_and_only_published_backs_official_validation` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_status::tests::every_transition_in_the_table_is_accepted_and_the_rest_are_illegal_state` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_status::tests::published_state_has_no_way_back_to_draft` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_status::tests::serde_uses_the_stable_uppercase_form` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `definition::schema_status::tests::vocabulary_is_exactly_the_five_published_states` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `error::schema_failure::tests::engine_failure_is_not_blamed_on_the_content` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `error::schema_failure::tests::every_schema_failure_uses_a_registered_pair` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `error::schema_failure::tests::message_names_the_subject_and_path_is_carried` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `error::schema_failure::tests::not_found_and_access_denied_are_distinguishable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `error::schema_failure::tests::version_unavailable_shares_the_not_found_code_by_design` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `error::schema_failure::tests::vocabulary_has_no_duplicates` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `loader::tests::rejects_empty_text` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `loader::tests::rejects_unknown_fields_including_status` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `loader::tests::loads_a_minimal_definition` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `parser::model_parser::tests::halting_point_is_reported_for_the_caller` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `loader::tests::source_digest_is_deterministic` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `parser::model_parser::tests::non_object_root_fails_the_structure_stage` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `parser::model_parser::tests::five_stages_are_always_recorded` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `parser::model_parser::tests::stage_vocabulary_is_stable_and_ordered` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `loader::tests::loaded_definition_projects_back_to_the_same_wire_shape` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `parser::model_parser::tests::syntax_failure_stops_the_pipeline_and_names_the_reason` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `parser::model_parser::tests::missing_root_type_records_type_resolution_as_unexecuted` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `parser::model_parser::tests::unbound_parsing_leaves_binding_type_and_reference_stages_unexecuted` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `parser::model_parser::tests::bound_parsing_binds_reference_and_collects_candidates` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `parser::model_parser::tests::type_problems_are_collected_but_not_turned_into_a_verdict` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::reference_resolver::tests::resolved_target_reports_kind_identity_and_workspace` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::reference_resolver::tests::missing_and_inaccessible_are_different_answers` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::reference_resolver::tests::the_other_three_kinds_are_named_but_unsupported` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::reference_resolver::tests::both_supported_kinds_round_trip_through_the_grammar` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::reference_resolver::tests::version_and_workspace_and_cycle_are_answered_separately` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::reference_resolver::tests::every_unpinned_or_latest_form_is_a_syntax_error` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::schema_resolver::tests::empty_resolver_resolves_nothing` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::schema_resolver::tests::a_missing_version_is_an_error_not_a_fallback` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::schema_resolver::tests::resolution_is_exact_and_carries_the_pinned_version` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::schema_resolver::tests::overwriting_a_registered_version_is_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::type_resolver::tests::calendar_dates_are_astronomically_correct` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `loader::tests::rejects_oversized_source` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::type_resolver::tests::array_element_errors_point_at_the_offending_index` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::type_resolver::tests::date_and_datetime_formats_are_checked_by_value_not_by_shape` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::type_resolver::tests::type_mismatch_keeps_the_field_path` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::type_resolver::tests::anonymous_object_only_gets_a_shape_verdict` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::type_resolver::tests::illegal_enum_value_is_listed_against_declared_candidates` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::type_resolver::tests::missing_required_field_is_reported_and_optional_is_not` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::type_resolver::tests::unknown_type_is_named_not_guessed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `resolver::type_resolver::tests::undeclared_extension_backed_type_is_incompatible` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `text::tests::display_text_rules_are_the_documented_four` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `serialization::tests::contract_round_trips_through_the_loader_shape` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `text::tests::long_text_allows_line_breaks_but_not_other_controls` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `serialization::tests::canonical_text_is_key_order_independent` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `serialization::tests::instance_digest_matches_the_kernel_canonical_rule` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `text::tests::key_rules_reject_every_form_that_cannot_be_compared` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `text::tests::text_failures_stay_inside_the_schema_failure_vocabulary` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `serialization::tests::contract_carries_no_status_field_in_the_wire_document` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `text::tests::property_keys_are_single_ascii_identifiers_not_dotted_keys` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::constraint_definition::tests::bad_text_and_unknown_rule_forms_are_caught` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::constraint_definition::tests::delegated_constraints_are_not_run_by_the_engine` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::constraint_definition::tests::inconsistent_ranges_and_empty_allow_lists_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::constraint_definition::tests::six_rule_elements_are_present` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::constraint_definition::tests::serde_round_trip_keeps_the_target_discriminant` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::extension_definition::tests::payload_vocabulary_is_three_and_only_two_are_executable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::extension_definition::tests::keys_and_names_follow_the_two_text_grammars` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::extension_definition::tests::serde_round_trip_and_unknown_field_rejection` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::extension_definition::tests::undeclared_extension_use_is_incompatible_not_ignored` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `serialization::tests::digest_is_stable_and_changes_only_with_content` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::field_definition::tests::all_six_declared_elements_are_present` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::field_definition::tests::identity_round_trips_as_text_and_rejects_nil` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::field_definition::tests::key_length_cap_is_the_documented_one` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::field_definition::tests::malformed_inputs_are_refused_with_paths` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::primitive_type::tests::four_types_cannot_stand_alone_without_declaration` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::field_definition::tests::renaming_the_label_keeps_identity` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::primitive_type::tests::shape_check_separates_the_four_json_discriminants` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::primitive_type::tests::serde_form_is_the_lowercase_contract_string` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::primitive_type::tests::uncovered_arch_types_are_rejected_not_approximated` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::relationship_definition::tests::cardinality_is_a_range_not_a_string` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::field_definition::tests::derivation_is_deterministic_and_scoped` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::primitive_type::tests::vocabulary_is_exactly_the_ten_p0_types` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::relationship_definition::tests::every_endpoint_and_carrier_must_be_well_formed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::relationship_definition::tests::relationship_kind_vocabulary_is_closed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_definition::tests::array_ref_cannot_lose_its_element_type` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::relationship_definition::tests::well_formed_relationship_round_trips` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_definition::tests::duplicate_enum_values_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_definition::tests::type_key_uses_the_dotted_key_grammar` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_definition::tests::base_and_declaration_must_be_consistent` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_definition::tests::duplicate_property_keys_inside_one_type_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_registry::tests::duplicate_and_shadowing_registration_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_definition::tests::type_ref_serde_rejects_ambiguous_shapes` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_registry::tests::empty_registry_is_explicitly_empty` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_registry::tests::field_references_must_close_over_the_registry` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_registry::tests::unregistered_named_type_is_not_fallback_guessed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_registry::tests::registration_is_additive_and_order_independent` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `types::type_registry::tests::ownership_cycles_are_caught_but_plain_association_may_loop` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::engine::tests::structural_pass_alone_never_claims_model_valid` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::engine::tests::every_layer_is_reported_even_when_nothing_was_declared` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::engine::tests::reference_layer_answers_the_five_questions` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::rule::tests::rule_set_dispatch_is_order_preserving` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::rule::tests::duplicate_rule_ids_are_not_silently_overwritten` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::engine::tests::missing_root_type_leaves_the_declared_type_check_unexecuted` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::engine::tests::type_level_issues_carry_the_field_identity_into_structural` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::rule::tests::rule_types_map_onto_the_four_layers_only` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::engine::tests::syntax_layer_rejects_non_object_and_bad_keys` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::rule::tests::six_elements_are_carried_and_traceable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::rule::tests::zero_version_and_bad_id_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::engine::tests::machine_constraints_are_executed_and_located` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::tests::status_vocabulary_is_stable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::tests::not_executed_is_never_reported_as_passed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_issue::tests::codes_come_from_the_kernel_table` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_issue::tests::describe_is_human_readable_and_located` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::engine::tests::fail_fast_stops_the_layer_and_records_what_was_left` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_issue::tests::only_error_severity_blocks` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_issue::tests::location_can_carry_all_three_coordinates` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_result::tests::aggregation_follows_the_documented_four_rules` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_issue::tests::serde_shape_is_stable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_result::tests::all_four_layers_are_always_present` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_result::tests::backward_clock_is_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_result::tests::duplicate_layer_is_not_appended_twice` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_result::tests::explicit_validation_id_is_honoured_for_replay` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_result::tests::result_is_bound_to_a_revision_not_a_model` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_result::tests::timestamps_are_ordered_and_issues_keep_layer_order` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validation_result::tests::serde_round_trip_keeps_layer_results` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validator::tests::carrier_key_is_independent_of_member_order` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validator::tests::instance_paths_are_normalized_into_the_crate_vocabulary` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::engine::tests::unexecutable_checks_are_recorded_not_passed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validator::tests::a_different_carrier_is_not_silently_reused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validator::tests::prepare_exposes_carrier_problems_before_validating` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validator::tests::failure_carries_a_schema_side_pointer_when_available` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validator::tests::compiling_is_eager_and_reports_engine_failure_not_validation` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `units` | `EXEC-60c4faf-44702-103607` | `validation::validator::tests::valid_and_invalid_instances_are_separated` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `canonical_serialization` | `EXEC-60c4faf-44702-103607` | `an_unserializable_input_is_reported_instead_of_panicking` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `canonical_serialization` | `EXEC-60c4faf-44702-103607` | `numeric_forms_keep_their_representation_and_only_the_sign_bit_of_zero_is_normalized` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `canonical_serialization` | `EXEC-60c4faf-44702-103607` | `the_contract_deliberately_omits_the_lifecycle_status` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `canonical_serialization` | `EXEC-60c4faf-44702-103607` | `null_is_kept_as_an_explicit_value_rather_than_dropped` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `canonical_serialization` | `EXEC-60c4faf-44702-103607` | `key_order_does_not_change_the_canonical_text_or_digest` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `canonical_serialization` | `EXEC-60c4faf-44702-103607` | `the_contract_projects_and_reads_back_without_losing_a_section` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `canonical_serialization` | `EXEC-60c4faf-44702-103607` | `the_canonical_text_is_stable_json_that_reads_back_identically` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `canonical_serialization` | `EXEC-60c4faf-44702-103607` | `unicode_and_escapes_survive_the_digest_without_normalization_drift` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `canonical_serialization` | `EXEC-60c4faf-44702-103607` | `digesting_a_fifty_thousand_element_document_stays_well_inside_the_budget` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `a_migration_plan_carries_all_five_elements` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `identical_definitions_are_compatible_and_produce_no_changes` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `definitions_of_different_identity_are_never_judged_compatible` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `a_plan_never_crosses_schema_identities_or_repeats_a_version` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `migration_checks_that_the_revision_matches_the_planned_source` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `making_an_optional_field_required_breaks_backward_readers_only` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `an_unjudgeable_change_accumulates_into_unknown` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `the_level_vocabulary_is_exactly_the_four_documented_values` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `adding_an_optional_property_is_backward_compatible` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `dropping_an_enum_candidate_is_a_tightening_not_a_neutral_edit` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `a_type_replacement_breaks_both_directions` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `migration_refuses_to_run_on_breaking_or_unknown_assessments` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-60c4faf-44702-103607` | `migration_produces_a_new_revision_and_leaves_the_source_untouched` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `a_broken_document_halts_at_syntax_and_the_rest_are_marked_not_executed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `a_non_object_root_fails_the_basic_structure_stage` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `a_carrier_of_the_wrong_dialect_cannot_be_constructed_let_alone_loaded` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `parsing_success_is_never_validation_success` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `malformed_sources_are_all_reported_as_definition_problems` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `without_a_binding_the_later_stages_are_not_executed_rather_than_passed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `the_five_parse_stages_are_recorded_in_order_each_with_an_outcome` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `reference_candidates_are_collected_without_being_resolved` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `external_input_cannot_claim_a_published_status` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `the_loaded_contract_round_trips_to_the_same_wire_shape` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `loader_and_parser` | `EXEC-60c4faf-44702-103607` | `loading_keeps_the_digest_and_byte_count_of_the_exact_input` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `reference_resolution` | `EXEC-60c4faf-44702-103607` | `the_five_questions_have_five_distinct_answers` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `reference_resolution` | `EXEC-60c4faf-44702-103607` | `a_missing_pinned_revision_is_reported_as_version_unavailable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `reference_resolution` | `EXEC-60c4faf-44702-103607` | `a_cycle_in_the_reference_chain_is_detected_before_existence` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `reference_resolution` | `EXEC-60c4faf-44702-103607` | `a_pinned_reference_resolves_to_a_target_carrying_kind_and_identity` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `reference_resolution` | `EXEC-60c4faf-44702-103607` | `only_model_and_schema_references_are_supported_in_stage_one` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `reference_resolution` | `EXEC-60c4faf-44702-103607` | `the_empty_directory_resolves_nothing_yet_reports_no_panic` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `reference_resolution` | `EXEC-60c4faf-44702-103607` | `cross_workspace_references_need_an_explicit_grant` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `reference_resolution` | `EXEC-60c4faf-44702-103607` | `missing_target_and_denied_access_are_different_facts` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `reference_resolution` | `EXEC-60c4faf-44702-103607` | `unpinned_or_unparsable_references_are_refused_at_parse_time` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-60c4faf-44702-103607` | `name_length_and_shape_are_enforced_at_construction` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-60c4faf-44702-103607` | `every_illegal_transition_is_refused_and_leaves_the_state_untouched` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-60c4faf-44702-103607` | `an_empty_carrier_is_refused_as_a_definition_not_as_a_validation_issue` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-60c4faf-44702-103607` | `the_status_vocabulary_is_exactly_the_five_documented_states` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-60c4faf-44702-103607` | `a_published_definition_still_validates_the_same_instance_after_revise` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-60c4faf-44702-103607` | `a_carrier_declaring_the_wrong_dialect_is_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-60c4faf-44702-103607` | `publishing_guards_mutation_and_revise_keeps_the_old_version_resolvable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-60c4faf-44702-103607` | `published_definitions_are_reachable_only_through_the_documented_path` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-60c4faf-44702-103607` | `duplicate_keys_across_the_four_sections_are_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-60c4faf-44702-103607` | `renaming_and_version_bump_never_change_the_schema_identity` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-60c4faf-44702-103607` | `an_empty_resolver_reports_the_same_shape_as_a_missing_version` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-60c4faf-44702-103607` | `republishing_over_an_existing_coordinate_is_refused` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-60c4faf-44702-103607` | `the_resolver_never_makes_compatibility_claims` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-60c4faf-44702-103607` | `latest_is_not_a_version_label_and_never_selects_the_newest` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-60c4faf-44702-103607` | `an_unregistered_schema_identity_is_distinct_from_an_unusable_version` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-60c4faf-44702-103607` | `resolution_is_a_pure_function_of_the_pinned_coordinate` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-60c4faf-44702-103607` | `a_draft_definition_can_be_resolved_but_is_flagged_as_not_publishable` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-60c4faf-44702-103607` | `a_missing_version_fails_loudly_instead_of_falling_back` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-60c4faf-44702-103607` | `display_text_rules_agree_on_every_probe` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-60c4faf-44702-103607` | `dotted_key_rules_agree_on_every_probe` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-60c4faf-44702-103607` | `long_text_rules_agree_except_for_the_documented_trim` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_extensibility` | `EXEC-60c4faf-44702-103607` | `the_primitive_type_vocabulary_is_not_extended_by_special_cases` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_extensibility` | `EXEC-60c4faf-44702-103607` | `an_extension_type_can_carry_constraints_and_be_registered_as_a_schema` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_extensibility` | `EXEC-60c4faf-44702-103607` | `core_code_holds_no_branch_on_business_type_keys` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_extensibility` | `EXEC-60c4faf-44702-103607` | `a_domain_type_never_seen_in_the_core_passes_resolution_and_validation` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_system_p0` | `EXEC-60c4faf-44702-103607` | `shape_matching_respects_the_ten_types_without_judging_content` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_system_p0` | `EXEC-60c4faf-44702-103607` | `a_named_type_must_carry_the_declaration_its_base_requires` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_system_p0` | `EXEC-60c4faf-44702-103607` | `a_registry_key_never_collides_with_a_primitive_type_name` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_system_p0` | `EXEC-60c4faf-44702-103607` | `the_uncovered_type_vocabularies_are_rejected_not_approximated` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_system_p0` | `EXEC-60c4faf-44702-103607` | `every_primitive_type_declares_its_own_shape_rule` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_system_p0` | `EXEC-60c4faf-44702-103607` | `all_ten_types_resolve_a_matching_instance_without_issues` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_system_p0` | `EXEC-60c4faf-44702-103607` | `the_vocabulary_is_exactly_the_ten_p0_types` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_system_p0` | `EXEC-60c4faf-44702-103607` | `unresolved_named_references_are_closed_out_at_the_registry` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_system_p0` | `EXEC-60c4faf-44702-103607` | `the_six_recognitions_of_section_7_2_each_produce_a_located_issue` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `type_system_p0` | `EXEC-60c4faf-44702-103607` | `field_identity_survives_a_rename_inside_the_same_schema` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `a_bad_carrier_degrades_the_structural_layer_instead_of_falsifying_it` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `a_missing_root_type_marks_the_declared_type_check_unexecuted_not_passed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `parsing_and_validation_stay_separate_concerns` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `machine_constraints_are_counted_as_executed_checks_and_located` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `pattern_constraints_are_declared_unexecutable_instead_of_passing` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `fail_fast_stops_the_remaining_rules_and_records_them_as_skipped` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `an_unexecuted_layer_is_never_reported_as_passed` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `structural_failure_wins_over_an_unexecuted_layer` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `the_engine_records_which_engine_decided_the_structural_layer` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `all_four_layers_are_always_reported_and_each_has_an_explicit_status` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `every_issue_carries_the_six_documented_rule_elements` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `the_reference_layer_executes_only_when_a_resolver_is_wired_in` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validation_engine_layers` | `EXEC-60c4faf-44702-103607` | `the_result_is_bound_to_a_revision_and_keeps_timestamp_order` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-60c4faf-44702-103607` | `an_unusable_carrier_degrades_to_not_executed_through_the_prepare_channel` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-60c4faf-44702-103607` | `a_second_implementation_can_be_injected_without_touching_the_crate` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-60c4faf-44702-103607` | `other_layers_keep_running_when_the_structural_engine_is_swapped` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-60c4faf-44702-103607` | `the_engine_type_never_leaks_into_the_domain_vocabulary` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-60c4faf-44702-103607` | `the_same_instance_can_pass_one_engine_and_fail_another` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-storage-sqlite` | `units` | `EXEC-60c4faf-44702-103607` | `pragma::tests::already_matching_pragmas_are_skipped` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-storage-sqlite` | `units` | `EXEC-60c4faf-44702-103607` | `pragma::tests::busy_timeout_is_issued_before_journal_mode` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-storage-sqlite` | `units` | `EXEC-60c4faf-44702-103607` | `pragma::tests::synchronous_off_is_only_available_via_the_test_baseline` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `doc` | `EXEC-60c4faf-44702-103607` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 24) - compile fail` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-kernel` | `doc` | `EXEC-60c4faf-44702-103607` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 11) - compile fail` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `doc` | `EXEC-60c4faf-44702-103607` | `crates/modlattice-model/src/baseline/model_baseline.rs - baseline::model_baseline::ModelBaseline (line 30) - compile fail` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `doc` | `EXEC-60c4faf-44702-103607` | `crates/modlattice-model/src/revision/model_revision.rs - revision::model_revision::ModelRevision (line 40) - compile fail` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `doc` | `EXEC-60c4faf-44702-103607` | `crates/modlattice-model/src/identity/model_id.rs - identity::model_id::ModelIdentity (line 36) - compile fail` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `doc` | `EXEC-60c4faf-44702-103607` | `crates/modlattice-model/src/reference/model_reference.rs - reference::model_reference::ModelReference (line 66) - compile fail` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-model` | `doc` | `EXEC-60c4faf-44702-103607` | `crates/modlattice-model/src/identity/model_id.rs - identity::model_id::ModelIdentity (line 46) - compile fail` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `doc` | `EXEC-60c4faf-44702-103607` | `crates/modlattice-schema/src/definition/schema_identity.rs - definition::schema_identity (line 17) - compile fail` | OK | 2026-12-19T10:36:07Z | — |
| `60c4faf` | `modlattice-schema` | `doc` | `EXEC-60c4faf-44702-103607` | `crates/modlattice-schema/src/definition/schema_identity.rs - definition::schema_identity (line 25) - compile fail` | OK | 2026-12-19T10:36:07Z | — |

<!-- 以下为手工追加的出口对账；`evidence.py` 只生成上方逐条用例表，重跑会覆盖本块，须先备份 _raw/f4-acceptance.md。 -->

<!-- 以下为手工追加的出口对账；`evidence.py` 只生成上方逐条用例表，重跑会覆盖本块，须先备份 _raw/f4-acceptance.md。 -->
## F4 出口对账（MLT-IMPL-01 §7.4 六条 + MLT-IMPL-05 §16 十二条）

判定口径：只有「测试名 + 通过状态」或「可复跑命令输出」才算证据；文档写了但无证据的一律记为缺口。

证据规模：`modlattice-schema` = 153 内联单测 + 95 集成用例（11 个文件）+ 2 个 `compile_fail` 文档测试
= 250 例；`modlattice-runtime/tests/architecture.rs` = 12 例（含 ADR-018 两条新断言）；
`cargo test --workspace` = **539 passed / 0 failed**；`bash scripts/check.sh` 六项全绿。

### MLT-IMPL-01 §7.4（阶段 1 F4 出口，6 条）

| # | 验收项 | 证据 | 状态 |
|---|---|---|---|
| 1 | Schema 可以被加载和解析 | `tests/loader_and_parser.rs` 全 11 例 → ok：`loading_keeps_the_digest_and_byte_count_of_the_exact_input`、`malformed_sources_are_all_reported_as_definition_problems`、`a_carrier_of_the_wrong_dialect_cannot_be_constructed_let_alone_loaded`、`the_five_parse_stages_are_recorded_in_order_each_with_an_outcome`、`a_non_object_root_fails_the_basic_structure_stage`、`external_input_cannot_claim_a_published_status`；内联 `loader::tests` 6 例 + `parser::model_parser` 9 例 → ok | 通过 |
| 2 | 模型实例可以依据 Schema 校验 | `tests/validation_engine_layers.rs` 全 13 例 → ok：`all_four_layers_are_always_reported_and_each_has_an_explicit_status`、`machine_constraints_are_counted_as_executed_checks_and_located`、`a_bad_carrier_degrades_the_structural_layer_instead_of_falsifying_it`、`the_result_is_bound_to_a_revision_and_keeps_timestamp_order`；`tests/validator_engine_substitution.rs::the_same_instance_can_pass_one_engine_and_fail_another` → ok；内联 `validation::engine` 9 例 + `validation::validation_result` 8 例 → ok | 通过 |
| 3 | 类型错误能够定位 | `tests/type_system_p0.rs::the_six_recognitions_of_section_7_2_each_produce_a_located_issue`（§7.2 六类识别各带 `instance_path`）、`shape_matching_respects_the_ten_types_without_judging_content`、`all_ten_types_resolve_a_matching_instance_without_issues` → ok；内联 `resolver::type_resolver` 9 例（逐类断言问题带 `$.…` 路径）+ `types::primitive_type` 5 例 → ok | 通过 |
| 4 | 引用错误能够识别 | `tests/reference_resolution.rs` 全 9 例 → ok：`the_five_questions_have_five_distinct_answers`（存在/类型/版本/可达/授权五问五个不同答案）、`missing_target_and_denied_access_are_different_facts`（NotFound ≠ Authorization，ADR-003 纪律）、`a_missing_pinned_revision_is_reported_as_version_unavailable`、`a_cycle_in_the_reference_chain_is_detected_before_existence`、`unpinned_or_unparsable_references_are_refused_at_parse_time`、`only_model_and_schema_references_are_supported_in_stage_one`、`cross_workspace_references_need_an_explicit_grant`；内联 `resolver::reference_resolver` 6 例 → ok | 通过 |
| 5 | 语义约束可以独立扩展 | `tests/type_extensibility.rs` 全 4 例 → ok：`a_domain_type_never_seen_in_the_core_passes_resolution_and_validation`（核心未见过的具名类型仅经注册表即可解析+校验）、`core_code_holds_no_branch_on_business_type_keys`（扫描生产源码，无按业务类型键的 `match`/硬编码字面量）、`the_primitive_type_vocabulary_is_not_extended_by_special_cases`、`an_extension_type_can_carry_constraints_and_be_registered_as_a_schema`；`tests/validation_engine_layers.rs::every_issue_carries_the_six_documented_rule_elements`（Rule ID/Type/Severity/Description/Evaluation Strategy/Version 六要素）+ `fail_fast_stops_the_remaining_rules_and_records_them_as_skipped` + `pattern_constraints_are_declared_unexecutable_instead_of_passing` → ok；内联 `types::constraint_definition` 5 例、`types::extension_definition` 4 例、`types::type_registry` 6 例、`validation::rule` 5 例 → ok | 通过 |
| 6 | Schema 版本能够被模型引用 | `tests/schema_resolver_discipline.rs` 全 8 例 → ok：`resolution_is_a_pure_function_of_the_pinned_coordinate`、`latest_is_not_a_version_label_and_never_selects_the_newest`、`a_missing_version_fails_loudly_instead_of_falling_back`、`a_draft_definition_can_be_resolved_but_is_flagged_as_not_publishable`、`an_unregistered_schema_identity_is_distinct_from_an_unusable_version`；`tests/schema_definition_lifecycle.rs::renaming_and_version_bump_never_change_the_schema_identity` + `publishing_guards_mutation_and_revise_keeps_the_old_version_resolvable` → ok。引用词表 `SchemaId`/`SchemaReference`/`SchemaVersion` 复用 `modlattice-model`（F3 VERIFIED），不建第二套；`schema → model` 边由 `deps-check.py` 与 `architecture.rs::dependency_graph_is_acyclic` 锁定 | 通过 |

### MLT-IMPL-05 §16（Schema 与 Model Runtime 验收，12 条）

| # | 验收项 | 证据 | 状态 |
|---|---|---|---|
| 1 | Schema 与 Model 的职责明确 | 六模块分工（`definition/ types/ loader/ parser/ resolver/ validation/ serialization/ compatibility/`）各自在 `mod.rs` 表格里绑定 §N；`SchemaDefinition` 只声明契约、`ParsedModel` 只产出解析事实——`tests/loader_and_parser.rs::parsing_success_is_never_validation_success` 与 `tests/validation_engine_layers.rs::parsing_and_validation_stay_separate_concerns` 双向锁死；`architecture.rs::runtime_does_not_host_schema_execution_components` 要求这八个模块**存在**于 schema crate 且**不存在**于 runtime（ADR-018 §Decision 2 双向可判定） | 通过 |
| 2 | SchemaId 和版本表达完整 | `SchemaIdentity` 只有 `SchemaId` 一个身份来源，2 个 `compile_fail` 文档测试（`schema_identity.rs` line 17/25）证明 `from_content_digest` 与 `from_name_and_version` 均无入口；`definition::schema_identity::tests` 4 例 + `definition::schema_metadata::tests` 5 例（Name/Description/Version/Status 四项）→ ok；`tests/schema_definition_lifecycle.rs::name_length_and_shape_are_enforced_at_construction` → ok | 通过 |
| 3 | 基础类型系统可表达核心模型结构 | `tests/type_system_p0.rs::the_vocabulary_is_exactly_the_ten_p0_types`（§5.1 十类封闭词表）+ `every_primitive_type_declares_its_own_shape_rule` + `a_named_type_must_carry_the_declaration_its_base_requires` + `a_registry_key_never_collides_with_a_primitive_type_name` + `unresolved_named_references_are_closed_out_at_the_registry` → ok；内联 `types::primitive_type` 5 例、`types::type_definition` 6 例、`types::field_definition` 6 例、`types::relationship_definition` 4 例 → ok。**注**：ARCH-004 扩展类型属未覆盖缺口，见缺口 1 | 通过 |
| 4 | Model Parser 能区分语法解析与语义验证 | `tests/loader_and_parser.rs::the_five_parse_stages_are_recorded_in_order_each_with_an_outcome`（§7.1 五阶段逐一留痕）、`a_broken_document_halts_at_syntax_and_the_rest_are_marked_not_executed`、`without_a_binding_the_later_stages_are_not_executed_rather_than_passed` → ok；内联 `parser::model_parser::tests` 9 例覆盖 `StageOutcome` 三值（COMPLETED/FAILED/NOT_EXECUTED）与 `ParseBinding` 绑定链 → ok | 通过 |
| 5 | Type Resolver 能识别类型错误 | `resolver::type_resolver::tests` 9 例（六类识别各出结论，问题带字段路径）+ `tests/type_system_p0.rs::the_six_recognitions_of_section_7_2_each_produce_a_located_issue`、`the_uncovered_type_vocabularies_are_rejected_not_approximated`（未覆盖类型词表被拒而非用近似类型顶替）→ ok | 通过 |
| 6 | Validation Result 具有结构化问题定位 | `tests/validation_engine_layers.rs::every_issue_carries_the_six_documented_rule_elements`、`machine_constraints_are_counted_as_executed_checks_and_located`、`structural_failure_wins_over_an_unexecuted_layer`、`an_unexecuted_layer_is_never_reported_as_passed` → ok；内联 `validation::validation_issue` 5 例（`instance_path` + `schema_path` 双定位）、`validation::validation_result` 8 例（§9.2 九字段 + 三档 Severity + 四值 Status）→ ok | 通过 |
| 7 | 引用使用稳定身份 | `tests/reference_resolution.rs::a_pinned_reference_resolves_to_a_target_carrying_kind_and_identity`、`only_model_and_schema_references_are_supported_in_stage_one`、`the_empty_directory_resolves_nothing_yet_reports_no_panic` → ok；引用文本以 `ModelId`/`SchemaId` 规范 UUID 为唯一坐标（复用 F3 `parse_reference`），名称/路径不参与；内联 `resolver::reference_resolver` 6 例 → ok | 通过 |
| 8 | Schema 缺失和版本不匹配不会静默回退 | `tests/schema_resolver_discipline.rs` 全 8 例 → ok（§6.2 禁选最新、禁缺失回退、禁覆盖已发布坐标）；`architecture.rs::schema_vocabularies_stay_separate_from_model_and_execution` 另锁「未执行 ≠ 通过」的词表前提 | 通过 |
| 9 | 规范化序列化具有确定性测试 | `tests/canonical_serialization.rs` 全 9 例 → ok：`key_order_does_not_change_the_canonical_text_or_digest`、`unicode_and_escapes_survive_the_digest_without_normalization_drift`、`numeric_forms_keep_their_representation_and_only_the_sign_bit_of_zero_is_normalized`、`null_is_kept_as_an_explicit_value_rather_than_dropped`、`the_canonical_text_is_stable_json_that_reads_back_identically`、`an_unserializable_input_is_reported_instead_of_panicking`、`the_contract_projects_and_reads_back_without_losing_a_section`、`the_contract_deliberately_omits_the_lifecycle_status`、`digesting_a_fifty_thousand_element_document_stays_well_inside_the_budget`；内联 `serialization::tests` 5 例 → ok。口径全部落在 F2 已 ACCEPTED 的 ADR-017 canonical v1 上，F4 不自建第二套 | 通过 |
| 10 | Schema Migration 不覆盖原始 Revision | `tests/compatibility_and_migration.rs` 全 13 例 → ok，其中 `migration_produces_a_new_revision_and_leaves_the_source_untouched`、`migration_checks_that_the_revision_matches_the_planned_source`、`migration_refuses_to_run_on_breaking_or_unknown_assessments`、`a_plan_never_crosses_schema_identities_or_repeats_a_version`；`tests/schema_definition_lifecycle.rs::publishing_guards_mutation_and_revise_keeps_the_old_version_resolvable` → ok。**注**：Revision 真实落库留 F5，见缺口 4 | 部分通过（见缺口 4） |
| 11 | Runtime 不依赖具体数据库 | `scripts/deps-check.py`：`modlattice-schema` 外部依赖 = `['jsonschema', 'serde', 'serde_json']`，无 rusqlite、无 async → ✓；`architecture.rs::runtime_does_not_host_schema_execution_components` 证明 IMPL-05 语义上的「Model Runtime」执行组件全在 schema crate，`modlattice-runtime` 仅剩装配层（其 `lib.rs` 须含字面量「纯装配层」）。**口径说明**：物理 `modlattice-runtime` crate 作为装配根确实引用 `modlattice-storage-sqlite`（IMPL-02 §5.2 允许），故本条判定对象是 IMPL-05 所指的运行时**执行组件**，非该 crate 名 | 通过 |
| 12 | 核心能力具有单元和集成测试 | 单元 153 例分 26 个内联模块组（`types` 36 / `validation` 36 / `definition` 23 / `resolver` 19 / `parser` 9 / `compatibility` 8 / `loader` 6 / `error` 6 / `serialization` 5 / `text` 5）；集成 95 例分 11 个能力面文件；另有 `architecture.rs` 12 例做跨 crate 门禁 → 全 ok | 通过 |

### 计划 §F4 交付清单 → 模块与文件映射

| 计划项 | 实现落点 | 集成证据（用例数） |
|---|---|---|
| Schema Definition + 五态生命周期（无 `VALID`）+ 已发布不可静默覆盖 | `src/definition/`（4 文件） | `schema_definition_lifecycle.rs`（10） |
| 类型系统 P0 十类 + 字段/关系/约束/扩展 + `TypeRegistry` | `src/types/`（7 文件） | `type_system_p0.rs`（10） |
| 可扩展性：新增类型不改核心运行时 | `TypeRegistry` + `TypeRef::Named` | `type_extensibility.rs`（4） |
| Loader（字节上限 + 输入摘要 + 方言钉定） | `src/loader.rs` | `loader_and_parser.rs`（11，含 Parser） |
| Parser 五阶段流水与产物 | `src/parser/` | 同上 |
| Schema Resolver 纪律（禁选最新、禁静默回退） | `src/resolver/schema_resolver.rs`（`SchemaResolver` trait + `InMemorySchemaResolver`） | `schema_resolver_discipline.rs`（8） |
| Reference Resolver 五问 | `src/resolver/reference_resolver.rs` | `reference_resolution.rs`（9） |
| Type Resolver 六类识别 | `src/resolver/type_resolver.rs` | `type_system_p0.rs` + 内联 9 例 |
| Validation Engine 四层 + 规则六要素 | `src/validation/`（5 文件） | `validation_engine_layers.rs`（13） |
| `SchemaValidator` 端口可替换（ADR-003，引擎不冻结） | `src/validation/validator.rs`（trait + `JsonSchemaValidator`） | `validator_engine_substitution.rs`（5） |
| 规范化序列化确定性（ADR-017 canonical v1） | `src/serialization/` | `canonical_serialization.rs`（9） |
| 兼容性四类判定 + Migration 产新 Revision | `src/compatibility/` | `compatibility_and_migration.rs`（13） |
| 文本规则不与 model 侧漂移 | `src/text.rs` | `text_rules_do_not_drift_between_model_and_schema.rs`（3） |
| ADR-018 组件归属 + 三词表门禁 | `modlattice-runtime/tests/architecture.rs` | 12 例（含 2 条新增） |

### 设计取舍与本轮事实修正（有据可查，非静默省略）

1. **数值不做等价归一**（改测试，不改实现）：初稿曾断言 `7` 与 `7.0` 摘要相同，与**已 ACCEPTED 的 ADR-017 规则 2**「不做数值等价归一」相反。现口径由 `numeric_forms_keep_their_representation_and_only_the_sign_bit_of_zero_is_normalized` 锁定：仅 `-0.0 → 0.0`（IEEE 负零在文本层不可区分），其余按 `i64/u64/f64` 原表示落文。
2. **整数语义禁止浮点**：`PrimitiveType::Integer` 的形态判定走 `as_i64()/as_u64()`，`json!(7.0)` 判为类型不符——与 ADR-017 一致，不采纳 JSON Schema「integer 接受 7.0」的宽松惯例。证据：内联 `types::primitive_type` 5 例 + `shape_matching_respects_the_ten_types_without_judging_content`。
3. **兼容性词表按「哪个方向仍成立」定义**（改测试，并把词表口径写入 ADR-018）：初稿把「可选转必填」当 BREAKING、「删枚举候选」当不兼容，与实现的 BACKWARD/FORWARD 语义冲突。定案：`breaks_backward = {Removing, Tightening, Replacement}`、`breaks_forward = {Additive, Loosening, Replacement}`，level 由二元组推导 `(true,false) → FORWARD`、`(false,true) → BACKWARD`、`(true,true) → BREAKING`，含 Indeterminate → UNKNOWN。故「可选转必填」= 仅破坏向后读 → `FORWARD`，由 `making_an_optional_field_required_breaks_backward_readers_only`、`dropping_an_enum_candidate_is_a_tightening_not_a_neutral_edit`、`adding_an_optional_property_is_backward_compatible`、`a_type_replacement_breaks_both_directions`、`an_unjudgeable_change_accumulates_into_unknown`、`the_level_vocabulary_is_exactly_the_four_documented_values` 逐条锁定；`UNKNOWN`/`BREAKING` 均 `is_compatible() == false`。
4. **三词表并非字符串全互斥**（architecture 断言据此改写）：Schema 五态是 Model 六态的**子集**（刻意复用，禁自造第六个状态名），且 `FAILED` 同时是 `ExecutionStatus` / `ValidationStatus` / `StageOutcome` 三个**不同类型**的稳定串——「全互斥」断言不成立。`schema_vocabularies_stay_separate_from_model_and_execution` 改为四条可成立的事实：Schema 生命周期恰 5 且不含 `VALID`；验证结论四值不泄漏进任何生命周期词表；执行十一态与两个生命周期词表交集**恰为** `{FAILED}`；源码级扫描（schema 不含执行态字面量、model 不含 Schema 专有态，均显式跳过 `FAILED`）。F3 建的 `lifecycle_and_execution_vocabularies_stay_disjoint` 保留不动。
5. **扩展类型需显式清单登记**：`TypeKey` 首段为 `ext` 即开启扩展门禁（`resolver::type_resolver::extension_gate_needed`），未在 `extensionDefinitions` 同名登记判 `INCOMPATIBLE_ASSET`「依赖未声明的扩展」——这是 §7.2「不支持的类型扩展」的可执行判定依据，而非注释里的提醒。
6. **流式校验不在阶段 1**：ADR-003 §Consequences 要求「采用流式必须先给出跨元素约束扫描与回退机制」，该扫描未实现 → 统一走全量 DOM。规模证据为 `digesting_a_fifty_thousand_element_document_stays_well_inside_the_budget`（50_000 元素，断言耗时 < 5_000 ms 且摘要与 `instance_digest` 一致）；POC-02 实测 10.5 ms 仅作参考基线，不冒充本阶段计时结果。
7. **契约投影刻意省略 `status`**：`the_contract_deliberately_omits_the_lifecycle_status` 锁定「wire 契约不含生命周期态」——状态是资产事实、由仓储列承载，进摘要会让发布动作误改内容身份。
8. **本轮暴露并修正的文档/实现漂移**（可复核）：`lib.rs` 曾写「可扩展性由 `TypeRegistry` 与 `TypeDefinition::extension` 承担」，但 `TypeDefinition` **无该字段**（真实入口是 `TypeRegistry::register` + `TypeRef::Named`）→ 已改为真实入口；同时模块地图表格首列链接私有子模块产生 17 条 `rustdoc::broken_intra_doc_links` 告警 → 首列降为纯代码跨度、第三列保留公开项链接，`cargo doc` 现零告警（门禁第 5 项）。

### 已知缺口（不在 F4 关闭）

1. **类型系统缺口未裁决**：MLT-ARCH-004 §5.2 的 Number/Duration/Identifier/URI、§5.4 的 List/Set/Map、§5.6 的 Domain Type 与 MLT-04-03 的 Record/Union/Optional 一律不实现、不写成已具备，登记于 ADR-018 §Decision 3 与 RISK-LEDGER R-4，正式裁决留阶段 2。`the_uncovered_type_vocabularies_are_rejected_not_approximated` 保证这些词表出现时**被拒**而非用近似类型顶替。
2. **Schema Registry 未持久化**：`SchemaResolver` 当前只有 `InMemorySchemaResolver` 实现（进程内目录），`schemas` 表、两阶段写入、`current_revision` CAS 归 F5；F4 只保证「端口形状 + 纪律可测」。
3. **Migration 不落库**：`MigrationPlan::apply` 只在领域侧产出新 Revision 并校验来源一致，真实写路径与 Evidence 关联留 F5/F7。
4. **Semantic 层规则内容由调用方注册**：F4 交付引擎、规则六要素与执行/跳过留痕，TaskFlow 七条领域规则（IMPL-08 §3.3）在 F7 落，因此本阶段 Semantic 层多数场景为 `NOT_EXECUTED` → 整体结论 `PARTIAL`（正是 §9.4 要求的行为，非缺陷）。
5. **载体内 `$ref` 交由 jsonschema 引擎**：Modlattice 层不做跨 Schema 文档的 `$ref` 组装（`schema_definition.rs:299` 仅把 `$ref` 当作「声明了结构」的信号之一），跨 Schema 复用走 `SchemaReference` + Resolver，阶段 1 只支持 Model/Schema 两类引用（`only_model_and_schema_references_are_supported_in_stage_one`）。
6. **引擎版本不冻结**：`jsonschema` 0.49.9（ADR-003），方言钉定 2020-12；引擎能力变化由 `SchemaValidator` 端口隔离（`the_engine_type_never_leaks_into_the_domain_vocabulary`、`other_layers_keep_running_when_the_structural_engine_is_swapped`），但未做跨版本引擎一致性回归测试。
7. **文本规则仍是第二份实现**：`src/text.rs` 与 model 侧 `pub(crate)` 规则并存，一致性由测试锁定而非单一来源；正式上移到 kernel 登记为阶段 2 收口项（含 `ModelMetadata` 的 trim 宽松差异，见 `long_text_rules_agree_except_for_the_documented_trim`）。
8. **IMPL-05 §2.1 元模型六构造只落五个**：Entity/Attribute/Relationship/Constraint/Reference 分别由 `TypeDefinition`（`base = Object`）、`FieldDefinition`、`RelationshipDefinition`、`ConstraintDefinition`、`TypeRef::Base { Reference }` + `reference_target` 表达；**`Operation` 未建**——操作的契约/授权/执行语义属 F6 Capability Registry（IMPL-07），在 schema 层再开一套会造出第二个能力入口，违反 ADR-005。因此阶段 1 的元模型是**结构元模型**（能表达数据形状与约束关系）而非行为元模型，不得按 §2.1 六构造全数上报。
