# F7 测试证据：TaskFlow 最小端到端闭环与 Golden Project

- execution_id：`EXEC-b99378a-68707-153426`
- commit_id：`b99378a`
- timestamp：`2026-12-19T15:34:26Z`
- 工具链：`cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin`
- `cargo test --workspace` 汇总：808 passed / 0 failed

## 按 crate 汇总

| crate | test_suite | 用例数 | ok | FAILED | ignored | test_status |
|---|---|---:|---:|---:|---:|---|
| `modlattice-application` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-capability` | 全套件合计 | 117 | 117 | 0 | 0 | PASSED |
| `modlattice-kernel` | 全套件合计 | 103 | 103 | 0 | 0 | PASSED |
| `modlattice-model` | 全套件合计 | 161 | 161 | 0 | 0 | PASSED |
| `modlattice-repository` | 全套件合计 | 37 | 37 | 0 | 0 | PASSED |
| `modlattice-runtime` | 全套件合计 | 31 | 31 | 0 | 0 | PASSED |
| `modlattice-schema` | 全套件合计 | 250 | 250 | 0 | 0 | PASSED |
| `modlattice-storage-sqlite` | 全套件合计 | 55 | 55 | 0 | 0 | PASSED |
| `taskflow` | 全套件合计 | 52 | 52 | 0 | 0 | PASSED |

## 逐条用例

| commit_id | crate | test_suite | execution_id | test | test_status | timestamp | 失败详情 |
|---|---|---|---|---|---|---|---|
| `b99378a` | `modlattice-application` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::category_and_code_pass_through_unchanged` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-application` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::display_keeps_stable_pair_and_adds_context` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::discovery_and_execution_gates_are_distinct` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::category_must_not_contradict_capability_namespace` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::risk_level_must_match_declared_side_effect` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::definition_is_complete_or_reports_every_missing_field` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::implementation_only_provenance_cannot_claim_a_matrix_ref` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::timeout_policy_refuses_unbounded_declarations` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::vocabularies_are_transcribed_from_the_specs` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::schema_and_permission_are_checked_before_registration` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::status_transitions_follow_the_registered_table` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::contract_key_is_stable_across_display_changes` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `discovery::tests::every_dimension_of_the_spec_is_honoured` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `discovery::tests::discoverable_excludes_draft_registered_and_disabled` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::conflict_dimension_is_distinguished_by_stable_code` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `discovery::tests::result_order_is_stable_across_backends` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `discovery::tests::descriptor_never_leaks_metadata_or_paths` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `discovery::tests::discovered_is_not_the_same_as_executable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `discovery::tests::side_effect_projection_is_consistent_with_the_definition` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `definition::tests::definition_round_trips_through_a_single_wire_form` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::error_surface_never_carries_the_input_value` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::domain_error_round_trip_keeps_code_and_path` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::identity_fields_are_optional_before_acceptance` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::kind_and_category_and_code_are_three_orthogonal_layers` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::kind_vocabulary_is_transcribed_not_extended` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::retry_hint_is_conservative_until_the_executor_decides` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::stored_error_codes_map_back_without_inventing_a_fourth_layer` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `execution::tests::execution_success_is_not_business_success` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `execution::tests::draft_is_accepted_only_and_carries_kernel_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `execution::tests::request_refuses_ambiguous_versions_and_derived_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `execution::tests::result_coherence_guard_rejects_contradictory_pairs` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `execution::tests::idempotency_key_is_trimmed_and_blank_becomes_absent` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `execution::tests::reused_result_carries_prior_identity_and_code` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `execution::tests::synchronous_start_skips_accepted_per_arch014` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::assembly_refuses_to_run_without_authorizer_or_evidence` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::asynchronous_capabilities_are_discoverable_but_not_executable_in_phase_one` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::authorization_denial_never_reaches_the_handler` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::delegated_subject_without_delegation_is_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::deny_all_assembly_rejects_every_call_without_touching_the_handler` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::execution_record_carries_every_field_of_section_11_1` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::handler_failure_is_recorded_as_failed_after_running` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::execution_success_is_not_business_success` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::cancellation_before_start_is_recorded_as_rejected_not_cancelled` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::forged_identity_fields_in_input_are_refused_before_the_contract` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::handler_reported_timeout_becomes_timed_out` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::capabilities_that_are_not_open_for_execution_are_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::input_contract_violation_is_rejected_not_handler_failure` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::keyless_call_to_a_key_requiring_capability_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::missing_handler_is_rejected_instead_of_reported_as_handler_failure` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::rejection_bookkeeping_failure_is_surfaced_not_swallowed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::output_contract_violation_is_a_handler_failure_not_a_success` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::replay_returns_the_prior_conclusion_without_a_second_side_effect` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::unregistered_contract_version_is_refused_without_an_execution_record` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::same_key_with_different_input_conflicts_without_a_new_record` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `handler::tests::handler_contract_is_sync_and_object_safe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `handler::tests::non_object_handler_result_is_rejected_not_wrapped` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `handler::tests::resolver_port_is_object_safe_and_reports_missing_bindings` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::success_walks_pending_authorized_running_and_records_evidence` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `handler::tests::input_must_be_an_object_and_digests_stably` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `handler::tests::structural_validator_rejects_missing_and_mistyped_fields` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `handler::tests::reserved_input_keys_are_detected_in_both_spellings` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `idempotency::tests::in_flight_and_digestless_priors_are_conflicts` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::reuse_without_a_digest_is_refused_instead_of_claiming_success` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `executor::tests::handler_self_report_mismatch_is_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `idempotency::tests::none_policy_never_short_circuits` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `idempotency::tests::missing_key_does_not_get_misread_as_replay` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `idempotency::tests::same_key_different_input_is_a_conflict_not_a_silent_reuse` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `idempotency::tests::policy_vocabulary_is_transcribed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `idempotency::tests::same_key_same_input_reuses_the_settled_result` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `identity::tests::capability_id_requires_namespaced_dotted_form` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `identity::tests::handler_id_is_separate_from_capability_id` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `identity::tests::matrix_ref_is_never_derived_from_capability_id` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `identity::tests::identities_round_trip_through_serde_without_form_drift` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `identity::tests::namespace_drives_discovery` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `identity::tests::version_compatibility_follows_semver_rules` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `identity::tests::version_refuses_aliases_and_leading_zeros` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `permission::tests::deny_all_placeholder_never_default_passes` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `permission::tests::delegated_subjects_are_refused_without_and_beyond_their_scope` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `permission::tests::external_side_effects_never_take_the_low_risk_shortcut` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `permission::tests::expired_and_out_of_scope_grants_do_not_pass` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `permission::tests::grant_matching_is_deliberately_minimal` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `permission::tests::low_risk_is_granted_and_high_risk_needs_an_explicit_record` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `permission::tests::r3_requires_an_approval_ticket_not_just_a_grant` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `registry::tests::business_extension_namespace_is_registerable_as_implementation_only` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `registry::tests::catalog_backed_registry_shares_the_same_rules` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `registry::tests::incoherent_namespace_category_provenance_triples_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `registry::tests::handler_identity_sharing_the_capability_name_is_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `registry::tests::linkage_check_compares_the_handler_self_reported_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `registry::tests::resolve_refuses_to_guess_a_latest_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `registry::tests::transition_follows_the_lifecycle_table` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `status::tests::authorized_denied_never_becomes_handler_failure` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `registry::tests::same_id_and_version_is_never_silently_overwritten` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `status::tests::rejected_terminal_lock_reports_conflict` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `status::tests::terminal_states_have_no_successors` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `status::tests::status_vocabulary_is_reused_not_invented` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `units` | `EXEC-b99378a-68707-153426` | `registry::tests::registration_reports_the_seven_checks_it_performed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-b99378a-68707-153426` | `delegation_out_of_capability_scope_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-b99378a-68707-153426` | `delegation_beyond_risk_ceiling_resource_or_deadline_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-b99378a-68707-153426` | `agent_without_delegation_is_rejected_and_never_reaches_the_handler` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-b99378a-68707-153426` | `revoked_grant_stops_authorizing` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-b99378a-68707-153426` | `external_side_effect_never_takes_the_low_risk_shortcut` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-b99378a-68707-153426` | `sensitive_input_never_reaches_persisted_or_loggable_surfaces` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-b99378a-68707-153426` | `user_without_delegation_is_not_subject_to_the_delegation_rule` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-b99378a-68707-153426` | `high_risk_capability_requires_an_explicit_grant_record` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-b99378a-68707-153426` | `caller_cannot_forge_the_execution_context` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `execution_status_contract` | `EXEC-b99378a-68707-153426` | `public_vocabulary_exposes_exactly_eleven_states` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `execution_status_contract` | `EXEC-b99378a-68707-153426` | `illegal_transition_carries_locatable_code` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `catalog_registers_and_reads_back` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `memory_disable_is_a_guarded_transition` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `catalog_disable_is_a_guarded_transition` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `catalog_duplicate_version_conflicts_without_overwrite` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `catalog_version_resolution_never_guesses` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `memory_duplicate_version_conflicts_without_overwrite` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `catalog_non_active_capability_is_not_executable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `memory_version_resolution_never_guesses` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `memory_registers_and_reads_back` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `catalog_discovery_separates_namespace_and_category` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `memory_non_active_capability_is_not_executable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-capability` | `registry_conformance` | `EXEC-b99378a-68707-153426` | `memory_discovery_separates_namespace_and_category` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `context::execution_context::tests::actor_type_vocabulary_is_reused_not_invented` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `context::execution_context::tests::build_reports_every_missing_required_field` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `error::domain_error::tests::category_vocabulary_is_reused_not_invented` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `context::execution_context::tests::start_and_builder_agree_on_shape` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `error::domain_error::tests::external_projection_ignores_human_text` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `context::execution_context::tests::trace_context_shape_is_enforced` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `error::domain_error::tests::stable_codes_do_not_collide` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `context::execution_context::tests::derived_execution_keeps_correlation_but_switches_execution` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `context::execution_context::tests::serde_rejects_unknown_fields_and_round_trips` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `error::kernel_violation::tests::kernel_error_mapping_is_one_to_one` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `error::kernel_violation::tests::kernel_vocabulary_is_reused_not_invented` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `error::kernel_violation::tests::violation_carries_locatable_path_and_stable_pair` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `event::domain_event::tests::command_and_event_are_separate_vocabulary` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `event::domain_event::tests::envelope_carries_dedup_identity_and_subject` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `event::domain_event::tests::serde_round_trip_keeps_envelope_equal` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `event::domain_event::tests::unstable_event_type_names_are_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `identity::entity_id::tests::content_identity_is_deterministic_and_namespace_scoped` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `identity::entity_id::tests::generated_id_is_v7_and_orderable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `identity::entity_id::tests::parse_accepts_canonical_text_and_rejects_variants` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `identity::entity_id::tests::serde_uses_stable_lowercase_text` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `identity::newtypes::tests::newtypes_are_distinct_types_at_runtime` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `identity::newtypes::tests::same_base_identity_wraps_to_equal_text_but_keeps_type` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::canonical::tests::escaping_matches_serde_json_minimal_set` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::canonical::tests::nfc_colliding_keys_are_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::canonical::tests::non_finite_numbers_cannot_reach_canonical_layer` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::canonical::tests::null_and_empty_containers_are_preserved` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::canonical::tests::key_insertion_order_does_not_change_output` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::canonical::tests::numbers_follow_v1_rules` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::canonical::tests::object_keys_are_byte_sorted_and_arrays_keep_order` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::content_digest::tests::malformed_digest_text_is_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::revision_number::tests::ordering_and_monotonic_progress` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::canonical::tests::unicode_is_nfc_normalized_but_non_ascii_is_raw` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::content_digest::tests::hex_round_trip_is_lowercase_and_fixed_length` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::content_digest::tests::sha256_golden_vectors_from_independent_implementation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::revision_number::tests::serializes_as_bare_number` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::revision_number::tests::zero_and_overflow_are_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::timestamp::tests::construction_normalizes_to_utc` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::timestamp::tests::out_of_range_is_rejected_not_wrapped` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::timestamp::tests::round_trip_is_stable_and_ordered` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::timestamp::tests::canonical_text_always_has_six_fraction_digits` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::timestamp::tests::sub_microsecond_precision_is_dropped_at_construction` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `units` | `EXEC-b99378a-68707-153426` | `value::canonical::tests::depth_beyond_limit_is_reported_as_invalid_value` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `canonical_digest` | `EXEC-b99378a-68707-153426` | `golden_content_identity_is_reproducible` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `canonical_digest` | `EXEC-b99378a-68707-153426` | `nfc_equivalent_strings_cannot_be_distinguished_after_normalization` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `canonical_digest` | `EXEC-b99378a-68707-153426` | `golden_corpus_locks_the_v1_wording` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `canonical_digest` | `EXEC-b99378a-68707-153426` | `deeply_nested_input_fails_as_error_not_crash` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `canonical_digest` | `EXEC-b99378a-68707-153426` | `property_digest_matches_canonical_bytes_and_is_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `canonical_digest` | `EXEC-b99378a-68707-153426` | `property_key_order_never_changes_digest_or_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-b99378a-68707-153426` | `command_and_event_are_two_non_convertible_vocabularies` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-b99378a-68707-153426` | `one_user_intent_groups_multiple_facts` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-b99378a-68707-153426` | `domain_modules_can_define_their_own_events` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-b99378a-68707-153426` | `event_type_must_be_a_stable_matchable_key` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-b99378a-68707-153426` | `event_identity_is_the_dedup_key_and_is_independent_of_content` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-b99378a-68707-153426` | `events_are_pure_data_without_infrastructure_handles` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `domain_event_expression` | `EXEC-b99378a-68707-153426` | `envelope_is_the_persistable_outbox_row_shape` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-b99378a-68707-153426` | `l1_vocabulary_equals_the_authoritative_eleven` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-b99378a-68707-153426` | `every_error_category_the_kernel_needs_is_expressible_and_distinct` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-b99378a-68707-153426` | `domain_error_is_usable_as_a_std_error` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-b99378a-68707-153426` | `violation_message_names_the_subject_type_for_localisation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-b99378a-68707-153426` | `human_text_and_path_do_not_affect_the_contract_pair` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-b99378a-68707-153426` | `internal_kinds_map_onto_l1_without_inventing_a_fifth_set` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-b99378a-68707-153426` | `l2_codes_are_unique_screaming_snake` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `error_taxonomy` | `EXEC-b99378a-68707-153426` | `real_public_api_failures_carry_the_documented_pair` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `execution_context` | `EXEC-b99378a-68707-153426` | `seven_fields_are_mandatory_and_two_are_optional` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `execution_context` | `EXEC-b99378a-68707-153426` | `empty_builder_lists_every_missing_field_at_once` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `execution_context` | `EXEC-b99378a-68707-153426` | `actor_type_vocabulary_is_exact` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `execution_context` | `EXEC-b99378a-68707-153426` | `context_carries_exactly_nine_fields_and_no_authorization_state` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `execution_context` | `EXEC-b99378a-68707-153426` | `trace_context_shape_is_enforced` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `execution_context` | `EXEC-b99378a-68707-153426` | `each_missing_required_field_is_reported_by_name` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `execution_context` | `EXEC-b99378a-68707-153426` | `unknown_fields_cannot_smuggle_protocol_objects` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_format` | `EXEC-b99378a-68707-153426` | `accepted_text_is_canonical_and_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_format` | `EXEC-b99378a-68707-153426` | `error_message_does_not_leak_sensitive_detail` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_format` | `EXEC-b99378a-68707-153426` | `every_newtype_applies_the_same_validation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_format` | `EXEC-b99378a-68707-153426` | `entity_id_rejects_every_non_canonical_spelling` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_format` | `EXEC-b99378a-68707-153426` | `try_from_is_the_same_gate_as_parse` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_isolation` | `EXEC-b99378a-68707-153426` | `every_identity_type_is_distinct` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_isolation` | `EXEC-b99378a-68707-153426` | `type_names_are_unique_and_usable_in_diagnostics` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_isolation` | `EXEC-b99378a-68707-153426` | `nil_identity_is_detectable_and_never_generated` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_isolation` | `EXEC-b99378a-68707-153426` | `shared_underlying_value_does_not_imply_identity_equality` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_isolation` | `EXEC-b99378a-68707-153426` | `only_the_documented_construction_entries_exist` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_serde` | `EXEC-b99378a-68707-153426` | `serde_error_text_is_actionable_not_a_panic` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_serde` | `EXEC-b99378a-68707-153426` | `ids_survive_struct_and_map_round_trip` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_serde` | `EXEC-b99378a-68707-153426` | `identity_serde_contract_holds_for_every_kind` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `identity_serde` | `EXEC-b99378a-68707-153426` | `generated_ids_are_unique_across_many_draws` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `public_api_availability` | `EXEC-b99378a-68707-153426` | `published_vocabulary_sizes_are_locked` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `public_api_availability` | `EXEC-b99378a-68707-153426` | `public_surface_is_value_semantic_and_thread_safe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `public_api_availability` | `EXEC-b99378a-68707-153426` | `context_event_and_error_api_composes_end_to_end` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `public_api_availability` | `EXEC-b99378a-68707-153426` | `value_objects_expose_the_documented_operations` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `public_api_availability` | `EXEC-b99378a-68707-153426` | `all_identity_newtypes_expose_the_same_api` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-b99378a-68707-153426` | `clock_readings_are_monotonic_enough_for_audit` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-b99378a-68707-153426` | `sub_microsecond_input_cannot_produce_two_distinct_values` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-b99378a-68707-153426` | `ordering_is_absolute_and_independent_of_offset_spelling` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-b99378a-68707-153426` | `unix_nanosecond_bridge_round_trips_within_the_microsecond_rule` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-b99378a-68707-153426` | `canonical_text_is_the_only_storage_and_digest_form` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-b99378a-68707-153426` | `same_instant_written_differently_is_one_value` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-b99378a-68707-153426` | `timestamps_feed_canonical_digest_stably` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `value_equality` | `EXEC-b99378a-68707-153426` | `content_digest_and_identity_are_not_interchangeable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `value_equality` | `EXEC-b99378a-68707-153426` | `identical_content_under_different_representation_differs_by_design` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `value_equality` | `EXEC-b99378a-68707-153426` | `entity_equality_is_identity_based_while_content_may_differ` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `value_equality` | `EXEC-b99378a-68707-153426` | `value_objects_compare_by_value_not_by_provenance` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `value_equality` | `EXEC-b99378a-68707-153426` | `namespace_participates_in_content_derived_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `baseline::baseline_member::tests::both_freeze_forms_are_constructible_and_verifiable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `baseline::baseline_member::tests::nil_and_mismatched_states_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `baseline::model_baseline::tests::empty_and_duplicated_membership_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `baseline::baseline_member::tests::member_serde_is_a_closed_four_field_object` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `baseline::model_baseline::tests::verification_names_the_missing_state` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `content::content_digest::tests::the_model_layer_alias_is_the_kernel_type_itself` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `content::model_content::tests::canonical_form_round_trips_and_refuses_the_wire_form` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `baseline::model_baseline::tests::serde_round_trip_recomputes_and_compares_the_digest` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `content::model_content::tests::null_payload_and_reserved_keys_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `content::model_content::tests::digest_covers_schema_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `content::model_content::tests::serde_round_trip_revalidates` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `content::schema_reference::tests::canonical_form_round_trips_and_refuses_the_wire_form` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `baseline::model_baseline::tests::membership_order_does_not_change_the_baseline_digest` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `content::schema_reference::tests::serde_carries_both_identity_and_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `content::schema_reference::tests::value_shape_is_stable_for_digesting` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `content::schema_reference::tests::version_is_mandatory_and_blanks_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::element_id::tests::empty_semantic_key_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::element_id::tests::assigned_ids_do_not_collide_with_derived_ids` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_document::tests::relationship_endpoints_must_be_registered_elements` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::element_id::tests::semantic_key_derivation_is_deterministic_and_scoped` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_document::tests::duplicate_and_foreign_ids_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `baseline::model_baseline::tests::baseline_freese_several_model_states` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_document::tests::removal_keeps_referential_integrity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_element::tests::kind_key_grammar_is_shared_with_model_type_key` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_element::tests::construction_rejects_non_object_properties_and_bad_names` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_document::tests::value_shape_exposes_three_fixed_sections` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_element::tests::value_shape_is_fixed_for_digesting` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `content::model_content::tests::document_bridge_projects_the_same_payload` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_relationship::tests::endpoints_are_ids_not_names` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_element::tests::rename_and_property_change_never_change_the_id` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_relationship::tests::kind_grammar_matches_element_kind` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_relationship::tests::self_loop_and_non_object_properties_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::audit_stamp::tests::now_uses_the_current_utc_moment_and_keeps_the_given_actor` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::audit_stamp::tests::stamp_carries_both_halves_and_round_trips` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model::tests::content_upgrade_follows_the_schema_binding` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model::tests::establishing_binds_schema_and_starts_from_draft` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model::tests::associations_may_not_point_at_the_model_itself` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model::tests::assemble_rejects_the_three_cross_section_contradictions` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model::tests::illegal_transition_leaves_the_asset_untouched` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model::tests::renaming_keeps_identity_and_digest_of_assets_untouched` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `element::model_document::tests::digest_ignores_insertion_order` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model::tests::published_assets_refuse_in_place_edits` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model_metadata::tests::invalid_text_and_timeline_are_refused_at_construction` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model_metadata::tests::name_and_slug_never_enter_identity_derivation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model_metadata::tests::ten_metadata_fields_are_all_readable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `error::model_error::tests::every_model_failure_uses_a_registered_category_and_code` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model::tests::serde_round_trip_revalidates_the_four_sections` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `error::model_error::tests::pairs_that_kernel_already_decided_are_not_re_decided_here` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `error::model_error::tests::message_names_the_subject_and_keeps_the_contract_pair` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `identity::model_id::tests::assigned_identity_is_stable_under_text_round_trip` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model_metadata::tests::slug_derivation_prefers_ascii_and_falls_back_to_id_prefix` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model::tests::revise_uses_current_content_and_rejects_foreign_base` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `identity::model_id::tests::identity_equality_ignores_provenance_time` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `identity::model_id::tests::content_derived_identity_is_deterministic_and_namespace_sensitive` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `identity::model_id::tests::malformed_external_input_is_rejected_not_silently_nil` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `identity::model_id::tests::serde_round_trip_keeps_the_text_form` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `entity::model_metadata::tests::serde_round_trip_revalidates_and_rejects_unknown_fields` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `layer::tests::layer_serde_round_trip_is_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `layer::tests::layer_vocabulary_is_four_and_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `lifecycle::model_status::tests::archived_is_terminal_and_editability_is_explicit` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `lifecycle::model_status::tests::illegal_transition_reports_the_documented_pair` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `lifecycle::model_status::tests::parse_is_inverse_of_as_str_and_rejects_unknown` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `lifecycle::model_status::tests::status_serde_uses_the_stable_column_text` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `lifecycle::model_status::tests::transition_table_covers_every_pair_exactly_once` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `lifecycle::model_status::tests::status_vocabulary_is_six_and_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `model_type::registry::tests::type_key_serde_uses_the_plain_text_form` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `model_type::registry::tests::unregistered_key_is_not_found_not_silently_defaulted` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `model_type::registry::tests::listing_is_order_independent` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `model_type::registry::tests::registry_is_the_only_place_layer_is_decided_and_overwrite_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `naming::tests::display_text_rules_are_the_documented_four` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `model_type::registry::tests::type_key_rejects_forms_that_cannot_be_persisted_stably` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `naming::tests::key_rules_reject_every_form_that_cannot_be_compared` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `reference::association::tests::duplicate_edges_collapse_and_nil_targets_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `naming::tests::long_text_allows_line_breaks_but_not_other_controls` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `reference::association::tests::five_kinds_are_the_documented_set` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `reference::association::tests::self_reference_is_refused_by_the_owner_side_check` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `reference::model_reference::tests::a_reference_always_names_one_concrete_state` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `reference::association::tests::value_shape_has_three_fixed_sections` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `reference::model_reference::tests::value_and_serde_agree_on_three_keys` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `reference::model_reference::tests::references_to_different_states_are_distinguishable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `revision::model_revision::tests::cross_model_base_and_empty_summary_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `revision::model_revision::tests::first_revision_has_no_base_and_number_one` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `version::model_version::tests::label_and_notes_rules_match_the_documented_bounds` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `revision::model_revision::tests::restore_rechecks_digest_and_number_base_pairing` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `version::model_version::tests::a_version_cannot_be_authored_without_a_revision` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `version::version_label::tests::blank_and_oversized_labels_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `version::model_version::tests::restore_rejects_a_forked_digest_or_wrong_revision` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `version::version_label::tests::semver_is_accepted_but_not_required` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `version::model_version::tests::value_shape_is_the_eight_documented_fields` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `revision::model_revision::tests::serde_round_trip_and_unknown_field_rejection` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `units` | `EXEC-b99378a-68707-153426` | `revision::model_revision::tests::successors_number_up_and_point_at_their_base` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `baseline_membership` | `EXEC-b99378a-68707-153426` | `an_empty_membership_is_not_a_baseline` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `baseline_membership` | `EXEC-b99378a-68707-153426` | `nil_identity_and_nil_membership_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `baseline_membership` | `EXEC-b99378a-68707-153426` | `one_model_contributes_at_most_one_member` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `baseline_membership` | `EXEC-b99378a-68707-153426` | `baseline_membership_does_not_reach_into_the_models` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `baseline_membership` | `EXEC-b99378a-68707-153426` | `members_carry_the_four_frozen_coordinates` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `baseline_membership` | `EXEC-b99378a-68707-153426` | `a_baseline_verifies_against_the_revisions_it_pins` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `baseline_membership` | `EXEC-b99378a-68707-153426` | `membership_can_never_be_edited_in_place` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `canonical_content_digest` | `EXEC-b99378a-68707-153426` | `content_rejects_the_fields_that_belong_to_the_asset_itself` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `canonical_content_digest` | `EXEC-b99378a-68707-153426` | `business_status_in_payload_is_not_a_reserved_key_collision` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `canonical_content_digest` | `EXEC-b99378a-68707-153426` | `schema_reference_is_part_of_the_content_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `canonical_content_digest` | `EXEC-b99378a-68707-153426` | `payload_key_order_does_not_change_the_content_digest` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `canonical_content_digest` | `EXEC-b99378a-68707-153426` | `the_same_payload_under_two_models_is_addressed_by_two_digests` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `canonical_content_digest` | `EXEC-b99378a-68707-153426` | `the_model_digest_is_exactly_the_content_digest` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `canonical_content_digest` | `EXEC-b99378a-68707-153426` | `document_digest_ignores_registration_order` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `element_identity` | `EXEC-b99378a-68707-153426` | `element_identity_text_is_the_canonical_uuid_form` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `element_identity` | `EXEC-b99378a-68707-153426` | `elements_of_another_model_cannot_be_registered` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `element_identity` | `EXEC-b99378a-68707-153426` | `element_and_relationship_ids_share_one_scope` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `element_identity` | `EXEC-b99378a-68707-153426` | `semantic_key_identity_is_deterministic_and_model_scoped` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `element_identity` | `EXEC-b99378a-68707-153426` | `element_ids_survive_the_document_round_trip` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `element_identity` | `EXEC-b99378a-68707-153426` | `element_identity_survives_rename_and_property_edit` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `identity_stability` | `EXEC-b99378a-68707-153426` | `renaming_a_model_never_changes_identity_or_content_digest` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `identity_stability` | `EXEC-b99378a-68707-153426` | `content_replacement_keeps_identity_and_moves_the_digest` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `identity_stability` | `EXEC-b99378a-68707-153426` | `nil_identity_is_refused_when_loading_a_model` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `identity_stability` | `EXEC-b99378a-68707-153426` | `serde_round_trip_preserves_identity_and_refuses_extra_columns` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `identity_stability` | `EXEC-b99378a-68707-153426` | `rebinding_a_schema_version_keeps_identity_and_revision_of_the_old_state` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `identity_stability` | `EXEC-b99378a-68707-153426` | `readable_labels_are_carried_outside_the_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-b99378a-68707-153426` | `the_vocabulary_is_exactly_the_six_documented_states` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-b99378a-68707-153426` | `the_allowed_edge_set_matches_the_documented_diagram` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-b99378a-68707-153426` | `every_pair_is_either_allowed_or_refused_with_one_voice` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-b99378a-68707-153426` | `an_illegal_transition_leaves_the_model_completely_untouched` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-b99378a-68707-153426` | `frozen_states_refuse_every_content_bearing_operation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-b99378a-68707-153426` | `the_only_way_to_move_state_is_a_domain_operation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `lifecycle_matrix` | `EXEC-b99378a-68707-153426` | `state_is_persisted_and_reread_through_the_domain_operation_only` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `relationship_reference` | `EXEC-b99378a-68707-153426` | `associations_only_point_at_pinned_states` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `relationship_reference` | `EXEC-b99378a-68707-153426` | `unpinned_and_nil_targets_cannot_be_expressed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `relationship_reference` | `EXEC-b99378a-68707-153426` | `a_referenced_element_cannot_disappear_before_its_edges` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `relationship_reference` | `EXEC-b99378a-68707-153426` | `self_referencing_association_is_refused_by_the_owner_model` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `relationship_reference` | `EXEC-b99378a-68707-153426` | `relationship_endpoints_are_never_equal` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `relationship_reference` | `EXEC-b99378a-68707-153426` | `relationship_endpoints_must_be_formal_elements` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `relationship_reference` | `EXEC-b99378a-68707-153426` | `cross_model_edge_is_reported_before_existence` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `relationship_reference` | `EXEC-b99378a-68707-153426` | `a_model_carries_its_traceability_edges_through_the_lifecycle` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `revision_immutability` | `EXEC-b99378a-68707-153426` | `a_base_revision_from_another_model_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `revision_immutability` | `EXEC-b99378a-68707-153426` | `successors_number_up_and_keep_the_base_chain` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `revision_immutability` | `EXEC-b99378a-68707-153426` | `a_revision_is_a_snapshot_that_later_edits_cannot_reach` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `revision_immutability` | `EXEC-b99378a-68707-153426` | `the_audit_clock_is_recorded_as_given_and_the_model_timeline_is_guarded` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `revision_immutability` | `EXEC-b99378a-68707-153426` | `a_stale_digest_is_detected_before_the_row_is_used` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `revision_immutability` | `EXEC-b99378a-68707-153426` | `frozen_states_cannot_produce_new_revisions` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `revision_immutability` | `EXEC-b99378a-68707-153426` | `number_and_base_pairing_is_rechecked_on_the_load_path` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `revision_immutability` | `EXEC-b99378a-68707-153426` | `revision_serde_round_trip_refuses_extra_columns_and_missing_summary` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-b99378a-68707-153426` | `an_unregistered_type_is_not_silently_given_a_layer` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-b99378a-68707-153426` | `duplicate_registration_cannot_move_a_type_to_another_layer` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-b99378a-68707-153426` | `project_instance_is_not_a_model_layer` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-b99378a-68707-153426` | `appending_types_never_rewrites_existing_resolutions` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-b99378a-68707-153426` | `a_type_never_seen_in_the_core_runs_the_whole_asset_chain` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-b99378a-68707-153426` | `pinned_version_identity_works_for_a_runtime_registered_type` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-b99378a-68707-153426` | `layer_is_a_registry_fact_and_one_layer_may_host_many_types` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-b99378a-68707-153426` | `the_chain_behaves_identically_across_layers_and_for_synthetic_types` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `type_registry_extensibility` | `EXEC-b99378a-68707-153426` | `core_code_holds_no_branch_on_the_model_type_key` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `version_reference` | `EXEC-b99378a-68707-153426` | `a_version_can_be_published_for_a_model_the_registry_knows` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `version_reference` | `EXEC-b99378a-68707-153426` | `release_notes_are_long_text_but_still_bounded` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `version_reference` | `EXEC-b99378a-68707-153426` | `a_version_cannot_be_fabricated_from_a_number_or_a_label` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `version_reference` | `EXEC-b99378a-68707-153426` | `blank_and_oversized_labels_are_refused_at_the_type_level` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `version_reference` | `EXEC-b99378a-68707-153426` | `restore_refuses_every_way_the_pair_can_stop_holding` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `version_reference` | `EXEC-b99378a-68707-153426` | `nil_version_identity_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `version_reference` | `EXEC-b99378a-68707-153426` | `a_version_always_names_the_revision_it_came_from` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `capability_repository::tests::asset_vocabulary_has_a_slot_for_capability_contracts` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `backup_repository::tests::port_is_object_safe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `backup_repository::tests::recoverability_requires_both_checks` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::conflict_carries_the_four_required_elements` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::conflict_kind_codes_are_distinct_per_semantics` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `capability_repository::tests::port_is_object_safe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `capability_repository::tests::entry_exposes_the_primary_key_and_the_enablement_rule` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::mapping_uses_only_registered_codes` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::domain_projection_keeps_category_and_code` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `execution_repository::tests::failed_terminal_without_reason_is_detectable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::seven_categories_are_the_spec_vocabulary` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `execution_repository::tests::ports_are_object_safe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `execution_repository::tests::status_and_actor_vocabularies_come_from_single_definition` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `content_store::tests::canonical_text_is_digest_source` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `model_repository::tests::port_never_returns_sql_shapes` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `model_repository::tests::port_is_object_safe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `content_store::tests::canonical_text_is_key_order_insensitive` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `model_repository::tests::revision_state_and_status_vocabularies_do_not_merge` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `query::tests::empty_filter_reports_itself` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `query::tests::page_new_rejects_zero_limit` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `query::tests::every_sort_carries_a_tiebreaker` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `query::tests::sort_vocabulary_is_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `query::tests::page_rejects_zero_and_oversized_limit` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `query::tests::window_determines_has_more_without_leaking_the_probe_row` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `record::tests::recovery_report_clean_means_nothing_pending` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `record::tests::trace_kind_round_trips_and_rejects_unknown` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `schema_repository::tests::published_schema_conflict_projects_to_compatibility` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `state::tests::only_prepared_can_commit` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `record::tests::pending_revision_carries_cas_and_content_bytes` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `state::tests::rejected_revision_is_terminal` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `state::tests::state_vocabulary_is_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `schema_repository::tests::both_ports_are_object_safe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `state::tests::storage_text_round_trips_and_rejects_unknown` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `trace_repository::tests::port_is_object_safe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `trace_repository::tests::endpoint_identity_is_validated_before_write` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `version_repository::tests::both_ports_are_object_safe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-repository` | `units` | `EXEC-b99378a-68707-153426` | `version_repository::tests::baseline_members_are_frozen_by_revision_identity_not_version_text` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `units` | `EXEC-b99378a-68707-153426` | `config::tests::data_layout_follows_adr014` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `units` | `EXEC-b99378a-68707-153426` | `config::tests::zero_busy_timeout_is_rejected_before_any_connection_attempt` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `units` | `EXEC-b99378a-68707-153426` | `config::tests::empty_data_dir_is_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `application_depends_on_neither_runtime_nor_sqlite` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `public_api_is_curated_at_crate_root` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `kernel_depends_on_no_other_modlattice_crate` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `runtime_does_not_host_schema_execution_components` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `every_member_crate_carries_real_responsibility` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `kernel_source_contains_no_infrastructure_identifiers` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `repository_port_does_not_reference_the_sqlite_adapter` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `lifecycle_and_execution_vocabularies_stay_disjoint` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `schema_vocabularies_stay_separate_from_model_and_execution` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `domain_crates_do_not_depend_on_application_or_runtime` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `domain_crates_do_not_depend_on_infrastructure` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `architecture` | `EXEC-b99378a-68707-153426` | `dependency_graph_is_acyclic` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `contract_validation` | `EXEC-b99378a-68707-153426` | `rejection_points_at_the_input_body` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `contract_validation` | `EXEC-b99378a-68707-153426` | `broken_contract_is_dependency_failure_not_caller_error` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `contract_validation` | `EXEC-b99378a-68707-153426` | `engine_and_structural_validator_agree_on_declared_structure` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `contract_validation` | `EXEC-b99378a-68707-153426` | `engine_blocks_violations_the_structural_subset_misses` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `journal_reports_missing_record_as_dependency_failure` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `discovery_and_linkage_share_one_registry_source` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `registration_through_service_lands_in_sqlite` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `rejected_execution_is_recorded_without_handler_call` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `bypassing_the_executor_leaves_no_audit_trace` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `execution_through_application_service_succeeds_end_to_end` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `concurrent_same_key_calls_produce_exactly_one_side_effect` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `evidence_is_linked_to_the_execution_and_the_result` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `idempotent_replay_reuses_the_recorded_execution` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `registration_and_execution_history_survive_reopen` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `state_transitions_are_persisted` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-runtime` | `integration` | `EXEC-b99378a-68707-153426` | `terminal_state_cannot_be_reopened_through_the_journal` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `compatibility::tests::plan_requires_same_identity_and_a_real_version_bump` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `compatibility::tests::making_a_field_required_breaks_backward` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `compatibility::tests::adding_an_optional_field_is_backward_only` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_definition::tests::duplicate_keys_within_a_schema_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `compatibility::tests::tightening_a_numeric_range_breaks_backward_only` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_definition::tests::eight_sections_are_all_present` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_definition::tests::empty_shell_definition_cannot_be_used_for_validation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `compatibility::tests::removing_a_field_and_its_required_is_breaking` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `compatibility::tests::undecidable_changes_are_unknown_and_not_compatible` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `compatibility::tests::identical_contracts_are_bidirectionally_compatible` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_definition::tests::json_schema_carrier_must_declare_the_2020_12_dialect` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_definition::tests::reference_carries_the_pinned_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `compatibility::tests::different_schema_identities_are_never_inferred` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_definition::tests::revising_keeps_identity_and_produces_a_new_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_definition::tests::published_requires_going_through_validating_and_a_positive_verdict` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_definition::tests::silent_overwrite_of_a_published_version_is_impossible` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_identity::tests::assigned_identities_are_distinct_and_never_nil` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_definition::tests::type_registry_is_built_from_the_definition` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_identity::tests::malformed_external_text_is_not_silently_accepted` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_identity::tests::nil_identity_is_refused_before_persistence` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_identity::tests::serde_round_trip_preserves_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_metadata::tests::bad_text_is_located_by_field_path` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_metadata::tests::empty_description_is_stored_as_empty_not_placeholder` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_metadata::tests::metadata_starts_as_draft_only` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_metadata::tests::published_cannot_be_claimed_directly` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_metadata::tests::transition_delegates_to_the_state_table` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_status::tests::archived_is_terminal_and_only_published_backs_official_validation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_status::tests::every_transition_in_the_table_is_accepted_and_the_rest_are_illegal_state` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_status::tests::published_state_has_no_way_back_to_draft` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_status::tests::serde_uses_the_stable_uppercase_form` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `definition::schema_status::tests::vocabulary_is_exactly_the_five_published_states` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `error::schema_failure::tests::engine_failure_is_not_blamed_on_the_content` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `error::schema_failure::tests::every_schema_failure_uses_a_registered_pair` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `error::schema_failure::tests::message_names_the_subject_and_path_is_carried` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `error::schema_failure::tests::not_found_and_access_denied_are_distinguishable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `error::schema_failure::tests::version_unavailable_shares_the_not_found_code_by_design` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `error::schema_failure::tests::vocabulary_has_no_duplicates` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `loader::tests::rejects_empty_text` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `loader::tests::loads_a_minimal_definition` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `loader::tests::rejects_unknown_fields_including_status` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `parser::model_parser::tests::halting_point_is_reported_for_the_caller` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `parser::model_parser::tests::non_object_root_fails_the_structure_stage` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `parser::model_parser::tests::five_stages_are_always_recorded` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `parser::model_parser::tests::bound_parsing_binds_reference_and_collects_candidates` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `parser::model_parser::tests::missing_root_type_records_type_resolution_as_unexecuted` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `loader::tests::loaded_definition_projects_back_to_the_same_wire_shape` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `parser::model_parser::tests::stage_vocabulary_is_stable_and_ordered` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `parser::model_parser::tests::syntax_failure_stops_the_pipeline_and_names_the_reason` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `loader::tests::source_digest_is_deterministic` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `parser::model_parser::tests::unbound_parsing_leaves_binding_type_and_reference_stages_unexecuted` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::reference_resolver::tests::both_supported_kinds_round_trip_through_the_grammar` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::reference_resolver::tests::resolved_target_reports_kind_identity_and_workspace` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::reference_resolver::tests::the_other_three_kinds_are_named_but_unsupported` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::reference_resolver::tests::version_and_workspace_and_cycle_are_answered_separately` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::reference_resolver::tests::missing_and_inaccessible_are_different_answers` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::reference_resolver::tests::every_unpinned_or_latest_form_is_a_syntax_error` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::schema_resolver::tests::empty_resolver_resolves_nothing` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::schema_resolver::tests::overwriting_a_registered_version_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::schema_resolver::tests::resolution_is_exact_and_carries_the_pinned_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::type_resolver::tests::calendar_dates_are_astronomically_correct` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `parser::model_parser::tests::type_problems_are_collected_but_not_turned_into_a_verdict` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::schema_resolver::tests::a_missing_version_is_an_error_not_a_fallback` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `loader::tests::rejects_oversized_source` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::type_resolver::tests::array_element_errors_point_at_the_offending_index` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::type_resolver::tests::unknown_type_is_named_not_guessed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::type_resolver::tests::illegal_enum_value_is_listed_against_declared_candidates` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::type_resolver::tests::type_mismatch_keeps_the_field_path` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `serialization::tests::contract_carries_no_status_field_in_the_wire_document` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::type_resolver::tests::missing_required_field_is_reported_and_optional_is_not` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::type_resolver::tests::anonymous_object_only_gets_a_shape_verdict` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `serialization::tests::contract_round_trips_through_the_loader_shape` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `serialization::tests::canonical_text_is_key_order_independent` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `serialization::tests::instance_digest_matches_the_kernel_canonical_rule` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `text::tests::display_text_rules_are_the_documented_four` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::type_resolver::tests::date_and_datetime_formats_are_checked_by_value_not_by_shape` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `text::tests::key_rules_reject_every_form_that_cannot_be_compared` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `text::tests::long_text_allows_line_breaks_but_not_other_controls` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `resolver::type_resolver::tests::undeclared_extension_backed_type_is_incompatible` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `text::tests::text_failures_stay_inside_the_schema_failure_vocabulary` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::constraint_definition::tests::bad_text_and_unknown_rule_forms_are_caught` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `text::tests::property_keys_are_single_ascii_identifiers_not_dotted_keys` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::constraint_definition::tests::inconsistent_ranges_and_empty_allow_lists_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::constraint_definition::tests::delegated_constraints_are_not_run_by_the_engine` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::extension_definition::tests::keys_and_names_follow_the_two_text_grammars` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::constraint_definition::tests::serde_round_trip_keeps_the_target_discriminant` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::constraint_definition::tests::six_rule_elements_are_present` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::extension_definition::tests::payload_vocabulary_is_three_and_only_two_are_executable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::extension_definition::tests::undeclared_extension_use_is_incompatible_not_ignored` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::field_definition::tests::all_six_declared_elements_are_present` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::field_definition::tests::key_length_cap_is_the_documented_one` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::extension_definition::tests::serde_round_trip_and_unknown_field_rejection` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `serialization::tests::digest_is_stable_and_changes_only_with_content` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::field_definition::tests::identity_round_trips_as_text_and_rejects_nil` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::primitive_type::tests::four_types_cannot_stand_alone_without_declaration` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::field_definition::tests::malformed_inputs_are_refused_with_paths` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::primitive_type::tests::serde_form_is_the_lowercase_contract_string` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::primitive_type::tests::shape_check_separates_the_four_json_discriminants` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::field_definition::tests::renaming_the_label_keeps_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::primitive_type::tests::vocabulary_is_exactly_the_ten_p0_types` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::field_definition::tests::derivation_is_deterministic_and_scoped` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::relationship_definition::tests::cardinality_is_a_range_not_a_string` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::primitive_type::tests::uncovered_arch_types_are_rejected_not_approximated` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::relationship_definition::tests::every_endpoint_and_carrier_must_be_well_formed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::relationship_definition::tests::relationship_kind_vocabulary_is_closed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_definition::tests::array_ref_cannot_lose_its_element_type` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::relationship_definition::tests::well_formed_relationship_round_trips` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_definition::tests::duplicate_enum_values_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_definition::tests::base_and_declaration_must_be_consistent` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_definition::tests::duplicate_property_keys_inside_one_type_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_registry::tests::duplicate_and_shadowing_registration_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_definition::tests::type_key_uses_the_dotted_key_grammar` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_registry::tests::empty_registry_is_explicitly_empty` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_registry::tests::field_references_must_close_over_the_registry` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_registry::tests::ownership_cycles_are_caught_but_plain_association_may_loop` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_registry::tests::registration_is_additive_and_order_independent` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_registry::tests::unregistered_named_type_is_not_fallback_guessed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `types::type_definition::tests::type_ref_serde_rejects_ambiguous_shapes` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::engine::tests::every_layer_is_reported_even_when_nothing_was_declared` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::engine::tests::structural_pass_alone_never_claims_model_valid` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::engine::tests::machine_constraints_are_executed_and_located` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::rule::tests::duplicate_rule_ids_are_not_silently_overwritten` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::engine::tests::fail_fast_stops_the_layer_and_records_what_was_left` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::rule::tests::rule_set_dispatch_is_order_preserving` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::rule::tests::rule_types_map_onto_the_four_layers_only` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::engine::tests::missing_root_type_leaves_the_declared_type_check_unexecuted` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::rule::tests::zero_version_and_bad_id_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::rule::tests::six_elements_are_carried_and_traceable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::tests::not_executed_is_never_reported_as_passed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::engine::tests::type_level_issues_carry_the_field_identity_into_structural` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::tests::status_vocabulary_is_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_issue::tests::codes_come_from_the_kernel_table` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::engine::tests::syntax_layer_rejects_non_object_and_bad_keys` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::engine::tests::reference_layer_answers_the_five_questions` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_issue::tests::describe_is_human_readable_and_located` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_issue::tests::location_can_carry_all_three_coordinates` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_issue::tests::only_error_severity_blocks` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_issue::tests::serde_shape_is_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_result::tests::aggregation_follows_the_documented_four_rules` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_result::tests::backward_clock_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_result::tests::all_four_layers_are_always_present` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_result::tests::duplicate_layer_is_not_appended_twice` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_result::tests::explicit_validation_id_is_honoured_for_replay` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_result::tests::timestamps_are_ordered_and_issues_keep_layer_order` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_result::tests::result_is_bound_to_a_revision_not_a_model` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validator::tests::carrier_key_is_independent_of_member_order` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validator::tests::instance_paths_are_normalized_into_the_crate_vocabulary` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::engine::tests::unexecutable_checks_are_recorded_not_passed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validator::tests::prepare_exposes_carrier_problems_before_validating` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validator::tests::compiling_is_eager_and_reports_engine_failure_not_validation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validator::tests::a_different_carrier_is_not_silently_reused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validation_result::tests::serde_round_trip_keeps_layer_results` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validator::tests::failure_carries_a_schema_side_pointer_when_available` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `units` | `EXEC-b99378a-68707-153426` | `validation::validator::tests::valid_and_invalid_instances_are_separated` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `canonical_serialization` | `EXEC-b99378a-68707-153426` | `an_unserializable_input_is_reported_instead_of_panicking` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `canonical_serialization` | `EXEC-b99378a-68707-153426` | `numeric_forms_keep_their_representation_and_only_the_sign_bit_of_zero_is_normalized` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `canonical_serialization` | `EXEC-b99378a-68707-153426` | `key_order_does_not_change_the_canonical_text_or_digest` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `canonical_serialization` | `EXEC-b99378a-68707-153426` | `the_contract_projects_and_reads_back_without_losing_a_section` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `canonical_serialization` | `EXEC-b99378a-68707-153426` | `the_contract_deliberately_omits_the_lifecycle_status` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `canonical_serialization` | `EXEC-b99378a-68707-153426` | `null_is_kept_as_an_explicit_value_rather_than_dropped` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `canonical_serialization` | `EXEC-b99378a-68707-153426` | `unicode_and_escapes_survive_the_digest_without_normalization_drift` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `canonical_serialization` | `EXEC-b99378a-68707-153426` | `the_canonical_text_is_stable_json_that_reads_back_identically` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `canonical_serialization` | `EXEC-b99378a-68707-153426` | `digesting_a_fifty_thousand_element_document_stays_well_inside_the_budget` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `a_migration_plan_carries_all_five_elements` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `a_type_replacement_breaks_both_directions` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `adding_an_optional_property_is_backward_compatible` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `a_plan_never_crosses_schema_identities_or_repeats_a_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `dropping_an_enum_candidate_is_a_tightening_not_a_neutral_edit` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `identical_definitions_are_compatible_and_produce_no_changes` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `making_an_optional_field_required_breaks_backward_readers_only` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `the_level_vocabulary_is_exactly_the_four_documented_values` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `migration_checks_that_the_revision_matches_the_planned_source` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `an_unjudgeable_change_accumulates_into_unknown` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `definitions_of_different_identity_are_never_judged_compatible` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `migration_produces_a_new_revision_and_leaves_the_source_untouched` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-b99378a-68707-153426` | `migration_refuses_to_run_on_breaking_or_unknown_assessments` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `a_non_object_root_fails_the_basic_structure_stage` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `a_broken_document_halts_at_syntax_and_the_rest_are_marked_not_executed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `parsing_success_is_never_validation_success` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `a_carrier_of_the_wrong_dialect_cannot_be_constructed_let_alone_loaded` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `malformed_sources_are_all_reported_as_definition_problems` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `the_five_parse_stages_are_recorded_in_order_each_with_an_outcome` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `without_a_binding_the_later_stages_are_not_executed_rather_than_passed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `reference_candidates_are_collected_without_being_resolved` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `external_input_cannot_claim_a_published_status` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `loading_keeps_the_digest_and_byte_count_of_the_exact_input` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `loader_and_parser` | `EXEC-b99378a-68707-153426` | `the_loaded_contract_round_trips_to_the_same_wire_shape` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `reference_resolution` | `EXEC-b99378a-68707-153426` | `a_missing_pinned_revision_is_reported_as_version_unavailable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `reference_resolution` | `EXEC-b99378a-68707-153426` | `a_cycle_in_the_reference_chain_is_detected_before_existence` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `reference_resolution` | `EXEC-b99378a-68707-153426` | `cross_workspace_references_need_an_explicit_grant` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `reference_resolution` | `EXEC-b99378a-68707-153426` | `only_model_and_schema_references_are_supported_in_stage_one` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `reference_resolution` | `EXEC-b99378a-68707-153426` | `the_empty_directory_resolves_nothing_yet_reports_no_panic` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `reference_resolution` | `EXEC-b99378a-68707-153426` | `the_five_questions_have_five_distinct_answers` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `reference_resolution` | `EXEC-b99378a-68707-153426` | `missing_target_and_denied_access_are_different_facts` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `reference_resolution` | `EXEC-b99378a-68707-153426` | `a_pinned_reference_resolves_to_a_target_carrying_kind_and_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `reference_resolution` | `EXEC-b99378a-68707-153426` | `unpinned_or_unparsable_references_are_refused_at_parse_time` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-b99378a-68707-153426` | `every_illegal_transition_is_refused_and_leaves_the_state_untouched` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-b99378a-68707-153426` | `name_length_and_shape_are_enforced_at_construction` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-b99378a-68707-153426` | `an_empty_carrier_is_refused_as_a_definition_not_as_a_validation_issue` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-b99378a-68707-153426` | `the_status_vocabulary_is_exactly_the_five_documented_states` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-b99378a-68707-153426` | `a_carrier_declaring_the_wrong_dialect_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-b99378a-68707-153426` | `published_definitions_are_reachable_only_through_the_documented_path` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-b99378a-68707-153426` | `publishing_guards_mutation_and_revise_keeps_the_old_version_resolvable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-b99378a-68707-153426` | `duplicate_keys_across_the_four_sections_are_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-b99378a-68707-153426` | `a_published_definition_still_validates_the_same_instance_after_revise` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-b99378a-68707-153426` | `renaming_and_version_bump_never_change_the_schema_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-b99378a-68707-153426` | `an_empty_resolver_reports_the_same_shape_as_a_missing_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-b99378a-68707-153426` | `latest_is_not_a_version_label_and_never_selects_the_newest` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-b99378a-68707-153426` | `an_unregistered_schema_identity_is_distinct_from_an_unusable_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-b99378a-68707-153426` | `republishing_over_an_existing_coordinate_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-b99378a-68707-153426` | `a_draft_definition_can_be_resolved_but_is_flagged_as_not_publishable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-b99378a-68707-153426` | `a_missing_version_fails_loudly_instead_of_falling_back` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-b99378a-68707-153426` | `the_resolver_never_makes_compatibility_claims` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-b99378a-68707-153426` | `resolution_is_a_pure_function_of_the_pinned_coordinate` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-b99378a-68707-153426` | `display_text_rules_agree_on_every_probe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-b99378a-68707-153426` | `dotted_key_rules_agree_on_every_probe` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-b99378a-68707-153426` | `long_text_rules_agree_except_for_the_documented_trim` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_extensibility` | `EXEC-b99378a-68707-153426` | `the_primitive_type_vocabulary_is_not_extended_by_special_cases` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_extensibility` | `EXEC-b99378a-68707-153426` | `an_extension_type_can_carry_constraints_and_be_registered_as_a_schema` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_extensibility` | `EXEC-b99378a-68707-153426` | `core_code_holds_no_branch_on_business_type_keys` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_extensibility` | `EXEC-b99378a-68707-153426` | `a_domain_type_never_seen_in_the_core_passes_resolution_and_validation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_system_p0` | `EXEC-b99378a-68707-153426` | `shape_matching_respects_the_ten_types_without_judging_content` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_system_p0` | `EXEC-b99378a-68707-153426` | `every_primitive_type_declares_its_own_shape_rule` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_system_p0` | `EXEC-b99378a-68707-153426` | `a_named_type_must_carry_the_declaration_its_base_requires` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_system_p0` | `EXEC-b99378a-68707-153426` | `the_vocabulary_is_exactly_the_ten_p0_types` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_system_p0` | `EXEC-b99378a-68707-153426` | `the_uncovered_type_vocabularies_are_rejected_not_approximated` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_system_p0` | `EXEC-b99378a-68707-153426` | `a_registry_key_never_collides_with_a_primitive_type_name` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_system_p0` | `EXEC-b99378a-68707-153426` | `unresolved_named_references_are_closed_out_at_the_registry` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_system_p0` | `EXEC-b99378a-68707-153426` | `all_ten_types_resolve_a_matching_instance_without_issues` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_system_p0` | `EXEC-b99378a-68707-153426` | `field_identity_survives_a_rename_inside_the_same_schema` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `type_system_p0` | `EXEC-b99378a-68707-153426` | `the_six_recognitions_of_section_7_2_each_produce_a_located_issue` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `a_bad_carrier_degrades_the_structural_layer_instead_of_falsifying_it` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `a_missing_root_type_marks_the_declared_type_check_unexecuted_not_passed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `all_four_layers_are_always_reported_and_each_has_an_explicit_status` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `an_unexecuted_layer_is_never_reported_as_passed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `machine_constraints_are_counted_as_executed_checks_and_located` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `every_issue_carries_the_six_documented_rule_elements` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `fail_fast_stops_the_remaining_rules_and_records_them_as_skipped` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `parsing_and_validation_stay_separate_concerns` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `the_engine_records_which_engine_decided_the_structural_layer` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `structural_failure_wins_over_an_unexecuted_layer` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `pattern_constraints_are_declared_unexecutable_instead_of_passing` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `the_reference_layer_executes_only_when_a_resolver_is_wired_in` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validation_engine_layers` | `EXEC-b99378a-68707-153426` | `the_result_is_bound_to_a_revision_and_keeps_timestamp_order` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-b99378a-68707-153426` | `an_unusable_carrier_degrades_to_not_executed_through_the_prepare_channel` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-b99378a-68707-153426` | `a_second_implementation_can_be_injected_without_touching_the_crate` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-b99378a-68707-153426` | `other_layers_keep_running_when_the_structural_engine_is_swapped` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-b99378a-68707-153426` | `the_engine_type_never_leaks_into_the_domain_vocabulary` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-b99378a-68707-153426` | `the_same_instance_can_pass_one_engine_and_fail_another` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `content::tests::digest_mismatch_is_refused_before_write` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `content::tests::missing_object_is_none_not_error` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `migrations::tests::checksum_is_stable_and_sixty_four_hex_chars` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `migrations::tests::migration_table_is_strictly_increasing_and_starts_at_one` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `pragma::tests::already_matching_pragmas_are_skipped` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `pragma::tests::busy_timeout_is_issued_before_journal_mode` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `pragma::tests::synchronous_off_is_only_available_via_the_test_baseline` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `migrations::tests::init_script_creates_every_specified_table_and_six_unique_indexes` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `migrations::tests::applying_to_fresh_database_reaches_latest_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `store::tests::unparsable_column_values_become_integrity_errors` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `migrations::tests::reapplication_is_idempotent` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `migrations::tests::tampered_script_is_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `content::tests::same_digest_different_bytes_is_integrity_violation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `content::tests::two_char_bucket_and_round_trip` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `store::tests::opening_creates_layout_and_applies_baseline` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `store::tests::test_off_baseline_is_the_only_way_to_get_synchronous_off` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `units` | `EXEC-b99378a-68707-153426` | `store::tests::reopening_an_existing_database_does_not_reapply_migrations` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `conformance` | `EXEC-b99378a-68707-153426` | `sqlite_conforms_revision_immutability` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `conformance` | `EXEC-b99378a-68707-153426` | `sqlite_conforms_row_version_cas` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `conformance` | `EXEC-b99378a-68707-153426` | `sqlite_conforms_create_and_read` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `conformance` | `EXEC-b99378a-68707-153426` | `sqlite_conforms_digest_verified_on_read` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `conformance` | `EXEC-b99378a-68707-153426` | `sqlite_conforms_outbox_per_commit` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `conformance` | `EXEC-b99378a-68707-153426` | `sqlite_conforms_recover_is_noop_when_clean` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `conformance` | `EXEC-b99378a-68707-153426` | `sqlite_conforms_revision_atomicity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `conformance` | `EXEC-b99378a-68707-153426` | `sqlite_store_is_usable_through_the_port_only` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `conformance` | `EXEC-b99378a-68707-153426` | `sqlite_conforms_pagination_contract` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `conformance` | `EXEC-b99378a-68707-153426` | `sqlite_conforms_stale_cas_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-b99378a-68707-153426` | `idempotency_key_lookup_finds_the_prior_record` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-b99378a-68707-153426` | `projection_drift_is_refused_rather_than_trusted` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-b99378a-68707-153426` | `status_transition_is_guarded_in_the_ledger` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-b99378a-68707-153426` | `duplicate_registration_is_idempotent_only_when_identical` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-b99378a-68707-153426` | `registration_survives_reopen` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-b99378a-68707-153426` | `execution_record_round_trips_and_stays_queryable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-b99378a-68707-153426` | `listing_orders_and_pages` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-b99378a-68707-153426` | `evidence_links_execution_and_subject` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-b99378a-68707-153426` | `terminal_execution_cannot_be_rewritten` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-b99378a-68707-153426` | `execution_records_are_queryable_by_key_correlation_and_capability` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-b99378a-68707-153426` | `migration_ledger_is_idempotent_and_separated_from_business_versions` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-b99378a-68707-153426` | `execution_records_lock_after_terminal` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-b99378a-68707-153426` | `evidence_registry_verifies_digest_and_links_subject` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-b99378a-68707-153426` | `reopen_reads_back_committed_facts` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-b99378a-68707-153426` | `backup_snapshot_is_self_consistent_and_refuses_overwrite` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-b99378a-68707-153426` | `recover_classifies_the_three_crash_windows` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `pragma_baseline_is_applied_and_reported` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `schema_repository_guards_published_versions` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `revision_creation_leaves_no_half_done_asset` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `stale_writer_loses_under_contention` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `crud_round_trip_and_filtered_query` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `failed_transaction_rolls_back_completely` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `baseline_freezes_member_revisions` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `committed_revision_cannot_be_rewritten` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `tampered_content_is_detected_not_silently_accepted` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `trace_edges_are_idempotent_and_order_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `version_publish_rules_hold` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-b99378a-68707-153426` | `validation_results_are_revision_bound_and_immutable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `application::services::tests::use_case_without_an_execution_anchor_is_refused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `application::services::tests::create_project_writes_asset_and_validation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `application::services::tests::blank_title_is_rejected_by_semantic_layer` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::identity::tests::business_identity_is_not_asset_identity` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::identity::tests::malformed_input_is_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::identity::tests::text_round_trip_is_stable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::project::tests::absent_description_is_omitted_not_nulled` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::project::tests::archive_keeps_identity_and_creation` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::project::tests::payload_round_trip_is_lossless` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::rules::tests::all_rules_register_and_split_by_layer` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::rules::tests::every_rule_carries_a_positive_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::rules::tests::update_context_adds_identity_rule` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::task::tests::payload_round_trip_is_lossless` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::task::tests::unpinned_reference_is_rejected` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `domain::task::tests::vocabulary_is_case_sensitive` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::not_found_and_validation_do_not_collapse` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `error::tests::revision_conflict_keeps_conflict_category_across_the_boundary` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `application::services::tests::create_task_derives_reference_from_repository` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `schemas::tests::both_contracts_build_a_closed_type_registry` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `schemas::tests::both_contracts_load_through_the_production_loader` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `application::services::tests::generic_channel_carries_out_of_vocabulary_status` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `schemas::tests::contract_carries_all_six_kinds_of_schema_information` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `capabilities::tests::discover_reports_unregistered_type_instead_of_empty_page` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `application::services::tests::stale_expected_revision_yields_conflict_without_new_revision` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `schemas::tests::source_digest_is_reproducible` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `application::services::tests::archived_project_rejects_new_task` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `capabilities::tests::ten_capabilities_are_registered_active_with_contracts` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `units` | `EXEC-b99378a-68707-153426` | `capabilities::tests::project_create_through_executor_produces_execution_and_evidence` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `domain_rules_beyond_schema` | `EXEC-b99378a-68707-153426` | `layer_of_rule_is_never_structural` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `domain_rules_beyond_schema` | `EXEC-b99378a-68707-153426` | `both_contract_carriers_are_loaded_and_addressable` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `domain_rules_beyond_schema` | `EXEC-b99378a-68707-153426` | `every_rule_declares_error_severity_and_a_version` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `domain_rules_beyond_schema` | `EXEC-b99378a-68707-153426` | `carrier_rejects_malformed_shape_so_the_layers_are_not_toothless` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `domain_rules_beyond_schema` | `EXEC-b99378a-68707-153426` | `archived_project_passes_the_carrier_but_fails_the_semantic_rule` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `domain_rules_beyond_schema` | `EXEC-b99378a-68707-153426` | `split_project_binding_passes_the_carrier_but_fails_the_semantic_rule` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `domain_rules_beyond_schema` | `EXEC-b99378a-68707-153426` | `blank_title_passes_min_length_but_fails_the_semantic_rule` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `domain_rules_beyond_schema` | `EXEC-b99378a-68707-153426` | `ownership_rule_does_not_redundantly_flag_what_carrier_already_covers` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `domain_rules_beyond_schema` | `EXEC-b99378a-68707-153426` | `identity_drift_passes_the_carrier_but_fails_the_semantic_rule` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `domain_rules_beyond_schema` | `EXEC-b99378a-68707-153426` | `unknown_project_is_invisible_to_the_carrier_but_fails_the_reference_layer` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_02b_missing_project_is_not_found_rather_than_empty_view` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_05_unknown_project_reference_fails_without_persisting_task` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_01_create_project_succeeds` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_02_get_project_returns_the_same_model` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_04_invalid_task_fails_validation_and_stays_draft` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_03_create_valid_task_succeeds_with_four_layers_passed` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_03b_one_project_hosts_many_tasks` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `full_chain_persists_execution_records_and_five_evidence_types` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_09_repeated_idempotency_key_reuses_without_second_side_effect` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_06_task_update_creates_a_new_revision` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_10_unauthorized_execution_is_rejected_before_handler` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_09b_same_key_with_different_input_is_not_silently_reused` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_07_stale_expected_revision_yields_conflict` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `taskflow` | `golden_project` | `EXEC-b99378a-68707-153426` | `gp_08_model_validation_returns_structured_result_bound_to_revision` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `doc` | `EXEC-b99378a-68707-153426` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 24) - compile fail` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-kernel` | `doc` | `EXEC-b99378a-68707-153426` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 11) - compile fail` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `doc` | `EXEC-b99378a-68707-153426` | `crates/modlattice-model/src/revision/model_revision.rs - revision::model_revision::ModelRevision (line 40) - compile fail` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `doc` | `EXEC-b99378a-68707-153426` | `crates/modlattice-model/src/baseline/model_baseline.rs - baseline::model_baseline::ModelBaseline (line 30) - compile fail` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `doc` | `EXEC-b99378a-68707-153426` | `crates/modlattice-model/src/reference/model_reference.rs - reference::model_reference::ModelReference (line 66) - compile fail` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `doc` | `EXEC-b99378a-68707-153426` | `crates/modlattice-model/src/identity/model_id.rs - identity::model_id::ModelIdentity (line 36) - compile fail` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-model` | `doc` | `EXEC-b99378a-68707-153426` | `crates/modlattice-model/src/identity/model_id.rs - identity::model_id::ModelIdentity (line 46) - compile fail` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `doc` | `EXEC-b99378a-68707-153426` | `crates/modlattice-schema/src/definition/schema_identity.rs - definition::schema_identity (line 17) - compile fail` | OK | 2026-12-19T15:34:26Z | — |
| `b99378a` | `modlattice-schema` | `doc` | `EXEC-b99378a-68707-153426` | `crates/modlattice-schema/src/definition/schema_identity.rs - definition::schema_identity (line 25) - compile fail` | OK | 2026-12-19T15:34:26Z | — |

<!-- 以下为手工追加的出口对账；`evidence.py` 只生成上方逐条用例表，重跑会覆盖本块，须先备份 _raw/f7-acceptance.md。 -->
## F7 出口对账（MLT-IMPL-08 §14 十二条 + §11.3 GP-01~GP-10 + 分阶段计划 F7 交付项 + MLT-IMPL-01 §7.7 首期范围 + MLT-IMPL-01 §11 阶段完成标准）

判定口径：只有「测试名 + 通过状态」「可复跑命令输出」或「真实进程的标准输出」才算证据；文档写了但无证据的一律记为缺口。

证据规模（F7 净增 53 例，755→**808 passed / 0 failed / 62 个套件**：`taskflow` 52 + `modlattice-model` 保留键回归护栏 1）：
`taskflow` = **28 内联单测**（domain identity/project/task/rules、application services/assets/schemas、capabilities、error 六模块）
+ `tests/golden_project.rs` **14 例**（§11.3 GP-01~GP-10 逐条 + 三条边界补强 + 一条主链完整性）
+ `tests/domain_rules_beyond_schema.rs` **10 例**（「领域规则不能仅靠 JSON Schema 表达」差分证据，含反空转对照）；
真实执行证据 = `cargo run -p taskflow --bin taskflow-golden-project /tmp/f7-run-docs` **退出码 0**，
`_raw/f7-golden-run.log`（126 行）含 Execution Record 表 13 条、Evidence 五类 28 条、§11.3 场景对照 14 条全 PASS；
`bash scripts/check.sh` 六项全绿（`_raw/f7-check.log`，1222 行），`cargo doc --workspace --no-deps` 零告警。

### MLT-IMPL-08 §14 验收十二条（= M1 出口）

| # | 验收项 | 证据 | 状态 |
|---|---|---|---|
| 1 | Cargo Workspace 能够正常构建 | `_raw/f7-check.log` 第 4 项 `cargo check --workspace` 与第 1 项 `cargo fmt --all -- --check` 全部通过，末行「门禁通过：fmt / clippy / test / check / doc / deps 六项全绿」；`taskflow` 作为 workspace 成员参与构建（`scripts/deps-check.py` 打印 9 个成员） | 通过 |
| 2 | Domain Core 不依赖协议和存储适配器 | `scripts/deps-check.py` 声明边：`modlattice-kernel` 外部依赖仅 `serde/serde_json/sha2/thiserror/time/unicode-normalization/uuid`，`modlattice-model`、`modlattice-capability` 无 DB/协议依赖；`modlattice-runtime/tests/architecture.rs` 12 例（含 F7 新增的「taskflow 业务类型不得被任何核心 crate 反向依赖」由 `deps-check.py` 的 `reverse` 断言守死，IMPL-08 §12 末段） | 通过 |
| 3 | Model Identity 具备稳定语义 | F3 已证（`F3-evidence.md`）；F7 侧在真实链路上复核：`golden_project.rs::gp_01_create_project_succeeds`、`gp_02_get_project_returns_the_same_model`（改名/改内容后 `model_id` 不变）、`gp_06_task_update_creates_a_new_revision`（新修订不改资产身份）+ 内联 `domain::identity::tests::business_identity_is_not_asset_identity`（业务 TaskId ≠ 资产 ModelId，§5 禁令）、`text_round_trip_is_stable`、`malformed_input_is_rejected` → ok | 通过 |
| 4 | Schema Runtime 能够执行基础结构、语义和引用验证 | `golden_project.rs::gp_03_create_valid_task_succeeds_with_four_layers_passed`（Syntax/Structural/Semantic/Reference 四层逐层 `executed_checks > 0`）、`gp_05_unknown_project_reference_fails_without_persisting_task`（Reference 层）、`gp_04_invalid_task_fails_validation_and_stays_draft`（Semantic 层）；差分套件 `unknown_project_is_invisible_to_the_carrier_but_fails_the_reference_layer`、`blank_title_passes_min_length_but_fails_the_semantic_rule`、`carrier_rejects_malformed_shape_so_the_layers_are_not_toothless`（反空转对照：形态违规必须被结构层抓到）→ ok | 通过 |
| 5 | Repository 能够通过真实 SQLite 完成模型持久化 | `golden_project.rs::full_chain_persists_execution_records_and_five_evidence_types`（`repo.db` 真实文件 + 从 `executions`/`execution_evidence`/`validation_results` 回读）；`main.rs` 场景跑完后 `ExecutionRepository::get` 逐条回读 13 条并断言状态一致（`_raw/f7-golden-run.log` 的 `[ER] PASS`）；内联 `both_contract_carriers_are_loaded_and_addressable` 从 `schemas` 表解析回两份契约 | 通过 |
| 6 | Revision 机制通过并发冲突测试 | `golden_project.rs::gp_07_stale_expected_revision_yields_conflict`（过期 `expected_revision` → `Conflict` + 不产生新修订）+ 内联 `application::services::tests::stale_expected_revision_yields_conflict_without_new_revision`；多线程并发 100% 冲突识别率属 F5 证据（`F5-evidence.md` 第 6 项），F7 复用同一 CAS 通道未另起实现 | 通过 |
| 7 | Capability Registry 能够注册和发现正式能力 | 内联 `capabilities::tests::ten_capabilities_are_registered_active_with_contracts`（十项逐条核对 ID / 风险等级 / 契约非空 / 状态 ACTIVE，取值照 §7 表格）+ `discover_reports_unregistered_type_instead_of_empty_page`；`golden_project.rs::gp_02...` 场景经 `model.discover` 检索到刚创建的资产（`main.rs` 的 `DISC PASS`） | 通过 |
| 8 | Capability Executor 能够统一执行真实业务用例 | `main.rs` 的 13 次调度**全部**经 `TaskFlowRuntime::execute` → `ExecutionCoordinator`（应用服务是唯一能力入口，ADR-005），日志打印每次的 `capability / status / actor / result / reused`；内联 `capabilities::tests::project_create_through_executor_produces_execution_and_evidence`；`gp_10_unauthorized_execution_is_rejected_before_handler` 证明授权维度在执行器流水线内拦截 | 通过 |
| 9 | Execution Record 能够持久化 | `_raw/f7-golden-run.log`「Execution Record 回读 13 条」+ `golden_project.rs::full_chain_persists_execution_records_and_five_evidence_types`；场景对照 `ER PASS`（每条记录 `execution_id/capability_id/status/input_digest` 与调度结论逐字段一致） | 通过 |
| 10 | Evidence 能够关联实际验证结果 | `main.rs` 打印「五类证据覆盖 5/5，缺失：无」，每条 Evidence 带 `subject=<model_id> revision=<revision_id> digest=<content_digest> artifact=validation://…`；`SCHEMA_VALIDATION` 证据的 `artifact_reference` 指向 `validation://<validation_id>`，即结论本身；`gp_10` 反证「未进 Handler 的执行没有任何证据写入」——证明证据不是补记出来的 | 通过 |
| 11 | TaskFlow Golden Project 的规定测试全部执行并生成报告 | §11.3 GP-01~GP-10 十条逐条有断言（下表）且 14 例全 ok；报告 = `docs/implementation/GOLDEN-PROJECT-REPORT.md`（含已执行场景、未覆盖的 BASE-04 完整案例项、延期项、未通过项、待 PoC 项，兑现 §11.4 末段「阶段报告须列出…」） | 通过 |
| 12 | 未通过的测试、未实现的功能和待 PoC 项目均有明确记录 | 本轮**无未通过测试**（808/0）；未实现功能与延期项集中记录在 `GOLDEN-PROJECT-REPORT.md` §4~§6 与本文件末段，并同步 `docs/adr/RISK-LEDGER.md` R-16；`poc/` 下 poc01~poc06 六组 spike 的工程结论作为 §15「技术 PoC 记录」的既有载体，报告 §6 逐组回指 | 通过 |

