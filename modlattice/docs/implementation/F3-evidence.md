# F3 测试证据：Model Identity 与模型对象（IMPL-04）

- execution_id：`EXEC-413f82a-73283-085856`
- commit_id：`413f82a`
- timestamp：`2026-12-19T08:58:56Z`
- 工具链：`cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin`
- `cargo test --workspace` 汇总：290 passed / 0 failed

## 按 crate 汇总

| crate | test_suite | 用例数 | ok | FAILED | ignored | test_status |
|---|---|---:|---:|---:|---:|---|
| `modlattice-application` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-capability` | 全套件合计 | 6 | 6 | 0 | 0 | PASSED |
| `modlattice-kernel` | 全套件合计 | 103 | 103 | 0 | 0 | PASSED |
| `modlattice-model` | 全套件合计 | 157 | 157 | 0 | 0 | PASSED |
| `modlattice-repository` | 全套件合计 | 3 | 3 | 0 | 0 | PASSED |
| `modlattice-runtime` | 全套件合计 | 14 | 14 | 0 | 0 | PASSED |
| `modlattice-schema` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-storage-sqlite` | 全套件合计 | 3 | 3 | 0 | 0 | PASSED |

## 逐条用例

| commit_id | crate | test_suite | execution_id | test | test_status | timestamp | 失败详情 |
|---|---|---|---|---|---|---|---|
| `413f82a` | `modlattice-application` | `units` | `EXEC-413f82a-73283-085856` | `error::tests::category_and_code_pass_through_unchanged` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-application` | `units` | `EXEC-413f82a-73283-085856` | `error::tests::display_keeps_stable_pair_and_adds_context` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-capability` | `units` | `EXEC-413f82a-73283-085856` | `status::tests::authorized_denied_never_becomes_handler_failure` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-capability` | `units` | `EXEC-413f82a-73283-085856` | `status::tests::terminal_states_have_no_successors` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-capability` | `units` | `EXEC-413f82a-73283-085856` | `status::tests::status_vocabulary_is_reused_not_invented` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-capability` | `units` | `EXEC-413f82a-73283-085856` | `status::tests::rejected_terminal_lock_reports_conflict` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-capability` | `execution_status_contract` | `EXEC-413f82a-73283-085856` | `public_vocabulary_exposes_exactly_eleven_states` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-capability` | `execution_status_contract` | `EXEC-413f82a-73283-085856` | `illegal_transition_carries_locatable_code` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `error::domain_error::tests::category_vocabulary_is_reused_not_invented` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `context::execution_context::tests::actor_type_vocabulary_is_reused_not_invented` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `context::execution_context::tests::start_and_builder_agree_on_shape` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `context::execution_context::tests::build_reports_every_missing_required_field` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `context::execution_context::tests::derived_execution_keeps_correlation_but_switches_execution` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `context::execution_context::tests::trace_context_shape_is_enforced` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `error::domain_error::tests::external_projection_ignores_human_text` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `error::domain_error::tests::stable_codes_do_not_collide` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `error::kernel_violation::tests::kernel_vocabulary_is_reused_not_invented` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `error::kernel_violation::tests::kernel_error_mapping_is_one_to_one` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `error::kernel_violation::tests::violation_carries_locatable_path_and_stable_pair` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `context::execution_context::tests::serde_rejects_unknown_fields_and_round_trips` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `event::domain_event::tests::command_and_event_are_separate_vocabulary` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `event::domain_event::tests::envelope_carries_dedup_identity_and_subject` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `event::domain_event::tests::unstable_event_type_names_are_rejected` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `event::domain_event::tests::serde_round_trip_keeps_envelope_equal` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `identity::entity_id::tests::generated_id_is_v7_and_orderable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `identity::entity_id::tests::parse_accepts_canonical_text_and_rejects_variants` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `identity::newtypes::tests::same_base_identity_wraps_to_equal_text_but_keeps_type` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `identity::entity_id::tests::content_identity_is_deterministic_and_namespace_scoped` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `identity::entity_id::tests::serde_uses_stable_lowercase_text` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::canonical::tests::escaping_matches_serde_json_minimal_set` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `identity::newtypes::tests::newtypes_are_distinct_types_at_runtime` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::canonical::tests::non_finite_numbers_cannot_reach_canonical_layer` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::canonical::tests::null_and_empty_containers_are_preserved` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::canonical::tests::numbers_follow_v1_rules` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::canonical::tests::nfc_colliding_keys_are_rejected` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::canonical::tests::key_insertion_order_does_not_change_output` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::canonical::tests::object_keys_are_byte_sorted_and_arrays_keep_order` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::canonical::tests::unicode_is_nfc_normalized_but_non_ascii_is_raw` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::content_digest::tests::hex_round_trip_is_lowercase_and_fixed_length` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::content_digest::tests::malformed_digest_text_is_rejected` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::revision_number::tests::ordering_and_monotonic_progress` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::revision_number::tests::zero_and_overflow_are_rejected` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::content_digest::tests::sha256_golden_vectors_from_independent_implementation` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::revision_number::tests::serializes_as_bare_number` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::timestamp::tests::canonical_text_always_has_six_fraction_digits` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::timestamp::tests::construction_normalizes_to_utc` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::timestamp::tests::out_of_range_is_rejected_not_wrapped` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::timestamp::tests::round_trip_is_stable_and_ordered` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::timestamp::tests::sub_microsecond_precision_is_dropped_at_construction` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `units` | `EXEC-413f82a-73283-085856` | `value::canonical::tests::depth_beyond_limit_is_reported_as_invalid_value` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `canonical_digest` | `EXEC-413f82a-73283-085856` | `nfc_equivalent_strings_cannot_be_distinguished_after_normalization` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `canonical_digest` | `EXEC-413f82a-73283-085856` | `golden_content_identity_is_reproducible` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `canonical_digest` | `EXEC-413f82a-73283-085856` | `golden_corpus_locks_the_v1_wording` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `canonical_digest` | `EXEC-413f82a-73283-085856` | `deeply_nested_input_fails_as_error_not_crash` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `canonical_digest` | `EXEC-413f82a-73283-085856` | `property_digest_matches_canonical_bytes_and_is_stable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `canonical_digest` | `EXEC-413f82a-73283-085856` | `property_key_order_never_changes_digest_or_identity` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-413f82a-73283-085856` | `command_and_event_are_two_non_convertible_vocabularies` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-413f82a-73283-085856` | `event_type_must_be_a_stable_matchable_key` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-413f82a-73283-085856` | `one_user_intent_groups_multiple_facts` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-413f82a-73283-085856` | `event_identity_is_the_dedup_key_and_is_independent_of_content` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-413f82a-73283-085856` | `domain_modules_can_define_their_own_events` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-413f82a-73283-085856` | `envelope_is_the_persistable_outbox_row_shape` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-413f82a-73283-085856` | `events_are_pure_data_without_infrastructure_handles` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-413f82a-73283-085856` | `internal_kinds_map_onto_l1_without_inventing_a_fifth_set` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-413f82a-73283-085856` | `l2_codes_are_unique_screaming_snake` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-413f82a-73283-085856` | `violation_message_names_the_subject_type_for_localisation` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-413f82a-73283-085856` | `human_text_and_path_do_not_affect_the_contract_pair` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-413f82a-73283-085856` | `l1_vocabulary_equals_the_authoritative_eleven` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-413f82a-73283-085856` | `domain_error_is_usable_as_a_std_error` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-413f82a-73283-085856` | `every_error_category_the_kernel_needs_is_expressible_and_distinct` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-413f82a-73283-085856` | `real_public_api_failures_carry_the_documented_pair` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `execution_context` | `EXEC-413f82a-73283-085856` | `empty_builder_lists_every_missing_field_at_once` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `execution_context` | `EXEC-413f82a-73283-085856` | `actor_type_vocabulary_is_exact` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `execution_context` | `EXEC-413f82a-73283-085856` | `trace_context_shape_is_enforced` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `execution_context` | `EXEC-413f82a-73283-085856` | `seven_fields_are_mandatory_and_two_are_optional` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `execution_context` | `EXEC-413f82a-73283-085856` | `each_missing_required_field_is_reported_by_name` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `execution_context` | `EXEC-413f82a-73283-085856` | `context_carries_exactly_nine_fields_and_no_authorization_state` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `execution_context` | `EXEC-413f82a-73283-085856` | `unknown_fields_cannot_smuggle_protocol_objects` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_format` | `EXEC-413f82a-73283-085856` | `error_message_does_not_leak_sensitive_detail` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_format` | `EXEC-413f82a-73283-085856` | `try_from_is_the_same_gate_as_parse` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_format` | `EXEC-413f82a-73283-085856` | `entity_id_rejects_every_non_canonical_spelling` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_format` | `EXEC-413f82a-73283-085856` | `every_newtype_applies_the_same_validation` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_format` | `EXEC-413f82a-73283-085856` | `accepted_text_is_canonical_and_stable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_isolation` | `EXEC-413f82a-73283-085856` | `every_identity_type_is_distinct` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_isolation` | `EXEC-413f82a-73283-085856` | `type_names_are_unique_and_usable_in_diagnostics` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_isolation` | `EXEC-413f82a-73283-085856` | `shared_underlying_value_does_not_imply_identity_equality` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_isolation` | `EXEC-413f82a-73283-085856` | `only_the_documented_construction_entries_exist` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_isolation` | `EXEC-413f82a-73283-085856` | `nil_identity_is_detectable_and_never_generated` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_serde` | `EXEC-413f82a-73283-085856` | `serde_error_text_is_actionable_not_a_panic` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_serde` | `EXEC-413f82a-73283-085856` | `ids_survive_struct_and_map_round_trip` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_serde` | `EXEC-413f82a-73283-085856` | `identity_serde_contract_holds_for_every_kind` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `identity_serde` | `EXEC-413f82a-73283-085856` | `generated_ids_are_unique_across_many_draws` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `public_api_availability` | `EXEC-413f82a-73283-085856` | `published_vocabulary_sizes_are_locked` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `public_api_availability` | `EXEC-413f82a-73283-085856` | `public_surface_is_value_semantic_and_thread_safe` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `public_api_availability` | `EXEC-413f82a-73283-085856` | `value_objects_expose_the_documented_operations` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `public_api_availability` | `EXEC-413f82a-73283-085856` | `context_event_and_error_api_composes_end_to_end` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `public_api_availability` | `EXEC-413f82a-73283-085856` | `all_identity_newtypes_expose_the_same_api` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-413f82a-73283-085856` | `unix_nanosecond_bridge_round_trips_within_the_microsecond_rule` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-413f82a-73283-085856` | `clock_readings_are_monotonic_enough_for_audit` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-413f82a-73283-085856` | `sub_microsecond_input_cannot_produce_two_distinct_values` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-413f82a-73283-085856` | `canonical_text_is_the_only_storage_and_digest_form` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-413f82a-73283-085856` | `same_instant_written_differently_is_one_value` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-413f82a-73283-085856` | `ordering_is_absolute_and_independent_of_offset_spelling` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-413f82a-73283-085856` | `timestamps_feed_canonical_digest_stably` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `value_equality` | `EXEC-413f82a-73283-085856` | `content_digest_and_identity_are_not_interchangeable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `value_equality` | `EXEC-413f82a-73283-085856` | `identical_content_under_different_representation_differs_by_design` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `value_equality` | `EXEC-413f82a-73283-085856` | `value_objects_compare_by_value_not_by_provenance` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `value_equality` | `EXEC-413f82a-73283-085856` | `namespace_participates_in_content_derived_identity` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `value_equality` | `EXEC-413f82a-73283-085856` | `entity_equality_is_identity_based_while_content_may_differ` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `baseline::baseline_member::tests::both_freeze_forms_are_constructible_and_verifiable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `baseline::model_baseline::tests::empty_and_duplicated_membership_are_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `baseline::baseline_member::tests::nil_and_mismatched_states_are_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `content::content_digest::tests::the_model_layer_alias_is_the_kernel_type_itself` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `baseline::baseline_member::tests::member_serde_is_a_closed_four_field_object` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `baseline::model_baseline::tests::baseline_freese_several_model_states` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `baseline::model_baseline::tests::verification_names_the_missing_state` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `baseline::model_baseline::tests::membership_order_does_not_change_the_baseline_digest` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `content::schema_reference::tests::serde_carries_both_identity_and_version` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `content::model_content::tests::serde_round_trip_revalidates` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `baseline::model_baseline::tests::serde_round_trip_recomputes_and_compares_the_digest` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `content::schema_reference::tests::value_shape_is_stable_for_digesting` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `content::model_content::tests::null_payload_and_reserved_keys_are_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `content::schema_reference::tests::version_is_mandatory_and_blanks_are_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::element_id::tests::empty_semantic_key_is_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::element_id::tests::assigned_ids_do_not_collide_with_derived_ids` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::element_id::tests::semantic_key_derivation_is_deterministic_and_scoped` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_document::tests::relationship_endpoints_must_be_registered_elements` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_document::tests::duplicate_and_foreign_ids_are_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `content::model_content::tests::digest_covers_schema_version` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_document::tests::value_shape_exposes_three_fixed_sections` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_document::tests::removal_keeps_referential_integrity` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_element::tests::construction_rejects_non_object_properties_and_bad_names` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_element::tests::rename_and_property_change_never_change_the_id` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_element::tests::kind_key_grammar_is_shared_with_model_type_key` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_relationship::tests::endpoints_are_ids_not_names` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_element::tests::value_shape_is_fixed_for_digesting` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `content::model_content::tests::document_bridge_projects_the_same_payload` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_relationship::tests::kind_grammar_matches_element_kind` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_relationship::tests::self_loop_and_non_object_properties_are_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::audit_stamp::tests::now_uses_the_current_utc_moment_and_keeps_the_given_actor` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model::tests::assemble_rejects_the_three_cross_section_contradictions` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::audit_stamp::tests::stamp_carries_both_halves_and_round_trips` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model::tests::content_upgrade_follows_the_schema_binding` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model::tests::illegal_transition_leaves_the_asset_untouched` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model::tests::establishing_binds_schema_and_starts_from_draft` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `element::model_document::tests::digest_ignores_insertion_order` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model::tests::published_assets_refuse_in_place_edits` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model::tests::renaming_keeps_identity_and_digest_of_assets_untouched` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model::tests::associations_may_not_point_at_the_model_itself` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model_metadata::tests::name_and_slug_never_enter_identity_derivation` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model_metadata::tests::invalid_text_and_timeline_are_refused_at_construction` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `error::model_error::tests::every_model_failure_uses_a_registered_category_and_code` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `error::model_error::tests::message_names_the_subject_and_keeps_the_contract_pair` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `error::model_error::tests::pairs_that_kernel_already_decided_are_not_re_decided_here` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model_metadata::tests::ten_metadata_fields_are_all_readable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `identity::model_id::tests::assigned_identity_is_stable_under_text_round_trip` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model_metadata::tests::slug_derivation_prefers_ascii_and_falls_back_to_id_prefix` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model::tests::serde_round_trip_revalidates_the_four_sections` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model::tests::revise_uses_current_content_and_rejects_foreign_base` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `identity::model_id::tests::content_derived_identity_is_deterministic_and_namespace_sensitive` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `entity::model_metadata::tests::serde_round_trip_revalidates_and_rejects_unknown_fields` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `identity::model_id::tests::identity_equality_ignores_provenance_time` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `identity::model_id::tests::malformed_external_input_is_rejected_not_silently_nil` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `identity::model_id::tests::serde_round_trip_keeps_the_text_form` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `layer::tests::layer_serde_round_trip_is_stable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `layer::tests::layer_vocabulary_is_four_and_stable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `lifecycle::model_status::tests::archived_is_terminal_and_editability_is_explicit` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `lifecycle::model_status::tests::illegal_transition_reports_the_documented_pair` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `lifecycle::model_status::tests::status_serde_uses_the_stable_column_text` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `lifecycle::model_status::tests::status_vocabulary_is_six_and_stable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `lifecycle::model_status::tests::transition_table_covers_every_pair_exactly_once` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `model_type::registry::tests::listing_is_order_independent` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `model_type::registry::tests::registry_is_the_only_place_layer_is_decided_and_overwrite_is_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `model_type::registry::tests::type_key_rejects_forms_that_cannot_be_persisted_stably` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `model_type::registry::tests::type_key_serde_uses_the_plain_text_form` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `model_type::registry::tests::unregistered_key_is_not_found_not_silently_defaulted` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `naming::tests::display_text_rules_are_the_documented_four` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `naming::tests::key_rules_reject_every_form_that_cannot_be_compared` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `naming::tests::long_text_allows_line_breaks_but_not_other_controls` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `reference::association::tests::duplicate_edges_collapse_and_nil_targets_are_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `reference::association::tests::five_kinds_are_the_documented_set` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `reference::association::tests::self_reference_is_refused_by_the_owner_side_check` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `reference::model_reference::tests::a_reference_always_names_one_concrete_state` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `reference::model_reference::tests::references_to_different_states_are_distinguishable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `reference::association::tests::value_shape_has_three_fixed_sections` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `reference::model_reference::tests::value_and_serde_agree_on_three_keys` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `revision::model_revision::tests::cross_model_base_and_empty_summary_are_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `revision::model_revision::tests::first_revision_has_no_base_and_number_one` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `version::model_version::tests::label_and_notes_rules_match_the_documented_bounds` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `revision::model_revision::tests::restore_rechecks_digest_and_number_base_pairing` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `revision::model_revision::tests::successors_number_up_and_point_at_their_base` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `version::version_label::tests::blank_and_oversized_labels_are_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `version::model_version::tests::restore_rejects_a_forked_digest_or_wrong_revision` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `version::model_version::tests::value_shape_is_the_eight_documented_fields` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `version::version_label::tests::semver_is_accepted_but_not_required` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `version::model_version::tests::a_version_cannot_be_authored_without_a_revision` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `units` | `EXEC-413f82a-73283-085856` | `revision::model_revision::tests::serde_round_trip_and_unknown_field_rejection` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `baseline_membership` | `EXEC-413f82a-73283-085856` | `an_empty_membership_is_not_a_baseline` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `baseline_membership` | `EXEC-413f82a-73283-085856` | `one_model_contributes_at_most_one_member` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `baseline_membership` | `EXEC-413f82a-73283-085856` | `baseline_membership_does_not_reach_into_the_models` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `baseline_membership` | `EXEC-413f82a-73283-085856` | `nil_identity_and_nil_membership_are_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `baseline_membership` | `EXEC-413f82a-73283-085856` | `members_carry_the_four_frozen_coordinates` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `baseline_membership` | `EXEC-413f82a-73283-085856` | `a_baseline_verifies_against_the_revisions_it_pins` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `baseline_membership` | `EXEC-413f82a-73283-085856` | `membership_can_never_be_edited_in_place` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `canonical_content_digest` | `EXEC-413f82a-73283-085856` | `content_rejects_the_fields_that_belong_to_the_asset_itself` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `canonical_content_digest` | `EXEC-413f82a-73283-085856` | `schema_reference_is_part_of_the_content_identity` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `canonical_content_digest` | `EXEC-413f82a-73283-085856` | `payload_key_order_does_not_change_the_content_digest` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `canonical_content_digest` | `EXEC-413f82a-73283-085856` | `the_same_payload_under_two_models_is_addressed_by_two_digests` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `canonical_content_digest` | `EXEC-413f82a-73283-085856` | `the_model_digest_is_exactly_the_content_digest` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `canonical_content_digest` | `EXEC-413f82a-73283-085856` | `document_digest_ignores_registration_order` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `element_identity` | `EXEC-413f82a-73283-085856` | `element_identity_text_is_the_canonical_uuid_form` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `element_identity` | `EXEC-413f82a-73283-085856` | `elements_of_another_model_cannot_be_registered` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `element_identity` | `EXEC-413f82a-73283-085856` | `element_and_relationship_ids_share_one_scope` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `element_identity` | `EXEC-413f82a-73283-085856` | `semantic_key_identity_is_deterministic_and_model_scoped` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `element_identity` | `EXEC-413f82a-73283-085856` | `element_ids_survive_the_document_round_trip` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `element_identity` | `EXEC-413f82a-73283-085856` | `element_identity_survives_rename_and_property_edit` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `identity_stability` | `EXEC-413f82a-73283-085856` | `rebinding_a_schema_version_keeps_identity_and_revision_of_the_old_state` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `identity_stability` | `EXEC-413f82a-73283-085856` | `renaming_a_model_never_changes_identity_or_content_digest` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `identity_stability` | `EXEC-413f82a-73283-085856` | `content_replacement_keeps_identity_and_moves_the_digest` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `identity_stability` | `EXEC-413f82a-73283-085856` | `readable_labels_are_carried_outside_the_identity` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `identity_stability` | `EXEC-413f82a-73283-085856` | `nil_identity_is_refused_when_loading_a_model` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `identity_stability` | `EXEC-413f82a-73283-085856` | `serde_round_trip_preserves_identity_and_refuses_extra_columns` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-413f82a-73283-085856` | `the_allowed_edge_set_matches_the_documented_diagram` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-413f82a-73283-085856` | `the_vocabulary_is_exactly_the_six_documented_states` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-413f82a-73283-085856` | `the_only_way_to_move_state_is_a_domain_operation` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-413f82a-73283-085856` | `an_illegal_transition_leaves_the_model_completely_untouched` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-413f82a-73283-085856` | `every_pair_is_either_allowed_or_refused_with_one_voice` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-413f82a-73283-085856` | `frozen_states_refuse_every_content_bearing_operation` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-413f82a-73283-085856` | `state_is_persisted_and_reread_through_the_domain_operation_only` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `relationship_reference` | `EXEC-413f82a-73283-085856` | `unpinned_and_nil_targets_cannot_be_expressed` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `relationship_reference` | `EXEC-413f82a-73283-085856` | `self_referencing_association_is_refused_by_the_owner_model` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `relationship_reference` | `EXEC-413f82a-73283-085856` | `relationship_endpoints_are_never_equal` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `relationship_reference` | `EXEC-413f82a-73283-085856` | `associations_only_point_at_pinned_states` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `relationship_reference` | `EXEC-413f82a-73283-085856` | `relationship_endpoints_must_be_formal_elements` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `relationship_reference` | `EXEC-413f82a-73283-085856` | `cross_model_edge_is_reported_before_existence` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `relationship_reference` | `EXEC-413f82a-73283-085856` | `a_referenced_element_cannot_disappear_before_its_edges` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `relationship_reference` | `EXEC-413f82a-73283-085856` | `a_model_carries_its_traceability_edges_through_the_lifecycle` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `revision_immutability` | `EXEC-413f82a-73283-085856` | `frozen_states_cannot_produce_new_revisions` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `revision_immutability` | `EXEC-413f82a-73283-085856` | `a_base_revision_from_another_model_is_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `revision_immutability` | `EXEC-413f82a-73283-085856` | `successors_number_up_and_keep_the_base_chain` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `revision_immutability` | `EXEC-413f82a-73283-085856` | `number_and_base_pairing_is_rechecked_on_the_load_path` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `revision_immutability` | `EXEC-413f82a-73283-085856` | `a_stale_digest_is_detected_before_the_row_is_used` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `revision_immutability` | `EXEC-413f82a-73283-085856` | `the_audit_clock_is_recorded_as_given_and_the_model_timeline_is_guarded` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `revision_immutability` | `EXEC-413f82a-73283-085856` | `a_revision_is_a_snapshot_that_later_edits_cannot_reach` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `revision_immutability` | `EXEC-413f82a-73283-085856` | `revision_serde_round_trip_refuses_extra_columns_and_missing_summary` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-413f82a-73283-085856` | `duplicate_registration_cannot_move_a_type_to_another_layer` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-413f82a-73283-085856` | `an_unregistered_type_is_not_silently_given_a_layer` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-413f82a-73283-085856` | `appending_types_never_rewrites_existing_resolutions` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-413f82a-73283-085856` | `a_type_never_seen_in_the_core_runs_the_whole_asset_chain` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-413f82a-73283-085856` | `project_instance_is_not_a_model_layer` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-413f82a-73283-085856` | `layer_is_a_registry_fact_and_one_layer_may_host_many_types` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-413f82a-73283-085856` | `pinned_version_identity_works_for_a_runtime_registered_type` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-413f82a-73283-085856` | `the_chain_behaves_identically_across_layers_and_for_synthetic_types` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-413f82a-73283-085856` | `core_code_holds_no_branch_on_the_model_type_key` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `version_reference` | `EXEC-413f82a-73283-085856` | `release_notes_are_long_text_but_still_bounded` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `version_reference` | `EXEC-413f82a-73283-085856` | `a_version_always_names_the_revision_it_came_from` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `version_reference` | `EXEC-413f82a-73283-085856` | `a_version_can_be_published_for_a_model_the_registry_knows` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `version_reference` | `EXEC-413f82a-73283-085856` | `a_version_cannot_be_fabricated_from_a_number_or_a_label` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `version_reference` | `EXEC-413f82a-73283-085856` | `nil_version_identity_is_refused` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `version_reference` | `EXEC-413f82a-73283-085856` | `blank_and_oversized_labels_are_refused_at_the_type_level` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `version_reference` | `EXEC-413f82a-73283-085856` | `restore_refuses_every_way_the_pair_can_stop_holding` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-repository` | `units` | `EXEC-413f82a-73283-085856` | `state::tests::only_prepared_can_commit` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-repository` | `units` | `EXEC-413f82a-73283-085856` | `state::tests::state_vocabulary_is_stable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-repository` | `units` | `EXEC-413f82a-73283-085856` | `state::tests::rejected_revision_is_terminal` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `units` | `EXEC-413f82a-73283-085856` | `config::tests::data_layout_follows_adr014` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `units` | `EXEC-413f82a-73283-085856` | `config::tests::zero_busy_timeout_is_rejected_before_any_connection_attempt` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `units` | `EXEC-413f82a-73283-085856` | `config::tests::empty_data_dir_is_rejected` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `application_depends_on_neither_runtime_nor_sqlite` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `public_api_is_curated_at_crate_root` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `repository_port_does_not_reference_the_sqlite_adapter` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `runtime_does_not_host_schema_execution_components` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `every_member_crate_carries_real_responsibility` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `kernel_source_contains_no_infrastructure_identifiers` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `lifecycle_and_execution_vocabularies_stay_disjoint` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `kernel_depends_on_no_other_modlattice_crate` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `domain_crates_do_not_depend_on_infrastructure` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `domain_crates_do_not_depend_on_application_or_runtime` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-runtime` | `architecture` | `EXEC-413f82a-73283-085856` | `dependency_graph_is_acyclic` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-schema` | `units` | `EXEC-413f82a-73283-085856` | `validation::tests::not_executed_is_never_reported_as_passed` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-schema` | `units` | `EXEC-413f82a-73283-085856` | `validation::tests::status_vocabulary_is_stable` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-storage-sqlite` | `units` | `EXEC-413f82a-73283-085856` | `pragma::tests::already_matching_pragmas_are_skipped` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-storage-sqlite` | `units` | `EXEC-413f82a-73283-085856` | `pragma::tests::busy_timeout_is_issued_before_journal_mode` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-storage-sqlite` | `units` | `EXEC-413f82a-73283-085856` | `pragma::tests::synchronous_off_is_only_available_via_the_test_baseline` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `doc` | `EXEC-413f82a-73283-085856` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 24) - compile fail` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-kernel` | `doc` | `EXEC-413f82a-73283-085856` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 11) - compile fail` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `doc` | `EXEC-413f82a-73283-085856` | `crates/modlattice-model/src/baseline/model_baseline.rs - baseline::model_baseline::ModelBaseline (line 30) - compile fail` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `doc` | `EXEC-413f82a-73283-085856` | `crates/modlattice-model/src/revision/model_revision.rs - revision::model_revision::ModelRevision (line 40) - compile fail` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `doc` | `EXEC-413f82a-73283-085856` | `crates/modlattice-model/src/identity/model_id.rs - identity::model_id::ModelIdentity (line 36) - compile fail` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `doc` | `EXEC-413f82a-73283-085856` | `crates/modlattice-model/src/reference/model_reference.rs - reference::model_reference::ModelReference (line 66) - compile fail` | OK | 2026-12-19T08:58:56Z | — |
| `413f82a` | `modlattice-model` | `doc` | `EXEC-413f82a-73283-085856` | `crates/modlattice-model/src/identity/model_id.rs - identity::model_id::ModelIdentity (line 46) - compile fail` | OK | 2026-12-19T08:58:56Z | — |

