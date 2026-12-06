# Fresh-eyes README trials (EXPECTATIONS 6.24), 2026-12-04

Both agents: a new Sonnet sub-agent (model pinned, never Opus), given a copy of the README and the packaged crate (`cargo package`, extracted) as a path dependency.
**Substitutions and limits, for both:**

- Path dependency instead of crates.io (only the `0.0.0` placeholder is published there).
- No real hosting account: forbidden to run `wrangler`, log in, use a token or deploy. Nothing that calls a host was run.
- "Read only the README" was an instruction, not a sandbox: the library source sat on the same disk. The agents were sub-agents of the lane's own session, so the
  harness's standing project instructions were in their context; neither had this repository's files given to it.
- Windows only, cargo/rustc 1.100.1, one agent per trial.
- The reports below are as returned. The only change: the lane's temporary directory is written `<scratch>`.

## Trial 1: README and crate source as on `main` 84135857 (plus the `exclude` line in `Cargo.toml`)

Result by the agent: goal 1 (run the example) PASS with edits; goal 2 (put an app on a host) **FAIL**; goal 3 (write an adapter) **FAIL**.
The README was then rewritten.

````text
Trial of `webhostant` using only the README. Results: goal 1 PASS (with edits), goal 2 FAIL, goal 3 FAIL.

**Commands run** (in `<scratch>\trial\work`; I first read `README.md` with the Read tool)
1. `ls -la && cargo --version && export CARGO_BUILD_JOBS=2 && cargo new demo 2>&1 && cat demo/Cargo.toml` (cargo 1.100.1, edition 2024)
2. In `demo`: `export CARGO_BUILD_JOBS=2 && echo 'webhostant = { path = "<scratch>/trial/pkg/webhostant-0.1.0" }' >> Cargo.toml && sed -n '/^```rust/,/^```$/p' ../README.md | sed '1d;$d' > src/main.rs && cat src/main.rs && cargo run 2>&1; echo "exit=$?"` (the README block pasted verbatim; exit 101)
3. In `demo`: rebuilt `src/main.rs` from the same block with shell, then built and ran it:
   `{ sed -n '/^```rust/,/^```$/p' ../README.md | sed '1d;$d' | grep '^use '; echo; echo 'fn main() -> Result<(), webhostant::Error> {'; sed -n '/^```rust/,/^```$/p' ../README.md | sed '1d;$d' | grep -v -e '^use ' -e '^#' -e '^$' | sed 's/^/    /'; echo '    Ok(())'; echo '}'; } > src/main.rs && cat src/main.rs && cargo build 2>&1; echo "build=$?"; cargo run -q; echo "exit=$?"` (build=0, exit=0)

I opened no library files, docs or sources, and used no accounts. Nothing was published, committed or sent.

**Compiler error from the verbatim paste**
```
error: expected item, found keyword `let`
 --> src\main.rs:4:1
  |
4 | let app = AppManifest::new("my-app").setting("BASE_URL").secret("API_TOKEN");
  | ^^^
  | |
  | `let` cannot be used for global variables
  | help: consider using `static` or `const` instead of `let`
  |
  = note: for a full list of items that can appear in modules, see <https://doc.rust-lang.org/reference/items.html>

error: could not compile `demo` (bin "demo") due to 1 previous error
```

**Edits to the README code**
- Wrapped the statements in `fn main() -> Result<(), webhostant::Error> { ... }`, because the block has no `main`.
- Replaced the last line, `# Ok::<(), webhostant::Error>(())`, with `Ok(())`. It is rustdoc hidden-line syntax, which shows up literally in a Markdown README.
- The API calls themselves needed no changes.

**Program output, verbatim** (exit 0, so the `assert!` passed)
```
DATA: whether data can follow a rollback is NOT KNOWN; the consumer did not say
create my-app
set BASE_URL = https://example.invalid
set secret API_TOKEN (value not shown)
```

**Guesses**
- "Create a new project" means `cargo new`; I chose the name `demo`. The README says nothing about creating one.
- The snippet belongs in `src/main.rs`, and the `#` line stands for returning `Ok(())` from `main`.
- The default features are enough. This held for `FakeTarget`.

**Goal 1: PASS**, but not by copying and pasting.

**Goal 2: FAIL.** Steps I can take from the README:
1. Create a project and add the dependency.
2. Describe the app with `AppManifest::new(name)`, adding `.setting(..)` and `.secret(..)` for each one.
3. Put the setting values in a `Config` and the secret values in a `MapSecrets`.
4. Rehearse against `FakeTarget`: `Host::new`, `plan`, print the plan, `apply`, check `applied.read_back.healthy`.
5. Swap `FakeTarget::new()` for the Cloudflare target.

