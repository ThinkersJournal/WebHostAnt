# Changelog

## [0.6.2] — tests for more untested claims, five tests that read repository files, docs reworded where no code exists; the message for an unusable rollback point tells the caller to pass the rollback point apply returned, unchanged

Tests and docs, plus one message text; the census rows that record them follow in the next change: the error for text that is not a rollback point now ends "pass the rollback point `apply` returned, unchanged". Each test was shown to fail by hand when its code is broken. Design promises with no code are marked planned, with rows P1 to P9 in ROADMAP.md.

## [0.6.1] — claims censuses (docs/CLAIMS.md, README-CLAIMS.md, DOCS-CLAIMS.md); four tests for README claims that had none; a test for the no-healthy-site claim; README says a failed health check is always inside ApplyFailed

Docs and tests only. The README sentence on a failed health check said the ReadBackMismatch came inside ApplyFailed "when steps had run"; the host wraps it every time, so the sentence now says always.

Four README claims that had no test now have one (the printed Try-it text and `steps_applied == 3`; `secret` is `Some` only for `SetSecret`; `observe` is not called for an absent or foreign app; the default `finish_apply` succeeds). Each was shown to fail by hand when its code is broken.

## [0.6.0] — **BREAKING**: take ConfigurAnt 0.15.0, SecretAnt 0.3.9, WebServAnt 0.7.0; tests for README claims that had none

Dependencies moved to crates.io newest: configurant 0.15.0, secretant 0.3.9, webservant 0.7.0, httpant-client 0.10.10, tokio 1.55.0. The only source change is reading ConfigurAnt's `Config::value` through `.expose()`. `docs/UPGRADING.md` says what a caller's own `configurant` and `secretant` dependencies must be.

New tests for README claims that were not asserted anywhere, each shown to fail first by breaking the behaviour in a scratch copy: the default `tls_status` refuses, a default snapshot of an absent app is empty, a manifest without `code_version` plans nothing for a code-only change, plan text names a secret and never shows a value, a rollback point is not signed, `service` never starts a program, an unhealthy probe fails a Cloudflare apply (the old tests all passed `|_| true`), Render and Local refuse `DeployCode`, and the certificate authority is Let's Encrypt staging unless the settings say otherwise.

The three `rust,ignore` README snippets are now `no_run` doctests, so they compile with their features on.

## [0.5.1] — CI

The `deny` job's cargo-deny action is repinned to the fix that restores the Docker action's `--all-features` default (coderipper 0.52.7); the job name, the checks and `deny.toml` are unchanged.

## [0.5.0] — **BREAKING**: take ConfigurAnt 0.14.1, HTTPAnt client 0.10.2, tokio 1.54.2, rcgen 0.14.12

ConfigurAnt 0.11.0 to 0.14.1 (0.14.0 was never published), httpant-client 0.9.10 to 0.10.2, tokio 1.54.2 and rcgen 0.14.12 (a test dependency), with `Cargo.lock`. ConfigurAnt 0.14 is breaking only for users of its `persistant` feature; webhostant does not use it (no `persistant` package is in the lock before or after). Types of ConfigurAnt are in the public API of the `configurant` feature, so a caller who names them must be on 0.14 too (see `docs/UPGRADING.md`). No source change was needed; verified with all features: check, tests, clippy, fmt. README: the versions of `secretant` and `configurant` to pin, the payload types of the failed-health match, and that the two `SecretValue` types differ, after a fresh-eyes re-trial of "Other hosts and features" (5 of 5 programs compiled on the first check).

## [0.4.7] — Fix the two Medium sweep findings; an upgrading note

`conformance::Profile` has a hand-written `Debug` (it prints the setting and whether a secret is set, and leaves the secret field out) instead of a derived one, so SEC-012 no longer needs a waiver for it. `.coderipper.toml`: the SEC-012 waivers for `Profile`, `ReadBack` and `Observed` are removed (`Profile` is fixed in code; the other two types are not flagged by the sweep at all, with either the old or the corrected key, so there was nothing to suppress), and SUP-017 is waived for `real-cloudflare.yml` with the reason (a registered machine with wrangler, not a GPU). No behaviour change beyond the text `Profile` prints.

`docs/UPGRADING.md` says what a caller changes between 0.1, 0.2, 0.3 and 0.4, read from the changelog. It also corrects two earlier notes: 0.4.3 said its tests killed 14 of the 20 `conformance.rs` survivors (they killed all 15 survivors outside `conformance.rs`; `conformance.rs` had 19), and 0.4.5 said the other 19 survivors could not be tripped by any adapter (11 could not; of the other 7, 0.4.6 kills 6 with new fake faults and the seventh turned out to be guarded by `Host` too; see `docs/MUTATION.md`). No code change.

## [0.4.6] — Docs and tests: the mutation record, fake faults, coderipper repin

`docs/MUTATION.md` records the 2026-12-16 mutation run over the core contract files (261 mutants), what killed the survivors and why 12 `conformance.rs` survivors cannot be reached by an adapter. New `fake::Fault::ForgetsAfterReadBack` and `ForgetsProgress` and `FakeTarget::already_holding` kill 6 more survivors (re-run: 35 of 40 caught, the 5 missed are the Host-guarded ones). CI: the portfolio workflow is pinned at coderipper v0.52.4. No behaviour change in the library.

## [0.4.5] — Tests: a fake fault for code that is never recorded

New `fake::Fault::CodeNotRecorded` (a deploy-code step reports success and records no version) and a test that the conformance suite reports "changed code is redeployed, and read back". Kills the mutant that removes that check (re-run: 6 of 8 mutants of `changed_code_is_redeployed` caught). The other 19 survivors of the 12-16 mutation run in `conformance.rs` are independent re-checks of what `Host` already verifies, so no broken adapter can trip them while `Host` is correct; they are listed in the PR.

## [0.4.4] — CI