<!-- 以下为手工追加的出口对账；`evidence.py` 只生成上方逐条用例表，重跑会覆盖本块，须先备份 _raw/f3-acceptance.md。 -->
## F3 出口对账（MLT-IMPL-01 §7.3 五条 + MLT-IMPL-04 §16 十三条）

判定口径：只有「测试名 + 通过状态」或「可复跑命令输出」才算证据；文档写了但无证据的一律记为缺口。

证据规模：`modlattice-model` = 88 内联单测 + 64 集成用例（9 个文件）+ 5 个 `compile_fail` 文档测试
= 157 例；`cargo test --workspace` = **290 passed / 0 failed**。

### MLT-IMPL-01 §7.3（阶段 1 F3 出口，5 条）

| # | 验收项 | 证据 | 状态 |
|---|---|---|---|
| 1 | 模型身份稳定 | `tests/identity_stability.rs`：`renaming_a_model_never_changes_identity_or_content_digest` / `content_replacement_keeps_identity_and_moves_the_digest` / `rebinding_a_schema_version_keeps_identity_and_revision_of_the_old_state` → ok；内联 `identity::model_id::tests::identity_equality_ignores_provenance_time`、`assigned_identity_is_stable_under_text_round_trip`、`content_derived_identity_is_deterministic_and_namespace_sensitive` → ok | 通过 |
| 2 | 模型名称和路径不参与身份定义 | `readable_labels_are_carried_outside_the_identity` → ok；内联 `entity::model_metadata::tests::name_and_slug_never_enter_identity_derivation`（改名/改 slug 后 `ModelIdentity` 与内容摘要逐字节不变）+ `slug_derivation_prefers_ascii_and_falls_back_to_id_prefix` → ok；`src/identity/model_id.rs` 的 2 个 `compile_fail` 文档测试证明 `ModelIdentity` 无法由文本名构造 → Doc-tests passed | 通过 |
| 3 | 模型元素具备稳定身份 | `tests/element_identity.rs` 全 6 例 → ok：`element_identity_survives_rename_and_property_edit`、`semantic_key_identity_is_deterministic_and_model_scoped`（`(modelId, 类别键, 语义键)` 派生可复现）、`element_identity_text_is_the_canonical_uuid_form`、`element_and_relationship_ids_share_one_scope`、`elements_of_another_model_cannot_be_registered`、`element_ids_survive_the_document_round_trip`；内联 `model_element::tests::rename_and_property_change_never_change_the_id` → ok | 通过 |
| 4 | 关系能够引用正式元素 | `tests/relationship_reference.rs` 全 8 例 → ok，其中 `relationship_endpoints_must_be_formal_elements`（未登记端点 → `RESOURCE_NOT_FOUND` 带 `$.relationships[].from`/`$.relationships[].to` 定位，且被拒关系不残留半条记录）与 `a_referenced_element_cannot_disappear_before_its_edges`（引用完整性）；内联 `element::model_document::tests::relationship_endpoints_must_be_registered_elements`、`removal_keeps_referential_integrity` → ok | 通过 |
| 5 | 模型内容可规范化序列化 | `tests/canonical_content_digest.rs` 全 6 例 → ok：`payload_key_order_does_not_change_the_content_digest`、`document_digest_ignores_registration_order`、`the_model_digest_is_exactly_the_content_digest`、`schema_reference_is_part_of_the_content_identity`、`content_rejects_the_fields_that_belong_to_the_asset_itself`、`the_same_payload_under_two_models_is_addressed_by_two_digests`；内联 `model_document::tests::digest_ignores_insertion_order`、`model_element::tests::value_shape_is_fixed_for_digesting`、`schema_reference::tests::value_shape_is_stable_for_digesting` → ok | 通过 |