### MLT-IMPL-08 §11.3 Golden Project 场景（GP-01~GP-10 逐条）

| 编号 | 场景 | 用例（`examples/taskflow/tests/golden_project.rs`） | 状态 |
|---|---|---|---|
| GP-01 | 创建 Project | `gp_01_create_project_succeeds`：成功 + 确定 `model_id` + 验证结论 PASSED + 业务 `project_id` 回填 | ok |
| GP-02 | 查询 Project | `gp_02_get_project_returns_the_same_model`（同一资产身份、同一业务名）+ `gp_02b_missing_project_is_not_found_rather_than_empty_view`（NotFound 不得塌缩成空视图） | ok |
| GP-03 | 创建有效 Task | `gp_03_create_valid_task_succeeds_with_four_layers_passed` | ok |
| GP-03+ | 一个 Project 承载多个 Task（BASE-04 REQ-018） | `gp_03b_one_project_hosts_many_tasks`：两条 `task_id`/`model_id` 互不相同、`project_ref` 同指一个项目修订、两次验证均 PASSED、库内 task=2 且 project=1 | ok |
| GP-04 | 创建无效 Task → 验证失败 | `gp_04_invalid_task_fails_validation_and_stays_draft`：结论 FAILED 且**不留可用修订** | ok |
| GP-05 | 引用不存在 Project → 引用验证失败 | `gp_05_unknown_project_reference_fails_without_persisting_task` | ok |
| GP-06 | 更新 Task → 新 Revision | `gp_06_task_update_creates_a_new_revision` | ok |
| GP-07 | 过期 Revision 更新 → 并发冲突 | `gp_07_stale_expected_revision_yields_conflict` | ok |
| GP-08 | 验证模型 → 结构化结果 | `gp_08_model_validation_returns_structured_result_bound_to_revision`：`validation_id / status / issues / layers` 俱全**且绑定确定修订**（计划 F7 明令） | ok |
| GP-09 | 重复幂等请求 → 不重复副作用 | `gp_09_repeated_idempotency_key_reuses_without_second_side_effect` + `gp_09b_same_key_with_different_input_is_not_silently_reused` | ok |
| GP-10 | 未授权执行 → 拒绝 | `gp_10_unauthorized_execution_is_rejected_before_handler`：REJECTED + 错误落在授权维 + Handler 0 调用（证据表无写入） | ok |
| 主链 | §8.1 六段全链留痕 | `full_chain_persists_execution_records_and_five_evidence_types` | ok |