The `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (cargo-deny 0.20.2, SHA-256 checked, no Docker Hub pull, which throttles) instead of the EmbarkStudios Docker image. The job name, the checks and `deny.toml` are unchanged.

— lane: coderipper

## [0.4.3] — Tests: kill the mutation survivors outside the conformance suite

A cargo-mutants run over host, manifest, probe, conformance, target and fake (261 mutants, 2026-12-16) left 34 missed. Ten new tests kill 14 of them (a plan and a rollback point report their app, a failed first step keeps a point that records one attempt, a rollback point with a bad setting name is refused, a manifest reports its id, Debug never shows a secret value, a plain http URL is refused, the default restore refuses, the fake names itself and refuses writes over another app); a rerun of those 48 mutants: 44 caught, 4 unviable, 0 missed. 20 survivors remain in `conformance.rs`: killing them needs new broken-adapter faults in `FakeTarget`. No behaviour change.

## [0.4.2] — Declare Rust 1.95 and build docs.rs with every feature; document Render, domains, local serving, SecretAnt and ConfigurAnt

`rust-version = "1.95"` (checked: builds on 1.95 with every feature, refused on 1.94; the optional `secretant` and `configurant` features need it), `[package.metadata.docs.rs] all-features`, and a refreshed crate description. The README gains "A failed health check" (an unhealthy read-back already fails the apply; a new test, `an_app_that_reads_back_unhealthy_fails_the_apply`, pins it) and "Other hosts and features". No behaviour change.

## [0.4.1] — Housekeeping: serde 1.0.230, sweep records moved out of the repo

Takes serde 1.0.230 (1.0.229 was yanked) and removes the sweep record files from the repo; they now live in private records. No code change.

## [0.4.0] — **BREAKING**: ConfigurAnt 0.11 and SecretAnt 0.2 types in the public API

ConfigurAnt 0.10.0 to 0.11.0 and SecretAnt 0.1.5 to 0.2.6. Types of both are in the public API of the `configurant` and `secretant` features, so a caller
who names them must move too. ConfigurAnt 0.11's `file` secret source refuses an empty secret file (`SourceFailure::Empty`) unless the caller opts in with
`FileSource::allow_empty(true)` or `CONFIGURANT_ALLOW_EMPTY_SECRETS=1`. Also: HTTPAnt client 0.9.10, WebServAnt 0.5.3, serde_json 1.0.157
(RUSTSEC-2026-0649/0650), sha2 0.11.3, and `Cargo.lock` updated. No source change was needed. Verified locally on Windows with all features: tests, clippy,
fmt, doc and cargo deny.

## [0.3.0] — **BREAKING**: configurant 0.10.0 (configurant::Config is in pub fn project_settings)

Take ConfigurAnt 0.10.0 (optional `configurant` feature). Its persistant 0.21.0 is a breaking change for MySQL/MariaDB: old and new versions do not share the batch lock.

## [0.2.0] — **BREAKING**: new `Error::InvalidRollbackPoint`, `Step::DeployCode`, `Op::DeployCode`, `Observed::code_version`, `Error::InvalidCodeVersion`

A code-only change used to give an empty plan. A consumer now names its code with `AppManifest::code_version`; a plan redeploys when the target records
another name or none. Cloudflare records it in the plain var `WEBHOSTANT_CODE`; Render and the local target answer `No`. The conformance suite checks it
for a target that answers `Yes`. Exhaustive matches on `Step`, `Op` or `Error`, and struct literals of `Observed`, need the new item. Verified with the
fake target and a fake `wrangler`, not on a real account. Also: `Cargo.lock` moves off the yanked `pin-project-lite 0.2.17`.

A rollback point can now be kept: `RollbackPoint::to_json` / `from_json`, used by a later process. A point from another target changes nothing,
and a loaded point that would delete the app needs `allow_delete`.

The README now states the adapter contract: every `Target` method, the types an adapter builds or matches, the conformance scenarios, `run` / `run_with` and how to read a failure. The examples compile as doctests (`cargo test --doc`, 6 passed). It also states the minimal Worker project, how the app id relates to the `wrangler` name, what to keep out of `vars`, and how to run the examples. ROADMAP F1, F2, F4, F5, F8.

The optional `configurant` requirement moves to 0.9.0 (BREAKING upstream: PersistAnt 0.19 types, and a database URL with no TLS mode now requires TLS).

`HANDOFF.md` is no longer tracked.

## [0.1.2] — Security: programs are no longer started through `cmd /C` on Windows

`ProcessRunner` ran the program through `cmd /C` on Windows, so a `&`, `|` or `%` in a setting value or app id ran as a command; fixed. The program
is now looked up in the absolute folders of the `PATH` and started directly, relying on the standard library's escaping of batch-file arguments
(fixed in Rust 1.77.2). An argument holding a control character is refused. A program that is not found is now an error from `run`, not a failed
`Output`. No version with the flaw was published (crates.io holds only the 0.0.0 placeholder). Checked by a Windows test that sends such values
through a `.cmd` file shaped like npm's and asserts that each arrives as written and no second command runs.

## [0.1.1] — README and packaging: first-release readiness

The README now covers adding the crate, a runnable example with its output, a Cloudflare Workers program and an adapter skeleton (all compiled as doctests), and states that a code-only change is not deployed. Repository working files are excluded from the published package. Adds `docs/FIRST-RELEASE.md` and `docs/FRESH-EYES-TRIAL.md`.

Packaging change: the `exclude` line in `Cargo.toml` removes repository working files from the published package. Adds `ROADMAP.md` rows F1 to F8.

## [0.1.0] — **BREAKING**: `configurant` feature moves to ConfigurAnt 0.8.11

- **Breaking** (feature `configurant`): the dependency moves from ConfigurAnt 0.7.2 to 0.8.11. `project_settings` and `secret_sources`
  take ConfigurAnt types, so an application must use the same release line.
- Added `webhostant::configurant_source::CONFIGURANT_FRAGMENT`, a schema fragment naming WebHostAnt's own options (health path, wait
  deadline and interval, Cloudflare project folder, Render workspace, image and plan). An application mounts it and reads the values;
  WebHostAnt does not read them by itself. A test mounts it and compares the health path and wait defaults and the plan list with the code.
- Patch offered by the ConfigurAnt lane.

## [0.0.72] — Docs: claim-to-command audit 4 (SECOND-HOST)

`docs/SECOND-HOST.md` heading for the Render cost estimate now says it predates the build: `src/render.rs` and `src/render_target.rs` exist, tested against a fake only. Checked by listing the public items in both files and `ROADMAP.md`; no code change.

## [0.0.71] — docs: HTTPS-CLIENT-NEEDS says the need is answered

The need note still said the HTTPAnt client could not do https. It now carries a status line: answered, with the client version and the files that use it. Checked by reading `Cargo.toml` and HTTPAnt `origin/main` README.

Claim-to-command audit 3: RENDER-FACTS read against `src/render.rs`, `src/render_target.rs` and the example (every named item exists); PATENT-SWEEP audited: a status note records that idea 3 has had one real staging run (ROADMAP C8d), ideas 4 and 6 still have none, and no later code touches a re-read trigger.

## [0.0.70] — ci: portfolio workflow pinned to CodeRipper 0.48.1

The portfolio job now uses ciresnave/coderipper portfolio.yml at 467fd259 (CodeRipper 0.48.1). CI only; no code change.

## [0.0.69] — docs: design docs state what is built (claim-to-command audit 2)

DOMAINS-DESIGN, ROLLBACK-DESIGN, DATA-AFTER-ROLLBACK-DESIGN, EDGE-AND-AGNOSTICISM, TLS-NEED-LIST and CONSUMER-CONTRACT no longer say nothing is built; each status line now says what exists and what has never run for real. Docs only; every claim was checked against the code at 54d8019.

## [0.0.68] — ROADMAP C9 and README state what is true now

The C9 row says the workflow exists (dispatch only, never run) and what it still waits on: a registered runner, the secret and the variable. Documentation only.
The README's `unverified against a real account` line was stale (real runs 2026-11-08/09, ROADMAP C5/C6); claim-to-command audit: the README doctest and the 20 conformance tests were run and pass.

## [0.0.67] — C9: nightly self-hosted workflow for the real Cloudflare test

Adds `.github/workflows/real-cloudflare.yml`: runs `cargo test --test real_cloudflare` with `WEBHOSTANT_REAL_TARGET=1` on `[self-hosted, Windows, X64]` on a nightly schedule, manual dispatch and push to main (never a pull request), read-only permissions, environment `real-cloudflare`, main ref only. The token is `secrets.CLOUDFLARE_API_TOKEN` and the account id `vars.CLOUDFLARE_ACCOUNT_ID`, referenced by name only; the test is not `#[ignore]`d. Until a runner is registered the job waits and runs nothing. Verified by YAML parse and a grep that no `pull_request` trigger is present; the workflow has not run.

## [0.0.66] — docs: ROADMAP C5 and C6 stated true, and an EasyAnts card

Documentation only. The ROADMAP rows for C5 (the runnable example) and C6 (`Restore` for Cloudflare) still said both needed a by-hand run; both are built (`examples/deploy.rs`, `CloudflareTarget::restore`) and the plain-Worker shapes were closed by real runs on 2026-11-08 and 2026-11-09. The rows now say so, record the PM's 2026-11-19 decision of no further real run, and name the one thing still unproven: whether a Worker rollback reverts what a Container binding runs. Checked by reading `src/cloudflare.rs` and `docs/CLOUDFLARE-FACTS.md` at origin/main.