### MLT-IMPL-04 §16（Model 对象验收，13 条）

| # | 验收项 | 证据 | 状态 |
|---|---|---|---|
| 1 | ModelId 与名称彻底分离 | `ModelIdentity` / `ModelName` / `Slug` 三个独立类型，`ModelIdentity` 无字符串构造入口；`identity_stability.rs::readable_labels_are_carried_outside_the_identity` + 内联 `name_and_slug_never_enter_identity_derivation` + 2 个 compile_fail 文档测试 → ok | 通过 |
| 2 | Model Metadata 与 Content 分离 | `Model { identity, metadata, content, associations }` 四段；内联 `entity::model::tests::establishing_binds_schema_and_starts_from_draft`、`assemble_rejects_the_three_cross_section_contradictions`（三段互相矛盾时逐条拒绝）与 `model_metadata::tests::ten_metadata_fields_are_all_readable`（§5 十字段齐备）→ ok | 通过 |
| 3 | ModelType 与 ModelLayer 分离 | `tests/type_registry_extensibility.rs` 全 9 例 → ok：`layer_is_a_registry_fact_and_one_layer_may_host_many_types`（同层多类型）、`project_instance_is_not_a_model_layer`（层级词表恰为 4 且不含实例概念）、`core_code_holds_no_branch_on_the_model_type_key`（扫描 20+ 生产文件，无按类型的 `match`、无硬编码键字面量）；内联 `model_type::registry::tests::registry_is_the_only_place_layer_is_decided_and_overwrite_is_refused` → ok | 通过 |
| 4 | Revision 创建后不可原地修改 | `tests/revision_immutability.rs` 全 8 例 → ok，其中 `a_revision_is_a_snapshot_that_later_edits_cannot_reach`（模型后续改名/换内容不改已生成修订的任何字段）与 `a_stale_digest_is_detected_before_the_row_is_used`（读路径摘要漂移即拒）；类型无 `&mut self` 方法，写路径只有 `draft/assigning/restore`；`ModelRevision` 的 compile_fail 文档测试（line 40）→ ok | 通过 |
| 5 | Version 必须引用明确 Revision | `tests/version_reference.rs` 全 7 例 → ok，尤其 `a_version_always_names_the_revision_it_came_from`、`a_version_cannot_be_fabricated_from_a_number_or_a_label`（无「只给版本号字符串」的构造入口）、`restore_refuses_every_way_the_pair_can_stop_holding`；内联 `model_version::tests::a_version_cannot_be_authored_without_a_revision`；compile_fail 文档测试（`ModelReference` line 66）堵住「不钉定状态」的引用 → ok | 通过 |
| 6 | Baseline 能固定多个模型状态 | `tests/baseline_membership.rs` 全 7 例 → ok：`members_carry_the_four_frozen_coordinates`（model/revision/version/digest 四元组）、`a_baseline_verifies_against_the_revisions_it_pins`、`baseline_membership_does_not_reach_into_the_models`；内联 `model_baseline::tests::baseline_freese_several_model_states` → ok | 通过 |
| 7 | Revision、Version、Baseline 语义独立 | 三个独立类型 + 三个独立身份 newtype（`RevisionId`/`VersionId`/`BaselineId`），彼此无 `From/Into`；内联 `duplicate_and_foreign_ids_are_refused` 与 compile_fail 文档测试 `ModelBaseline (line 30)` 证明不可互换；`serde_round_trip_*` 三套各自形态不同 → ok | 通过 |
| 8 | Model Revision 明确 Schema 版本 | `ModelRevision::schema_reference()` 由内容携带并在 `create` 期校验非 nil；内联 `revision::model_revision::tests::restore_rechecks_digest_and_number_base_pairing`（`schema_reference` 从内容回填并被复检）+ `content::model_content::tests::digest_covers_schema_version`（换 Schema 版本 → 摘要变化）+ `identity_stability.rs::rebinding_a_schema_version_keeps_identity_and_revision_of_the_old_state` → ok | 通过 |
| 9 | Model 生命周期具有受控状态转换 | `tests/lifecycle_matrix.rs` 全 7 例 → ok：`the_vocabulary_is_exactly_the_six_documented_states`、`the_allowed_edge_set_matches_the_documented_diagram`（8 条合法边逐一对 §12）、`every_pair_is_either_allowed_or_refused_with_one_voice`（6×6 全矩阵无静默放过）、`an_illegal_transition_leaves_the_model_completely_untouched`、`the_only_way_to_move_state_is_a_domain_operation`、`frozen_states_refuse_every_content_bearing_operation`、`state_is_persisted_and_reread_through_the_domain_operation_only`；内联 `transition_table_covers_every_pair_exactly_once` → ok | 通过 |
| 10 | 内容摘要具备确定性 | `canonical_content_digest.rs` 6 例 + 内联 `element::model_document::tests::digest_ignores_insertion_order`、`baseline::model_baseline::tests::membership_order_does_not_change_the_baseline_digest` → ok；摘要口径统一走 F2 已 ACCEPTED 的 `kernel::value::canonical`（ADR-017 canonical v1），F3 不自建第二套 | 通过 |
| 11 | 模型资产能够追踪来源和工程使用关系 | `ModelAssociations` 三段：`requirements`（需求关联）/ `parents`（钉定的来源模型）/ `related`（带类别的工程使用边）；关系类别 `AssociationKind::ALL` 恰为五值 DERIVED_FROM / REFINES / SATISFIES / CONFLICTS_WITH / DEPENDS_ON——内联 `reference::association::tests::five_kinds_are_the_documented_set`；`tests/relationship_reference.rs::a_model_carries_its_traceability_edges_through_the_lifecycle` 与 `associations_only_point_at_pinned_states`；`tests/revision_immutability.rs::successors_number_up_and_keep_the_base_chain`（来源链 `base_revision`）→ ok。**注**：`Model ↔ Project` 关联契约属 IMPL-04 §15 P1，见下方缺口 4 | 部分通过（见缺口 4） |
| 12 | 领域模块不依赖具体存储实现 | `scripts/deps-check.py`：`modlattice-model` 内部依赖 = `['modlattice-kernel']`，外部 = `['serde', 'serde_json']`，无 rusqlite/无 async → ✓；`architecture.rs::domain_crates_do_not_depend_on_infrastructure` / `domain_crates_do_not_depend_on_application_or_runtime` / `dependency_graph_is_acyclic` → ok | 通过 |
| 13 | 单元测试覆盖身份、版本和生命周期规则 | 身份 20 例（`identity_stability` 6 + `element_identity` 6 + 内联 `model_id` 5 + `element_id` 3）；版本/基线 28 例（`version_reference` 7 + `baseline_membership` 7 + 内联 `model_version` 4 + `version_label` 2 + `model_baseline` 5 + `baseline_member` 3）；生命周期 21 例（`lifecycle_matrix` 7 + 内联 `model_status` 5 + `entity::model` 9）；另 `type_registry_extensibility` 9 例补类型/层级分离 → 全 ok | 通过 |

