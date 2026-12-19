# F6 测试证据：Capability Registry 与 Executor

- execution_id：`EXEC-ec85794-07783-134958`
- commit_id：`ec85794`
- timestamp：`2026-12-19T13:49:58Z`
- 工具链：`cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin`
- `cargo test --workspace` 汇总：755 passed / 0 failed

## 按 crate 汇总

| crate | test_suite | 用例数 | ok | FAILED | ignored | test_status |
|---|---|---:|---:|---:|---:|---|
| `modlattice-application` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-capability` | 全套件合计 | 117 | 117 | 0 | 0 | PASSED |
| `modlattice-kernel` | 全套件合计 | 103 | 103 | 0 | 0 | PASSED |
| `modlattice-model` | 全套件合计 | 160 | 160 | 0 | 0 | PASSED |
| `modlattice-repository` | 全套件合计 | 37 | 37 | 0 | 0 | PASSED |
| `modlattice-runtime` | 全套件合计 | 31 | 31 | 0 | 0 | PASSED |
| `modlattice-schema` | 全套件合计 | 250 | 250 | 0 | 0 | PASSED |
| `modlattice-storage-sqlite` | 全套件合计 | 55 | 55 | 0 | 0 | PASSED |

## 逐条用例

| commit_id | crate | test_suite | execution_id | test | test_status | timestamp | 失败详情 |
|---|---|---|---|---|---|---|---|
| `ec85794` | `modlattice-application` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::category_and_code_pass_through_unchanged` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-application` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::display_keeps_stable_pair_and_adds_context` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::discovery_and_execution_gates_are_distinct` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::category_must_not_contradict_capability_namespace` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::status_transitions_follow_the_registered_table` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::implementation_only_provenance_cannot_claim_a_matrix_ref` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::risk_level_must_match_declared_side_effect` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::definition_is_complete_or_reports_every_missing_field` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::timeout_policy_refuses_unbounded_declarations` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::contract_key_is_stable_across_display_changes` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::vocabularies_are_transcribed_from_the_specs` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::definition_round_trips_through_a_single_wire_form` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `definition::tests::schema_and_permission_are_checked_before_registration` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::conflict_dimension_is_distinguished_by_stable_code` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::domain_error_round_trip_keeps_code_and_path` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `discovery::tests::discovered_is_not_the_same_as_executable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::error_surface_never_carries_the_input_value` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::kind_and_category_and_code_are_three_orthogonal_layers` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::identity_fields_are_optional_before_acceptance` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `discovery::tests::descriptor_never_leaks_metadata_or_paths` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::kind_vocabulary_is_transcribed_not_extended` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `discovery::tests::every_dimension_of_the_spec_is_honoured` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::retry_hint_is_conservative_until_the_executor_decides` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::stored_error_codes_map_back_without_inventing_a_fourth_layer` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `execution::tests::idempotency_key_is_trimmed_and_blank_becomes_absent` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `execution::tests::execution_success_is_not_business_success` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `execution::tests::request_refuses_ambiguous_versions_and_derived_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `discovery::tests::result_order_is_stable_across_backends` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `execution::tests::result_coherence_guard_rejects_contradictory_pairs` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `discovery::tests::discoverable_excludes_draft_registered_and_disabled` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `execution::tests::reused_result_carries_prior_identity_and_code` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `execution::tests::synchronous_start_skips_accepted_per_arch014` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `discovery::tests::side_effect_projection_is_consistent_with_the_definition` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `execution::tests::draft_is_accepted_only_and_carries_kernel_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::assembly_refuses_to_run_without_authorizer_or_evidence` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::asynchronous_capabilities_are_discoverable_but_not_executable_in_phase_one` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::authorization_denial_never_reaches_the_handler` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::cancellation_before_start_is_recorded_as_rejected_not_cancelled` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::delegated_subject_without_delegation_is_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::execution_record_carries_every_field_of_section_11_1` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::execution_success_is_not_business_success` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::handler_failure_is_recorded_as_failed_after_running` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::deny_all_assembly_rejects_every_call_without_touching_the_handler` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::capabilities_that_are_not_open_for_execution_are_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::handler_self_report_mismatch_is_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::forged_identity_fields_in_input_are_refused_before_the_contract` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::handler_reported_timeout_becomes_timed_out` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::missing_handler_is_rejected_instead_of_reported_as_handler_failure` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::output_contract_violation_is_a_handler_failure_not_a_success` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::keyless_call_to_a_key_requiring_capability_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::input_contract_violation_is_rejected_not_handler_failure` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::rejection_bookkeeping_failure_is_surfaced_not_swallowed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::reuse_without_a_digest_is_refused_instead_of_claiming_success` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::same_key_with_different_input_conflicts_without_a_new_record` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `handler::tests::handler_contract_is_sync_and_object_safe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `handler::tests::non_object_handler_result_is_rejected_not_wrapped` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::success_walks_pending_authorized_running_and_records_evidence` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `handler::tests::resolver_port_is_object_safe_and_reports_missing_bindings` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::unregistered_contract_version_is_refused_without_an_execution_record` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `handler::tests::reserved_input_keys_are_detected_in_both_spellings` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `handler::tests::input_must_be_an_object_and_digests_stably` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `handler::tests::structural_validator_rejects_missing_and_mistyped_fields` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `executor::tests::replay_returns_the_prior_conclusion_without_a_second_side_effect` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `idempotency::tests::in_flight_and_digestless_priors_are_conflicts` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `idempotency::tests::none_policy_never_short_circuits` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `idempotency::tests::policy_vocabulary_is_transcribed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `idempotency::tests::missing_key_does_not_get_misread_as_replay` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `idempotency::tests::same_key_different_input_is_a_conflict_not_a_silent_reuse` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `idempotency::tests::same_key_same_input_reuses_the_settled_result` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `identity::tests::capability_id_requires_namespaced_dotted_form` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `identity::tests::handler_id_is_separate_from_capability_id` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `identity::tests::identities_round_trip_through_serde_without_form_drift` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `identity::tests::matrix_ref_is_never_derived_from_capability_id` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `identity::tests::namespace_drives_discovery` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `identity::tests::version_compatibility_follows_semver_rules` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `identity::tests::version_refuses_aliases_and_leading_zeros` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `permission::tests::deny_all_placeholder_never_default_passes` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `permission::tests::delegated_subjects_are_refused_without_and_beyond_their_scope` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `permission::tests::expired_and_out_of_scope_grants_do_not_pass` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `permission::tests::external_side_effects_never_take_the_low_risk_shortcut` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `permission::tests::grant_matching_is_deliberately_minimal` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `permission::tests::low_risk_is_granted_and_high_risk_needs_an_explicit_record` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `permission::tests::r3_requires_an_approval_ticket_not_just_a_grant` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `registry::tests::business_extension_namespace_is_registerable_as_implementation_only` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `registry::tests::catalog_backed_registry_shares_the_same_rules` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `registry::tests::handler_identity_sharing_the_capability_name_is_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `registry::tests::incoherent_namespace_category_provenance_triples_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `registry::tests::linkage_check_compares_the_handler_self_reported_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `registry::tests::registration_reports_the_seven_checks_it_performed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `registry::tests::resolve_refuses_to_guess_a_latest_version` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `status::tests::authorized_denied_never_becomes_handler_failure` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `registry::tests::transition_follows_the_lifecycle_table` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `registry::tests::same_id_and_version_is_never_silently_overwritten` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `status::tests::rejected_terminal_lock_reports_conflict` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `status::tests::status_vocabulary_is_reused_not_invented` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `units` | `EXEC-ec85794-07783-134958` | `status::tests::terminal_states_have_no_successors` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-ec85794-07783-134958` | `delegation_out_of_capability_scope_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-ec85794-07783-134958` | `agent_without_delegation_is_rejected_and_never_reaches_the_handler` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-ec85794-07783-134958` | `delegation_beyond_risk_ceiling_resource_or_deadline_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-ec85794-07783-134958` | `sensitive_input_never_reaches_persisted_or_loggable_surfaces` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-ec85794-07783-134958` | `external_side_effect_never_takes_the_low_risk_shortcut` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-ec85794-07783-134958` | `user_without_delegation_is_not_subject_to_the_delegation_rule` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-ec85794-07783-134958` | `revoked_grant_stops_authorizing` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-ec85794-07783-134958` | `high_risk_capability_requires_an_explicit_grant_record` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `cap_executor_authorization` | `EXEC-ec85794-07783-134958` | `caller_cannot_forge_the_execution_context` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `execution_status_contract` | `EXEC-ec85794-07783-134958` | `public_vocabulary_exposes_exactly_eleven_states` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `execution_status_contract` | `EXEC-ec85794-07783-134958` | `illegal_transition_carries_locatable_code` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `memory_disable_is_a_guarded_transition` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `catalog_registers_and_reads_back` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `catalog_version_resolution_never_guesses` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `catalog_non_active_capability_is_not_executable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `catalog_duplicate_version_conflicts_without_overwrite` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `memory_duplicate_version_conflicts_without_overwrite` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `catalog_disable_is_a_guarded_transition` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `memory_discovery_separates_namespace_and_category` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `catalog_discovery_separates_namespace_and_category` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `memory_registers_and_reads_back` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `memory_non_active_capability_is_not_executable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-capability` | `registry_conformance` | `EXEC-ec85794-07783-134958` | `memory_version_resolution_never_guesses` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `context::execution_context::tests::actor_type_vocabulary_is_reused_not_invented` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `context::execution_context::tests::derived_execution_keeps_correlation_but_switches_execution` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `context::execution_context::tests::build_reports_every_missing_required_field` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `error::domain_error::tests::category_vocabulary_is_reused_not_invented` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `context::execution_context::tests::start_and_builder_agree_on_shape` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `context::execution_context::tests::trace_context_shape_is_enforced` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `error::domain_error::tests::external_projection_ignores_human_text` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `error::domain_error::tests::stable_codes_do_not_collide` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `error::kernel_violation::tests::kernel_error_mapping_is_one_to_one` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `error::kernel_violation::tests::kernel_vocabulary_is_reused_not_invented` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `context::execution_context::tests::serde_rejects_unknown_fields_and_round_trips` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `error::kernel_violation::tests::violation_carries_locatable_path_and_stable_pair` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `event::domain_event::tests::command_and_event_are_separate_vocabulary` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `event::domain_event::tests::envelope_carries_dedup_identity_and_subject` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `event::domain_event::tests::unstable_event_type_names_are_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `event::domain_event::tests::serde_round_trip_keeps_envelope_equal` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `identity::entity_id::tests::generated_id_is_v7_and_orderable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `identity::entity_id::tests::content_identity_is_deterministic_and_namespace_scoped` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `identity::entity_id::tests::parse_accepts_canonical_text_and_rejects_variants` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `identity::entity_id::tests::serde_uses_stable_lowercase_text` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `identity::newtypes::tests::newtypes_are_distinct_types_at_runtime` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `identity::newtypes::tests::same_base_identity_wraps_to_equal_text_but_keeps_type` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::canonical::tests::escaping_matches_serde_json_minimal_set` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::canonical::tests::key_insertion_order_does_not_change_output` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::canonical::tests::non_finite_numbers_cannot_reach_canonical_layer` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::canonical::tests::null_and_empty_containers_are_preserved` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::canonical::tests::nfc_colliding_keys_are_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::canonical::tests::numbers_follow_v1_rules` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::canonical::tests::object_keys_are_byte_sorted_and_arrays_keep_order` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::canonical::tests::unicode_is_nfc_normalized_but_non_ascii_is_raw` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::content_digest::tests::hex_round_trip_is_lowercase_and_fixed_length` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::content_digest::tests::malformed_digest_text_is_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::revision_number::tests::ordering_and_monotonic_progress` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::content_digest::tests::sha256_golden_vectors_from_independent_implementation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::revision_number::tests::serializes_as_bare_number` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::revision_number::tests::zero_and_overflow_are_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::timestamp::tests::canonical_text_always_has_six_fraction_digits` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::timestamp::tests::construction_normalizes_to_utc` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::timestamp::tests::out_of_range_is_rejected_not_wrapped` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::timestamp::tests::round_trip_is_stable_and_ordered` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::timestamp::tests::sub_microsecond_precision_is_dropped_at_construction` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `units` | `EXEC-ec85794-07783-134958` | `value::canonical::tests::depth_beyond_limit_is_reported_as_invalid_value` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `canonical_digest` | `EXEC-ec85794-07783-134958` | `nfc_equivalent_strings_cannot_be_distinguished_after_normalization` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `canonical_digest` | `EXEC-ec85794-07783-134958` | `golden_content_identity_is_reproducible` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `canonical_digest` | `EXEC-ec85794-07783-134958` | `golden_corpus_locks_the_v1_wording` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `canonical_digest` | `EXEC-ec85794-07783-134958` | `deeply_nested_input_fails_as_error_not_crash` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `canonical_digest` | `EXEC-ec85794-07783-134958` | `property_digest_matches_canonical_bytes_and_is_stable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `canonical_digest` | `EXEC-ec85794-07783-134958` | `property_key_order_never_changes_digest_or_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `domain_event_expression` | `EXEC-ec85794-07783-134958` | `command_and_event_are_two_non_convertible_vocabularies` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `domain_event_expression` | `EXEC-ec85794-07783-134958` | `one_user_intent_groups_multiple_facts` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `domain_event_expression` | `EXEC-ec85794-07783-134958` | `domain_modules_can_define_their_own_events` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `domain_event_expression` | `EXEC-ec85794-07783-134958` | `event_identity_is_the_dedup_key_and_is_independent_of_content` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `domain_event_expression` | `EXEC-ec85794-07783-134958` | `event_type_must_be_a_stable_matchable_key` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `domain_event_expression` | `EXEC-ec85794-07783-134958` | `events_are_pure_data_without_infrastructure_handles` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `domain_event_expression` | `EXEC-ec85794-07783-134958` | `envelope_is_the_persistable_outbox_row_shape` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `error_taxonomy` | `EXEC-ec85794-07783-134958` | `internal_kinds_map_onto_l1_without_inventing_a_fifth_set` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `error_taxonomy` | `EXEC-ec85794-07783-134958` | `l1_vocabulary_equals_the_authoritative_eleven` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `error_taxonomy` | `EXEC-ec85794-07783-134958` | `l2_codes_are_unique_screaming_snake` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `error_taxonomy` | `EXEC-ec85794-07783-134958` | `violation_message_names_the_subject_type_for_localisation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `error_taxonomy` | `EXEC-ec85794-07783-134958` | `human_text_and_path_do_not_affect_the_contract_pair` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `error_taxonomy` | `EXEC-ec85794-07783-134958` | `domain_error_is_usable_as_a_std_error` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `error_taxonomy` | `EXEC-ec85794-07783-134958` | `every_error_category_the_kernel_needs_is_expressible_and_distinct` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `error_taxonomy` | `EXEC-ec85794-07783-134958` | `real_public_api_failures_carry_the_documented_pair` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `execution_context` | `EXEC-ec85794-07783-134958` | `seven_fields_are_mandatory_and_two_are_optional` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `execution_context` | `EXEC-ec85794-07783-134958` | `each_missing_required_field_is_reported_by_name` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `execution_context` | `EXEC-ec85794-07783-134958` | `empty_builder_lists_every_missing_field_at_once` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `execution_context` | `EXEC-ec85794-07783-134958` | `trace_context_shape_is_enforced` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `execution_context` | `EXEC-ec85794-07783-134958` | `actor_type_vocabulary_is_exact` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `execution_context` | `EXEC-ec85794-07783-134958` | `context_carries_exactly_nine_fields_and_no_authorization_state` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `execution_context` | `EXEC-ec85794-07783-134958` | `unknown_fields_cannot_smuggle_protocol_objects` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_format` | `EXEC-ec85794-07783-134958` | `error_message_does_not_leak_sensitive_detail` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_format` | `EXEC-ec85794-07783-134958` | `accepted_text_is_canonical_and_stable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_format` | `EXEC-ec85794-07783-134958` | `every_newtype_applies_the_same_validation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_format` | `EXEC-ec85794-07783-134958` | `try_from_is_the_same_gate_as_parse` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_format` | `EXEC-ec85794-07783-134958` | `entity_id_rejects_every_non_canonical_spelling` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_isolation` | `EXEC-ec85794-07783-134958` | `type_names_are_unique_and_usable_in_diagnostics` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_isolation` | `EXEC-ec85794-07783-134958` | `every_identity_type_is_distinct` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_isolation` | `EXEC-ec85794-07783-134958` | `shared_underlying_value_does_not_imply_identity_equality` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_isolation` | `EXEC-ec85794-07783-134958` | `only_the_documented_construction_entries_exist` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_isolation` | `EXEC-ec85794-07783-134958` | `nil_identity_is_detectable_and_never_generated` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_serde` | `EXEC-ec85794-07783-134958` | `serde_error_text_is_actionable_not_a_panic` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_serde` | `EXEC-ec85794-07783-134958` | `ids_survive_struct_and_map_round_trip` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_serde` | `EXEC-ec85794-07783-134958` | `identity_serde_contract_holds_for_every_kind` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `identity_serde` | `EXEC-ec85794-07783-134958` | `generated_ids_are_unique_across_many_draws` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `public_api_availability` | `EXEC-ec85794-07783-134958` | `published_vocabulary_sizes_are_locked` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `public_api_availability` | `EXEC-ec85794-07783-134958` | `public_surface_is_value_semantic_and_thread_safe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `public_api_availability` | `EXEC-ec85794-07783-134958` | `value_objects_expose_the_documented_operations` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `public_api_availability` | `EXEC-ec85794-07783-134958` | `context_event_and_error_api_composes_end_to_end` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `public_api_availability` | `EXEC-ec85794-07783-134958` | `all_identity_newtypes_expose_the_same_api` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-ec85794-07783-134958` | `clock_readings_are_monotonic_enough_for_audit` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-ec85794-07783-134958` | `ordering_is_absolute_and_independent_of_offset_spelling` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-ec85794-07783-134958` | `unix_nanosecond_bridge_round_trips_within_the_microsecond_rule` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-ec85794-07783-134958` | `sub_microsecond_input_cannot_produce_two_distinct_values` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-ec85794-07783-134958` | `same_instant_written_differently_is_one_value` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-ec85794-07783-134958` | `canonical_text_is_the_only_storage_and_digest_form` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `timestamp_consistency` | `EXEC-ec85794-07783-134958` | `timestamps_feed_canonical_digest_stably` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `value_equality` | `EXEC-ec85794-07783-134958` | `identical_content_under_different_representation_differs_by_design` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `value_equality` | `EXEC-ec85794-07783-134958` | `value_objects_compare_by_value_not_by_provenance` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `value_equality` | `EXEC-ec85794-07783-134958` | `content_digest_and_identity_are_not_interchangeable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `value_equality` | `EXEC-ec85794-07783-134958` | `namespace_participates_in_content_derived_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `value_equality` | `EXEC-ec85794-07783-134958` | `entity_equality_is_identity_based_while_content_may_differ` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `baseline::baseline_member::tests::both_freeze_forms_are_constructible_and_verifiable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `baseline::model_baseline::tests::empty_and_duplicated_membership_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `baseline::baseline_member::tests::member_serde_is_a_closed_four_field_object` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `baseline::baseline_member::tests::nil_and_mismatched_states_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `content::content_digest::tests::the_model_layer_alias_is_the_kernel_type_itself` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `baseline::model_baseline::tests::verification_names_the_missing_state` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `content::model_content::tests::canonical_form_round_trips_and_refuses_the_wire_form` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `baseline::model_baseline::tests::membership_order_does_not_change_the_baseline_digest` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `baseline::model_baseline::tests::baseline_freese_several_model_states` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `content::model_content::tests::null_payload_and_reserved_keys_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `content::model_content::tests::digest_covers_schema_version` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `content::schema_reference::tests::value_shape_is_stable_for_digesting` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `content::schema_reference::tests::canonical_form_round_trips_and_refuses_the_wire_form` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `content::schema_reference::tests::version_is_mandatory_and_blanks_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `content::schema_reference::tests::serde_carries_both_identity_and_version` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `baseline::model_baseline::tests::serde_round_trip_recomputes_and_compares_the_digest` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `content::model_content::tests::serde_round_trip_revalidates` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::element_id::tests::assigned_ids_do_not_collide_with_derived_ids` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::element_id::tests::empty_semantic_key_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::element_id::tests::semantic_key_derivation_is_deterministic_and_scoped` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_document::tests::removal_keeps_referential_integrity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_document::tests::value_shape_exposes_three_fixed_sections` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_element::tests::construction_rejects_non_object_properties_and_bad_names` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_element::tests::kind_key_grammar_is_shared_with_model_type_key` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_document::tests::duplicate_and_foreign_ids_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_document::tests::relationship_endpoints_must_be_registered_elements` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `content::model_content::tests::document_bridge_projects_the_same_payload` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_element::tests::value_shape_is_fixed_for_digesting` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_relationship::tests::kind_grammar_matches_element_kind` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_element::tests::rename_and_property_change_never_change_the_id` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_relationship::tests::endpoints_are_ids_not_names` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::audit_stamp::tests::now_uses_the_current_utc_moment_and_keeps_the_given_actor` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_relationship::tests::self_loop_and_non_object_properties_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::audit_stamp::tests::stamp_carries_both_halves_and_round_trips` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model::tests::assemble_rejects_the_three_cross_section_contradictions` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model::tests::establishing_binds_schema_and_starts_from_draft` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model::tests::content_upgrade_follows_the_schema_binding` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model::tests::associations_may_not_point_at_the_model_itself` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model::tests::renaming_keeps_identity_and_digest_of_assets_untouched` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model::tests::published_assets_refuse_in_place_edits` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model::tests::illegal_transition_leaves_the_asset_untouched` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model_metadata::tests::name_and_slug_never_enter_identity_derivation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model_metadata::tests::invalid_text_and_timeline_are_refused_at_construction` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model_metadata::tests::serde_round_trip_revalidates_and_rejects_unknown_fields` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model::tests::serde_round_trip_revalidates_the_four_sections` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `error::model_error::tests::every_model_failure_uses_a_registered_category_and_code` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model_metadata::tests::slug_derivation_prefers_ascii_and_falls_back_to_id_prefix` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model_metadata::tests::ten_metadata_fields_are_all_readable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `error::model_error::tests::message_names_the_subject_and_keeps_the_contract_pair` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `identity::model_id::tests::assigned_identity_is_stable_under_text_round_trip` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `identity::model_id::tests::identity_equality_ignores_provenance_time` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `identity::model_id::tests::content_derived_identity_is_deterministic_and_namespace_sensitive` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `identity::model_id::tests::serde_round_trip_keeps_the_text_form` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `error::model_error::tests::pairs_that_kernel_already_decided_are_not_re_decided_here` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `layer::tests::layer_vocabulary_is_four_and_stable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `identity::model_id::tests::malformed_external_input_is_rejected_not_silently_nil` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `layer::tests::layer_serde_round_trip_is_stable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `lifecycle::model_status::tests::archived_is_terminal_and_editability_is_explicit` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `element::model_document::tests::digest_ignores_insertion_order` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `entity::model::tests::revise_uses_current_content_and_rejects_foreign_base` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `lifecycle::model_status::tests::parse_is_inverse_of_as_str_and_rejects_unknown` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `lifecycle::model_status::tests::status_vocabulary_is_six_and_stable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `lifecycle::model_status::tests::illegal_transition_reports_the_documented_pair` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `lifecycle::model_status::tests::status_serde_uses_the_stable_column_text` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `lifecycle::model_status::tests::transition_table_covers_every_pair_exactly_once` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `model_type::registry::tests::listing_is_order_independent` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `model_type::registry::tests::registry_is_the_only_place_layer_is_decided_and_overwrite_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `model_type::registry::tests::type_key_rejects_forms_that_cannot_be_persisted_stably` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `model_type::registry::tests::unregistered_key_is_not_found_not_silently_defaulted` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `model_type::registry::tests::type_key_serde_uses_the_plain_text_form` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `naming::tests::key_rules_reject_every_form_that_cannot_be_compared` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `naming::tests::long_text_allows_line_breaks_but_not_other_controls` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `naming::tests::display_text_rules_are_the_documented_four` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `reference::association::tests::duplicate_edges_collapse_and_nil_targets_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `reference::association::tests::five_kinds_are_the_documented_set` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `reference::association::tests::self_reference_is_refused_by_the_owner_side_check` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `reference::association::tests::value_shape_has_three_fixed_sections` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `reference::model_reference::tests::a_reference_always_names_one_concrete_state` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `reference::model_reference::tests::references_to_different_states_are_distinguishable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `reference::model_reference::tests::value_and_serde_agree_on_three_keys` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `revision::model_revision::tests::cross_model_base_and_empty_summary_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `revision::model_revision::tests::successors_number_up_and_point_at_their_base` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `version::model_version::tests::a_version_cannot_be_authored_without_a_revision` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `version::model_version::tests::label_and_notes_rules_match_the_documented_bounds` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `version::model_version::tests::restore_rejects_a_forked_digest_or_wrong_revision` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `revision::model_revision::tests::first_revision_has_no_base_and_number_one` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `revision::model_revision::tests::serde_round_trip_and_unknown_field_rejection` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `revision::model_revision::tests::restore_rechecks_digest_and_number_base_pairing` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `version::model_version::tests::value_shape_is_the_eight_documented_fields` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `version::version_label::tests::blank_and_oversized_labels_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `units` | `EXEC-ec85794-07783-134958` | `version::version_label::tests::semver_is_accepted_but_not_required` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `baseline_membership` | `EXEC-ec85794-07783-134958` | `an_empty_membership_is_not_a_baseline` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `baseline_membership` | `EXEC-ec85794-07783-134958` | `members_carry_the_four_frozen_coordinates` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `baseline_membership` | `EXEC-ec85794-07783-134958` | `baseline_membership_does_not_reach_into_the_models` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `baseline_membership` | `EXEC-ec85794-07783-134958` | `one_model_contributes_at_most_one_member` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `baseline_membership` | `EXEC-ec85794-07783-134958` | `nil_identity_and_nil_membership_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `baseline_membership` | `EXEC-ec85794-07783-134958` | `a_baseline_verifies_against_the_revisions_it_pins` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `baseline_membership` | `EXEC-ec85794-07783-134958` | `membership_can_never_be_edited_in_place` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `canonical_content_digest` | `EXEC-ec85794-07783-134958` | `content_rejects_the_fields_that_belong_to_the_asset_itself` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `canonical_content_digest` | `EXEC-ec85794-07783-134958` | `payload_key_order_does_not_change_the_content_digest` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `canonical_content_digest` | `EXEC-ec85794-07783-134958` | `the_same_payload_under_two_models_is_addressed_by_two_digests` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `canonical_content_digest` | `EXEC-ec85794-07783-134958` | `schema_reference_is_part_of_the_content_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `canonical_content_digest` | `EXEC-ec85794-07783-134958` | `the_model_digest_is_exactly_the_content_digest` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `canonical_content_digest` | `EXEC-ec85794-07783-134958` | `document_digest_ignores_registration_order` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `element_identity` | `EXEC-ec85794-07783-134958` | `element_identity_text_is_the_canonical_uuid_form` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `element_identity` | `EXEC-ec85794-07783-134958` | `elements_of_another_model_cannot_be_registered` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `element_identity` | `EXEC-ec85794-07783-134958` | `element_and_relationship_ids_share_one_scope` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `element_identity` | `EXEC-ec85794-07783-134958` | `semantic_key_identity_is_deterministic_and_model_scoped` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `element_identity` | `EXEC-ec85794-07783-134958` | `element_ids_survive_the_document_round_trip` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `element_identity` | `EXEC-ec85794-07783-134958` | `element_identity_survives_rename_and_property_edit` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `identity_stability` | `EXEC-ec85794-07783-134958` | `rebinding_a_schema_version_keeps_identity_and_revision_of_the_old_state` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `identity_stability` | `EXEC-ec85794-07783-134958` | `renaming_a_model_never_changes_identity_or_content_digest` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `identity_stability` | `EXEC-ec85794-07783-134958` | `content_replacement_keeps_identity_and_moves_the_digest` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `identity_stability` | `EXEC-ec85794-07783-134958` | `readable_labels_are_carried_outside_the_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `identity_stability` | `EXEC-ec85794-07783-134958` | `nil_identity_is_refused_when_loading_a_model` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `identity_stability` | `EXEC-ec85794-07783-134958` | `serde_round_trip_preserves_identity_and_refuses_extra_columns` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `lifecycle_matrix` | `EXEC-ec85794-07783-134958` | `the_vocabulary_is_exactly_the_six_documented_states` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `lifecycle_matrix` | `EXEC-ec85794-07783-134958` | `the_allowed_edge_set_matches_the_documented_diagram` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `lifecycle_matrix` | `EXEC-ec85794-07783-134958` | `the_only_way_to_move_state_is_a_domain_operation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `lifecycle_matrix` | `EXEC-ec85794-07783-134958` | `an_illegal_transition_leaves_the_model_completely_untouched` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `lifecycle_matrix` | `EXEC-ec85794-07783-134958` | `frozen_states_refuse_every_content_bearing_operation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `lifecycle_matrix` | `EXEC-ec85794-07783-134958` | `every_pair_is_either_allowed_or_refused_with_one_voice` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `lifecycle_matrix` | `EXEC-ec85794-07783-134958` | `state_is_persisted_and_reread_through_the_domain_operation_only` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `relationship_reference` | `EXEC-ec85794-07783-134958` | `self_referencing_association_is_refused_by_the_owner_model` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `relationship_reference` | `EXEC-ec85794-07783-134958` | `associations_only_point_at_pinned_states` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `relationship_reference` | `EXEC-ec85794-07783-134958` | `unpinned_and_nil_targets_cannot_be_expressed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `relationship_reference` | `EXEC-ec85794-07783-134958` | `a_referenced_element_cannot_disappear_before_its_edges` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `relationship_reference` | `EXEC-ec85794-07783-134958` | `relationship_endpoints_must_be_formal_elements` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `relationship_reference` | `EXEC-ec85794-07783-134958` | `cross_model_edge_is_reported_before_existence` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `relationship_reference` | `EXEC-ec85794-07783-134958` | `relationship_endpoints_are_never_equal` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `relationship_reference` | `EXEC-ec85794-07783-134958` | `a_model_carries_its_traceability_edges_through_the_lifecycle` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `revision_immutability` | `EXEC-ec85794-07783-134958` | `a_base_revision_from_another_model_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `revision_immutability` | `EXEC-ec85794-07783-134958` | `frozen_states_cannot_produce_new_revisions` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `revision_immutability` | `EXEC-ec85794-07783-134958` | `a_revision_is_a_snapshot_that_later_edits_cannot_reach` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `revision_immutability` | `EXEC-ec85794-07783-134958` | `successors_number_up_and_keep_the_base_chain` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `revision_immutability` | `EXEC-ec85794-07783-134958` | `a_stale_digest_is_detected_before_the_row_is_used` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `revision_immutability` | `EXEC-ec85794-07783-134958` | `revision_serde_round_trip_refuses_extra_columns_and_missing_summary` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `revision_immutability` | `EXEC-ec85794-07783-134958` | `number_and_base_pairing_is_rechecked_on_the_load_path` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `revision_immutability` | `EXEC-ec85794-07783-134958` | `the_audit_clock_is_recorded_as_given_and_the_model_timeline_is_guarded` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `type_registry_extensibility` | `EXEC-ec85794-07783-134958` | `an_unregistered_type_is_not_silently_given_a_layer` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `type_registry_extensibility` | `EXEC-ec85794-07783-134958` | `duplicate_registration_cannot_move_a_type_to_another_layer` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `type_registry_extensibility` | `EXEC-ec85794-07783-134958` | `project_instance_is_not_a_model_layer` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `type_registry_extensibility` | `EXEC-ec85794-07783-134958` | `appending_types_never_rewrites_existing_resolutions` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `type_registry_extensibility` | `EXEC-ec85794-07783-134958` | `layer_is_a_registry_fact_and_one_layer_may_host_many_types` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `type_registry_extensibility` | `EXEC-ec85794-07783-134958` | `a_type_never_seen_in_the_core_runs_the_whole_asset_chain` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `type_registry_extensibility` | `EXEC-ec85794-07783-134958` | `pinned_version_identity_works_for_a_runtime_registered_type` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `type_registry_extensibility` | `EXEC-ec85794-07783-134958` | `the_chain_behaves_identically_across_layers_and_for_synthetic_types` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `type_registry_extensibility` | `EXEC-ec85794-07783-134958` | `core_code_holds_no_branch_on_the_model_type_key` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `version_reference` | `EXEC-ec85794-07783-134958` | `a_version_can_be_published_for_a_model_the_registry_knows` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `version_reference` | `EXEC-ec85794-07783-134958` | `a_version_cannot_be_fabricated_from_a_number_or_a_label` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `version_reference` | `EXEC-ec85794-07783-134958` | `nil_version_identity_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `version_reference` | `EXEC-ec85794-07783-134958` | `release_notes_are_long_text_but_still_bounded` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `version_reference` | `EXEC-ec85794-07783-134958` | `a_version_always_names_the_revision_it_came_from` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `version_reference` | `EXEC-ec85794-07783-134958` | `blank_and_oversized_labels_are_refused_at_the_type_level` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `version_reference` | `EXEC-ec85794-07783-134958` | `restore_refuses_every_way_the_pair_can_stop_holding` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `capability_repository::tests::asset_vocabulary_has_a_slot_for_capability_contracts` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::conflict_kind_codes_are_distinct_per_semantics` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `backup_repository::tests::port_is_object_safe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `backup_repository::tests::recoverability_requires_both_checks` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::conflict_carries_the_four_required_elements` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `capability_repository::tests::port_is_object_safe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::mapping_uses_only_registered_codes` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::domain_projection_keeps_category_and_code` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `capability_repository::tests::entry_exposes_the_primary_key_and_the_enablement_rule` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `error::tests::seven_categories_are_the_spec_vocabulary` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `execution_repository::tests::failed_terminal_without_reason_is_detectable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `execution_repository::tests::ports_are_object_safe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `execution_repository::tests::status_and_actor_vocabularies_come_from_single_definition` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `model_repository::tests::port_never_returns_sql_shapes` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `model_repository::tests::revision_state_and_status_vocabularies_do_not_merge` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `query::tests::empty_filter_reports_itself` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `query::tests::every_sort_carries_a_tiebreaker` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `query::tests::page_new_rejects_zero_limit` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `query::tests::page_rejects_zero_and_oversized_limit` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `model_repository::tests::port_is_object_safe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `content_store::tests::canonical_text_is_digest_source` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `query::tests::sort_vocabulary_is_stable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `query::tests::window_determines_has_more_without_leaking_the_probe_row` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `content_store::tests::canonical_text_is_key_order_insensitive` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `record::tests::recovery_report_clean_means_nothing_pending` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `record::tests::trace_kind_round_trips_and_rejects_unknown` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `schema_repository::tests::published_schema_conflict_projects_to_compatibility` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `record::tests::pending_revision_carries_cas_and_content_bytes` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `state::tests::only_prepared_can_commit` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `state::tests::rejected_revision_is_terminal` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `schema_repository::tests::both_ports_are_object_safe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `state::tests::state_vocabulary_is_stable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `state::tests::storage_text_round_trips_and_rejects_unknown` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `trace_repository::tests::endpoint_identity_is_validated_before_write` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `trace_repository::tests::port_is_object_safe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `version_repository::tests::baseline_members_are_frozen_by_revision_identity_not_version_text` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-repository` | `units` | `EXEC-ec85794-07783-134958` | `version_repository::tests::both_ports_are_object_safe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `units` | `EXEC-ec85794-07783-134958` | `config::tests::empty_data_dir_is_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `units` | `EXEC-ec85794-07783-134958` | `config::tests::zero_busy_timeout_is_rejected_before_any_connection_attempt` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `units` | `EXEC-ec85794-07783-134958` | `config::tests::data_layout_follows_adr014` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `application_depends_on_neither_runtime_nor_sqlite` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `public_api_is_curated_at_crate_root` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `kernel_depends_on_no_other_modlattice_crate` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `lifecycle_and_execution_vocabularies_stay_disjoint` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `runtime_does_not_host_schema_execution_components` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `every_member_crate_carries_real_responsibility` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `kernel_source_contains_no_infrastructure_identifiers` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `repository_port_does_not_reference_the_sqlite_adapter` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `schema_vocabularies_stay_separate_from_model_and_execution` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `domain_crates_do_not_depend_on_infrastructure` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `domain_crates_do_not_depend_on_application_or_runtime` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `architecture` | `EXEC-ec85794-07783-134958` | `dependency_graph_is_acyclic` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `contract_validation` | `EXEC-ec85794-07783-134958` | `rejection_points_at_the_input_body` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `contract_validation` | `EXEC-ec85794-07783-134958` | `broken_contract_is_dependency_failure_not_caller_error` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `contract_validation` | `EXEC-ec85794-07783-134958` | `engine_and_structural_validator_agree_on_declared_structure` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `contract_validation` | `EXEC-ec85794-07783-134958` | `engine_blocks_violations_the_structural_subset_misses` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `journal_reports_missing_record_as_dependency_failure` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `discovery_and_linkage_share_one_registry_source` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `registration_through_service_lands_in_sqlite` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `state_transitions_are_persisted` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `rejected_execution_is_recorded_without_handler_call` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `bypassing_the_executor_leaves_no_audit_trace` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `concurrent_same_key_calls_produce_exactly_one_side_effect` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `idempotent_replay_reuses_the_recorded_execution` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `execution_through_application_service_succeeds_end_to_end` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `evidence_is_linked_to_the_execution_and_the_result` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `registration_and_execution_history_survive_reopen` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-runtime` | `integration` | `EXEC-ec85794-07783-134958` | `terminal_state_cannot_be_reopened_through_the_journal` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `compatibility::tests::different_schema_identities_are_never_inferred` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_definition::tests::duplicate_keys_within_a_schema_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_definition::tests::eight_sections_are_all_present` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `compatibility::tests::plan_requires_same_identity_and_a_real_version_bump` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `compatibility::tests::undecidable_changes_are_unknown_and_not_compatible` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `compatibility::tests::identical_contracts_are_bidirectionally_compatible` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `compatibility::tests::adding_an_optional_field_is_backward_only` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_definition::tests::empty_shell_definition_cannot_be_used_for_validation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `compatibility::tests::removing_a_field_and_its_required_is_breaking` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `compatibility::tests::making_a_field_required_breaks_backward` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `compatibility::tests::tightening_a_numeric_range_breaks_backward_only` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_definition::tests::published_requires_going_through_validating_and_a_positive_verdict` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_definition::tests::reference_carries_the_pinned_version` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_definition::tests::revising_keeps_identity_and_produces_a_new_version` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_definition::tests::silent_overwrite_of_a_published_version_is_impossible` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_identity::tests::assigned_identities_are_distinct_and_never_nil` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_identity::tests::malformed_external_text_is_not_silently_accepted` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_definition::tests::type_registry_is_built_from_the_definition` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_identity::tests::nil_identity_is_refused_before_persistence` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_definition::tests::json_schema_carrier_must_declare_the_2020_12_dialect` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_metadata::tests::bad_text_is_located_by_field_path` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_metadata::tests::empty_description_is_stored_as_empty_not_placeholder` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_metadata::tests::metadata_starts_as_draft_only` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_metadata::tests::published_cannot_be_claimed_directly` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_metadata::tests::transition_delegates_to_the_state_table` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_status::tests::archived_is_terminal_and_only_published_backs_official_validation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_status::tests::every_transition_in_the_table_is_accepted_and_the_rest_are_illegal_state` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_status::tests::published_state_has_no_way_back_to_draft` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_status::tests::vocabulary_is_exactly_the_five_published_states` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_status::tests::serde_uses_the_stable_uppercase_form` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `error::schema_failure::tests::engine_failure_is_not_blamed_on_the_content` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `definition::schema_identity::tests::serde_round_trip_preserves_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `error::schema_failure::tests::every_schema_failure_uses_a_registered_pair` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `error::schema_failure::tests::message_names_the_subject_and_path_is_carried` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `error::schema_failure::tests::not_found_and_access_denied_are_distinguishable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `error::schema_failure::tests::version_unavailable_shares_the_not_found_code_by_design` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `error::schema_failure::tests::vocabulary_has_no_duplicates` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `loader::tests::rejects_empty_text` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `loader::tests::rejects_unknown_fields_including_status` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `parser::model_parser::tests::halting_point_is_reported_for_the_caller` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `loader::tests::loads_a_minimal_definition` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `loader::tests::source_digest_is_deterministic` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `parser::model_parser::tests::five_stages_are_always_recorded` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `parser::model_parser::tests::missing_root_type_records_type_resolution_as_unexecuted` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `parser::model_parser::tests::non_object_root_fails_the_structure_stage` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `loader::tests::rejects_oversized_source` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `parser::model_parser::tests::stage_vocabulary_is_stable_and_ordered` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `loader::tests::loaded_definition_projects_back_to_the_same_wire_shape` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `parser::model_parser::tests::syntax_failure_stops_the_pipeline_and_names_the_reason` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `parser::model_parser::tests::bound_parsing_binds_reference_and_collects_candidates` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `parser::model_parser::tests::unbound_parsing_leaves_binding_type_and_reference_stages_unexecuted` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `parser::model_parser::tests::type_problems_are_collected_but_not_turned_into_a_verdict` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::reference_resolver::tests::the_other_three_kinds_are_named_but_unsupported` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::schema_resolver::tests::a_missing_version_is_an_error_not_a_fallback` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::schema_resolver::tests::empty_resolver_resolves_nothing` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::reference_resolver::tests::resolved_target_reports_kind_identity_and_workspace` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::reference_resolver::tests::both_supported_kinds_round_trip_through_the_grammar` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::reference_resolver::tests::missing_and_inaccessible_are_different_answers` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::reference_resolver::tests::every_unpinned_or_latest_form_is_a_syntax_error` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::schema_resolver::tests::resolution_is_exact_and_carries_the_pinned_version` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::reference_resolver::tests::version_and_workspace_and_cycle_are_answered_separately` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::schema_resolver::tests::overwriting_a_registered_version_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::type_resolver::tests::calendar_dates_are_astronomically_correct` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::type_resolver::tests::unknown_type_is_named_not_guessed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::type_resolver::tests::anonymous_object_only_gets_a_shape_verdict` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::type_resolver::tests::array_element_errors_point_at_the_offending_index` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::type_resolver::tests::date_and_datetime_formats_are_checked_by_value_not_by_shape` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::type_resolver::tests::undeclared_extension_backed_type_is_incompatible` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `serialization::tests::contract_round_trips_through_the_loader_shape` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `serialization::tests::contract_carries_no_status_field_in_the_wire_document` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::type_resolver::tests::missing_required_field_is_reported_and_optional_is_not` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::type_resolver::tests::type_mismatch_keeps_the_field_path` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `text::tests::long_text_allows_line_breaks_but_not_other_controls` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `serialization::tests::instance_digest_matches_the_kernel_canonical_rule` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `text::tests::property_keys_are_single_ascii_identifiers_not_dotted_keys` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `serialization::tests::canonical_text_is_key_order_independent` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `text::tests::display_text_rules_are_the_documented_four` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `text::tests::key_rules_reject_every_form_that_cannot_be_compared` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `text::tests::text_failures_stay_inside_the_schema_failure_vocabulary` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::constraint_definition::tests::bad_text_and_unknown_rule_forms_are_caught` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `resolver::type_resolver::tests::illegal_enum_value_is_listed_against_declared_candidates` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::constraint_definition::tests::delegated_constraints_are_not_run_by_the_engine` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::constraint_definition::tests::inconsistent_ranges_and_empty_allow_lists_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::constraint_definition::tests::six_rule_elements_are_present` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `serialization::tests::digest_is_stable_and_changes_only_with_content` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::extension_definition::tests::keys_and_names_follow_the_two_text_grammars` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::extension_definition::tests::payload_vocabulary_is_three_and_only_two_are_executable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::constraint_definition::tests::serde_round_trip_keeps_the_target_discriminant` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::extension_definition::tests::undeclared_extension_use_is_incompatible_not_ignored` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::extension_definition::tests::serde_round_trip_and_unknown_field_rejection` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::field_definition::tests::all_six_declared_elements_are_present` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::field_definition::tests::key_length_cap_is_the_documented_one` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::field_definition::tests::identity_round_trips_as_text_and_rejects_nil` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::field_definition::tests::malformed_inputs_are_refused_with_paths` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::primitive_type::tests::four_types_cannot_stand_alone_without_declaration` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::primitive_type::tests::serde_form_is_the_lowercase_contract_string` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::field_definition::tests::renaming_the_label_keeps_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::primitive_type::tests::uncovered_arch_types_are_rejected_not_approximated` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::primitive_type::tests::shape_check_separates_the_four_json_discriminants` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::primitive_type::tests::vocabulary_is_exactly_the_ten_p0_types` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::relationship_definition::tests::cardinality_is_a_range_not_a_string` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::field_definition::tests::derivation_is_deterministic_and_scoped` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::relationship_definition::tests::every_endpoint_and_carrier_must_be_well_formed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::relationship_definition::tests::relationship_kind_vocabulary_is_closed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_definition::tests::array_ref_cannot_lose_its_element_type` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::relationship_definition::tests::well_formed_relationship_round_trips` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_definition::tests::duplicate_enum_values_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_definition::tests::type_key_uses_the_dotted_key_grammar` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_definition::tests::base_and_declaration_must_be_consistent` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_definition::tests::type_ref_serde_rejects_ambiguous_shapes` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_definition::tests::duplicate_property_keys_inside_one_type_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_registry::tests::empty_registry_is_explicitly_empty` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_registry::tests::duplicate_and_shadowing_registration_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_registry::tests::field_references_must_close_over_the_registry` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_registry::tests::ownership_cycles_are_caught_but_plain_association_may_loop` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_registry::tests::registration_is_additive_and_order_independent` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `types::type_registry::tests::unregistered_named_type_is_not_fallback_guessed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::engine::tests::every_layer_is_reported_even_when_nothing_was_declared` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::engine::tests::machine_constraints_are_executed_and_located` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::engine::tests::reference_layer_answers_the_five_questions` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::rule::tests::rule_set_dispatch_is_order_preserving` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::rule::tests::duplicate_rule_ids_are_not_silently_overwritten` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::engine::tests::type_level_issues_carry_the_field_identity_into_structural` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::rule::tests::rule_types_map_onto_the_four_layers_only` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::engine::tests::fail_fast_stops_the_layer_and_records_what_was_left` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::rule::tests::six_elements_are_carried_and_traceable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::engine::tests::syntax_layer_rejects_non_object_and_bad_keys` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::tests::not_executed_is_never_reported_as_passed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::tests::status_vocabulary_is_stable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::rule::tests::zero_version_and_bad_id_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::engine::tests::missing_root_type_leaves_the_declared_type_check_unexecuted` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_issue::tests::describe_is_human_readable_and_located` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_issue::tests::codes_come_from_the_kernel_table` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::engine::tests::structural_pass_alone_never_claims_model_valid` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_issue::tests::only_error_severity_blocks` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_issue::tests::location_can_carry_all_three_coordinates` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_result::tests::aggregation_follows_the_documented_four_rules` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_issue::tests::serde_shape_is_stable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_result::tests::all_four_layers_are_always_present` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_result::tests::backward_clock_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_result::tests::duplicate_layer_is_not_appended_twice` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_result::tests::explicit_validation_id_is_honoured_for_replay` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_result::tests::result_is_bound_to_a_revision_not_a_model` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_result::tests::timestamps_are_ordered_and_issues_keep_layer_order` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validation_result::tests::serde_round_trip_keeps_layer_results` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validator::tests::carrier_key_is_independent_of_member_order` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validator::tests::prepare_exposes_carrier_problems_before_validating` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::engine::tests::unexecutable_checks_are_recorded_not_passed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validator::tests::a_different_carrier_is_not_silently_reused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validator::tests::valid_and_invalid_instances_are_separated` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validator::tests::compiling_is_eager_and_reports_engine_failure_not_validation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validator::tests::failure_carries_a_schema_side_pointer_when_available` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `units` | `EXEC-ec85794-07783-134958` | `validation::validator::tests::instance_paths_are_normalized_into_the_crate_vocabulary` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `canonical_serialization` | `EXEC-ec85794-07783-134958` | `numeric_forms_keep_their_representation_and_only_the_sign_bit_of_zero_is_normalized` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `canonical_serialization` | `EXEC-ec85794-07783-134958` | `an_unserializable_input_is_reported_instead_of_panicking` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `canonical_serialization` | `EXEC-ec85794-07783-134958` | `the_contract_deliberately_omits_the_lifecycle_status` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `canonical_serialization` | `EXEC-ec85794-07783-134958` | `the_contract_projects_and_reads_back_without_losing_a_section` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `canonical_serialization` | `EXEC-ec85794-07783-134958` | `key_order_does_not_change_the_canonical_text_or_digest` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `canonical_serialization` | `EXEC-ec85794-07783-134958` | `null_is_kept_as_an_explicit_value_rather_than_dropped` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `canonical_serialization` | `EXEC-ec85794-07783-134958` | `the_canonical_text_is_stable_json_that_reads_back_identically` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `canonical_serialization` | `EXEC-ec85794-07783-134958` | `unicode_and_escapes_survive_the_digest_without_normalization_drift` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `canonical_serialization` | `EXEC-ec85794-07783-134958` | `digesting_a_fifty_thousand_element_document_stays_well_inside_the_budget` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `a_type_replacement_breaks_both_directions` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `an_unjudgeable_change_accumulates_into_unknown` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `adding_an_optional_property_is_backward_compatible` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `a_plan_never_crosses_schema_identities_or_repeats_a_version` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `a_migration_plan_carries_all_five_elements` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `identical_definitions_are_compatible_and_produce_no_changes` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `the_level_vocabulary_is_exactly_the_four_documented_values` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `definitions_of_different_identity_are_never_judged_compatible` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `dropping_an_enum_candidate_is_a_tightening_not_a_neutral_edit` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `migration_checks_that_the_revision_matches_the_planned_source` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `making_an_optional_field_required_breaks_backward_readers_only` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `migration_refuses_to_run_on_breaking_or_unknown_assessments` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `compatibility_and_migration` | `EXEC-ec85794-07783-134958` | `migration_produces_a_new_revision_and_leaves_the_source_untouched` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `a_broken_document_halts_at_syntax_and_the_rest_are_marked_not_executed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `a_non_object_root_fails_the_basic_structure_stage` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `malformed_sources_are_all_reported_as_definition_problems` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `a_carrier_of_the_wrong_dialect_cannot_be_constructed_let_alone_loaded` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `without_a_binding_the_later_stages_are_not_executed_rather_than_passed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `parsing_success_is_never_validation_success` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `reference_candidates_are_collected_without_being_resolved` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `the_five_parse_stages_are_recorded_in_order_each_with_an_outcome` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `external_input_cannot_claim_a_published_status` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `the_loaded_contract_round_trips_to_the_same_wire_shape` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `loader_and_parser` | `EXEC-ec85794-07783-134958` | `loading_keeps_the_digest_and_byte_count_of_the_exact_input` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `reference_resolution` | `EXEC-ec85794-07783-134958` | `the_five_questions_have_five_distinct_answers` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `reference_resolution` | `EXEC-ec85794-07783-134958` | `the_empty_directory_resolves_nothing_yet_reports_no_panic` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `reference_resolution` | `EXEC-ec85794-07783-134958` | `cross_workspace_references_need_an_explicit_grant` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `reference_resolution` | `EXEC-ec85794-07783-134958` | `a_missing_pinned_revision_is_reported_as_version_unavailable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `reference_resolution` | `EXEC-ec85794-07783-134958` | `only_model_and_schema_references_are_supported_in_stage_one` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `reference_resolution` | `EXEC-ec85794-07783-134958` | `missing_target_and_denied_access_are_different_facts` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `reference_resolution` | `EXEC-ec85794-07783-134958` | `a_cycle_in_the_reference_chain_is_detected_before_existence` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `reference_resolution` | `EXEC-ec85794-07783-134958` | `a_pinned_reference_resolves_to_a_target_carrying_kind_and_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `reference_resolution` | `EXEC-ec85794-07783-134958` | `unpinned_or_unparsable_references_are_refused_at_parse_time` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-ec85794-07783-134958` | `name_length_and_shape_are_enforced_at_construction` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-ec85794-07783-134958` | `every_illegal_transition_is_refused_and_leaves_the_state_untouched` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-ec85794-07783-134958` | `the_status_vocabulary_is_exactly_the_five_documented_states` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-ec85794-07783-134958` | `published_definitions_are_reachable_only_through_the_documented_path` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-ec85794-07783-134958` | `duplicate_keys_across_the_four_sections_are_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-ec85794-07783-134958` | `publishing_guards_mutation_and_revise_keeps_the_old_version_resolvable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-ec85794-07783-134958` | `renaming_and_version_bump_never_change_the_schema_identity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-ec85794-07783-134958` | `an_empty_carrier_is_refused_as_a_definition_not_as_a_validation_issue` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-ec85794-07783-134958` | `a_carrier_declaring_the_wrong_dialect_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_definition_lifecycle` | `EXEC-ec85794-07783-134958` | `a_published_definition_still_validates_the_same_instance_after_revise` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-ec85794-07783-134958` | `an_empty_resolver_reports_the_same_shape_as_a_missing_version` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-ec85794-07783-134958` | `latest_is_not_a_version_label_and_never_selects_the_newest` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-ec85794-07783-134958` | `a_draft_definition_can_be_resolved_but_is_flagged_as_not_publishable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-ec85794-07783-134958` | `a_missing_version_fails_loudly_instead_of_falling_back` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-ec85794-07783-134958` | `resolution_is_a_pure_function_of_the_pinned_coordinate` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-ec85794-07783-134958` | `an_unregistered_schema_identity_is_distinct_from_an_unusable_version` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-ec85794-07783-134958` | `republishing_over_an_existing_coordinate_is_refused` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `schema_resolver_discipline` | `EXEC-ec85794-07783-134958` | `the_resolver_never_makes_compatibility_claims` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-ec85794-07783-134958` | `display_text_rules_agree_on_every_probe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-ec85794-07783-134958` | `dotted_key_rules_agree_on_every_probe` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `text_rules_do_not_drift_between_model_and_schema` | `EXEC-ec85794-07783-134958` | `long_text_rules_agree_except_for_the_documented_trim` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_extensibility` | `EXEC-ec85794-07783-134958` | `the_primitive_type_vocabulary_is_not_extended_by_special_cases` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_extensibility` | `EXEC-ec85794-07783-134958` | `an_extension_type_can_carry_constraints_and_be_registered_as_a_schema` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_extensibility` | `EXEC-ec85794-07783-134958` | `core_code_holds_no_branch_on_business_type_keys` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_extensibility` | `EXEC-ec85794-07783-134958` | `a_domain_type_never_seen_in_the_core_passes_resolution_and_validation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_system_p0` | `EXEC-ec85794-07783-134958` | `every_primitive_type_declares_its_own_shape_rule` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_system_p0` | `EXEC-ec85794-07783-134958` | `shape_matching_respects_the_ten_types_without_judging_content` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_system_p0` | `EXEC-ec85794-07783-134958` | `the_vocabulary_is_exactly_the_ten_p0_types` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_system_p0` | `EXEC-ec85794-07783-134958` | `the_uncovered_type_vocabularies_are_rejected_not_approximated` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_system_p0` | `EXEC-ec85794-07783-134958` | `a_named_type_must_carry_the_declaration_its_base_requires` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_system_p0` | `EXEC-ec85794-07783-134958` | `unresolved_named_references_are_closed_out_at_the_registry` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_system_p0` | `EXEC-ec85794-07783-134958` | `a_registry_key_never_collides_with_a_primitive_type_name` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_system_p0` | `EXEC-ec85794-07783-134958` | `all_ten_types_resolve_a_matching_instance_without_issues` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_system_p0` | `EXEC-ec85794-07783-134958` | `the_six_recognitions_of_section_7_2_each_produce_a_located_issue` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `type_system_p0` | `EXEC-ec85794-07783-134958` | `field_identity_survives_a_rename_inside_the_same_schema` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `a_bad_carrier_degrades_the_structural_layer_instead_of_falsifying_it` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `parsing_and_validation_stay_separate_concerns` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `every_issue_carries_the_six_documented_rule_elements` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `a_missing_root_type_marks_the_declared_type_check_unexecuted_not_passed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `all_four_layers_are_always_reported_and_each_has_an_explicit_status` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `machine_constraints_are_counted_as_executed_checks_and_located` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `fail_fast_stops_the_remaining_rules_and_records_them_as_skipped` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `an_unexecuted_layer_is_never_reported_as_passed` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `pattern_constraints_are_declared_unexecutable_instead_of_passing` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `the_engine_records_which_engine_decided_the_structural_layer` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `structural_failure_wins_over_an_unexecuted_layer` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `the_result_is_bound_to_a_revision_and_keeps_timestamp_order` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validation_engine_layers` | `EXEC-ec85794-07783-134958` | `the_reference_layer_executes_only_when_a_resolver_is_wired_in` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-ec85794-07783-134958` | `the_engine_type_never_leaks_into_the_domain_vocabulary` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-ec85794-07783-134958` | `an_unusable_carrier_degrades_to_not_executed_through_the_prepare_channel` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-ec85794-07783-134958` | `a_second_implementation_can_be_injected_without_touching_the_crate` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-ec85794-07783-134958` | `other_layers_keep_running_when_the_structural_engine_is_swapped` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `validator_engine_substitution` | `EXEC-ec85794-07783-134958` | `the_same_instance_can_pass_one_engine_and_fail_another` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `migrations::tests::migration_table_is_strictly_increasing_and_starts_at_one` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `migrations::tests::checksum_is_stable_and_sixty_four_hex_chars` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `content::tests::missing_object_is_none_not_error` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `pragma::tests::already_matching_pragmas_are_skipped` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `pragma::tests::busy_timeout_is_issued_before_journal_mode` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `content::tests::digest_mismatch_is_refused_before_write` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `pragma::tests::synchronous_off_is_only_available_via_the_test_baseline` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `migrations::tests::init_script_creates_every_specified_table_and_six_unique_indexes` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `migrations::tests::applying_to_fresh_database_reaches_latest_version` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `migrations::tests::reapplication_is_idempotent` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `migrations::tests::tampered_script_is_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `store::tests::unparsable_column_values_become_integrity_errors` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `content::tests::two_char_bucket_and_round_trip` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `content::tests::same_digest_different_bytes_is_integrity_violation` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `store::tests::test_off_baseline_is_the_only_way_to_get_synchronous_off` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `store::tests::opening_creates_layout_and_applies_baseline` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `units` | `EXEC-ec85794-07783-134958` | `store::tests::reopening_an_existing_database_does_not_reapply_migrations` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `conformance` | `EXEC-ec85794-07783-134958` | `sqlite_conforms_create_and_read` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `conformance` | `EXEC-ec85794-07783-134958` | `sqlite_conforms_revision_immutability` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `conformance` | `EXEC-ec85794-07783-134958` | `sqlite_conforms_recover_is_noop_when_clean` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `conformance` | `EXEC-ec85794-07783-134958` | `sqlite_conforms_digest_verified_on_read` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `conformance` | `EXEC-ec85794-07783-134958` | `sqlite_conforms_row_version_cas` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `conformance` | `EXEC-ec85794-07783-134958` | `sqlite_conforms_revision_atomicity` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `conformance` | `EXEC-ec85794-07783-134958` | `sqlite_conforms_outbox_per_commit` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `conformance` | `EXEC-ec85794-07783-134958` | `sqlite_conforms_pagination_contract` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `conformance` | `EXEC-ec85794-07783-134958` | `sqlite_store_is_usable_through_the_port_only` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `conformance` | `EXEC-ec85794-07783-134958` | `sqlite_conforms_stale_cas_rejected` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-ec85794-07783-134958` | `duplicate_registration_is_idempotent_only_when_identical` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-ec85794-07783-134958` | `idempotency_key_lookup_finds_the_prior_record` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-ec85794-07783-134958` | `status_transition_is_guarded_in_the_ledger` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-ec85794-07783-134958` | `projection_drift_is_refused_rather_than_trusted` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-ec85794-07783-134958` | `listing_orders_and_pages` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-ec85794-07783-134958` | `registration_survives_reopen` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-ec85794-07783-134958` | `execution_record_round_trips_and_stays_queryable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-ec85794-07783-134958` | `evidence_links_execution_and_subject` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_capability_registry` | `EXEC-ec85794-07783-134958` | `terminal_execution_cannot_be_rewritten` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-ec85794-07783-134958` | `execution_records_are_queryable_by_key_correlation_and_capability` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-ec85794-07783-134958` | `execution_records_lock_after_terminal` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-ec85794-07783-134958` | `migration_ledger_is_idempotent_and_separated_from_business_versions` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-ec85794-07783-134958` | `evidence_registry_verifies_digest_and_links_subject` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-ec85794-07783-134958` | `reopen_reads_back_committed_facts` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-ec85794-07783-134958` | `backup_snapshot_is_self_consistent_and_refuses_overwrite` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_recovery` | `EXEC-ec85794-07783-134958` | `recover_classifies_the_three_crash_windows` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `pragma_baseline_is_applied_and_reported` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `crud_round_trip_and_filtered_query` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `schema_repository_guards_published_versions` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `baseline_freezes_member_revisions` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `stale_writer_loses_under_contention` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `revision_creation_leaves_no_half_done_asset` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `committed_revision_cannot_be_rewritten` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `failed_transaction_rolls_back_completely` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `trace_edges_are_idempotent_and_order_stable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `tampered_content_is_detected_not_silently_accepted` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `version_publish_rules_hold` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-storage-sqlite` | `sqlite_repository` | `EXEC-ec85794-07783-134958` | `validation_results_are_revision_bound_and_immutable` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `doc` | `EXEC-ec85794-07783-134958` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 24) - compile fail` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-kernel` | `doc` | `EXEC-ec85794-07783-134958` | `crates/modlattice-kernel/src/identity/mod.rs - identity (line 11) - compile fail` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `doc` | `EXEC-ec85794-07783-134958` | `crates/modlattice-model/src/baseline/model_baseline.rs - baseline::model_baseline::ModelBaseline (line 30) - compile fail` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `doc` | `EXEC-ec85794-07783-134958` | `crates/modlattice-model/src/revision/model_revision.rs - revision::model_revision::ModelRevision (line 40) - compile fail` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `doc` | `EXEC-ec85794-07783-134958` | `crates/modlattice-model/src/reference/model_reference.rs - reference::model_reference::ModelReference (line 66) - compile fail` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `doc` | `EXEC-ec85794-07783-134958` | `crates/modlattice-model/src/identity/model_id.rs - identity::model_id::ModelIdentity (line 36) - compile fail` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-model` | `doc` | `EXEC-ec85794-07783-134958` | `crates/modlattice-model/src/identity/model_id.rs - identity::model_id::ModelIdentity (line 46) - compile fail` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `doc` | `EXEC-ec85794-07783-134958` | `crates/modlattice-schema/src/definition/schema_identity.rs - definition::schema_identity (line 25) - compile fail` | OK | 2026-12-19T13:49:58Z | — |
| `ec85794` | `modlattice-schema` | `doc` | `EXEC-ec85794-07783-134958` | `crates/modlattice-schema/src/definition/schema_identity.rs - definition::schema_identity (line 17) - compile fail` | OK | 2026-12-19T13:49:58Z | — |

<!-- 以下为手工追加的出口对账；`evidence.py` 只生成上方逐条用例表，重跑会覆盖本块，须先备份 _raw/f6-acceptance.md。 -->
## F6 出口对账（MLT-IMPL-01 §7.6 六条 + MLT-IMPL-07 §16 四组与 §17 验收八条）

判定口径：只有「测试名 + 通过状态」或「可复跑命令输出」才算证据；文档写了但无证据的一律记为缺口。

证据规模（F6 新增 139 例，`cargo test --workspace` = **755 passed / 0 failed**，F5 收口时 616）：
`modlattice-capability` = **94 内联单测**（4 → 94，覆盖 definition / identity / registry / discovery /
handler / executor / execution / idempotency / error / status / permission 十一模块）
+ `registry_conformance.rs` **12 例**（§16 Registry 六项 × InMemory 与 Catalog 两后端）
+ `cap_executor_authorization.rs` **9 例**（§16 安全五项端到端）
+ `execution_status_contract.rs` **2 例**（F1 骨架期建的词表契约，锁定 ARCH-014 §8.1 十一态，F6 沿用为验收 7 证据）；
`modlattice-repository` = 37 内联（+3：第 11 端口 `CapabilityRegistryRepository` 对象安全与词表）；
`modlattice-storage-sqlite` = `sqlite_capability_registry.rs` **9 例**（真实文件库，零 Mock）；
`modlattice-runtime` = `integration.rs` **12 例** + `contract_validation.rs` **4 例** + `architecture.rs` 12 例；
`bash scripts/check.sh` 六项全绿（`_raw/f6-check.log`），`cargo doc --workspace --no-deps` 零告警。

### MLT-IMPL-01 §7.6（阶段 1 F6 出口，6 条）

| # | 验收项 | 证据 | 状态 |
|---|---|---|---|
| 1 | 能力可以注册和发现 | `registry_conformance.rs` 的 `*_registers_and_reads_back`（两后端）、`*_discovery_separates_namespace_and_category`、`*_version_resolution_never_guesses` → ok；SQLite 侧 `sqlite_capability_registry.rs::registration_survives_reopen`、`listing_orders_and_pages` → ok；跨 crate 侧 `integration.rs::registration_through_service_lands_in_sqlite`（经 `CapabilityRegistrationService` 登记后从 `CapabilityRegistryRepository` 端口读回逐字段对账）+ `discovery_and_linkage_share_one_registry_source` → ok | 通过 |
| 2 | 输入参数可以依据 Schema 校验 | `contract_validation.rs` 4 例：`engine_blocks_violations_the_structural_subset_misses`（同一契约、同一批输入，`StructuralValidator` 侧 5 次全部 `Succeeded` 并真的产生副作用，`SchemaContractValidator` 侧 5 次全部 `Rejected` + `SCHEMA_VALIDATION_FAILED` + Handler 0 调用）、`engine_and_structural_validator_agree_on_declared_structure`（已声明结构两侧结论一致，换引擎不回退）、`broken_contract_is_dependency_failure_not_caller_error`、`rejection_points_at_the_input_body`；执行器侧 `executor.rs::input_contract_violation_is_rejected_not_handler_failure`、`output_contract_violation_is_a_handler_failure_not_a_success` → ok | 通过 |
| 3 | 能力调用产生 Execution Record | `integration.rs::execution_through_application_service_succeeds_end_to_end`（`ExecutionRepository::get` 读回逐字段：状态/能力/版本/主体/关联/摘要/时间）+ `rejected_execution_is_recorded_without_handler_call`（被拒也留痕并带稳定码）+ `registration_and_execution_history_survive_reopen`（跨重启可查）→ ok | 通过 |
| 4 | 执行结果具有统一结构 | `execution.rs` 内联（`CapabilityExecutionResult` 构造守卫：`Succeeded` 必带 output+digest、`Rejected/Failed` 必带 error、复用结论必须指认既有 execution_id）+ `executor.rs::replay_returns_the_prior_conclusion_without_a_second_side_effect`、`reuse_without_a_digest_is_refused_instead_of_claiming_success`、`execution_success_is_not_business_success` → ok；库侧 `sqlite_capability_registry.rs::execution_record_round_trips_and_stays_queryable` → ok | 通过 |
| 5 | 错误具有稳定分类 | `error.rs` 内联（九类词表逐条转录 ARCH-006 §11.1 + `to_domain_error`/`from_domain_error` 往返保码）+ `execution_status_contract.rs::illegal_transition_carries_locatable_code`；§7.6 的错误分类始终经 `DomainError{category,code}` 上浮，测试断言见 `contract_validation.rs` 的 `ErrorCategory::Validation` / `ErrorCategory::Dependency` 与 `integration.rs::concurrent_same_key_calls_produce_exactly_one_side_effect` 的 `ErrorCategory::Conflict` → ok | 通过 |
| 6 | 适配器不能绕过统一执行入口 | `integration.rs::bypassing_the_executor_leaves_no_audit_trace`（直调 Handler：0 执行记录 / 0 证据 / `list_unfinished` 空；同一次业务动作走应用服务则三件俱全）+ `journal_reports_missing_record_as_dependency_failure`；结构侧由 `scripts/deps-check.py`（`modlattice-application` 无 storage/runtime 依赖，runtime 只在装配边表末位）与 `architecture.rs` 12 例守住 → ok | 通过 |

### MLT-IMPL-07 §16 四组 → 用例落点

| 组 | 条目 | 用例 |
|---|---|---|
| Registry | 能力正常注册 | `memory/catalog_registers_and_reads_back`、`sqlite::registration_survives_reopen` |
| Registry | 重复版本冲突 | `*_duplicate_version_conflicts_without_overwrite`、`sqlite::duplicate_registration_is_idempotent_only_when_identical` |
| Registry | 能力停用 | `*_disable_is_a_guarded_transition`、`sqlite::status_transition_is_guarded_in_the_ledger` |
| Registry | 版本解析 | `*_version_resolution_never_guesses`（不猜最新、缺版本不回退） |
| Registry | 不同类别能力发现 | `*_discovery_separates_namespace_and_category`、`sqlite::listing_orders_and_pages` |
| Registry | 非 ACTIVE 的发现与执行限制 | `*_non_active_capability_is_not_executable`、`executor.rs::capabilities_that_are_not_open_for_execution_are_rejected`、`asynchronous_capabilities_are_discoverable_but_not_executable_in_phase_one`、`sqlite::projection_drift_is_refused_rather_than_trusted` |
| Executor | 正常执行 | `success_walks_pending_authorized_running_and_records_evidence`（两段 CAS 轨迹 + 证据落账） |
| Executor | 输入契约失败 | `input_contract_violation_is_rejected_not_handler_failure` + `contract_validation.rs` 全部 4 例（引擎级差分） |
| Executor | Handler 不存在 | `missing_handler_is_rejected_instead_of_reported_as_handler_failure`、`handler_self_report_mismatch_is_rejected`、`assembly_refuses_to_run_without_authorizer_or_evidence` |
| Executor | 授权拒绝 | `authorization_denial_never_reaches_the_handler`、`deny_all_assembly_rejects_every_call_without_touching_the_handler` |
| Executor | 超时处理 | `handler_reported_timeout_becomes_timed_out` + `deadline_exhausted`（预算在开始前耗尽即拒，`ExecutionTimeout`） |
| Executor | 执行异常 | `handler_failure_is_recorded_as_failed_after_running`、`output_contract_violation_is_a_handler_failure_not_a_success`、`execution_success_is_not_business_success` |
| Executor | 终态不可重复修改 | `status.rs::terminal_states_have_no_successors`、`rejected_terminal_lock_reports_conflict`；库/端口侧 `sqlite::terminal_execution_cannot_be_rewritten`、`integration::terminal_state_cannot_be_reopened_through_the_journal` |
| Executor | 幂等键冲突 | `idempotency.rs::same_key_different_input_is_a_conflict_not_a_silent_reuse`、`in_flight_and_digestless_priors_are_conflicts`、`missing_key_does_not_get_misread_as_replay`；执行器侧 `same_key_with_different_input_conflicts_without_a_new_record`、`keyless_call_to_a_key_requiring_capability_is_refused` |
| Executor | 并发执行保护 | `integration.rs::concurrent_same_key_calls_produce_exactly_one_side_effect`（真实 SQLite，6 线程同键同输入 Barrier 起跑：成功者指认同一 `execution_id`、非复用受理恰 1 次、落败方一律 `Conflict`+`REVISION_CONFLICT`、Handler 只调 1 次、库里 1 条执行记录 + 1 条证据、`find_by_idempotency_key` 可回查）——该用例连跑 5 次无抖动 |
| 安全 | Agent 无 Delegation 拒绝 | `cap_executor_authorization::agent_without_delegation_is_rejected_and_never_reaches_the_handler`、`executor.rs::delegated_subject_without_delegation_is_rejected`、`permission.rs::delegated_subjects_are_refused_without_and_beyond_their_scope` |
| 安全 | Delegation 超范围拒绝 | `delegation_out_of_capability_scope_is_refused`、`delegation_beyond_risk_ceiling_resource_or_deadline_is_refused` |
| 安全 | 未授权主体不得执行高风险 | `high_risk_capability_requires_an_explicit_grant_record`、`revoked_grant_stops_authorizing`、`permission.rs::r3_requires_an_approval_ticket_not_just_a_grant`、`expired_and_out_of_scope_grants_do_not_pass`、`external_side_effects_never_take_the_low_risk_shortcut` |
| 安全 | 调用方不得伪造 ExecutionContext | `caller_cannot_forge_the_execution_context`、`executor.rs::forged_identity_fields_in_input_are_refused_before_the_contract`、`integration.rs::bypassing_the_executor_leaves_no_audit_trace`（伪造请求计数不上升） |
| 安全 | 敏感输入不无控制进日志 | `sensitive_input_never_reaches_persisted_or_loggable_surfaces`（脱敏只落摘要，`CapabilityInput::digest()` 与错误消息不含字段值） |
| 集成 | Registry 与 SQLite Adapter | `integration.rs::registration_through_service_lands_in_sqlite`、`state_transitions_are_persisted` + `sqlite_capability_registry.rs` 全 9 例 |
| 集成 | Executor 与 Application Service | `execution_through_application_service_succeeds_end_to_end`（三个应用服务为唯一入口，ADR-005） |
| 集成 | Execution Record 持久化 | 同上（读回库侧记录逐字段）+ `registration_and_execution_history_survive_reopen` |
| 集成 | 执行结果与 Evidence 关联 | `evidence_is_linked_to_the_execution_and_the_result`（证据摘要 = 输出摘要 = 规范化摘要三者一致；按执行与按模型两个查询维度同时命中） |

### MLT-IMPL-07 §17 验收八条

| # | 验收条件 | 证据 | 状态 |
|---|---|---|---|
| 1 | 至少实现一项真实模型领域 Capability | 契约、注册、发现、执行、记账五段链路已按 `model.revision.create` 打通（`integration.rs` 全部用例即走该标识），但 Handler 目前是测试替身 `CountingHandler`；**真实业务 Handler 落 F7**（`examples/taskflow` 内实现并接同一套装配） | 部分（显式登记，见缺口 1） |
| 2 | 注册、发现、执行均经过正式服务 | `integration.rs` 三个入口全部取 `modlattice-application` 的 `CapabilityRegistrationService` / `CapabilityDiscoveryService` / `CapabilityExecutionService`；`bypassing_the_executor_leaves_no_audit_trace` 给出反面对照 | 通过 |
| 3 | 所有执行都能关联 Execution ID | `execution.rs` 构造守卫 + `executor.rs` 全路径 `.with_execution(..)`；`evidence_is_linked_to_the_execution_and_the_result`、`sqlite::evidence_links_execution_and_subject`、`integration::idempotent_replay_reuses_the_recorded_execution`（复用结论仍指认既有 ID）→ ok | 通过 |
| 4 | 执行记录能够持久化和查询 | `sqlite::execution_record_round_trips_and_stays_queryable`、`idempotency_key_lookup_finds_the_prior_record`、`integration::registration_and_execution_history_survive_reopen`（含 `list_unfinished` 恢复视图与库位落点 `repo.db` 断言）→ ok | 通过 |
| 5 | 授权失败不会进入 Handler | `authorization_denial_never_reaches_the_handler`（单元）+ `rejected_execution_is_recorded_without_handler_call`（真实 SQLite：`calls==0`、0 证据、`output_digest` 为 `None`）+ `deny_all_assembly_rejects_every_call_without_touching_the_handler` → ok | 通过 |
| 6 | MCP、CLI 等适配器不能绕过 Executor | `bypassing_the_executor_leaves_no_audit_trace` + `deps-check.py`（阶段 1 无协议 crate；未来适配器只能依赖 `modlattice-application`）+ `architecture.rs` 12 例 | 通过 |
| 7 | 关键状态迁移具有测试覆盖 | `status.rs` 4 例 + `execution_status_contract.rs` 2 例（十一态词表恰为 11、不自造第四套）+ `registry_conformance::*_disable_is_a_guarded_transition`（能力状态机）+ `integration::state_transitions_are_persisted`（迁移落库）+ `terminal_state_cannot_be_reopened_through_the_journal` | 通过 |
| 8 | 不以 Mock 测试代替真实 SQLite 集成测试 | 全部 25 例跨 crate 用例（`integration.rs` 12 + `contract_validation.rs` 4 + `sqlite_capability_registry.rs` 9）均 `SqliteStore::open` 真实文件库；`capability/tests/` 里的内存替身只用于端口语义，未替代任何一条 §16 集成项 | 通过 |

### 计划 §F6 交付清单 → 落点

| 计划项 | 落点 | 证据 |
|---|---|---|
| 九模块（IMPL-07 §12） | `modlattice-capability/src/` 实为 11 个模块：`definition/identity/registry/discovery/handler/executor/execution/idempotency/error` + 独立成文的 `status`（十一态词表）与 `permission`（授权判定表） | 内联 94 例 |
| `runtime/capability/{handler_resolver,execution_coordinator}` | 两文件在位，另**新增第三文件** `contract_validator.rs`（见取舍 5） | `integration.rs` 12 + `contract_validation.rs` 4 |
| `application/capability/{registration,discovery,execution}_service.rs` | 三服务在位并导出（`mod.rs`） | `integration.rs` 全部用例以此为入口 |
| 同步 trait（ADR-016 落地，替换 IMPL-07 §5/§13 async 形状） | `CapabilityHandler`（`capability_id`/`handler_id`/`execute`）、`CapabilityRegistry`（register/discover/resolve）、`CapabilityExecutor`（execute）全同步 + `Send + Sync` | `scripts/deps-check.py` 末行结论「核心链无 async/DB/协议依赖」（逐 crate 扫 `tokio`/`async-trait` 等标识）+ `architecture.rs::kernel_source_contains_no_infrastructure_identifiers`、`domain_crates_do_not_depend_on_infrastructure` | 
| Executor 固定流水线 | `executor.rs::execute` 十一步：解析契约 → 幂等预检 → 受理落库 → 前置检查（含输入契约、Handler 对账）→ 授权 → Pending→Authorized→Running → Handler → 输出契约 → 终态 → 证据 | `success_walks_pending_authorized_running_and_records_evidence` 断言轨迹顺序 |
| 授权失败 → REJECTED 且伪装成 Handler 失败被禁止 | `prechecks`/`authorize` 失败统一走 `reject()`（`error_code` 落库、`output_digest: None`、终态 Rejected） | `authorized_denied_never_becomes_handler_failure`、`input_contract_violation_is_rejected_not_handler_failure` |
| 十一态 + 终态锁定 + 再次执行新建 Execution | `status.rs` + `execution_coordinator.rs`（CAS 推进）+ `sqlite` 侧终态拒写 | 上表验收 7 各行 |
| `PermissionCheckPort` + `PolicyGate`（R0/R1 放行、R2/R3 需显式记录，Delegation 缺失即拒） | `permission.rs` | `permission.rs` 7 例 + `cap_executor_authorization.rs` 9 例 |
| 幂等 `NONE/REQUEST_KEY/NATURAL_KEY` + 同键不同输入不静默复用 | `idempotency.rs::decide` | `idempotency.rs` 6 例 + 执行器 4 例 + `integration` 2 例 |
| `ExecutionContext` 由 Executor 侧构造、请求体不得携带身份 | `handler.rs::RESERVED_INPUT_KEYS`（19 个键黑名单）+ `executor.rs` 4.5 前置 | `forged_identity_field` 相关 3 例 |
| `ExecutionRecord` 落库可查询（F5 记为 16 字段） | `execution_repository.rs` + `sqlite::execution_record_round_trips_and_stays_queryable` | 逐字段断言见 `integration.rs` |
| repository 第 11 端口 + storage-sqlite registry_store（§15 P0-11） | `repository/src/capability_repository.rs`、`storage-sqlite/src/registry_store.rs` | repository 内联 +3、`sqlite_capability_registry.rs` 9 例 |
| R-3 处置：`model.revision.create`、`model.discover` 登记为实施专用能力 | `docs/decisions/capability-mapping.md`；`CapabilityProvenance::ImplementationOnly` | `definition.rs` 内联（专用能力不得冒充矩阵编号）+ `integration.rs` 夹具即用它 |

### 设计取舍与本轮事实修正（有据可查，非静默省略）

1. **`is_unique_violation` 原先把外键违反也当成唯一冲突**（真实缺陷，测试逼出）：`rusqlite` 的 `SQLiteErrorCode::Error` 下细分码不体现在主码里，导致 `capability_registrations` 外键失败被误判为 `AlreadyExists`，注册表把「引用不存在」说成「版本已存在」。修法是在主码之外读扩展码并只对 `PRIMARYKEY(1555)/UNIQUE(2067)/ROWID(2579)` 三类返回真。
2. **并发抢键时记账链路会断裂**（真实缺陷，`concurrent_same_key_calls_...` 逼出）：`ExecutionCoordinator::begin` 的 `AlreadyExists` 分支一律 `require(execution_id)` 读回自己的记录，而并发落败方拿到的 `execution_id` 属于**另一条**执行，读回 `None` → 被报成 `DependencyUnavailable`。现按「同 id 重放 / 他人抢占 / 读回失败」三分支处理，抢占显式给出 `Conflict` + `REVISION_CONFLICT`。
3. **并发落败方的错误分类曾会分裂成两种**（改实现而非改测试）：若直接 `lift(RepositoryError::AlreadyExists)`，它会经 `BUSINESS_RULE_VIOLATION → DomainRuleViolation → ErrorCategory::Validation`，与幂等预检路径给出的 `Conflict` 自相矛盾。同一种竞争结果必须只有一个分类，故在装配层显式构造 `Conflict`。
4. **`RegisteredCapability::is_enabled()` 不等于「对外可用」**（我一度写反测试）：§4.3 语义是「仅 `DISABLED` 关闭对外提供」，`DRAFT` 返回真。因此「DRAFT 不对外」的证据改用发现视图：`discover()` 为空、`discover_audit()` 可见但 `availability.discoverable == false`、`executable == false`、`blocked_reason` 含 `DRAFT`。端口投影位与业务状态闸门是两件事，已在类型文档写明。
5. **验收 2 原先只有结构级子集证据**（口径问题，非代码问题）：`StructuralValidator` 只查 `type`/顶层 `required`/一层 `properties.type`，用它冒充「依据 Schema 校验」违反 IMPL-05 §9「未执行的检查不得记为通过」。处置是落地 ADR-018 预留的 `contracts(..)` 接入点：新增 `SchemaContractValidator` 委托 `modlattice-schema::JsonSchemaValidator`，并把 `integration.rs` 的装配切到引擎版；差分（子集放行 / 引擎拦下）由 `contract_validation.rs` 固定为回归证据。**未削弱任何既有断言**。
6. **契约缺陷与输入违规分属两类**：Schema 自身编译失败报 `DependencyUnavailable` + `RESOURCE_UNAVAILABLE` + 定位 `$.schema`（登记方的错），实例不符才报 `SchemaValidationFailed`（调用方的错）；后者才进 `/input/...`。混用会让调用方去改输入而问题在定义里。
7. **`modlattice-runtime` 新增 `serde_json` 为正式依赖**：`ContractValidator` 端口的签名即 `&serde_json::Value`，装配层实现它就绕不开该类型；`deps-check.py` 的 runtime 外部清单随之登记，不是「顺手多引」。
8. **阶段 1 的超时/取消只做可判定部分**：同步执行无法抢占已启动的 Handler，故只做「未开始可取消」（`cancellation_before_start_is_recorded_as_rejected_not_cancelled`）与 Handler 自报超时上抛（`handler_reported_timeout_becomes_timed_out`）；协作式取消与外部 `CancellationSignal` 投递属 P1，端口 `CancellationSignal` 已预留并有 `cancelled()` 夹具覆盖。
9. **不引入 ARCH-011 §7.3 第四套状态词表（R-1 未裁决）**：`status.rs::status_vocabulary_is_reused_not_invented` + `execution_status_contract::public_vocabulary_exposes_exactly_eleven_states` 把这一点钉成断言，防后续阶段悄悄加分支。
10. **能力目录（catalog）后端与内存后端跑同一套 conformance**：`registry_conformance.rs` 的六项 × 两后端 = 12 例共用同一批断言体，避免「SQLite 侧只测happy path」；`persistent_registry` 是唯一推荐构造路径，`CapabilityRegistry` 装箱自 `Arc<dyn CapabilityRegistryRepository>`。

### 已知缺口（不在 F6 关闭）

1. **§17 验收 1 的「真实模型领域 Capability」只完成到契约与链路，Handler 是替身**：真实 `model.revision.create` / `taskflow.*` 业务 Handler 与七个应用服务用例在 F7 `examples/taskflow` 落地，届时 `integration.rs` 的装配形状可直接复用。
2. **异步/长任务能力可发现但不可执行**：`asynchronous_capabilities_are_discoverable_but_not_executable_in_phase_one` 明确拒绝，执行侧异步留阶段 3（ADR-016 分层）。
3. **真实 RBAC+ABAC 与 Delegation 签发未建**：`PolicyGate` 是内置最小策略（`grant_matching_is_deliberately_minimal` 自证其克制），权限体系属阶段 6（ARCH-012）；阶段 1 不自造权限控制台。
4. **Outbox 仍只有投递标记，无投递器**：F5 缺口 6 延续，能力执行写出的 Outbox 记录尚无消费者。
5. **`capability_definitions/registrations` 表用 JSON payload 列**：结构约束在领域侧构造校验完成，未落第二套 Schema 表；`contract` 演进（同一能力多版本契约并存的历史查询）只做了 `list_versions`，未做差异比较。
6. **幂等只覆盖同进程真实并发**：跨进程/多实例的键争用未测（同 F5 缺口 1）；`NATURAL_KEY` 策略有决策表用例，但真实业务自然键（如 `(model_id, revision_number)`）到 F7 才有生产者。
7. **执行超时不可强制中断已启动 Handler**：见取舍 8，`TIMED_OUT` 目前只能由 Handler 自报或预算前置判定产生，协作式取消留 P1。