Adds `easyants-card.toml` at the repo root (format: ThinkersJournal/easyants `docs/CARD-FORMAT.md` at 12844fd). It is a `not-ready` card ("Name reserved, not released"): crates.io holds `webhostant` 0.0.0 only (read 2026-11-19), so no install link or example is given. No code changed.
Replaces `LICENSE-APACHE` with the canonical Apache-2.0 text (the old copy had missing words in sections 2 and 3 and "authorship covered by this License" for "authorship"); the new file is byte-identical to the canonical copy in ciresnave/PersistAnt (11358 bytes, sha256 `cfc7749b...`).

## [0.0.65] — Docs: ROADMAP C8a and C8d state what is true now

C8d no longer says the staging run is still to do (the PM ran it on 2026-11-16, recorded in the row), and C8a no longer says two httpant lines compile side by side: with webservant 0.4.12 `cargo tree -d --features local` lists no duplicate httpant crate (every httpant crate is 0.7.10). No code change.

## [0.0.64] — Added: `SecretAntStore`, a `Secrets` source over SecretAnt's store (ROADMAP C7b)

`secretant_source::SecretAntStore::open(ReadConfig)` reads SecretAnt's encrypted store through `SecretReader` (SecretAnt 0.1.5, raised from 0.0.2): `try_get(name)` tells a missing secret (`Ok(None)`) from an unreadable store (`Err`, SecretAnt's `ReadError` class), `names()` lists names only, and `Secrets::get` gives no value for both. Empty and non-UTF-8 values give no value, as `SecretAntSecrets` does. No audit: SecretAnt 0.1.5 has none. Verified: 7 new tests on a real store in a temporary folder (read by name, sorted names, wrong passphrase gives Denied, missing store gives Unreachable, store removed after open gives an error not a missing secret, a rotated value is seen at once, Debug shows nothing, a plan applies from it), and a mutation (swallowing every error) is caught; `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --all-features` pass. Not shown: the OS-bound unlock, or a store holding real secrets.

## [0.0.63] — Raise webservant to 0.4.12

The `local` feature depends on `webservant` 0.4.12 (published on crates.io; was 0.4.4), taking `httpant-server` 0.5.22 to 0.7.10 in the lockfile. Verified: `cargo clippy --all-targets --all-features -- -D warnings` clean and `cargo test --all-features` pass (186 + 5 + 2), unchanged from 0.4.4.

## [0.0.62] — Hygiene: FakeTarget holds secrets as SecretValue, SPDX headers, CodeRipper waivers

`FakeTarget` kept the secret values it was given as plain `String` under a derived `Debug`; they are now `SecretValue`, which prints `<redacted>` (CodeRipper SEC-012, a true positive). All 23 `.rs` files carry `// SPDX-License-Identifier: MIT OR Apache-2.0` (SUP-016). A new `.coderipper.toml` waives, with reasons, owner and removal condition, the three SEC-012 reports on fields that hold secret NAMES (`Profile`, `ReadBack`, `Observed`) until CodeRipper's type-aware SEC-012 lands. Verified: fmt, clippy and the full test suite pass (one re-run of the known flaky `a_call_that_outlives_its_limit_is_stopped_and_reported`). The Portfolio job is to be read on the PR. `fake::Fault` gains `OverwritesForeign` and `ClaimsUnsupportedIsSupported`, with tests that the conformance suite catches each: the README's claims that it fails on an overwritten foreign app and on an unsupported operation that does not error had checks but no test that they catch a bad target. The `local_staging` example set `BIND` before `ACME_CONTACT`, so LocalTarget refused a non-loopback `BIND` and the documented command exited 2 (found by the PM's real staging run on 2026-11-16, which reached Let's Encrypt staging after a local patch); the contact now comes first, a test holds that order, and the example prints the staging directory URL. ROADMAP C8d records the run and what is still unshown.

## [0.0.61] — Fix: the `local_staging` example builds only with `local`