### 计划 F3 测试清单八项 → 文件映射

计划 §F3「测试」列出的八项逐一落点：

| 计划项 | 落点文件 | 用例数 |
|---|---|---:|
| 身份稳定性（改名/改内容/升 Schema 不变） | `tests/identity_stability.rs` | 6 |
| 元素身份稳定 | `tests/element_identity.rs` | 6 |
| 关系引用正式元素 | `tests/relationship_reference.rs` | 8 |
| 规范化序列化确定性 | `tests/canonical_content_digest.rs` | 6 |
| Revision 不可原地改 | `tests/revision_immutability.rs` | 8 |
| Version→Revision 引用完整性 | `tests/version_reference.rs` | 7 |
| Baseline 成员固定与不可静默改集 | `tests/baseline_membership.rs` | 7 |
| 生命周期全合法/非法转换矩阵 | `tests/lifecycle_matrix.rs` | 7 |
| （计划未列、IMPL-04 §6 尾句要求）ModelType 注册表可扩展 | `tests/type_registry_extensibility.rs` | 9 |

另有 `tests/common/mod.rs`（构造脚手架，不单独成二进制）与
`modlattice-runtime/tests/architecture.rs::lifecycle_and_execution_vocabularies_stay_disjoint`
——后者把「Model 六态与 ARCH-014 执行十一态不得混用」从注释升级为门禁：
两词表交集为空 + `modlattice-model` 源码不含任何执行态字符串字面量 +
`modlattice-capability` 源码不含 `ModelStatus` 与 `modlattice_model::`。