### 分阶段计划 F7 交付项对账

| 计划条目（原文） | 落点 | 状态 |
|---|---|---|
| 领域对象仅 Project + Task；`taskflow.project`/`taskflow.task` 属 Domain Model；Task ID 与 Model ID 不混淆 | `src/domain/{project,task,identity}.rs`；内联 `business_identity_is_not_asset_identity` | 完成 |
| 七条领域规则落 Semantic/Reference 层（Rule ID + Severity + Version） | `src/domain/rules.rs` 七个 `RULE_*` 常量 + `rule_inventory()` 七行（条款号 §3.3-1~6 与 §4.2 双轨）；内联 `all_rules_register_and_split_by_layer`、`every_rule_carries_a_positive_version`；差分套件 `layer_of_rule_is_never_structural`、`every_rule_declares_error_severity_and_a_version` | 完成 |
| 「验证领域规则不能仅靠 JSON Schema 表达」这一目标本身 | `tests/domain_rules_beyond_schema.rs` 10 例：差分侧（同一载荷只喂载体 → 零问题；喂四层引擎 → 目标层 FAILED 且 issue 带 `RuleIdentity{rule_id,version}`）+ 反空转侧（形态违规必须被结构层抓到） | 完成 |
| 七个 Application Service 用例（§6） | `src/application/services.rs`：`create_project/get_project/create_task/get_task/update_task/validate_model/create_model_revision`；Handler 只做契约转换（`capabilities/mod.rs` 模块头 + `dispatch` 三段结构） | 完成 |
| 十项能力注册（§7，含 R0/R1 取值） | `capabilities::catalogue()` 十条；内联 `ten_capabilities_are_registered_active_with_contracts` 逐条核对 | 完成 |
| 主链 Definition→Resolution→Validation→Persistence→Execution→Evidence | `main.rs` 13 次调度贯通六段，`full_chain_*` 用例断言留痕 | 完成 |
| 更新 Task 必须带 `expected_revision`，过期即并发冲突 | `update_task` 强制该参数；`gp_07` + 内联 `stale_expected_revision_...` | 完成 |
| 五类 Evidence 必录且八字段齐 | `main.rs`「五类证据覆盖 5/5」；每条打印 `evidence_type/subject_id/subject_revision_id/content_digest/artifact_reference`；`created_at` 由 `EvidenceRepository::register` 落库 | 完成 |
| `main.rs` 可执行入口跑完整场景序列并把三类摘要打到 stdout（非仅测试断言） | `_raw/f7-golden-run.log`：`[Execution Record]` 表 + `[Evidence]` 分组 + `[对照]` 14 条 + `[小结]`，退出码 0 | 完成 |
| 交付报告 `docs/implementation/GOLDEN-PROJECT-REPORT.md` | 已生成，含 §11.4 三张表要求的「已执行场景 / 未覆盖完整案例项 / 延期项」+ 未通过项 + 待 PoC 项 + 12 项取舍 | 完成 |
| TaskFlow 业务类型不得进核心 crate（IMPL-08 §505） | 反向禁令进门禁：`scripts/deps-check.py` 断言任何核心 crate 的声明边里都不出现 `taskflow`，且 taskflow 第三方白名单仅 `serde/serde_json/thiserror` | 完成 |
| GP 必须参与门禁 | `deps-check.py` 断言 `taskflow` 在 workspace members 内，否则门禁失败（防止测试与门禁脱钩） | 完成 |