`examples/local_staging.rs` uses `webservant` and `local_target`, both behind the `local` feature, so `cargo check --all-targets` without the feature failed with E0432 (red Portfolio job on main since #57). The example now declares `required-features = ["local"]`. Verified: `cargo check --all-targets` failed before the change, and passes both without the feature and with `--features local`.

## [0.0.60] — Docs: a real patent sweep record for the 0.0 line

`docs/PATENT-SWEEP.md` replaces the 0.0.0 placeholder: 10 ideas (plan/apply/read-back with a plan digest, host adapters with a conformance suite, automatic certificates and TLS read-back for local serving, secrets pushed by name, service definitions, probe, rollback, static hosting, domain attach), 13 recorded queries with a positive control, and the independent claims of 15 patents read in full or to the stated point. All 15 are clear as read, none needs review; the two closest active hits carry re-read triggers. Not a clearance, not legal advice. Root `PATENT-SWEEP.md` is now a pointer. No code change.

## [0.0.59] — CI: CodeRipper 0.47.5 (portfolio workflow pin moved)

Moves the shared portfolio workflow pin to coderipper c72a6e0, which installs CodeRipper 0.47.5. This repo has no `.coderipper.toml` and no rule names in other files, so `migrate-rule-ids.py` has nothing to rewrite (it exits 2: no config to read). No code change.

## [0.0.58] — C8d: an example for the staging reachability run

Adds `examples/local_staging.rs`: builds a `LocalTarget` site with `ACME_CONTACT` (authority left at its Let's Encrypt STAGING default), calls `check_reachable` once and prints the answer. `--fake-ca` runs it offline against a local stand-in. Verified offline: exit 0 with the fake CA; with the stand-in made to refuse, exit 1 and its reason printed (mutation applied and reverted); clippy clean. Not yet run against real staging.

## [0.0.57] — C8e: a service definition for the on-boot path (generated, shown, installed only with its digest)

Row C8e. New `service` module (no feature needed, adds no dependency): `ServiceSpec::systemd_unit` and `ServiceSpec::windows_service` build a `ServiceDefinition` (text, file name, `digest`, `show`), after checking every value (name charset, absolute paths, no control characters, a plain account name) and quoting every value for the target syntax (systemd: words double-quoted, `\`, `"`, `%` and `$` escaped; PowerShell: single-quoted, `'` doubled; a `"` in a Windows argument is refused). `install_unit_file(definition, approved_digest, dir)` writes a systemd unit only when given that definition's digest, never overwrites a file, never installs a Windows service, and does not run `systemctl`. No secret field exists. Six mutations (digest unchecked, overwrite allowed, `$` unescaped, control characters allowed, Windows installable, `'` undoubled) each fail a test. UNVERIFIED: neither text was run through a real `systemd-analyze verify` or a Windows host; SupervisorAnt does not exist, so this stays ours. Not breaking.

## [0.0.56] — Raise httpant-client to 0.7.10

The PM asked for the repin after httpant 0.7.10 (core, server, client) was published. `httpant-client` 0.7.1 to 0.7.10 (it also brings `httpant-core` 0.7.10 and `ipnet` into `Cargo.lock`); the 0.5.22 copies that remain come in through the published `webservant` 0.4.4, which is unchanged. Verified by the test suite with and without `--features local`. Not breaking.

## [0.0.55] — C8d: `ACME_CONTACT` opts in to a non-loopback `BIND` and `HTTP_BIND`

Row C8d, PM ruling option A. A `LocalTarget` app that already holds `ACME_CONTACT` may set a `BIND` or `HTTP_BIND` beyond loopback (a certificate authority must reach port 80); without it, or `allow_non_loopback`, the setting is still refused at apply. Order matters: `ACME_CONTACT` first. The default authority stays Let's Encrypt staging. Verified by the changed refusal test (refused without the contact, accepted after it, refused if the contact comes after). Not breaking. No network, no real CA.

## [0.0.54] - 2026-11-12

- Process only (CireSnave 2026-11-12, via the PM): changelog fragments. From now on a PR carries one `changelog.d/<topic>.md` and edits no version line, `Cargo.lock` or `CHANGELOG.md`; the PM stamps the version at merge with `tools/stamp-version.py`. Adds `tools/stamp-version.py`, `tools/check-fragment.py`, the `Changelog fragment` workflow and `changelog.d/README.md`, copied from `C:\Projects	oolsragment-stamp-kit`. A dry run with a throwaway fragment listed Cargo.toml, Cargo.lock and CHANGELOG.md. No code change. Version provisional; the PM allocates.

## [0.0.53] - 2026-11-11

- Row C8d, first slice (fake CA only; no real Let's Encrypt run yet): `LocalTarget` takes automatic certificates. New settings `ACME_CONTACT` (an email; setting it turns ACME on), `ACME_STAGING` (`true`/`false`), `ACME_DIRECTORY`, `ACME_ROOT`, `ACME_STORE`, `ACME_NAMES` (comma list) and `HTTP_BIND` (loopback unless `allow_non_loopback`, like `BIND`; with ACME both default to a free loopback port). Let's Encrypt STAGING is the default authority, so production is reached only by `ACME_STAGING=false`. `ReadTls` is now served (`Unverified` until `trust_operations`): the certificate is read back over a real handshake, names and `Renewal::Failed` come from WebServAnt's manager. New `LocalTarget::check_reachable(app_id)` wraps `Site::check_reachable()` (one issuance, throwaway store) and `with_acme_client` supplies a fake CA. Four mutations each fail a test. NOT covered: that the default directory really is staging (needs the network; WebServAnt's own check forces staging for production), and any real CA. The staging run waits for the PM and a public name with ports 80/443. Not breaking. Version provisional; the PM allocates.

## [0.0.52] - 2026-11-11

- Row C8c (stacked on 0.0.51): `LocalTarget` supports `Restore`. The snapshot is the settings held; restoring puts them back and restarts the site from them (stopping the one that ran), stops a site whose restored settings have nothing to serve (neither `FILES` nor `PROXY`), and for an app that did not exist stops its site and forgets it. A site that is not ours is refused and left as it was. The conformance suite's rollback checks now run against a real loopback site, and a changed folder is served again after a rollback (read back over a real request). Eight mutations each fail a test. Not breaking. Version provisional; the PM allocates.

## [0.0.51] - 2026-11-11

- Row C8b (stacked on 0.0.50): `local_target::LocalTarget` (feature `local`), a `Target` that serves an app from this machine with WebServAnt 0.4.4. `Create` registers the app, `SetSetting` records `FILES`, `BIND` (loopback unless `allow_non_loopback`; default a free `127.0.0.1` port) or `PROXY` (`/prefix=http://upstream`); any other setting name is refused when applied, never recorded. `finish_apply` starts the site, or stops and restarts it, once per apply. `observe` returns the settings held and asks the running site over a real request whether it answers its health path. Secrets, domains, `ReadTls` and `Restore` are `No` (C8d, C8c). The conformance suite passes against a real loopback site (using `Profile` from 0.0.50, with a test wrapper for the unreachable/failing-step/foreign-app scenarios). Fifteen mutations each fail a test. Adds `tokio/rt-multi-thread` to the `local` feature. Behaviour on another operating system, and with TLS, is UNVERIFIED. Version provisional; the PM allocates.

## [0.0.50] - 2026-11-10

- Conformance suite: `Profile` and `run_with(&Profile, make)`. The suite's app is no longer fixed to a `BASE_URL` setting and an `API_TOKEN` secret: a target that accepts only certain setting names (a local server: `FILES`, `BIND`) or holds no secrets passes its own profile; the checks that need a secret are skipped for a profile without one, and a by-hand `SetSecret` must still be an `Unsupported` error. `run(make)` is `run_with(&Profile::default(), make)`, so every existing caller is unchanged. Not breaking (additive). Three mutations of the new code survive as equivalent (the independent read-back lines are shadowed by the host's own read-back; the secretless leak check has no secret to leak). Prepares C8b (`LocalTarget`). Version provisional; the PM allocates.

## [0.0.49] - 2026-11-10

- Row C7a: feature `secretant` (optional `secretant` 0.0.2) and `SecretAntSecrets`, a `Secrets` source over a getter that returns SecretAnt's `SecretValue`. A value that is not UTF-8 gives no value (no lossy copy), an empty value gives no value, `Debug` shows no value. The store (C7b) waits for SecretAnt; our `SecretValue` stays text (no breaking swap). Four mutations (lossy text, empty allowed, name ignored, Debug shows a value) each fail a test. Version provisional; the PM allocates.

## [0.0.48] - 2026-11-10

- Render, the first PASSING real run (PM, 2026-11-10, run 3 at `render-example@6e44811`): create, a second apply with one deploy at the end, read-back, rollback and cleanup on a free service; the workspace's service count was 0 before and after. Recorded with what it does NOT show in `docs/RENDER-FACTS.md`. Runs 1 and 2 failed only because a Git Bash rewrote `--health-path /` into a Windows path; so `create_web_service` now refuses a health path that is not a URL path (one slash, then letters, digits and `- _ . ~ /`) before any call. Five mutations (slash not required, `//` allowed, `:` allowed, space allowed, check not applied) each fail a test. Version provisional; the PM allocates.

- Render: the first real run (PM, 2026-11-10) created the service and cleaned up, but the first deploy did not finish in 600 s and the run said only that. Now `wait_live` notes each status Render reports, the word exactly as sent, when it CHANGES (so a timeout leaves the last one seen in `diagnostics()`), `Deploy` carries that `word`, and `examples/render_deploy.rs` prints the adapter log when a run fails; it also takes `--port` (sets the `PORT` variable: nginx listens on 80 while Render expects 10000, UNVERIFIED as the cause). The timeout is NOT raised. Three mutations (never noted; noted on every read; parsed label noted instead of the word) each fail a test. Version provisional; the PM allocates.

- `examples/render_deploy.rs` (stacked on 0.0.46) and `RenderApi::service_count`: one throwaway free-tier Render service end to end for the by-hand real-account check: count the workspace's services, create, a second apply (two settings and a dummy secret, one deploy at the end), roll back, then delete the service it made (also on failure; only when the marker shows it is ours) and count again; it passes only when the count is unchanged. The key comes from `RENDER_API_KEY` only; output is fixed labels and service counts; a name not starting `webhostant-check` is refused. Nothing ran against Render yet. Version provisional; the PM allocates.
## [0.0.47] - 2026-11-10

- Row C8a (stacked on 0.0.46): feature `local` (optional `webservant` 0.4.4 and `x509-parser` 0.18) and `local::read_tls(site, name)`: the certificate a running WebServAnt site presents, read over a real handshake (`RunningSite::served_certificate`), as a `TlsStatus` (expiry as RFC 3339, issuer, and, when the site has automatic certificates, the covered names and how the last renewal ended; a certificate from files says `Renewal::Unknown`). The handshake does not validate the certificate, so the answer is for reporting only. Found while testing: a listener holding one certificate from files serves it for ANY name a client sends, so the names reported come from the certificate's own DNS subject alternative names, never from the name asked (an echo would claim coverage). Tested on a loopback port with a self-signed pair from `rcgen`, no network. Ten mutations (asked name echoed; month, leap-day, range and unit slips in the date; failed or absent renewal reported as success; issuer dropped; manager names ignored; unreadable names invented) each fail a test. The real path against Let's Encrypt is row C8d. Not breaking (new optional feature). Version provisional; the PM allocates.

## [0.0.46] - 2026-11-10

- Render adapter: one deploy at the end of an apply (stacked on 0.0.45). `Target` gains `finish_apply(app_id)` (default: nothing), called by `Host::apply` once after every step is applied and before the read-back, never after a failed step; a failure there is an `ApplyFailed` with a rollback point, like a failed step. `RenderTarget` no longer deploys after each `SetSetting`/`SetSecret`: it marks a deploy pending and `finish_apply` triggers ONE deploy and waits until it is live (a plan with four variable changes made four deploys before; now one). `Create` still deploys on its own; a plan with no variable change makes no extra deploy. Seven mutations (never deploys; deploys per change again; secret not marked; pending never cleared; deploys with nothing pending; host never calls the hook; hook failure ignored) each fail a test. The fake's drop-after-N count for the conformance suite goes from six to five changing calls. Not breaking for callers (a new defaulted method; a custom `Target` is unaffected). Behaviour against a real Render account is UNVERIFIED until the PM-approved run. Version provisional; the PM allocates.

## [0.0.45] - 2026-11-10

- Docs: ROADMAP row C8 (local serving and TLS) split into C8a to C8e, the first (a `local` feature and the `ReadTls` read-back from a real handshake) buildable now against webservant 0.4.4. Noted: webservant pins httpant `~0.5.22` while we use `httpant-client` 0.7.1, so two httpant lines compile together until webservant moves. No code change. Version provisional; the PM allocates.

## [0.0.44] - 2026-11-10

- Dependency: `httpant-client` 0.5.22 -> 0.7.1 (CireSnave's keep-current rule; the PM named 0.7.1 as published). No code change needed: clippy with warnings denied, all tests and doc tests pass. `a_call_that_outlives_its_limit_is_stopped_and_reported` failed once in two runs and passed in two (the known flaky test; it measures a time limit). Version provisional; the PM allocates.

## [0.0.43] - 2026-11-09

- Docs: recorded the PM's first real run of `tests/real_cloudflare.rs` on the test account (5 passed, Workers 0 before and after, same fingerprint; `docs/REAL-TARGET-TESTS.md`). No code change. Version provisional; the PM allocates.

## [0.0.42] - 2026-11-08

- Dependency: `configurant` 0.5.43 -> 0.7.2 (optional feature `configurant`; CireSnave's keep-current rule). 0.7.0 is Breaking upstream (an unset table is absent), 0.7.1 and 0.7.2 add `Config::project`/`configurant project --format env|wrangler|compose`; WebHostAnt's `configurant_source` needed no code change and all tests, clippy and doc tests pass. Possible later use of `project --format wrangler` is not started. No behaviour change. Version provisional; the PM allocates.

## [0.0.41] - 2026-11-08

- Render adapter, slice 3 (stacked on 0.0.40): `Restore` and `ReadTls` for `RenderTarget`, against the schema-shaped fake. `RenderApi` gains `live_deploy` (`GET /services/{id}/deploys?status=live&limit=1`; a deploy in the answer that is not live is an error), `delete_service` and `delete_env_var`. `snapshot` records the live deploy id; `restore` rolls back to it (`POST /services/{id}/rollback`, waited until live) and then ALWAYS reconciles the variables, because whether Render's rollback restores them is UNVERIFIED: a setting back to its snapshot value, a variable made later deleted, the secret-names variable put back, one redeploy at the end if anything changed. When the service did not exist at the snapshot, restore deletes the service this apply created, and only when the marker shows it is ours. Not undone, and said so in the docs: data in a database or disk, custom domains attached since, a secret's old value (a secret gone since the snapshot shows as a difference in the read-back). `ReadTls` reports the custom domains Render has VERIFIED, no expiry, no issuer and an `Unknown` renewal (Render's domain schema has none); an unverified name has no certificate yet and is left out. `supports(Restore)` and `supports(ReadTls)` move from `No` to `Unverified` (`Yes` once trusted); `DeleteSecret` stays `No`. The conformance suite now runs against Render's `Restore` and `ReadTls` (the fake drops the network after the sixth changing call for the lost-host check). Eight mutations (no live deploy recorded; delete without the ownership check; later variables kept; settings not put back; secret-names variable left; unverified domain counted; an expiry invented; the wrong deploy rolled back to) each fail a test. Shapes are from the published schema, **not** a live answer (no Render account yet). Breaking? No: no new variants. Version provisional; the PM allocates.

## [0.0.40] - 2026-11-08

- Cloudflare path row C9, the real-target tests (`tests/real_cloudflare.rs`, `docs/REAL-TARGET-TESTS.md`): what `examples/deploy.rs` did by hand, as a test for a self-hosted runner and the D6 test account: create, setting, secret, delete the secret, a later change rolled back, and a first deploy rolled back, on throwaway `webhostant-ci-...` Workers. A real run only when `WEBHOSTANT_REAL_TARGET=1`; then `CLOUDFLARE_ACCOUNT_ID` (the environment, so CI can substitute) and `CLOUDFLARE_API_TOKEN` (the secrets store) are required, and a missing or blank one fails the run by name, never skips. Not `#[ignore]`, not behind a feature: it always compiles, and on GitHub-hosted runners it prints one fixed line and returns. The account's Workers are counted and fingerprinted before and after (through the REST list, across pages), a guard deletes every Worker made even on a panic, and a leftover Worker fails the run; nothing prints a token, a value, a Worker name or the account id. **The real path has not been run**: it needs the vault, which the PM runs through `with-secret`; only the flag rules, the list parsing, the names and the failure paths ran here (six mutations each fail a test). The workflow file waits on the PM (runner label, secret delivery). No library change. Version provisional; the PM allocates.

## [0.0.39] - 2026-11-08

- Cloudflare path row C6, `Restore` for the Cloudflare adapter: `snapshot` records the version deployed now (from `deployments list`); `restore` runs `wrangler rollback <that version> --name ... --yes`, or, when the app did not exist at the snapshot, deletes the Worker this apply created (`wrangler delete ... --force`), and only when the marker shows it is ours (a Worker that is not ours, or an absent one, is never deleted). `supports(Restore)` moves from `No` to `Unverified` (`Yes` once trusted). A version id that is not hex digits and dashes is never sent (it could be read as a flag); both calls carry the flag that skips wrangler's question. What a rollback does NOT undo is stated in the code and in `docs/ROLLBACK-DESIGN.md`: data in any store, a container's image or instances (UNVERIFIED whether a Worker rollback changes what a Container binding runs), a secret's old value, domain bindings. The conformance suite now runs against the Cloudflare adapter's `Restore` too (the fake wrangler keeps a version history, and drops the network after the third change for the lost-host check). `examples/deploy.rs` gains `--trust restore` and `--rollback-after` for checking it on a throwaway Worker. Mutations (delete without the ownership check; version id unchecked; no snapshot handle; Restore always `Yes`; `--yes` dropped; a failed rollback reported as success) each fail a test. **Run for real on a throwaway Worker on 2026-11-08** (see `docs/CLOUDFLARE-FACTS.md`): restoring a first deploy deletes the Worker; restoring a later version puts the settings back, and, because a real rollback leaves a secret made after the snapshot in place and then Cloudflare refuses secret changes (code 10215), `restore` deletes the secrets the snapshot did not have BEFORE the rollback. The first attempt failed on exactly that; the fake wrangler now behaves the same way. Not breaking. Version provisional; the PM allocates.

## [0.0.38] - 2026-11-08

- Cloudflare path, the first real run (stacked on 0.0.37): `examples/deploy.rs` ran by hand on a throwaway Worker (`webhostant-check`, no container or data, a dummy secret value, PM-approved, then deleted; the account's Workers counted the same before and after). `Create`, `SetSetting`, `SetSecret` and `DeleteSecret` each applied and read back, and the answer shapes of `deployments list`, `versions view` and `secret list`, and error code 10007 for a missing Worker, match what the adapter assumed. Recorded in `docs/CLOUDFLARE-FACTS.md`; the UNVERIFIED comments in `src/cloudflare.rs` for those shapes now say they were checked. Operations still default to `Unverified` until a caller trusts them (one run by hand is not the D6 account); `Restore`, containers, domains and API-token logins were not tried. No behaviour change. Version provisional; the PM allocates.

## [0.0.37] - 2026-11-08

- Cloudflare path row C5, the runnable example (`examples/deploy.rs`): preflight, then plan, then apply only the plan whose digest you pass, then read back, for one Cloudflare Worker from the command line. Without `--approve` it prints the plan and its digest and changes nothing; with `--approve <digest>` it applies exactly that plan (a changed plan is refused by the existing digest check). Secret values are read from environment variables of the secret's name (`EnvSecrets`), never from arguments; `--trust` names the operations a real run has proven, one at a time, as `docs/RELEASE-CHECKLIST.md` now says. It uses everything C1 to C4 added: `--without-secret`, `EnvSecrets`, the waiting probe after each deploy, and the preflight. **Not run against a real account yet**: that run needs CireSnave's wrangler login or the D6 account, and waits for the PM's go. Only its argument errors were exercised here. After the apply it prints no name or count derived from what was read back, only the step count and health (CodeQL: cleartext logging of secret names; a count taken from the names is flagged too); the plan it prints before approval still names each secret, because the person approving must see which are pushed. No library change. Version provisional; the PM allocates.

## [0.0.36] - 2026-11-08

- Cloudflare path row C4, preflight (module `preflight`): `Preflight::run` reads, and changes nothing, to say before a deploy whether `wrangler` is present and at least 4.141.0 (compared as numbers), whether there is a login (`wrangler whoami --json`, `loggedIn`), which needed token scopes are missing (named; the Containers scopes only for `with_containers`), and for a container whether Docker is installed with a running daemon. A login that lists no scopes (an API token) is `Unknown`, never `Ok`, and does not block. The report carries no email, account id or name, or token (a test with canaries checks it). The scope names are those the working demo login held on 2026-11-08 (`whoami --json` `tokenPermissions`); that they are the minimum is UNVERIFIED (D6). `ProcessRunner::program` runs another program (`docker`) the same way. Mutations (a missing scope passes; versions compared as text; the person echoed; a stopped daemon passes; Docker checked for a plain Worker) each fail a test. Not breaking. Version provisional; the PM allocates.

## [0.0.35] - 2026-11-08

- Cloudflare path row C3, readiness (stacked on 0.0.34): `wait_until_healthy`, `HealthProbe::wait` and `into_waiting_probe`, with `WaitPolicy` (default 10 minutes, every 15 seconds, from Humboldt's 2026-11-08 demo) and `Waited` (every answer in order, so a failure says what the app said). It asks at least once, stops at once on healthy, never retries a `Refused` (the private-address guard), and never sleeps past the deadline. `CloudflareTarget::with_ready_wait` waits after `Create` and each `SetSetting` deploy and fails that step if the app does not come up, so the failed apply carries its rollback point; planning and read-back keep the plain probe. Also pinned by a test: a notice on stderr with exit 0 is a success (only the exit code decides; the demo's PowerShell script read an npm notice as an error). The Windows `cmd /C wrangler` path was already in `ProcessRunner`. Mutations (retry a refusal; ignore the deadline; sleep after success; wait after a secret put; stderr decides) each fail a test. Not breaking. Version provisional; the PM allocates.

## [0.0.34] - 2026-11-08

- Cloudflare path row C2: `EnvSecrets`, a `Secrets` source that reads named environment variables, which is how Humboldt's 2026-11-08 demo deploy delivered `DATABASE_URL` (a tool exports it to one process). A secret reads the variable of its own name, or another via `EnvSecrets::var`; an unset, empty or non-text variable gives no value (an empty secret is never sent), so `apply` still stops with `MissingSecret` before changing anything. `with_lookup` replaces the environment for tests. Its `Debug` shows mapped names, never a value. Mutations (empty value passed through; mapping ignored) fail tests. Not breaking: new public type. Version provisional; the PM allocates.

## [0.0.33] - 2026-11-08

- Cloudflare path row C1: a secret the app must NOT have is deleted. `AppManifest::without_secret`, `Op::DeleteSecret`, `Step::DeleteSecret`; a plan adds the delete only when the host holds that name (printed `delete secret NAME`, part of the plan digest, checked gone on read-back). Cloudflare runs `wrangler secret delete` (name in the arguments, the confirmation on stdin, the name kept out of its log and errors; the real wrangler 4.141.0 accepts the arguments in the dry-run test); the fake wrangler answers `Secret not found` for a name it does not hold (an assumed shape, UNVERIFIED until D6). Render answers `DeleteSecret` = `No`. A name declared both wanted and unwanted is `Error::SecretBothWays`. Why: a Cloudflare deploy keeps secrets that were not deleted, and Humboldt's 2026-11-08 demo deploy had to delete three by hand. Mutations (plan never deletes; digest omits the delete; read-back ignores it; misspelled wrangler argument; name in the log) each fail a test. Breaking pre-1.0: new public enum variants (`Op`, `Step`, `Error`). Version provisional; the PM allocates.

## [0.0.32] - 2026-11-08

- Docs: ROADMAP gains the Cloudflare path build order (rows C1 to C8) from Humboldt's by-hand demo deploy of 2026-11-08, and states what is already built. No code change. Version provisional; the PM allocates.

## [0.0.31] - 2026-10-31

- Render adapter, slice 2 (module `render_target`; stacked on 0.0.30): `RenderTarget`, a `Target` over `RenderApi`. A service is ours when its variable `WEBHOSTANT_APP` equals the app id; a secret is a variable whose name is listed in `WEBHOSTANT_SECRETS` and is reported by name only (Render's variable schema has no secret flag; whether the API shows a value to a token holder is UNVERIFIED). Create waits for the first deploy; every variable change triggers a deploy that is waited for (whether Render redeploys by itself on a variable change is UNVERIFIED); a failed deploy is an error, a deploy that never goes live is `TimedOut`. Domains are bound with the custom-domain call. `Restore` and `ReadTls` are `No` for now. Every operation is `Unverified` until trusted. The conformance suite passes against a fake that answers in the schema's shapes. Six mutations (secret left in settings, in-progress counted as live, failed deploy ignored, restore claimed, secret not listed, everything ours) fail tests. `RenderApi::create_web_service` now returns `Created` (service plus first deploy id). Per the PM's ruling the secret limitation is stated loudly: in the module docs, in `RenderTarget::help()` and in `docs/SECOND-HOST.md` (on Render a secret is an ordinary environment variable that the API may show to any holder of the API key; use a dedicated workspace and key); `RenderTarget` and `RenderApi` have a `Debug` that carries no value, and a test checks `Debug`, `help()` and the log for a canary. Version 0.0.31 allocated by the PM.

## [0.0.30] - 2026-10-31

- Render adapter, slice 1 of about five (module `render`; recommended in `docs/SECOND-HOST.md`): `RenderApi` over the existing `Rest` trait for the calls the adapter will make: find a service by exact name and workspace, create a web service that runs a container image (plan checked against the schema's list before any call), read and set variables and secret files, list and add custom domains (with `verified` from `verificationStatus`), trigger and read deploys (status words classified; an unknown word is never live), and roll back. Shapes are from Render's published OpenAPI file, **not** a live answer (no Render account yet); tests use a fake that answers in them. Not yet a `Target`. Seven mutations (substring name match, other workspace, unknown status as live, plan unchecked, domain answer for another name, deploy answer for another deploy, full page trusted) each fail a test. A secret value never appears in an error. `cloudflare_domains::Method` gains `Post` and its `plain_id` is shared. Version provisional; the PM allocates.

## [0.0.29] - 2026-10-31

- Docs: `docs/SECOND-HOST.md`, Render, DigitalOcean App Platform and Fly.io read against DESIGN 3.1's six criteria from their published OpenAPI files and documentation pages, each cell naming what was read and marking the rest UNVERIFIED. Recommends Render, with the build cost (about five PRs) and what could not be read. Also commits the rewritten `HANDOFF.md`. No code change. Version provisional; the PM allocates.

## [0.0.28] - 2026-10-31

- ConfigurAnt integration, first slice (cargo feature `configurant`, module `configurant_source`, on ConfigurAnt 0.5.43): `project_settings` renders an app's declared plain settings from a resolved ConfigurAnt configuration into the `Config` that planning takes (found by the schema value's `env` name, else its `key`; unset values are left out so planning reports them missing), and `secret_sources` returns the schema's `source` reference for each of the app's secrets, naming a secret without ever reading its value. A value the schema marks `secret` can never be projected as a plain setting, and a manifest secret the schema does not mark secret is refused; neither error shows a value. This is DESIGN 6.3 item 1 (projection) and needs nothing new from ConfigurAnt. Mutations (secret check removed in either direction; the source reference replaced by the value) fail tests; an end-to-end test plans and applies with projected settings. CI now builds, lints, tests and documents with `--all-features`. Version provisional; the PM allocates.

## [0.0.27] - 2026-10-31

- `ReadTls` for Cloudflare, from the zone's certificate packs (`GET /zones/{zone_id}/ssl/certificate_packs`; fields read from Cloudflare's published OpenAPI schema, not a live answer, D6): `Domains::certificate_packs` and `tls_findings`. The status reports the soonest expiry among **active** packs that cover the app's bound hostnames (a `*.` wildcard covers one label only), the issuer, and a failed renewal only when a covering pack is `*_timed_out` or has validation errors; otherwise the renewal is `Unknown` because the schema carries no renewal history. A pending pack claims no expiry; dates that cannot be compared as text claim none; more than one page is refused. Like `BindDomain`, `ReadTls` is `No` without `with_domains`, `Unverified` until trusted; the adapter asks the Worker side first, so an unreachable or foreign host is never answered for. Mutations (wildcard over many labels; pending counted as active; latest instead of soonest expiry) fail tests; the conformance suite passes with `ReadTls` trusted. Version provisional; the PM allocates.

## [0.0.26] - 2026-10-31

- Domain binding for Cloudflare over the Workers REST API (`cloudflare_domains`: `Rest` trait, `Domains` list/attach/detach, `HttpRest` on httpant-client with the private-address guard on and redirects off). `CloudflareTarget::with_domains` turns `BindDomain` from `No` to `Unverified` (and `Yes` once trusted); `observe` then reads the app's bound hostnames. Shapes are those of Cloudflare's published OpenAPI schema, **not** a recorded live answer (D6): tests use a fake that answers in those shapes. Negative controls (each mutation fails a test): a hostname held by another Worker is never overwritten (no write is sent); an attach answer naming a different hostname is refused; a `success:false`, non-2xx or non-JSON answer is an error that carries Cloudflare's code and message; more than one page is refused, not truncated; ids that could add path segments are refused; the API token never appears in `Debug` or errors. The conformance suite passes with domains bound through the fake REST. `ReadTls` is still `Unverified` (certificate fields not extracted). Version provisional; the PM allocates.

## [0.0.25] - 2026-10-31

- Docs: the Workers custom-domains REST calls (list, get, attach, detach) read from Cloudflare's published OpenAPI schema into `docs/CLOUDFLARE-FACTS.md`, with what the schema does not say (idempotence, the code for a hostname held by another Worker, certificate expiry); this replaces "endpoint path not read". New `docs/RELEASE-CHECKLIST.md`: the by-hand check before a release that touches the Cloudflare adapter, until the D6 test account exists. No code change. Version provisional; the PM allocates.

## [0.0.24] - 2026-10-31

- Real health probe (`HealthProbe`, `Health`), built on the published `httpant-client` 0.5.22: one `GET` of the app's health path; `200` is healthy, any other status is reported as itself, and redirects are never followed (a `302` to a login page is `Status(302)`, not healthy). The private-address guard (`refuse_private_addresses`) is on by default and plain `http` is refused with it; `allow_private(true)` opts in for local development. `HealthProbe::into_probe` gives the closure `CloudflareTarget::new` takes. Mutations (guard off; `3xx` counted healthy) fail tests; a positive control shows the same server is healthy once opted in. Adds dependencies `httpant-client` (https) and `tokio` (rt). Not yet wired into a default; the consumer chooses the URL. Version provisional; the PM allocates.

## [0.0.23] - 2026-10-31

- Cloudflare dry-run row 2: the arguments of every other `wrangler` call the adapter makes (`deployments list`, `versions view`, `secret list`, `secret put`; now built by small functions the code and the test share) are checked by the **real** wrangler 4.141.0 with no credentials, an empty config directory and `CI=1`: it parses its arguments and stops at "set a CLOUDFLARE_API_TOKEN" before any network call, so it cannot reach a real account. Mutation (`--format` misspelled) fails it with wrangler's "Unknown argument"; a positive-control test shows an unknown flag is reported. This proves the flags exist, not what Cloudflare answers (output shapes stay UNVERIFIED until D6). The test names each call by a fixed label and never prints its arguments (CodeQL cleartext-logging alerts); `secret_put_args` is now `secret_name_put_args`: it carries the secret's NAME only, the value goes on stdin. No public API change. Version provisional; the PM allocates.

## [0.0.22] - 2026-10-31

- First Cloudflare dry-run row: a test runs the **real** `wrangler deploy --dry-run` with the exact arguments the adapter sends (`deploy_args`, split out of `deploy`), which builds the Worker and exits before any upload, so it needs no account. It proves wrangler 4.141.0 accepts `--cwd`, `--name`, `--keep-vars` and `--var`, and that variable values are not echoed. Mutation (a misspelled flag) fails it with wrangler's own "Unknown arguments"; a second test shows the dry run can fail. CI installs `wrangler@4.141.0`. Does not verify anything on Cloudflare's side (D6). No public API change. Version provisional; the PM allocates.

## [0.0.21] - 2026-10-31

- Docs: `docs/HTTPS-CLIENT-NEEDS.md`, what WebHostAnt needs from the HTTPAnt client for https (Cloudflare API calls and a real health probe), each need marked must/should. No code change. Version provisional; the PM allocates.

## [0.0.20] - 2026-10-30

- Docs: `docs/TLS-NEED-LIST.md`, the need list for HTTPAnt (who terminates, certificate source, SNI, ALPN, renewal without restart, what HTTPAnt reports), each need marked must/should. HTTPAnt gets a certificate hole, not a TLS stack. No code change. Version provisional; the PM allocates.

## [0.0.19] - 2026-10-29

- Data after a rollback, as proposed in `docs/DATA-AFTER-ROLLBACK-DESIGN.md` and answered by the PM: `Migrations` (`NoData`, `Reversible`, `ForwardOnlyOlderTolerates` = additive-only, `ForwardOnlyOlderRefuses`) on the manifest, `Release` and `Host::plan_release` beside `Host::plan` (which keeps `Unknown`), `DataAfterRollback` on the plan, printed as a first `DATA:` line and included in `Plan::digest`, so an approved plan with the warning edited away is refused. `NeedsBackupRestore` is information, not a block; rollback still never touches data. Mutations (data left out of the digest; a refusing migration reported as following) fail tests. Breaking pre-1.0: `Plan` text gains a line, new public types.
- Secret names stay out of logs (CodeQL cleartext-logging alerts on this PR): the Cloudflare adapter's log, its errors and the timeout text withhold a secret's name (`secret put`, not `secret put <NAME>`); the fake target logs `set secret`. Names still appear in `Plan`'s text (the person approving must see which secrets are pushed) and in `Error::MissingSecret` (the person must know which one to supply); neither is logged by WebHostAnt. One test captures log, errors and call text for a recognisable fake name; putting the name back fails it.
- New `SECURITY.md` with the portfolio's "Supported versions" text (latest line gets fixes; an older line only when the backport is small; no period promised).

## [0.0.18] - 2026-10-29

- Docs: propose stating before apply whether data can follow a rollback (`docs/DATA-AFTER-ROLLBACK-DESIGN.md`): a `Migrations` policy on the manifest, a per-release flag, `DataAfterRollback` on the plan and in its digest. No code change. Version provisional; the PM allocates.

## [0.0.17] - 2026-10-29

- Docs: `docs/CLOUDFLARE-FACTS.md` records that Cloudflare custom domains have no wrangler bind or list command. Ruled by the PM: no Cloudflare `BindDomain`/`ReadTls` adapter until the D6 test account exists and HTTPAnt can carry REST calls. No code change.

## [0.0.16] - 2026-10-29

- Approved plans only (CONSUMER-CONTRACT section 2: "a hash so a tampered plan is refused"): `Plan::digest()` is a SHA-256 fingerprint of the app, undo note and every step (setting values, secret names only); `Host::apply_approved(plan, digest, secrets)` refuses a changed plan with the new `Error::PlanChanged` before the target is touched. `Host::apply` is unchanged. New dependency `sha2`. Mutation (digest ignores steps) fails two tests. Breaking pre-1.0: `Error` gains a variant. Version provisional; the PM allocates at gate.

## [0.0.14] - 2026-10-29

- Setting up domains, as proposed in `docs/DOMAINS-DESIGN.md`: `AppManifest::domain(name)`, `Step::BindDomain`, `Op::BindDomain`, `Observed.domains`, `ReadBack.domains`, `Error::InvalidDomain`. `plan` refuses a name that is not a plain host name before touching the target, and binds each declared name the target does not already show; the read-back fails unless every bound name is shown. Names bound but not declared are left alone. No DNS and no certificate work; rollback does not unbind. The Cloudflare adapter declares `BindDomain` as `No` (not built).
- Conformance: one new check; `fake::Fault::DomainNotBound` proves it can fail. Breaking pre-1.0: `Op`, `Step` and `Error` gain variants, `Observed` and `ReadBack` gain fields.

## [0.0.13] - 2026-10-29

- Docs: propose setting up domains (`docs/DOMAINS-DESIGN.md`): `AppManifest::domain`, `Step::BindDomain`, bound names in `Observed`, read-back and conformance. No code change.

## [0.0.12] - 2026-10-29

- TLS read-back: `Host::tls_status(app_id)` returns `TlsStatus { names, not_after, issuer, last_renewal }` as the target reports it (`Op::ReadTls`, `Target::tls_status`, defaulted to refuse). An app that is absent or not ours, an unreachable host and a target that cannot report are errors, never an empty status. Read-only; setting up domains is a later slice. The Cloudflare adapter does not implement it yet (stays `Unverified`, so `Unsupported`).
- Conformance: one new check; `fake::Fault::TlsEmptyInsteadOfError` proves it can fail. Breaking pre-1.0: `Op` gains a variant.

## [0.0.11] - 2026-10-29

- Rollback and per-step apply results, as ruled by the PM (`docs/ROLLBACK-DESIGN.md`). `apply` snapshots before the first step (when the target can restore) and, on any failure after it starts, returns `Error::ApplyFailed { steps, cause, rollback_point }` with one `StepOutcome` (`Applied`/`Skipped`/`Failed`) per step; a re-plan then resumes without repeating finished steps. `Host::rollback` restores, reads the target back, and answers `Rollback::Restored | Unchanged | Unknown { reason, details }`: never `Restored` unless the read-back matched. New `Op::Restore`, `Snapshot`, `Target::snapshot`/`restore` (defaulted: a target that does not override `restore` refuses), `Host::can_roll_back`, `Plan::undoable`. A target that cannot restore (Cloudflare, for now: `Support::No`) is told so in the plan text and gets no rollback point. Secrets: only the name set is restored.
- Conformance: five new checks and two scenarios (`FailsLastStepOnce`, `DropsAfterApply`; a custom `make` closure must handle them). `fake::Fault::RestoreDoesNothing` proves a dishonest restore is caught; mutations (read-back always passes; failed step not marked) fail the suite.
- Breaking (pre-1.0): `Op` and `Error` gain variants, `Applied` gains a field, `Scenario` gains variants.

## [0.0.10] - 2026-10-29

- Host-call timeouts: `cloudflare::ProcessRunner` now stops a `wrangler` call (and its child processes) that outlives its limit (`DEFAULT_TIMEOUT` 10 min, `ProcessRunner::with_timeout`) and returns the new `Error::TimedOut`, which says the target may be partly changed. A timeout is an error, never "absent". `ProcessRunner` is no longer a unit struct (use `ProcessRunner::default()`); new `Error` variant. Mutation (limit never fires) fails the test.

## [0.0.9] - 2026-10-29

- `docs/ROLLBACK-DESIGN.md`: proposed per-step apply results, `snapshot`/`restore` and a `Rollback` outcome that is never `Restored` unless read back. Design only; nothing built.

## [0.0.8] - 2026-10-29

- `conformance`: new check that an unreachable host is never reported as not installed (`Scenario::Unreachable`; `fake::Fault::UnreachableIsAbsent` proves it can fail). Adds public enum variants, so a custom `make` closure must handle `Scenario::Unreachable`.

## [0.0.7] - 2026-10-29

- `cloudflare::CloudflareTarget`: a `Target` that drives a pinned `wrangler` through a `Runner` trait (`ProcessRunner` runs the real one). Ownership is a `WEBHOSTANT_APP` marker setting; unreachable or unauthenticated is an error, never "absent"; secrets go in on stdin and are redacted from `Debug`, logs and errors. Every operation is `Unverified` until the caller opts in per operation (`trust_operations`): commands and flags were read from `wrangler 4.141.0 --help`, but what wrangler prints is assumed (marked UNVERIFIED in the code) until a test account exists (D6). Conformance suite passes against a fake runner; a mutation (secrets not stored) fails it. Adds `serde_json`. Not for release: patent sweep rows still owed.

## [0.0.6] - 2026-10-29

- `docs/CLOUDFLARE-FACTS.md`: Containers plan requirement not stated (probably paid); deploy documented only through `wrangler deploy` with local Docker. Docs only.

## [0.0.5] - 2026-10-29

- First code: contract types (`AppManifest`, `Plan`, `Step`, `Target`, `Host`), plan/apply/read-back, an in-memory `fake::FakeTarget` with deliberate faults, and `conformance::run` (plan inert; read-back proves apply; idempotent; no secret leak; refusals change nothing; foreign app never overwritten; unsupported is an error). No real adapter; Cloudflare is next. README example compiled as a doctest. Not for release: the patent sweep rows (PATENT-SWEEP.md) are still owed before a release with functionality.

## [0.0.4] - 2026-10-28

- DESIGN.md 4.1-4.3 and every other copy of the unauthenticated-signature claim replaced (retraction, not caveat). Rulings applied (docs only): Cloudflare is the only first target, secrets are pushed with a manual-paste fallback, and presence is a host-side check then an authenticated configuration retrieval, with no unauthenticated tier (`docs/CONSUMER-CONTRACT.md` 1a, 2a).

## [0.0.3] - 2026-10-28

- `docs/CONSUMER-CONTRACT.md` (what a consumer provides and gets back, generalised from Humboldt's installer design) and `docs/EDGE-AND-AGNOSTICISM.md` (edge/TLS as a capability interface; updated for the build-order ruling: local serving waits for WebServAnt, which waits for HTTPAnt). Docs only.

## [0.0.2] - 2026-10-28

- HANDOFF for the new WebHostAnt lane; ROADMAP records the spin-out ruling (board 320). Docs only.

## [0.0.1] - 2026-10-28

- Design note `docs/DESIGN.md`: goals, targets, detection, local TLS (build or adopt), ConfigurAnt and SecretAnt integration, adapter interface, threat model, slices, patent queries, decisions. Docs only; still no functionality, not published.

## [0.0.0] - 2026-10-28

- Name reserved with an empty placeholder crate.