### 设计取舍（有据可查，非静默省略）

1. **内容摘要的「模型解耦」只针对顶层 `modelId`，不针对元素级 `modelId`**。
   F3 前期此处断言写反，实测后确立口径：`ModelContent::content_payload()` 去掉顶层
   `modelId`（归属由 `ModelRevision.model_id` 唯一承载，烧进摘要会让内容寻址存储失去
   「相同内容 → 相同 blob」），但元素级 `modelId` 是 MLT-03-02 §5 的**必需字段**
   （元素身份以模型为作用域），属语义载荷本身。因此同一份元素载荷挂到另一个模型
   会得到**不同**的 content digest —— 由
   `the_same_payload_under_two_models_is_addressed_by_two_digests` 与
   `payload_key_order_does_not_change_the_content_digest` 双向锁定边界。
   `ModelDocument::digest()` 另含顶层 modelId（文档摘要绑定资产身份），与内容摘要是
   两个有意不同的口径，由 `the_model_digest_is_exactly_the_content_digest` 说明其关系。
2. **两套文本约定刻意并存**（已写入 `lib.rs` 模块文档）：`Serialize/Deserialize` =
   仓储结构镜像（snake_case + `deny_unknown_fields`），`to_value()` = 对外契约文本
   （camelCase 固定键，进摘要与 Evidence）。故往返测试必须走 `serde_json::to_value(&x)`
   而不是与 `to_value()` 直接比较——`relationship_reference.rs` 与 `association.rs` 内联
   测试在此前一轮被写错后已按此口径改正。