**The README stops at step 5.** It gives only the name `cloudflare::CloudflareTarget` and the comment "a real target (Cloudflare) replaces this". It does not say:
- how to construct the target, or how it takes credentials and an account ID;
- how to "opt in" so operations stop being `Unverified`, or what `Unverified` is (error, status or return value);
- how to give it the app itself. The example's manifest has a name, a setting and a secret, but no code, build output, Worker script or container image, so I cannot tell how "my web app" gets to the host;
- how to reach the deployed app or check it from outside. `read_back.healthy` is described as the target's own state matching, which does not show the app answers at a URL;
- how to roll back, although the README says rollback was run.

It points to `examples/deploy.rs`, `ROADMAP.md` and `docs/`, which I was not allowed to read and which a reader of the README alone does not have.

**Goal 3: FAIL.** I could not write an adapter or run the suite from the README. It names `Target` and `webhostant::conformance::run` but gives:
- no `Target` methods, signatures, associated types or module path;
- no arguments or return type for `conformance::run`, or how to read a failure;
- no statement of whether the suite is async, needs a feature, or needs a fresh or resettable target, a pre-seeded "foreign app" or a secrets source;
- no definition of "foreign app" or how ownership is recorded, and no way to declare or report an unsupported operation.

The list of what the suite fails on is a useful statement of intent, but not enough to implement against.

**Where the README fell short**
1. The example does not compile as pasted (no `main`, visible `#` line).
2. There is no dependency line, install step, toolchain or minimum Rust version, or feature information.
3. There are no steps for creating a project or running the example.
4. It shows no expected output.
5. The first output line, `DATA: whether data can follow a rollback is NOT KNOWN; the consumer did not say`, is unexplained. It reads like a warning about something the example left out, and nothing says what "data" or "the consumer" is or how to declare it.
6. There is no real-host path (the goal 2 list), even though the first line promises one.
7. The adapter contract is two sentences (the goal 3 list).
8. `plan`, `apply`, `Applied`, `read_back` and `Error` are explained only by inline comments, and failure handling is not shown.
9. The status paragraph is dense and mixes history (dates, a throwaway Worker) with what a user can do today. It also says the library is not ready for developer use until it passes this kind of trial.
10. A minor point: the dependency builds a network and TLS stack (including `ring`) even for the fake-only example. The README does not mention this or any build prerequisites. It built without trouble on this machine.

The trial project is at `<scratch>\trial\work\demo`.

— lane: webhostant
````

## Trial 2: the rewritten README, commit 8fafd51 on `lane/first-release-readiness` (a squash merge drops this id)

A stricter task than trial 1: build the Cloudflare program, and actually write an adapter and run the suite.
Result by the agent: goal 1 PASS (no edits, output identical); goal 2 PASS **for building only, never run**, with guesses; goal 3 PASS on the third attempt, **not from the README alone**
(it learned types from compiler errors, which quoted a few library source lines).

````text
Fresh-eyes trial of `webhostant`: Goal 1 PASS. Goal 2 PASS for building (with guesses; never run). Goal 3 PASS in the end (suite clean), but the README alone was not enough and I had to learn the types from compiler errors.

All work is under <scratch>\trial2\work (called W below). I ran no wrangler, login or deploy, and did no publish, commit, push or messaging. I did not open any library, registry or project files. One disclosure: rustc diagnostics quoted a few lines of the library's `src/target.rs` (the `Step` variant names and the `Renewal` enum with its doc comments).

## Commands
All via Bash, rustc and cargo 1.100.1, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=W/target (CARGO_TARGET_DIR was unset before).
1. `ls -la; cat README.md`
2. `cargo --version; rustc --version`
3. For noaccount, cfdeploy, adapter: `cargo new --vcs none <p>`, then appended the given `webhostant = { path = ... }` line to Cargo.toml.
4. An `awk` function extracted README rust blocks 1, 2 and 3 into the three `src/main.rs` files; `cat noaccount/Cargo.toml; wc -l */src/main.rs`.
5. noaccount: `cargo build`; `cargo run -q 2>stderr.txt >stdout.txt`; wrote expected.txt; `diff --strip-trailing-cr`.
6. cfdeploy: `cargo build` (unedited); wrote `worker/wrangler.jsonc` and `worker/src/index.js` by heredoc; `cat src/main.rs`; `sed` edits; `grep`; `cargo build`.
7. adapter: `cargo build` (skeleton, piped through `grep -v Compiling`); `python guess.py`; `cargo run` (attempt 1); `sed` fix; `cargo run` (attempt 2); four rounds of deliberately wrong probe code with `cargo build` (method signatures; Snapshot/TlsStatus/Step; field types; Renewal), each followed by restoring the saved main.rs; python edit; `cargo run` (attempt 3, clean); a mutation `cargo run -q`; restored and `cargo run -q`.