### MLT-IMPL-01 §7.7「首期范围」十条对账（不粉饰：三条未被 Golden Project 场景触达）

| # | 条目 | 证据 | 状态 |
|---|---|---|---|
| 1 | 导入 TaskFlow 最小需求 | `schemas/{project,task}.schema.json` + `Assets::open` 生产加载器读入（内联 `both_contracts_load_through_the_production_loader`、`source_digest_is_reproducible`）；**需求文档本身的导入**属阶段 2（IMPL-08 §16 L567 把 Requirement Model 列为后续扩展） | 部分（模型定义导入已做，Requirement 导入未做） |
| 2 | 创建 Requirement Model | 未做。分阶段计划 F7 明令「领域对象仅 Project + Task」；`ModelLayer::Requirement` 与 `model.create` 的任意已登记类型通道已具备（内联 `generic_channel_carries_out_of_vocabulary_status` 证明通道不绑业务词表），但示例未注册 `taskflow.requirement` 类型 | **移交阶段 2**（M1 评审 2026-12-19 裁决，见 IMPL-01 §14 CH-001 与计划 §5 P2-8；原记为缺口，见 RISK-LEDGER R-16） |
| 3 | 创建 Domain Model | `gp_01`/`gp_03` 创建的 `taskflow.project`/`taskflow.task` 即 Domain Model | 通过 |
| 4 | 加载 Schema | 内联 `both_contracts_build_a_closed_type_registry`、`contract_carries_all_six_kinds_of_schema_information`；差分套件 `both_contract_carriers_are_loaded_and_addressable` | 通过 |
| 5 | 验证 Model | `gp_08`、`gp_03`（四层 PASSED）、`gp_04`（FAILED） | 通过 |
| 6 | 保存模型 | `full_chain_*` + `main.rs` 从 `models`/`model_revisions` 回读 | 通过 |
| 7 | 创建 Revision | `gp_06`（业务通道）+ `gp_06+`（通用 `model.revision.create` 通道，`main.rs` 场景 6） | 通过 |
| 8 | 创建 Baseline | **示例场景未触达**。能力层由 F3（`ModelBaseline` + `BaselineMember` 不可静默改集）与 F5（`sqlite_repository.rs::baseline_freezes_member_revisions`）在模型/仓库层证明可用；分阶段计划 F7 未把 Baseline 列为 Golden Project 场景，IMPL-08 §6/§7/§11.3 亦无对应条目 | **移交阶段 2**（同上 CH-001 / P2-8；Baseline **机制**本身仍属阶段 1 已交付，见 §11 第 6 项）|
| 9 | 通过 Capability Executor 调用上述能力 | 除第 2、8 两项（已移交阶段 2）外，**阶段 1 交付的十项能力全部经执行器调度**（`main.rs` 13 次，无一处直调 Handler）| 通过（阶段 1 范围内；整体十条的闭环待阶段 2 P2-8 补齐后重判）|
| 10 | 输出完整执行记录 | `[Execution Record]` 表 13 条逐条回读 + `ER PASS` | 通过 |