3. **生命周期无 `PUBLISHED → DRAFT` 边**。§12 转换图未给该边；已发布资产若可退回 DRAFT，
   等于留下静默撤回已钉定状态的通道，与 §9「Version 不可变」冲突。取消发布走
   `PUBLISHED → DEPRECATED`，`DEPRECATED → ARCHIVED` 为唯一收敛。由
   `the_allowed_edge_set_matches_the_documented_diagram` 锁死（自环亦一律非法）。
4. **`ModelVersion` 不提供 `Deserialize`**，读路径统一走 `ModelVersion::restore` +
   `verify_against(source_revision)`。理由：从 JSON 直接反序列化出一个「引用不存在修订的
   版本」在本类型层无法阻止，而 F5 仓储读路径必然拿得到来源修订。
   `restore_refuses_every_way_the_pair_can_stop_holding` 覆盖三条破坏路径。
5. **`ModelFailure::RevisionConflict` 用 ADR-004 的 `REVISION_CONFLICT`，与 kernel
   `Conflict`（`VERSION_CONFLICT`）不同码**。两者不是同一场景：前者是 CAS 基线不匹配，
   后者是并发写乐观锁失败。`error::model_error::tests::pairs_that_kernel_already_decided_are_not_re_decided_here`
   断言的是「kernel 已裁决的配对不在此重定义」，`RevisionConflict` 属本 crate 新增场景，
   已在该测试内显式注释排除，不视为遗漏。
