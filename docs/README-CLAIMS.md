# README claims census for `webhostant`

Every behavioural claim in `README.md`, with the test or doctest that pins it (or the lack of one). Status words: `tested`, `weak`, `untested`, `needs-runner`.
Made by reading `README.md` and the tests (src/*.rs `#[cfg(test)]` modules, tests/*.rs, README doctests) at branch `lane/census-2026-12-25`, HEAD `3ac247f799774ced9831b0e20f17f5e8203d2741`.
`tested` means "read, not mutation-checked": the test's assertions were read and would fail if the claim were false, but no test was shown to fail by hand.

Key. Test names are `file::test_fn`. "README doctest Ln" is the code block that opens at `README.md` line n; `src/lib.rs` includes the README, so rustdoc runs it (CI runs `cargo test --all-features`, so the feature-gated blocks run too; I did not run cargo, so rustdoc's own `src/lib.rs - (line M)` name for each block is not looked up). Blocks marked `no_run` are compiled, not run: they pin names and signatures only. Provenance claims ("shapes come from Render's published API description") and facts about outside systems are not behaviour of this crate and have no row, except where noted. A claim is `weak` when the cited test passes even if the claim is false; the clause after the test names says why.

| # | claim (README section) | test or doctest | status |
|---|---|---|---|
| | **Opening** | | |
| 1 | "every operation is `Unverified` until opted in" (intro) | `src/cloudflare.rs::restore_is_unverified_until_trusted`, `bind_domain_is_no_without_rest_and_unverified_until_trusted`, `an_untrusted_adapter_refuses_to_plan`; weak: only Restore, BindDomain and Create are asserted, not every `Op` | weak |
| 2 | "A code change is deployed only when you name it with `AppManifest::code_version`" (intro, Cloudflare) | `src/host.rs::a_code_only_change_is_planned_and_an_unrecordable_name_is_refused`, `without_a_code_version_a_changed_code_gives_an_empty_plan` | tested |
| | **Add it** | | |
| 3 | "only a `0.0.0` placeholder is there" on crates.io (Add it) | none; a fact about crates.io | untested (hand check 2026-12-27: crates.io API shows `webhostant` 0.0.0 only (1 version); a fact about the registry, so no test can hold it) |
| 4 | "edition 2024", "declares Rust 1.95 as its minimum", "built and tested with Rust 1.100.1" (Add it) | `tests/repo_claims.rs::the_readme_edition_and_minimum_rust_are_the_ones_cargo_toml_declares` (edition and 1.95 only; "built and tested with 1.100.1" is not pinned) (hand-broken: kb16b) | weak |
| 5 | "compiles a TLS stack for its health probe" (Add it) | `src/probe.rs::the_default_refuses_a_loopback_address_that_would_answer`; weak: no test completes a TLS handshake through `HealthProbe` | weak |
| | **Try it with no account** | | |
| 6 | whole `src/main.rs` builds and runs: `plan`, `apply`, `read_back.healthy` is true (Try it) | README doctest L17 (runs; asserts `applied.read_back.healthy`) | tested |
| 7 | `plan` "changes nothing: shows what would change" (Try it) | `src/conformance.rs::acting_during_plan_is_caught` (check "plan is inert", on the fake); `a_correct_target_passes_every_check`; `src/cloudflare.rs::the_conformance_suite_passes_against_the_fake_wrangler` | tested |
| 8 | "secrets appear by name only" in the plan (Try it) | `src/host.rs::the_plan_text_names_a_secret_and_never_shows_a_value` | tested |
| 9 | "`Ok` means the target's own state matched the plan, not just that a command returned" (Try it) | `src/host.rs::a_delete_the_host_ignores_is_a_read_back_mismatch`; `src/conformance.rs::a_silent_noop_is_caught`, `a_host_that_loses_state_after_the_read_back_fails_the_re_plans` | tested |
| 10 | the program prints exactly `create my-app` / `set BASE_URL = ...` / `set secret API_TOKEN (value not shown)` / `applied 3 steps; healthy` (Try it, `text` block) | `src/host.rs::the_try_it_program_prints_the_text_the_readme_shows_and_applies_three_steps` (asserts the whole plan text and `steps_applied == 3`; hand-broken: kb13) | tested |
| 11 | the `DATA:` line is first and says whether data can follow a rollback is "NOT KNOWN" until you say (Try it) | `src/host.rs::plain_plan_says_not_known_and_prints_a_data_line_first` (asserts prefix `DATA: ` and `Unknown`, not the exact sentence) | tested |
| 12 | `AppManifest::migrations(..)` + `Host::plan_release(..)` change that answer (Try it) | `src/host.rs::each_policy_and_release_gives_its_one_statement`, `a_refusing_migration_never_prints_follows`, `an_approved_plan_with_the_warning_edited_away_is_refused` | tested |
| | **Put it on Cloudflare Workers** | | |
| 13 | the `CloudflareTarget` program compiles: `HealthProbe::into_probe`, `ProcessRunner::default()`, `trust_operations`, `apply_approved`, `EnvSecrets::new()`, `RollbackPoint::app_id()` (Cloudflare) | README doctest L54 (`no_run`: compile only) | tested |
| 14 | "Nothing is trusted by default: a plan that needs an `Unverified` operation fails with `Error::Unsupported`" (Cloudflare) | `src/cloudflare.rs::an_untrusted_adapter_refuses_to_plan` (asserts `Unsupported { op: Create }`); `src/render_target.rs::an_untrusted_adapter_refuses_to_plan`; `src/local_target.rs::secrets_and_domains_are_declared_no_and_reading_the_certificate_needs_trust` | tested |
| 15 | `wrangler` on PATH "(checked with 4.141.0)" (Cloudflare) | `src/cloudflare.rs::real_wrangler_accepts_the_deploy_arguments_in_a_dry_run` runs whatever wrangler is installed; weak: the version is not asserted anywhere | weak |
| 16 | logged in with `wrangler login`, or `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` (Cloudflare) | `tests/real_cloudflare.rs::real_cloudflare_create_setting_secret_delete_restore_and_cleanup` (real account only, gated on `WEBHOSTANT_REAL_TARGET=1`) | needs-runner |
| 17 | the health URL `https://{app}.<subdomain>.workers.dev/health` is the one probed (Cloudflare) | `tests/real_cloudflare.rs::real_cloudflare_create_setting_secret_delete_restore_and_cleanup` | needs-runner |
| 18 | "Your app should answer `200` on a health path" (Cloudflare) | `src/probe.rs::a_200_is_healthy`, `a_500_is_not_healthy`, `a_redirect_is_seen_not_followed` | tested |
| 19 | "Containers also need Docker" (Cloudflare) | `src/preflight.rs::docker_missing_or_stopped_blocks_a_container`, `container_scopes_are_asked_only_for_a_container` | tested |
| 20 | "a container deploy is **unproven**" (intro, Cloudflare) | none: no test deploys a container (the real test has no container) | untested (reason: the claim is that nothing was tried; the first container deploy needs a real account and [ASK] to the PM, so it waits on that run) |
| 21 | "WebHostAnt passes the app id to `wrangler` as `--name`" (Cloudflare, Names) | `src/cloudflare.rs::real_wrangler_accepts_the_deploy_arguments_in_a_dry_run`; weak: the dry run passes the config's own name, so it passes with `--name` removed | weak |
| 22 | "Every deploy passes `--keep-vars`" (Cloudflare, `vars`) | same test; weak: wrangler accepts the call with or without the flag, and no fake asserts it | weak |
| 23 | a config `vars` entry named like a setting comes back on a later deploy ("reasoned from those rules, not tried") (Cloudflare, `vars`) | none: the README itself says it was not tried | untested (reason: the README says this was reasoned, not tried; a test needs a real account `vars` round trip, so it waits on the runner/[ASK]) |
| 24 | "A plan never removes a variable it does not name" (Cloudflare, `vars`) | `src/host.rs::untested_row_tests::a_setting_the_manifest_does_not_name_is_never_removed_by_a_plan` (hand-broken: kb15) | tested |
| 25 | "WebHostAnt does not read your code" (Cloudflare) | none; Hand check 2026-12-26 at f58f5b1 (not a test): grep of read_to_string, fs::read(, File::open in src/cloudflare.rs, host.rs, probe.rs finds nothing; the same pattern finds two uses in tests/real_cloudflare.rs | untested |
| 26 | with `code_version` and `Op::DeployCode` trusted, a plan redeploys when the Worker records another name (Cloudflare) | `src/host.rs::a_code_only_change_is_planned_and_an_unrecordable_name_is_refused`; `src/cloudflare.rs::the_conformance_suite_passes_against_the_fake_wrangler` (DeployCode trusted; the suite reads `code_version` back); `src/conformance.rs::code_that_is_never_recorded_is_caught` | tested |
| 27 | the recorded name lives in the plain var `WEBHOSTANT_CODE` (Cloudflare) | row 26 tests; weak: the same constant `CODE_MARKER` is used on both sides, so renaming it passes | weak |
| 28 | "Without a `code_version`, code is uploaded only by a step that creates the Worker or changes a setting" (Cloudflare) | `src/cloudflare.rs::a_deploy_is_waited_for_when_asked_and_a_secret_put_is_not` shows a secret put does not deploy; weak: the fake wrangler does not model code, so nothing shows what a deploy uploads | weak |
| 29 | "Render and the local target do not support this operation" (DeployCode) (Cloudflare) | `src/render_target.rs::a_deploy_code_step_is_refused_and_changes_nothing`, `restore_and_read_tls_are_unverified_until_trusted_and_delete_secret_is_not_claimed`; `src/local_target.rs::secrets_and_domains_are_declared_no_and_reading_the_certificate_needs_trust` | tested |
| 30 | "A plan that deletes a secret also needs `Op::DeleteSecret` trusted" (Cloudflare) | `src/cloudflare.rs::a_plan_that_deletes_a_secret_is_refused_while_delete_secret_is_not_trusted` (hand-broken: kb15) | tested |
| 31 | `RollbackPoint::to_json` / `from_json` carry a point to a later host; "tested with the fake target only" (Keeping a rollback point) | `tests/rollback_point.rs::a_kept_point_rolls_back_from_a_new_host` (fake target) | tested |
| 32 | a point "holds setting values and secret names, never secret values" (Keeping a rollback point) | `tests/rollback_point.rs::a_kept_point_rolls_back_from_a_new_host` (asserts the JSON lacks the value); `src/host.rs::a_rollback_point_with_a_bad_setting_name_is_refused` (shows `BASE_URL` in the JSON) | tested |
| 33 | "is not signed" (Keeping a rollback point) | `src/host.rs::a_rollback_point_is_not_signed_so_an_edited_one_loads_and_says_what_was_edited` | tested |
| 34 | text that is not a point is `Error::InvalidRollbackPoint` (Keeping a rollback point) | `tests/rollback_point.rs::text_that_is_not_a_point_is_refused` (six damaged texts); `src/host.rs::a_rollback_point_with_a_bad_setting_name_is_refused` | tested |
| 35 | a loaded point whose app did not exist "does nothing until you call `allow_delete`" (Keeping a rollback point) | `tests/rollback_point.rs::a_kept_point_that_would_delete_the_app_needs_consent` | tested |
| 36 | `host.rollback(&point)` undoes the apply: settings and secret names go back to the snapshot (Cloudflare) | `src/cloudflare.rs::rolling_back_returns_settings_and_secret_names_to_the_snapshot`; `tests/rollback_point.rs::a_kept_point_rolls_back_from_a_new_host` | tested |
| 37 | `Host::rollback` "answers `Rollback::Restored` only after reading the host back" (Cloudflare) | `src/conformance.rs::a_restore_that_does_nothing_reads_back_as_unknown`, `a_restore_that_does_nothing_is_caught`; `src/cloudflare.rs::rolling_back_returns_settings_and_secret_names_to_the_snapshot` | tested |
| 38 | a rollback does not undo "data in a store" (Cloudflare) | none;  Hand check 2026-12-26 at 9ae7bbf (not a test): `Snapshot` (src/target.rs) holds `existed`, `observed` (settings, secret names) and an adapter handle, with no data field, so a restore has nothing of a data store to put back; control: the same struct does hold the settings and secret names it claims | untested |
| 39 | a rollback does not undo "a secret's old value" (Cloudflare) | `src/host.rs::a_secret_deleted_by_the_apply_cannot_be_put_back_so_the_rollback_says_unknown` | tested |
| 40 | a rollback does not undo "domain bindings" (Cloudflare) | `src/host.rs::the_rollback_read_back_does_not_compare_domains` | tested |
| 41 | a rollback does not undo "(unverified) a container's image or instances" (Cloudflare) | none | untested |
| 42 | "A Worker that WebHostAnt did not create is `Error::NotOurs` and is never overwritten" (Cloudflare) | `src/cloudflare.rs::the_conformance_suite_passes_against_the_fake_wrangler` (HoldsOtherApp), `rolling_back_a_first_deploy_deletes_only_a_worker_that_is_ours` (asserts `NotOurs` and no `delete` call); `src/conformance.rs::overwriting_an_app_that_is_not_ours_is_caught` | tested |
| 43 | `CloudflareTarget::with_ready_wait` waits for a container after a deploy (Cloudflare) | `src/cloudflare.rs::a_deploy_is_waited_for_when_asked_and_a_secret_put_is_not`, `a_deploy_whose_app_never_comes_up_fails_the_step` | tested |
| 44 | "A container needs minutes before it answers" (Cloudflare) | none; a fact about Cloudflare (`src/probe.rs::a_container_that_comes_up_late_is_waited_for_and_every_answer_is_kept` tests the waiting helper only) | untested (reason: the waiting is Cloudflare behaviour, observable only on a real container deploy; the helper test covers our side only) |
| 45 | `cargo run --example preflight` "checks your machine" (Cloudflare) | `src/preflight.rs::a_ready_machine_passes_every_check`, `not_logged_in_and_no_wrangler_block`, `a_missing_scope_is_named_and_blocks`; weak: the library logic is tested with fakes, the example's `main` is only compiled by `cargo test --all-targets`, never run | weak |
| 46 | `cargo run --example deploy -- <flags>` and "its flags are described at the top of `examples/deploy.rs`" (Cloudflare) | `tests/repo_claims.rs::every_flag_the_deploy_example_takes_is_described_at_the_top_of_the_file` (the header gained `--health-path` and `--code-version`, which it had left out) (hand-broken: kb17) | tested |
| | **A failed health check** | | |
| 47 | `Host::apply_approved` reads the target back and an unhealthy app returns an error: `Error::ReadBackMismatch` with `health` in its details, inside `Error::ApplyFailed` (Failed health check) | `src/host.rs::an_app_that_reads_back_unhealthy_fails_the_apply` (the README names it); `src/cloudflare.rs::healthy_on_cloudflare_is_the_answer_of_the_probe_and_an_unhealthy_app_fails_the_apply` | tested |
| 48 | the same for `Host::apply` (Failed health check) | same tests (`apply_approved` calls `apply`, `src/host.rs` lines 503-518; no test calls `apply` on an unhealthy target directly) | weak |
| 49 | "`Applied::read_back.healthy` is `true` in every `Ok`" (Failed health check) | `src/host.rs::the_approved_plan_applies`, `an_app_that_reads_back_unhealthy_fails_the_apply`; README doctest L17 | tested |
| 50 | the failed health check is returned as `Error::ReadBackMismatch` with `health` among its details, always inside `Error::ApplyFailed` (Failed health check; README corrected from "when steps had run": `Host::apply` wraps every read-back failure) | `src/cloudflare.rs::healthy_on_cloudflare_is_the_answer_of_the_probe_and_an_unhealthy_app_fails_the_apply` (asserts the `ApplyFailed` cause is a `ReadBackMismatch` containing `health`); `src/host.rs` test near line 997 matches the same shape | tested |
| 51 | on Cloudflare "healthy" is the answer of the `HealthProbe` you passed to `CloudflareTarget::new` (Failed health check) | `src/cloudflare.rs::healthy_on_cloudflare_is_the_answer_of_the_probe_and_an_unhealthy_app_fails_the_apply` (probe returns false) | tested |
| 52 | "The app is left as the apply left it" (Failed health check) | `src/host.rs::untested_row_tests::a_failed_health_check_leaves_the_app_as_the_apply_left_it` (restores == 0, settings still there; hand-broken: kb14) | tested |
| 53 | `ApplyFailed` carries the `rollback_point` (when the target can undo) for `Host::rollback` (Failed health check) | `src/host.rs::a_failed_first_step_keeps_a_point_that_records_one_attempt`; `src/render_target.rs::a_deploy_that_fails_at_the_end_is_an_apply_failure_with_a_rollback_point` | tested |
| 54 | `cause` is a `Box<Error>`, `details` a `Vec<String>`, match on `"health"` (Failed health check) | `src/host.rs::an_app_that_reads_back_unhealthy_fails_the_apply` does exactly that match | tested |
| | **Other hosts and features** | | |
| 55 | each operation is refused (`Error::Unsupported`) until listed in `trust_operations`, for every host here (Other hosts) | row 14 for Cloudflare, Render, Local; `src/local_target.rs::secrets_and_domains_are_declared_no_and_reading_the_certificate_needs_trust` | tested |
| 56 | features `local`, `secretant`, `configurant` gate their modules; "the docs.rs build turns them all on" (Other hosts) | `tests/repo_claims.rs::the_docs_rs_build_turns_every_feature_on` (docs.rs half; the gating itself is the compiler's, CI uses --all-features) (hand-broken: kb16b) | tested |
| 57 | "Each snippet below compiled in a fresh-eyes trial"; every `?` constructor returns a `Result` (Other hosts) | README doctests L148, L168, L197, L224, L243 (compile only, `no_run`) | tested |
| | **Render** | | |
| 58 | "No feature" is needed for Render (Render) | none: CI builds with `--all-features` only, so adding a gate would not be caught | weak |
| 59 | `plan` must be one of `render::WEB_SERVICE_PLANS`; anything else is refused (Render) | `src/render.rs::a_plan_the_schema_does_not_list_is_refused_before_any_call` | tested |
| 60 | `health_path` is what Render checks (Render) | `src/render.rs::the_create_call_asks_for_an_image_service_with_the_documented_fields` (asserts `healthCheckPath`), `a_health_path_that_is_not_a_url_path_is_refused_before_any_call` | tested |
| 61 | settings and secrets are Render environment variables (Render) | `src/render.rs::variables_and_secret_files_go_to_their_documented_paths_with_the_value_in_the_body` | tested |
| 62 | "a secret is visible to anyone holding the API key" and `SECRET_LIMITATION` says so (Render) | `src/render_target.rs::the_target_s_debug_and_help_carry_no_value_and_state_the_limitation` (asserts the help text; the visibility itself is Render's behaviour) | tested |
| 63 | `DeleteSecret` is refused (Render) | `src/render_target.rs::restore_and_read_tls_are_unverified_until_trusted_and_delete_secret_is_not_claimed`; weak: asserts `supports == No`, not a refused plan or step | weak |
| 64 | `DeployCode` is refused (Render) | `src/render_target.rs::a_deploy_code_step_is_refused_and_changes_nothing` | tested |
| 65 | "A service is yours only if it carries the `WEBHOSTANT_APP` marker" (Render) | `src/render_target.rs::a_service_without_the_marker_is_not_ours`, `the_conformance_suite_passes_against_the_fake_render` | tested |
| 66 | "One deploy runs at the end of an apply and is waited for" (Render) | `src/render_target.rs::a_plan_with_many_variable_changes_deploys_once_at_the_end_and_waits_for_it`, `a_deploy_that_never_goes_live_times_out_instead_of_succeeding`, `a_failed_step_means_no_final_deploy` | tested |
| 67 | `cargo run --example render_deploy` "makes and deletes one throwaway service" (Render) | none (`tests/real_cloudflare.rs` is Cloudflare only) | untested |
| 68 | `HttpRest` lives in `webhostant::cloudflare_domains` and is shared by both hosts (Render) | README doctest L148 (`no_run`: imports `HttpRest` from there and hands it to `RenderApi::new`); `src/cloudflare_domains.rs::http_rest_sends_a_bearer_token_encodes_the_query_and_returns_the_body` | tested |
| | **Domains on Cloudflare** | | |
| 69 | "No feature" needed for domains (Domains) | none (same reason as row 58) | weak |
| 70 | declare with `AppManifest::domain`, `with_domains`, trust `Op::BindDomain`; the name is bound (Domains) | `src/cloudflare.rs::the_conformance_suite_passes_with_domains_bound_through_the_rest_api`; `src/conformance.rs::a_bind_that_binds_nothing_is_caught`; `src/cloudflare_domains.rs::attach_then_list_shows_the_domain_and_detach_removes_it` | tested |
| 71 | `ReadTls` "reports a bound name's certificate" (Domains) | `src/cloudflare_domains.rs::certificate_packs_are_parsed_from_the_documented_shape`, `the_soonest_expiry_of_the_active_covering_packs_is_reported`; `src/conformance.rs::an_empty_tls_status_instead_of_an_error_is_caught` | tested |
| 72 | "It never takes a hostname another Worker holds" (Domains) | `src/cloudflare_domains.rs::a_hostname_held_by_another_worker_is_never_overwritten` (asserts an error and no PUT) | tested |
| 73 | `HttpRest::new(token)` takes a `SecretValue` and "keeps it in memory only" (Domains) | `src/cloudflare_domains.rs::http_rest_refuses_plain_http_and_private_addresses_by_default_and_hides_its_token` (token not in Debug or errors); weak: nothing checks it is never written to disk or env | weak |
| 74 | `with_domains` wants `Domains<Box<dyn Rest>>`, so box the transport (Domains) | README doctest L168 (`no_run`: compile) | tested |
| | **Local (feature `local`)** | | |
| 75 | `LocalTarget` serves a folder with WebServAnt (Local) | `src/local_target.rs::an_applied_app_answers_a_real_request_on_loopback`, `the_conformance_suite_passes_against_a_real_loopback_site` | tested |
| 76 | settings `FILES`, `BIND`, `PROXY` and `ACME_*`; other names are refused (Local) | `src/local_target.rs::a_setting_it_does_not_take_is_refused_not_recorded`, `proxy_and_files_values_are_checked` | tested |
| 77 | `BIND` is optional: without it the site listens on loopback at a free port (Local) | `src/local_target.rs::without_bind_the_site_listens_on_a_free_loopback_port` | tested |
| 78 | loopback only "unless `allow_non_loopback()`" (Local) | `src/local_target.rs::a_bind_beyond_loopback_is_refused_unless_allowed`, `a_wide_bind_with_a_contact_earlier_in_the_same_settings_is_accepted` | tested |
| 79 | `ACME_CONTACT` is the switch; without it the site is plain HTTP (Local) | `src/local_target.rs::without_acme_contact_the_site_has_no_automatic_certificates`, `the_reachability_check_needs_a_contact_and_the_acme_settings_are_validated` | tested |
| 80 | Let's Encrypt **staging** is the default authority (Local) | `src/local_target.rs::the_certificate_authority_is_staging_unless_the_settings_say_otherwise` | tested |
| 81 | supports `Create`, `SetSetting`, `Restore`, `ReadTls`; secrets, domains, code upload refused (Local) | `src/local_target.rs::secrets_and_domains_are_declared_no_and_reading_the_certificate_needs_trust` | tested |
| 82 | the site serves as long as the `LocalTarget` lives; dropping it stops it (Local) | `src/local_target.rs::dropping_the_target_frees_the_port` | tested |
| 83 | ending the program stops it, and "nothing else does" (Local) | none | untested (part: `src/local_target.rs::a_live_site_holds_its_port_and_only_dropping_the_target_releases_it` (red when the runtime and sites are leaked on drop, kb20b 2026-12-27) and `dropping_the_target_frees_the_port` cover dropping and holding the port; "ending the program stops it" and "nothing else does" are not run in a test) |
| 84 | the app id names the site; one `LocalTarget` holds a site per id (Local) | `src/local_target.rs::the_app_id_names_the_site_and_two_ids_are_two_sites` | tested |
| 85 | the app id "is the name a certificate is asked for" (Local) | `src/local_target.rs::a_site_with_automatic_certificates_reports_the_issued_certificate_read_back_from_its_listener`; weak: not read to confirm the name asked of the CA equals the app id | weak |
| 86 | "`FILES` is not read when planning, and an apply for a folder that is not there fails" (Local) | `src/local_target.rs::a_folder_that_does_not_exist_plans_fine_and_fails_the_apply` (pins only "the apply fails"; stronger known-bad kb11 still passes); `src/local_target.rs::after_a_failed_apply_for_a_missing_folder_no_site_is_reported_healthy` (nothing is left serving, nothing reads back healthy) | tested |
| 87 | `FILES` should be absolute; "what a relative one resolves against is WebServAnt's" (Local) | none | untested (reason: what a relative path resolves against is WebServAnt's; published webservant 0.7.0 (the version Cargo.lock uses) `src/files.rs:53` does `root.canonicalize()`, which resolves against the process working directory, read 2026-12-27; not pinned by a test here because a test would have to change the process-wide working directory) |
| 88 | "Do not call it from inside an async runtime" (Local) | none | untested (hand check 2026-12-27: the same warning is the module doc of `src/local_target.rs`; `calling_it_from_inside_an_async_runtime_panics_as_the_docs_warn` shows apply inside a runtime panics, but its break (start and read-back moved off-thread) was not red because another path still panics, so it pins the outcome, not one mechanism) |
| 89 | "Planning makes no network call by design; no test pins that" (Local) | none (the README says so itself); Hand check 2026-12-26 at f58f5b1 (not a test): LocalTarget locate and observe read an in-memory map; no network type is used on that path | untested |
| 90 | `cargo run --features local --example local_staging` "asks whether certificates would work here, against staging only" (Local) | `src/local_target.rs::the_reachability_check_answers_from_one_issuance_and_leaves_the_store_empty` (fake CA, library only); weak: the example is not run and "staging only" is not asserted | weak |
| 91 | `webhostant::service` writes a systemd unit or shows a Windows service definition (Local) | `src/service.rs::a_systemd_unit_is_the_exact_text_we_mean`, `a_windows_service_is_single_quoted_and_needs_absolute_windows_paths`, `show_carries_the_digest_the_text_and_the_unverified_note` | tested |
| 92 | `service` "never runs `systemctl`" (Local) | `src/service.rs::this_module_never_starts_a_program` (source scan for process APIs) | tested |
| 93 | `service` installs a file only when given that text's digest (Local) | `src/service.rs::nothing_is_installed_without_the_digest_of_exactly_that_definition`, `an_existing_file_is_never_overwritten_and_a_windows_service_is_never_installed` | tested |
| 94 | `plan.digest()` is a `String`; `apply_approved` takes `&str` and returns `Error::PlanChanged`, touching nothing, when the plan no longer matches (Local) | `src/host.rs::a_tampered_plan_is_refused_and_the_target_is_untouched`, `the_same_plan_has_the_same_digest_and_a_changed_plan_does_not` | tested |
| 95 | "With no secrets declared, pass an empty `MapSecrets::new()`" (Local) | `src/local_target.rs::an_applied_app_answers_a_real_request_on_loopback` (applies with `MapSecrets::new()`) | tested |
| 96 | "A `Host` owns its target, so dropping the `Host` stops the site" (Local) | `src/local_target.rs::dropping_the_target_frees_the_port` (drops the host, connect fails) | tested |
| 97 | after an apply you can plan again on the same `Host`: a changed setting plans one `SetSetting`, and applying it restarts the site (Local) | `src/local_target.rs::a_changed_setting_restarts_the_site_once_and_a_second_plan_is_empty` | tested |
| 98 | `Observed` and `Snapshot` derive `Debug`, `Clone`, `PartialEq`, `Eq` (Local) | `src/target.rs::observed_and_snapshot_derive_what_the_readme_says` | tested |
| 99 | "`Target` itself needs none of them" (Local) | `src/target.rs` doctest on the `Target` trait (`NotSend(Rc<()>)` implements `Target`; the block precedes `pub trait Target`) | tested |
| 100 | the `local` snippet compiles (Local) | README doctest L197 (`no_run`, needs feature `local`) | tested |
| | **SecretAnt (feature `secretant`)** | | |
| 101 | `SecretAntSecrets::new(closure)` is a `Secrets` source (SecretAnt) | `src/secretant_source.rs::a_named_secret_is_read_through_the_getter`, `it_feeds_a_plan_like_any_other_source` | tested |
| 102 | `SecretAntStore::open(config)` is a `Secrets` source (SecretAnt) | `src/secretant_source.rs::a_secret_is_read_from_a_real_store_by_name`, `a_real_store_feeds_a_plan` | tested |
| 103 | "A value that is empty or not UTF-8 counts as missing" (SecretAnt) | `src/secretant_source.rs::an_empty_value_gives_no_value`, `a_value_that_is_not_text_gives_no_value` | tested |
| 104 | "nothing prints a value" (SecretAnt) | `src/secretant_source.rs::debug_shows_no_value`, `debug_of_a_store_source_shows_no_value_and_no_passphrase`; weak: covers `Debug` only, not every printing path | weak |
| 105 | `secretant::SecretValue` and `webhostant::SecretValue` are two different types (SecretAnt) | README doctest L224 imports only the secretant one; weak: it would also compile if they were the same type | weak |
| 106 | add `secretant = "0.3.9"`, "the version webhostant uses" (SecretAnt) | `tests/repo_claims.rs::the_readme_names_the_versions_of_secretant_and_configurant_that_cargo_toml_uses` (hand-broken: kb16b) | tested |
| 107 | the snippet compiles (SecretAnt) | README doctest L224 (`no_run`, needs feature `secretant`) | tested |
| | **ConfigurAnt (feature `configurant`)** | | |
| 108 | `project_settings(&config, &app)` returns the `webhostant::Config` that `plan` takes (ConfigurAnt) | `src/configurant_source.rs::projected_settings_plan_and_apply_end_to_end` | tested |
| 109 | "A schema value is matched by its `env` name, else its key" (ConfigurAnt) | `src/configurant_source.rs::settings_are_found_by_env_name_or_key_and_rendered_as_text`, `an_undefined_setting_is_an_error` | tested |
| 110 | "a value the schema marks secret is an error as a setting" (ConfigurAnt) | `src/configurant_source.rs::a_secret_is_never_projected_as_a_setting_and_its_value_is_never_shown` | tested |
| 111 | `secret_sources` returns each secret's name to a reference such as `vault:TOKEN`, "never a value" (ConfigurAnt) | `src/configurant_source.rs::secret_sources_name_the_reference_and_never_read_the_value`, `a_manifest_secret_that_the_schema_does_not_mark_secret_is_an_error` | tested |
| 112 | add `configurant = "0.15.0"`, "the version webhostant uses" (ConfigurAnt) | `tests/repo_claims.rs::the_readme_names_the_versions_of_secretant_and_configurant_that_cargo_toml_uses` (hand-broken: kb16b) | tested |
| 113 | the snippet compiles (ConfigurAnt) | README doctest L243 (`no_run`, needs feature `configurant`) | tested |
| | **Write an adapter: the trait** | | |
| 114 | the trait listing "compiles as it stands" with every method, defaulted ones included (The trait) | README doctest L266 (`no_run`: compile; fails if a method or type changes) | tested |
| 115 | "only `Support::Yes` lets a plan use an operation" (supports) | `src/cloudflare.rs::an_untrusted_adapter_refuses_to_plan`; `src/conformance.rs::claiming_support_it_lacks_is_caught` | tested |
| 116 | defaults of `restore` and `tls_status` refuse with `Error::Unsupported`, even when `supports` said `Yes` (supports) | `src/target.rs::the_default_restore_refuses`, `the_default_tls_status_refuses` | tested |
| 117 | `locate`: `Absent`, `Ours` or `NotOurs`; an unreachable host is an `Err`, never `Absent` | `src/cloudflare.rs::unreachable_is_never_absent`; `src/render_target.rs::unreachable_is_never_absent`; `src/conformance.rs::unreachable_reported_as_absent_is_caught` | tested |
| 118 | `observe` is called "only after `locate` said `Ours`" | `src/host.rs::observe_is_not_called_for_an_absent_app_or_a_foreign_one` (spy counts `observe`; control `observe_is_called_once_the_app_is_ours`; hand-broken: kb13) | tested |
| 119 | `observe` reads from the host itself, "without your own marker" | none | untested |
| 120 | "`locate` and `observe` must change nothing, and must not add to `diagnostics`" | `src/conformance.rs::acting_during_plan_is_caught` (check "plan is inert" compares state and diagnostics) | tested |
| 121 | "`Target` has no `Send`, `Sync` or `'static` bound" | doctest on the `Target` trait in `src/target.rs` (`NotSend(Rc<()>)`) | tested |
| 122 | `secret` is `Some` only for `Step::SetSecret` (apply_step) | `src/host.rs::a_secret_value_reaches_the_target_only_with_a_set_secret_step` (hand-broken: kb13) | tested |
| 123 | "The same step may be applied twice (the suite re-applies a whole plan, `Create` included), and the second time must succeed and change nothing" (apply_step) | `src/conformance.rs::a_correct_target_passes_every_check`; weak: no test gives the suite a target that fails or changes on re-apply, so the re-apply check is never shown to catch anything | weak |
| 124 | `DeployCode`: answer `Yes` only if `apply_step` handles it and `observe` reports `version` in `code_version` | `src/conformance.rs::code_that_is_never_recorded_is_caught`; `src/fake.rs` fault `CodeNotRecorded` | tested |
| 125 | `DeployCode`: otherwise answer `No` and leave `code_version` as `None` | `src/local_target.rs::secrets_and_domains_are_declared_no_and_reading_the_certificate_needs_trust`, `src/render_target.rs::restore_and_read_tls_are_unverified_until_trusted_and_delete_secret_is_not_claimed` (both `No`); weak: `code_version == None` is not asserted for them | weak |
| 126 | `finish_apply` is called once after all steps succeeded, before the read-back (finish_apply) | `src/render_target.rs::a_plan_with_many_variable_changes_deploys_once_at_the_end_and_waits_for_it`, `a_plan_that_changes_no_variable_triggers_no_extra_deploy`, `a_failed_step_means_no_final_deploy` | tested |
| 127 | `finish_apply` default "does nothing" | `src/target.rs::survivor_tests::the_default_finish_apply_does_nothing_and_succeeds` (hand-broken: kb13) | tested |
| 128 | `snapshot` is read-only (takes `&self`) | `compile_fail` doctest on `Target::snapshot` in `src/target.rs` plus its `&mut` control | tested |
| 129 | default `snapshot` is "built from `locate` and `observe`, with `handle: None`; `Error::NotOurs` for a foreign app" | `src/target.rs::the_default_snapshot_of_an_absent_app_is_empty_and_has_no_handle`; weak: only the absent branch is asserted, the `Ours` and `NotOurs` branches are not | weak |
| 130 | "The host library handles absent and foreign apps before calling `tls_status`" | `src/host.rs::the_library_answers_an_absent_or_foreign_app_before_asking_the_target_for_tls` (call counter, with an `Ours` control) | tested |
| 131 | `restore` puts settings and secret names back; if `existed` is false, removes the app so `locate` says `Absent` | `src/cloudflare.rs::rolling_back_a_first_deploy_deletes_only_a_worker_that_is_ours`, `rolling_back_returns_settings_and_secret_names_to_the_snapshot`; `src/conformance.rs::a_restore_that_does_nothing_is_caught` | tested |
| 132 | a deleted or overwritten secret's old value is not in the snapshot; the host library reports `Unknown` | `src/host.rs::a_secret_deleted_by_the_apply_cannot_be_put_back_so_the_rollback_says_unknown` | tested |
| 133 | "The read-back does not compare domains" (restore) | `src/host.rs::the_rollback_read_back_does_not_compare_domains` | tested |
| 134 | `tls_status`: `Err` when you cannot reach the host; never an empty status made up | `src/conformance.rs::an_empty_tls_status_instead_of_an_error_is_caught` | tested |
| 135 | `diagnostics`: the suite searches it for the secret value | `src/conformance.rs::a_secret_in_the_log_is_caught`, `a_failure_never_contains_the_canary` | tested |
| 136 | `diagnostics`: the suite compares it to see that a refused apply changed nothing | `src/conformance.rs::overwriting_an_app_that_is_not_ours_is_caught` (check "a refusal changes nothing") | tested |
| 137 | "an adapter that logs nothing weakens both checks" (diagnostics) | `src/conformance.rs::tests::an_adapter_that_logs_nothing_hides_a_secret_leak_from_the_suite` (hand-broken: kb18) | tested |
| 138 | `healthy`: after the suite's apply, `observe` must report `true` | `src/host.rs::an_app_that_reads_back_unhealthy_fails_the_apply` shows the apply fails; weak: no test shows the suite itself reports a failure for it | weak |
| 139 | the host library calls `locate` before it plans, applies, or reads TLS status, and refuses a foreign app itself | `src/conformance.rs::overwriting_an_app_that_is_not_ours_is_caught`; `src/host.rs::the_library_answers_an_absent_or_foreign_app_before_asking_the_target_for_tls` | tested |
| 140 | the same before it rolls back (foreign app, rollback) | `src/host.rs::untested_row_tests::a_rollback_onto_a_host_that_now_holds_something_else_restores_nothing` (hand-broken: kb14) | tested |
| 141 | an overriding `snapshot` must return `NotOurs` for a foreign app, and `existed: false` with `Observed::default()` for an absent one | `src/host.rs::untested_row_tests::the_default_snapshot_of_an_app_that_is_not_ours_is_refused` (the default only; an override is still advice; hand-broken: kb14) | tested |
| 142 | "`Op` and `Support` are `Copy` and compare with `==`" | README doctest L360 (uses `op` after a `match`, so `Copy`); `src/cloudflare.rs::restore_is_unverified_until_trusted` (`Support ==`); weak: `Op ==` is not asserted anywhere | weak |
| | **The types** | | |
| 143 | the `types` function "builds or matches every type an adapter touches, so it stops compiling if one changes" (The types) | README doctest L360 (compile; not called) | tested |
| 144 | `supports` answers `Yes`, `No` or `Unverified`; `locate` answers the three `Presence` values; `Step`'s six variants and their field types | README doctest L360 | tested |
| 145 | field-type comments: `BTreeMap`, `BTreeSet`, `Option<String>` "RFC 3339", `handle: Option<String>` | README doctest L360; weak: `.into()` accepts other collections, and nothing checks the RFC 3339 form for `not_after` outside `src/local.rs::unix_seconds_become_rfc3339_including_leap_days_and_before_1970` | weak |
| 146 | "`Observed::default()` is the empty one" | `src/target.rs::the_default_snapshot_of_an_absent_app_is_empty_and_has_no_handle` compares to it; weak: nothing asserts every field is empty | weak |
| 147 | "Return `Error::Target` for your own failures"; `Error::NotOurs` from `snapshot`, `Error::Unsupported` from a refusal | README doctest L360 (constructs them); `src/cloudflare.rs::a_failed_secret_put_does_not_echo_the_value` | tested |
| | **The scenarios** | | |
| 148 | "`build` is called many times; return a new, independent target each time" | `src/conformance.rs::tests::the_suite_builds_a_fresh_target_for_every_check_and_many_times` (the count of builds; independence of each target is the adapter's) (hand-broken: kb18) | tested |
| 149 | the suite's app id is `conformance-app` | `src/cloudflare.rs` tests call `observe("conformance-app")` on fakes; weak: the literal is duplicated, so changing the suite's id would break only some of them | weak |
| 150 | the suite's plan is create, set `BASE_URL`, set secret `API_TOKEN` (one `apply_step` each) | `src/conformance.rs::debug_of_a_profile_shows_the_setting_and_whether_there_is_a_secret_but_not_its_name`, `a_correct_target_passes_every_check` (fails on the third call, index 2) | tested |
| 151 | one check also binds the domain `app.example.org` | `src/conformance.rs::a_bind_that_binds_nothing_is_caught` | tested |
| 152 | scenario `Empty`: nothing deployed, every supported operation answers `Yes` | `src/conformance.rs::a_target_that_already_holds_the_app_is_not_an_empty_target`, `a_correct_target_passes_every_check` | tested |
| 153 | scenario `HoldsOtherApp`: `locate` says `NotOurs` for every id | `src/conformance.rs::overwriting_an_app_that_is_not_ours_is_caught`; `src/fake.rs::a_host_holding_another_app_refuses_to_write` | tested |
| 154 | scenario `SecretsUnsupported`: `supports(Op::SetSecret)` is `No` or `Unverified` | `src/conformance.rs::claiming_support_it_lacks_is_caught`; `src/cloudflare.rs::the_conformance_suite_passes_against_the_fake_wrangler` (secrets left untrusted) | tested |
| 155 | scenario `Unreachable`: every `Result` call errs, `supports` still answers | `src/cloudflare.rs::unreachable_is_never_absent`, `src/conformance.rs::unreachable_reported_as_absent_is_caught`; weak: "every call" and "`supports` still answers" are not asserted | weak |
| 156 | scenario `FailsLastStepOnce`: the third `apply_step` fails once, changing nothing; later calls work | `src/conformance.rs::a_correct_target_passes_every_check` (built with `failing_step_once(2)`); weak: that a failed step "changes nothing" and that later calls work are not asserted on their own | weak |
| 157 | scenario `DropsAfterApply`: after three successful steps every `Result` call fails | `src/conformance.rs::a_correct_target_passes_every_check`, `nothing_applied_means_nothing_to_undo`; `src/cloudflare.rs::the_conformance_suite_passes_against_the_fake_wrangler` ("a rollback then must say Unknown") | tested |
| 158 | "These are usually built on a fake of your host's API, so the suite needs no account" | `src/cloudflare.rs::the_conformance_suite_passes_against_the_fake_wrangler`, `src/render_target.rs::the_conformance_suite_passes_against_the_fake_render` | tested |
| | **Running the suite** | | |
| 159 | `conformance::run(make)` takes `impl Fn(Scenario) -> T` and returns `Vec<conformance::Failure>`; synchronous | README doctest L266 (`no_run`: compile); `src/conformance.rs::a_correct_target_passes_every_check` | tested |
| 160 | `conformance::run` "needs no feature" | none: CI builds and tests only with `--all-features`, so a feature gate added to the module would not be caught | weak |
| 161 | `Failure { check: &'static str, detail: String }`; `check` names the rule, `detail` says what was seen | `src/conformance.rs::a_silent_noop_is_caught`, `a_host_that_loses_state_after_the_read_back_fails_the_re_plans` (assert on `check` and detail text) | tested |
| 162 | "One broken method can fail several checks" | `src/conformance.rs::tests::one_broken_method_can_fail_several_checks` (hand-broken: kb18) | tested |
| 163 | "A pass is an empty list and prints nothing" | `src/conformance.rs::a_correct_target_passes_every_check` (empty list); weak: "prints nothing" is not asserted | weak |
| 164 | checks for `Restore`, `ReadTls`, `BindDomain`, `DeployCode` run in full only on `Yes`; otherwise the suite checks, at most, that the operation is refused | `src/cloudflare.rs::the_conformance_suite_passes_against_the_fake_wrangler` (BindDomain `No`); weak: no test shows a `Yes` skipping the full check or a `No` being refused wrongly | weak |
| 165 | `conformance::run_with(&profile, make)` for a host that takes certain names or holds no secrets | `src/conformance.rs::a_target_without_secrets_passes_with_its_own_profile`, `the_value_in_the_profile_is_the_one_read_back`, `faults_are_still_caught_under_a_secretless_profile` | tested |
| 166 | with `secret: None` the plan has two steps, so fail the second call and drop after two; `Empty` also serves as the unsupported-secrets case | `src/conformance.rs::a_target_without_secrets_passes_with_its_own_profile` (uses `failing_step_once(1)`, `going_down_after(2)`, `Empty` and `SecretsUnsupported` sharing one arm), `the_default_profile_still_asks_a_secretless_target_for_a_secret` | tested |
| 167 | the `run_with` snippet runs and `failures.is_empty()` (profile with `FakeTarget`) | README doctest L433 (runs, asserts) | tested |
| 168 | "`webhostant::fake::FakeTarget` is a working in-memory adapter that passes the suite" | `src/conformance.rs::a_correct_target_passes_every_check`, `a_target_without_secrets_passes_with_its_own_profile` | tested |

## Counts

Counts per status, computed by counting the rows of the table above (rows 1 to 168; the 10 section-heading rows with an empty `#` cell are not counted):

| status | rows |
|---|---|
| tested | 122 |
| weak | 31 |
| untested | 13 |
| needs-runner | 2 |
| total | 168 |

## Untested and weak rows

**untested** (13):

- 3: "only a `0.0.0` placeholder is there" on crates.io (Add it)
- 20: "a container deploy is **unproven**" (intro, Cloudflare)
- 23: a config `vars` entry named like a setting comes back on a later deploy ("reasoned from those rules, not tr...
- 25: "WebHostAnt does not read your code" (Cloudflare)
- 38: a rollback does not undo "data in a store" (Cloudflare)
- 41: a rollback does not undo "(unverified) a container's image or instances" (Cloudflare)
- 44: "A container needs minutes before it answers" (Cloudflare)
- 67: `cargo run --example render_deploy` "makes and deletes one throwaway service" (Render)
- 83: ending the program stops it, and "nothing else does" (Local)
- 87: `FILES` should be absolute; "what a relative one resolves against is WebServAnt's" (Local)
- 88: "Do not call it from inside an async runtime" (Local)
- 89: "Planning makes no network call by design; no test pins that" (Local)
- 119: `observe` reads from the host itself, "without your own marker"

**weak** (31):

- 1: "every operation is `Unverified` until opted in" (intro)
- 4: "edition 2024", "declares Rust 1.95 as its minimum", "built and tested with Rust 1.100.1" (Add it)
- 5: "compiles a TLS stack for its health probe" (Add it)
- 15: `wrangler` on PATH "(checked with 4.141.0)" (Cloudflare)
- 21: "WebHostAnt passes the app id to `wrangler` as `--name`" (Cloudflare, Names)
- 22: "Every deploy passes `--keep-vars`" (Cloudflare, `vars`)
- 27: the recorded name lives in the plain var `WEBHOSTANT_CODE` (Cloudflare)
- 28: "Without a `code_version`, code is uploaded only by a step that creates the Worker or changes a setting" (C...
- 45: `cargo run --example preflight` "checks your machine" (Cloudflare)
- 48: the same for `Host::apply` (Failed health check)
- 58: "No feature" is needed for Render (Render)
- 63: `DeleteSecret` is refused (Render)
- 69: "No feature" needed for domains (Domains)
- 73: `HttpRest::new(token)` takes a `SecretValue` and "keeps it in memory only" (Domains)
- 85: the app id "is the name a certificate is asked for" (Local)
- 90: `cargo run --features local --example local_staging` "asks whether certificates would work here, against st...
- 104: "nothing prints a value" (SecretAnt)
- 105: `secretant::SecretValue` and `webhostant::SecretValue` are two different types (SecretAnt)
- 123: "The same step may be applied twice (the suite re-applies a whole plan, `Create` included), and the second ...
- 125: `DeployCode`: otherwise answer `No` and leave `code_version` as `None`
- 129: default `snapshot` is "built from `locate` and `observe`, with `handle: None`; `Error::NotOurs` for a forei...
- 138: `healthy`: after the suite's apply, `observe` must report `true`
- 142: "`Op` and `Support` are `Copy` and compare with `==`"
- 145: field-type comments: `BTreeMap`, `BTreeSet`, `Option<String>` "RFC 3339", `handle: Option<String>`
- 146: "`Observed::default()` is the empty one"
- 149: the suite's app id is `conformance-app`
- 155: scenario `Unreachable`: every `Result` call errs, `supports` still answers
- 156: scenario `FailsLastStepOnce`: the third `apply_step` fails once, changing nothing; later calls work
- 160: `conformance::run` "needs no feature"
- 163: "A pass is an empty list and prints nothing"
- 164: checks for `Restore`, `ReadTls`, `BindDomain`, `DeployCode` run in full only on `Yes`; otherwise the suite ...