处置说明：第 2、8 项是 **IMPL-01 §7.7 与 IMPL-08 §6/§7/§11.3/§16 之间的口径差**，不是实现遗漏后未记录。分阶段计划 F7 段以 IMPL-08 为出口依据（「出口 = M1：IMPL-08 §14 十二条」），因此本轮按 IMPL-08 范围交付并把该差口径写入 RISK-LEDGER R-16 与报告 §5。

**M1 评审裁决结果（2026-12-19）：正式移交阶段 2**。所选处置不是“把两条归为已完成”，而是通走 BASE-06 §14 变更治理把阶段划分写回规范：MLT-IMPL-01 §7.7 第 2、8 两条已标注为阶段 2 承接，并新增 §14 变更记录 **CH-001**（类型 Compatible，本文版本 1.0→1.1）；IMPL-08 文本未改（仅回指其 §16 L567 既有口径）；承接项已列入《Modlattice 分阶段实现计划》§5 **P2-8**。**不得误读为已覆盖**：`taskflow.requirement` 仍未注册、示例内仍无 Baseline 场景、仍无对应 GP 断言，本表第 2、8 项的状态由「缺口」改为「移交阶段 2」只是**责任阶段变更**而非完成度变更；P2-8 完成前不得宣布 §7.7 十条全部达成（R-16 因此仍不得关闭）。