6. **本轮由集成测试暴露并修掉的三处真实缺口**（改实现，非改断言）：
   - `Model::revise` 原不做生命周期门禁，允许 PUBLISHED/VALIDATING 态创建修订，
     与 `ModelStatus::is_editable` 文档自相矛盾 → 补 `require_editable("创建新修订")`
     （`frozen_states_cannot_produce_new_revisions` 锁住）。
   - `ModelAssociations::new` 原只查 `model_id` 非 nil，**未查钉定的 revision/version
     身份非 nil**，等价于允许「未解析出具体状态」的引用逃逸，违反 §13 →
     补 `reject_nil_pinned` + requirements 段 nil 检查
     （`unpinned_and_nil_targets_cannot_be_expressed` 锁住）。
   - `Model::transition_to` 的错误无定位路径 → 补 `with_path("$.metadata.status")`。
   - `ModelContent::new` 的 null 载荷消息里含未替换的 `{}` 占位符（原样输出给用户）→
     改为完整句。属文案缺陷但会进 Evidence，一并修。

### 已知缺口（不在 F3 关闭）

1. **IMPL-04 §7.2 的「内容边界」只落了可静态判定的部分**：保留键黑名单
   （`RESERVED_KEYS` 9 项，`content_rejects_the_fields_that_belong_to_the_asset_itself`；
   F7 收口时从 10 项收敛——原集合含业务词表的 `status`，会让「模型生命周期状态」与
   「任务业务状态」在内容层互相污染，故移除，理由见 `F7-evidence.md` 取舍 8）
   已拦下「把资产自身字段重复塞进内容」；但**绝对路径、UI 临时态、Agent 推理痕迹、
   生成器日志**四类属语义级判定，JSON 结构层无法穷举 → 留 F4 由 Validation Engine 的
   Semantic 规则层带 Rule ID / Severity / Version 表达（计划 §F4 已列四层校验）。
   不以「已实现」上报。