## Goal 1: PASS
No edits to the code. Build succeeded, run exit 0, stderr empty. stdout:
```
DATA: whether data can follow a rollback is NOT KNOWN; the consumer did not say
create my-app
set BASE_URL = https://example.invalid
set secret API_TOKEN (value not shown)
applied 3 steps; healthy
```
This is identical to the README's block (diff clean).

## Goal 2: PASS (build only)
The unedited README program built. The edited one also built (exit 0, no errors). No output to report, since it was never run.

Edits:
- `YOUR-SUBDOMAIN` became `example-subdomain` (invented; I have no account).
- The BASE_URL value `https://example.org` became `https://my-app.example-subdomain.workers.dev` (my app's own URL).
- Added `W/cfdeploy/worker/` with a `wrangler.jsonc` and a `src/index.js` that answers 200 on `/health` and reads `env.BASE_URL`.

Guesses and things the README leaves open:
- What a minimal Worker project must contain. I guessed `name`, `main` and `compatibility_date`.
- Whether `name` in the wrangler config must equal the `AppManifest` name, and which wins if they differ.
- How settings and secrets reach the Worker. I assumed they appear as `env.NAME`. It also does not say whether `vars` already in the wrangler config are kept, overwritten or reported as drift.
- `./worker` is presumably relative to the current directory, not to the crate. Not stated.
- `trust_operations` lists four ops. It does not say what each `Unverified` op risks, whether domains or secret deletion need more, or give the full list of `Op` values. A second deploy over an existing app may need an op that is not listed; I cannot tell.
- `HealthProbe::new().into_probe(..)` has no explanation: expected status, timeout, retries, redirects.
- The rollback comment says to call `host.rollback(&point)`, but the program only prints that a point exists and then exits. Nothing says whether a point can be saved and used in a later process, so with this program I cannot undo after seeing a bad result.
- `healthy: false` still exits 0. "Prove it is there" is left to the reader to turn into a failure.
- The digest flow does not say whether the digest is stable across runs or covers secret values or Worker code. It also does not say what happens on a second run when only the code changed: is the plan empty, and does the new code get deployed? This is a significant gap for "put my app on a host".
- `examples/deploy.rs` and `examples/preflight.rs` are referred to but are not available to someone who only has the dependency and README.

## Goal 3: PASS after three attempts
The skeleton "compiles as it stands": confirmed, with `todo!()` left in.

### Attempt 1 (first `cargo run` of my adapter): did not compile
```
error[E0599]: no variant, associated function, or constant named `Host` found for enum `webhostant::Error` in the current scope
  --> src\main.rs:30:31
error[E0560]: struct `Observed` has no field named `secrets`
  --> src\main.rs:67:13
   = note: available fields are: `secret_names`
error[E0599]: no variant, associated function, or constant named `Host` found for enum `webhostant::Error` in the current scope
  --> src\main.rs:82:31
error[E0599]: no variant, associated function, or constant named `Host` found for enum `webhostant::Error` in the current scope
  --> src\main.rs:95:40
error: could not compile `adapter` (bin "adapter") due to 4 previous errors
```
(Source-caret lines trimmed.)

Fixes: `secrets:` became `secret_names:`; `Error::Host(..)` became `Error::Target(..)`, a blind guess that compiled.

### Attempt 2 (first run of the suite): 4 failures, verbatim
```
rollback puts the app back, proven by read-back: expected Restored, got Unknown { reason: "restore failed: target `my-host` does not support Restore; choose a target that does, or do that step by hand", details: [] }
a half-finished apply can be rolled back: expected Restored with the app gone, got Unknown { reason: "restore failed: target `my-host` does not support Restore; choose a target that does, or do that step by hand", details: [] }
domain and certificate status is read from the target, never made up: a deployed app has no status: target `my-host` does not support ReadTls; choose a target that does, or do that step by hand
a declared domain is bound, proven by read-back, and not bound twice: apply failed: the apply stopped (3 applied, 1 failed, 0 not run): the target reported: not handled: BindDomain { name: "app.example.org" }. Roll back with the rollback point, or plan again to finish what is left

thread 'main' (73056) panicked at src\main.rs:126:5:
assertion failed: failures.is_empty()
```
Note that my `supports` already answered `Yes` to everything. The "does not support" text therefore comes from the trait's default `restore` and `tls_status` methods, and reads as if `supports` had said no. That is misleading.

### Attempt 3: clean
I added `snapshot`, `restore` and `tls_status`, plus the `BindDomain` and `DeleteSecret` arms. `cargo run` exited 0 and printed nothing.

Because a pass is silent, I ran a control: making `locate` return `Absent` for a foreign app produced 3 "never overwritten" failures and 1 domain/certificate "not ours" failure, with exit 101. Restoring it gave exit 0. So the suite really runs.

Final adapter: W\adapter\src\main.rs. Intermediate versions are skeleton.rs, attempt1.rs, attempt2.rs and attempt3.rs in W\adapter. The edits to the README skeleton were:
- `MyHost` became a struct holding a map of apps, scenario flags, call and applied counters, and a log.
- Every `todo!()` was filled in, including the six scenarios.
- `snapshot`, `restore` and `tls_status` were added, with their imports.

### Guesses, and how each was resolved
Not in the README; learned from compiler errors:
- `Observed { settings, secret_names, domains, healthy }`.
- `Step` variants `Create`, `SetSetting { name, value }`, `SetSecret { name }`, `DeleteSecret { name }`, `BindDomain { name }`. The field names were guesses that compiled.
- Signatures of `finish_apply`, `snapshot`, `restore` and `tls_status`.
- `Snapshot { existed: bool, observed: Observed, handle: Option<String> }`.
- `TlsStatus { names: Vec<String>, not_after: Option<String>, issuer: Option<String>, last_renewal: Renewal }`.
- `Renewal::{Succeeded, Failed(String), Unknown}`.

Pure guesses that the suite accepted but that remain unconfirmed:
- Which `Error` variant an adapter should return (`Error::Target(String)`), including for "unreachable".
- `Support::Yes` / `Support::No`, and `Presence::{Absent, Ours, NotOurs}`, taken from the README's comments.
- `observe` on an absent app returns an empty `Observed` with `healthy: false`, not an error.
- `healthy` means the app exists.
- `snapshot.handle = None`.
- `tls_status.names` is the list of bound domains, and an undeployed app is an `Err`.
- `FailsLastStepOnce` means exactly the third call fails, once.
- `DropsAfterApply` counts successful steps.
- I never overrode `finish_apply`, and I do not know when it is needed.

## Where the README fell short
1. The adapter section is the biggest gap. It lists none of the types an implementer must build or match: `Observed`, `Step`, `Op`, `Snapshot`, `TlsStatus`, `Renewal`, or the `Error` variant to return.
2. It gives no signatures for the four defaulted methods. It says to override `restore` but not that `snapshot` goes with it. (I added both together and did not test `restore` without `snapshot`.)
3. It does not say that the suite exercises `ReadTls`, domain binding and restore when `supports` answers `Yes`.
4. It does not say that success is silent, or how many checks ran.
5. `run_with` and `Profile` are named with no example (I did not need them).
6. The Cloudflare section has the gaps listed under Goal 2, mainly: Worker project requirements, the name relationship, redeploying changed code, rollback from a later process, and the unshipped examples.
7. "Add it" suggests `path = "../WebHostAnt"` (I used the path you gave me instead). It also says "Not ready for developer use until it passes the fresh-eyes trial", which is fine as a status note.
````

## Text-only edits after trial 2 (no re-trial)

No code or example changed. Added to the README, each read from `src/host.rs`, `src/cloudflare.rs` and `src/target.rs`: a plan does not cover code; `--name`;
`Op::DeleteSecret`; the rollback point is in memory; which default methods refuse; `Error::Target`; where the other types are documented; a pass is silent.
No trial has seen these sentences.

Still open from trial 2: what a minimal Worker project must contain; what happens to `vars` already in the `wrangler` config; what the digest does not cover (secret
values and code); probe timeouts; `healthy: false` does not make the program fail; no example of `run_with`; the adapter types are not listed in the README.

— lane: webhostant

## Trial 3: adapter only, commit 2fa3d0f on `lane/adapter-contract` (a squash merge may drop this id)

ROADMAP F2. One new Sonnet sub-agent, the README and the packaged crate, same limits as above; "README only" was again an instruction, not a sandbox.
**PASS on the first attempt**: an adapter answering `Yes` to all seven operations, overriding all four defaulted methods, with no compile error and no suite
failure. Its control (a foreign app read as `Absent`) failed the suite, and restoring it passed. It reported nothing in the README as shown to be wrong.
This is the lane's summary of the agent's report, not the report verbatim. It did not test how well the suite catches a broken `restore`, `tls_status` or bind.

Gaps it reported: how to construct `Error::NotOurs` and `Error::Unsupported`; foreign and absent apps outside `locate`; restoring a deleted secret, and domains;
that writes must be logged in `diagnostics`; what `healthy` must be. Sentences for these were added afterwards (read from `src/host.rs` and
`src/conformance.rs`); no trial has seen them.

— lane: webhostant