### MLT-IMPL-01 §11「阶段完成标准」十条对账（= 阶段 1 出口 = M1，跨 F1~F7 汇总）

分阶段计划的交付目标行写的是「出口 = `MLT-IMPL-01` §11 十条 + `MLT-IMPL-08` §14 十二条」，故本节不只对 F7 自身负责的部分，而是把整个阶段 1 的十条逐条回到当前 HEAD 的可查事实（数据一律取本文件上方的 `cargo test --workspace` 逐 crate 汇总，不沿用各子阶段当时的旧数字）。

| # | 完成标准 | 证据（当前 HEAD `b99378a` 可复跑） | 状态 |
|---|---|---|---|
| 1 | Rust Workspace 能够稳定构建 | `bash scripts/check.sh` 六步全绿（`_raw/f7-check.log` 1222 行，末行「门禁通过」）；9 个成员（8 crate + `examples/taskflow`）参与同一 `cargo test --workspace` = 808 例；`rust-toolchain.toml` 锁 stable 1.99.1 且本次日志头部记录了实际 `cargo 1.99.1` / `rustc 1.99.1` / `aarch64-apple-darwin` | 通过 |
| 2 | 领域内核可以独立测试 | `modlattice-kernel` **103 例**全 ok（F2 建立：42 内联 + 59 集成 + 2 compile_fail 文档测试）；独立性能由 `scripts/deps-check.py` 第 6 步强制：kernel 外部依赖仅 `serde`/`serde_json`/`sha2`/`thiserror`/`time`/`unicode-normalization`/`uuid`，无 DB/协议/async | 通过 |
| 3 | Model Identity 和核心模型对象已经实现 | `modlattice-model` **161 例**全 ok（F3 的 identity/entity/content/revision/version/baseline/lifecycle 七模块 + F7 新增保留键回归护栏）；F7 在真实链路上复核身份稳定性（`gp_02_get_project_returns_the_same_model`、`gp_06_task_update_creates_a_new_revision`） | 通过 |
| 4 | Schema Runtime 可以完成基础模型校验 | `modlattice-schema` **250 例**全 ok（F4）；F7 侧四层真实执行有证据：`gp_03_..._four_layers_passed` 断言 Syntax/Structural/Semantic/Reference 四层顺序稳定且逐层 `PASSED`，`domain_rules_beyond_schema.rs` 10 例出差分结论 | 通过 |
| 5 | SQLite Repository 可以管理模型资产 | `modlattice-storage-sqlite` **55 例** + `modlattice-repository` **37 例**全 ok（F5 十二项禁 Mock + F6 第 11 端口）；F7 的 `full_chain_persists_execution_records_and_five_evidence_types` 与 `main.rs` 均开**真实文件库** `repo.db` + `content/` 并回读 | 通过 |
| 6 | Revision、Version 和 Baseline 机制可以实际运行 | Revision：F5 `sqlite_repository.rs` 的原子性/不可变/CAS 用例 + F7 `gp_06_task_update_creates_a_new_revision`、`gp_07_stale_expected_revision_yields_conflict`、通用 `model.revision.create` 通道；Version：`sqlite_repository.rs::version_publish_rules_hold`；Baseline：`sqlite_repository.rs::baseline_freezes_member_revisions` + `baseline_membership::baseline_membership_does_not_reach_into_the_models`（均在本文件逐条表中 `OK`）。**口径区分**：本条只要求三机制「可实际运行」，已在仓库/领域层以真实执行取得证据，故判通过；而 §7.7 第 8 项要求的是把 Baseline 写进 TaskFlow 示例场景，那一项已经 M1 评审裁决**移交阶段 2**（CH-001 / P2-8），两者不得互相顶替 | 通过 |
| 7 | Capability Executor 可以统一执行正式能力 | `modlattice-capability` **117 例** + `modlattice-runtime` **31 例** + `modlattice-application` **2 例**全 ok；F7 的 13 次调度**全部**经 `TaskFlowRuntime::execute` → `ExecutionCoordinator`（无一处直调 Handler），`gp_10_unauthorized_execution_is_rejected_before_handler` 证明授权失败不进 Handler，F6 `bypassing_the_executor_leaves_no_audit_trace` 证明绕行者不留痕 | 通过 |
| 8 | TaskFlow 最小模型闭环可以实际运行 | `cargo run -p taskflow --bin taskflow-golden-project /tmp/f7-run-docs` **退出码 0**（`_raw/f7-golden-run.log` 126 行：13 次调度 / 13 条 Execution Record 回读 / 28 条 Evidence / 五类证据 5/5 / 14 条对照全 PASS）；这是真实进程 stdout，非测试断言 | 通过 |
| 9 | 关键测试具有可复核证据 | `docs/implementation/F1~F7-evidence.md` 七份已入库，字段严格对齐 IMPL-01 §8.3（`commit_id / crate / test_suite / execution_id / test_status / timestamp / 失败详情`），F7 份含 **808 条用例逐条列表**；复跑命令 = 报告 §9。**必须声明的限制**：`docs/implementation/_raw/` 受 `modlattice/.gitignore` 排除，故原始 `check.sh` 日志与真实运行 stdout 只在本机保留（未入库），随库分发的是解析后的逐条用例表 + 手工对账块；换机复核需重跑命令而非阅读本目录 | 通过（附 _raw 不入库的显式声明） |
| 10 | 实际实现与冻结规范不存在未处理的重大冲突 | 已晋升的 ADR 仅 001~005/010/014 + 本轮 016/017/018（各自 ACCEPTED 范围见 `RISK-LEDGER.md` 状态说明）；M0 §4.2 的 ADR-006/007/008/009/011/012/013/015 **未被当作既成事实**：仓内无 Prototype Registry、无 MCP/REST/CLI 适配器实现、无生成引擎、无多租户与分布式调度代码（核实口径：`Prototype` 只作为 `CapabilityCategory` 的分类词表项存在（IMPL-07 §5），MCP/REST 只出现在“后续阶段才接”的注释里，`axum`/`rmcp` 仅作为**被禁名单**出现在 `architecture.rs` 的黑名单断言，且十份 Cargo.toml（根为 virtual workspace，无 `[dependencies]` 段）无任一协议/运行时依赖声明）；与冻结规范的差异均**已登记且已处置**而非未处理：R-4 类型系统 interim、R-1 执行态第四套不引入、R-3 能力映射不扩写、R-12~R-15 四项纪律型风险、R-16 本期新增已于 **M1 评审 2026-12-19 裁决处置**（选「正式移交阶段 2」，回写件为 IMPL-01 §14 CH-001，本文 1.0→1.1）。**诚实结论**：曾唯一依赖「完成标准」与「首期范围」语义区分的那一项已不再悬空 —— §11 本条要求的是「不存在**未处理**的重大冲突」，而 R-16 已经变更治理**处理完毕**（冲突不再靠实现方自行解释，已有基线级裁决记录与阶段 2 承接项），因此本条记为**通过**：冲突已处理 ≠ 口径差已消失，R-16 本身仍开放至 P2-8 完成。| 通过 |