2. **`ModelTypeRegistry` 尚未与 F6 授权钩子、Schema 绑定接通**。阶段 1 它是进程内可变
   注册表，无持久化（§14 目录未给它仓储位置，IMPL-07 §12 的 Registry 才是持久化归宿）；
   「未登记类型」当前返回 `Compatibility / INCOMPATIBLE_ASSET`，与「无权看到」的
   `Authorization` 区分留 F6 落地。
3. **Version 与 Baseline 的发布门槛仅两条**（来源修订存在 + 摘要一致），
   IMPL-04 §15 把「版本发布规则」「历史状态查询」列 P1。计划 §F3 已裁决「把
   `ModelVersion` + `ModelBaseline` 的最小可运行实现提前纳入阶段 1 以满足 F7 闭环」，
   权限校验走 F6 授权钩子，因此 §16 第 5/6 条判为**通过**，但「发布需审批/需满足前置规则」
   未实现，此处显式登记。
4. **`Model ↔ Project` 关联契约未建**（IMPL-04 §15 P1 第 4 项）：F3 提供的是
   `ModelAssociations` 三段边集（`requirements` / `parents` / `related`）与
   `RequirementAssociation`，Project Instance 由 F7 TaskFlow
   以模型类型 `taskflow.project` 表达（`project_instance_is_not_a_model_layer` 已确认
   它不进层级词表）。跨资产关联表结构留 F5/F7。
5. **无仓储级证据**：F3 是纯领域层，「修订不可原地改」目前由类型无写入口 + 读路径
   `restore` 复检证明；真实的 `UPDATE` 拒改、两阶段写入、CAS 冲突归 F5
   `storage-sqlite` 的 12 项测试（IMPL-06 §15），不在本阶段用 Mock 冒充。
6. **`ModelName`/`Slug` 的唯一性与路径语义未定**：§4.2 只给 Slug 生成规则，未给「同名模型
   是否允许共存」的裁决 → 属仓库约束（唯一索引），留 F5 按 IMPL-06 §5.2 六条索引定。