本节与上方 §14 十二条的关系：§14 是 F7 子阶段（= TaskFlow Golden Project）的出口，§11 是整个阶段 1 的出口；两者均附证据后才可宣布 M1 达成。

### 取舍与裁决（12 项，全部对应真实代码位置）

1. **`schemas/*.schema.json` 是 SchemaContract 契约文档，不是裸 JSON Schema 文件**：外层承载 `typeDefinitions/relationshipDefinitions/constraintDefinitions/extensionDefinitions/modelType/lifecycle`，结构载体在 `jsonSchema` 字段（IMPL-05 §2.4「JSON Schema ≠ Modlattice Schema」）。
2. **Rule ID 形态**：`RuleIdentity` 只接受点分小写键，`TF-R-001` 会被直接拒绝 → 规则键取 `taskflow.task.*`，§3.3 条款号写在 description 首段并由 `rule_inventory()` 提供双轨对账表；`domain/task.rs` 的注释已归一到该口径（不再出现 `TF-R-00N`）。
3. **task 契约内声明一个 fields 为空的 `taskflow.project` 类型**：`assert_references_closed` 要求 Reference 目标类型必须在同一定义内闭合，否则示例无法通过 F4 的注册表校验；登记为 F4 契约装配的待评审收紧点。
4. **`ReferenceResolver` 端口无法表达「解析器自身故障」**：五问里没有这一问，SQLite 查询失败时返回 `VersionMismatch`（唯一不与「目标不存在」混淆且此刻为真的陈述）+ 原文留存 `take_dependency_error`；**绝不返回 `Missing`**。缺口已写入报告 §5。
5. **跨 Workspace 那一问不参与判定**：F5 的 `models` 表无 `workspace_id` 列（归属记在 `executions`），`resolve` 返回 `workspace_id: None` 并在模块头显式声明，不假装已隔离。
6. **先落库再验证**：`validation_results` 对 `models/revisions` 有 FK，验证结论必须钉在真实修订上（§10「Evidence 关联实际验证结果」的前提）；因此 GP-04 的无效载荷留为 DRAFT 资产而非静默丢弃。
7. **§3.3-3 越界状态只能经通用 `model.create` 的 raw payload 通道端到端触达**：`taskflow.task.create` 的输入契约在边界就把越界值挡掉，故语义层规则是否真的生效改由 `generic_channel_carries_out_of_vocabulary_status` 举证（内联）+ 差分套件的 `carrier_rejects_malformed_shape_...` 对照。
8. **`ModelContent::RESERVED_KEYS` 由 10 项收敛为 9 项**：保留键集合此前把业务词表里的 `status` 当资产键，导致「模型状态」与「验证状态」两个词表在内容层互相污染；F7 落地时暴露该冲突并移除，**F3-evidence.md 的相应表述已同步为 9 项**。
9. **不可判定的约束不登记进 `constraintDefinitions`**：登记一条永远为真的约束等于伪造覆盖，宁可留空并在契约注释里写明未表达项。
10. **幂等键冲突复用 `REVISION_CONFLICT` 稳定码**：`CapabilityError::conflict()` 只开放 VERSION/REVISION 两个码，自造第三码会破坏 F6 已冻结的错误词表；语义偏差登记在报告 §5，待阶段 2 与 MLT-14-01 词表一并评审。
11. **§3.3-5 的「已归档 Project」事实在差分夹具里只能合成**：阶段 1 的能力面无 `taskflow.project.update`，无法经真实入口把项目置为 ARCHIVED；因此该条只验证「规则层能抓、结构载体抓不到」，不主张端到端归档链路（报告 §5 记为待补能力）。
12. **clippy 结论只在真跑时成立**：增量缓存曾让 7 项 taskflow 违例（`too_many_arguments` ×2、`collapsible_if` ×2、`redundant_closure`、`expect_used`、`print_literal`）静默通过。已逐条处置：契约必要参数多者用 `#[allow]` + 写明哪些坐标不可折叠，不变量断言保留 `expect` + 理由（不换成另一种 panic 形式绕开 lint），其余真改。修后 `cargo clippy -p taskflow --all-targets --all-features -- -D warnings` 与 workspace 全链零告警。

### 未覆盖 / 延期 / 待 PoC（摘自已执行证据，非预测）

1. **BASE-04 完整案例项未覆盖**（§11.4 表格口径）：任务删除、列表筛选、需求理解、原型绑定、工程生成、Web 应用验收。
2. **§11.1 单元测试清单里的「Schema Type Resolver」**：由 F4 套件承载，示例侧只做契约闭合断言，未重复覆盖。
3. **多进程真实并发、掉电/`fsync` 失败**：延续 F5 缺口 1，示例只覆盖同进程。
4. **Baseline 与 Requirement 的端到端场景**：见 §7.7 对账第 2、8 项，已经 M1 评审 2026-12-19 裁决**正式移交阶段 2**（IMPL-01 §14 CH-001 + 计划 §5 P2-8）。
5. **文档测试为 0**：`Doc-tests taskflow` 套件解析到 0 例，示例 crate 的用法说明目前是叙述性文档，未提供可编译 example；补 example 需先冻结对外 API 形状（阶段 2 议题）。
