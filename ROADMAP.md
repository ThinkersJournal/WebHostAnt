# Roadmap

Built at 0.0.31 (2026-11-08): the contract types and conformance harness, a Cloudflare Worker target (wrangler), Cloudflare domain binding and `ReadTls` over REST, a Render target, the HTTPAnt health probe, ConfigurAnt projection. Every real-account shape is still UNVERIFIED (D6). Original order, set by the PM on CireSnave's proposal (2026-10-28):

1. Wait for the Humboldt installer's first slices to show what the interface needs (extract after two consumers).
2. (Drafted: `docs/DESIGN.md`, awaiting CireSnave decisions.) A short design note and a build-or-adopt comparison (Caddy and other existing deployment/TLS tools, ACME libraries).
3. Host adapters, two or three first; local serving with automatic TLS; ConfigurAnt integration as its own row.

## Spin-out ruling (CireSnave 2026-10-28, board 320)

Adapters are built here from the start; the Humboldt installer depends on this crate; Humboldt is the first consumer and goal-setter, nothing Humboldt-specific lives here. First: consumer contract, edge/agnosticism answer, contract types + conformance harness. See HANDOFF.md.

## Build order ruling (CireSnave 2026-10-28, verbatim)

*"I'm thinking WebHostAnt's local serving should wait until WebServAnt is available. Similarly, WebServAnt should wait until HTTPAnt is available. If we work it that way then we build the tools before we build what sits on top of them. WebHostAnt can still build the remote hosting portions before that."*

Order: HTTPAnt -> WebServAnt (`webservant`) -> WebHostAnt local serving/TLS. Now: **Cloudflare is the only first target** (a Docker server needs local serving or a TLS front, so it waits), contract types and conformance harness for the remote contract. The Caddy/edge interface stays; Caddy is an optional external adapter.

## Target, secrets and presence ruling (CireSnave 2026-10-28, verbatim)

CireSnave, 2026-10-28, first-hand, verbatim: *"I'm fine with Cloudflare as the first remote server. Secrets should be pushed. The 'is our app here' would likely be a configuration retrieval request ... it is needed for configuration."* and *"we delay local serving entirely until WebServAnt is available. Doesn't that negate the docker server?"*

So: first remote target Cloudflare only; secrets are pushed (names and values from SecretAnt at deploy; manual paste is the fallback); presence is host-side (the host's API with the host credential), then an authenticated configuration retrieval from the app, with **no unauthenticated tier** (CireSnave: *"why would an 'Is our app here?' respond at all to unauthenticated users?"*); see `docs/CONSUMER-CONTRACT.md` 1a. Open for CireSnave: D6 test account, D7 ConfigurAnt additions, D8 ReleaseAnt.

## Cloudflare path (PM task 2026-11-08; CireSnave 2026-11-08 verbatim: *"Yes, go ahead and get WebHostAnt started on the Cloudflare path."*)

Requirements come from Humboldt's by-hand demo deploy of 2026-11-08 (`.lane-state/humboldt-demo-deploy*.ps1/.out`): install the database, `wrangler secret put` each secret, delete
secrets the app must not have, `wrangler deploy` (a Worker plus a container), poll `/health` until the container is up (about 10 minutes allowed), smoke checks. What went wrong by
hand, and the row that fixes it:

- A deploy KEEPS secrets that were not deleted, and the adapter cannot delete one: row C1.
- Secret values reached the script through the process environment (`with-secret`), with no `Secrets` source for that: row C2.
- A PowerShell script read an npm notice on stderr as an error; the adapter must trust the exit code only, and find `wrangler` behind its `.cmd` shim: row C3.
- The container needs minutes after `deploy` before `/health` answers: row C3.
- A token without the Containers scope fails late; scopes beyond Pages, Workers and Containers are unchecked: row C4.
- Worker secrets are write-only, so existence is checked by name (already so in `secret_names`).

One PR per row, red first, mutations listed in each PR. Rows C1 to C6 are buildable now against fakes; none needs a decision from CireSnave.

| Row | Slice | Needs |
|---|---|---|
| C1 | `Op::DeleteSecret` and `Step::DeleteSecret`: the manifest names secrets that must be absent; planning compares with the observed names; Cloudflare runs `wrangler secret delete`; plan text and digest show it | nothing |
| C2 | `EnvSecrets`: a `Secrets` source that reads named environment variables (what `with-secret` exports); a value never reaches `Debug`, errors or the log | nothing |
| C3 | Deploy hardening: success from the exit code only, the real `wrangler` found on Windows, and a readiness wait (`HealthProbe` retried until a deadline, each answer reported) after a container deploy | nothing |
| C4 | Read-only preflight: `wrangler` and Docker present and recent enough, login present, token scopes that the deploy needs named as present or missing (names only) | nothing |
| C5 | (DONE: `examples/deploy.rs` is the example: plan, show the digest, approve, apply, read back, `--rollback-after`; the plain-Worker shapes were closed by real runs on a throwaway Worker on 2026-11-08 and 2026-11-09, `docs/CLOUDFLARE-FACTS.md`.) **Decided 2026-11-19 (PM): no further real run.** **Still UNVERIFIED: whether a Worker rollback reverts what a Container binding runs** (it needs Docker and a container Worker project this repo does not hold); a container deploy stays unproven | nothing |
| C6 | (DONE: `CloudflareTarget::restore` rolls back to the snapshot's version id, or deletes a Worker this apply created; conformance-tested against a fake and run for real twice on 2026-11-08.) Its doc comment states what a rollback does not undo: data in a store, a secret's old value, domain bindings, and a container's image or instances (**UNVERIFIED**, as in C5) | nothing |
| C7a | `secretant` feature: `SecretAntSecrets`, a `Secrets` source over a getter returning SecretAnt's `SecretValue` (non-UTF-8 and empty give no value; never printed). DONE in 0.0.49 | nothing |
| C7b | A source over SecretAnt's store: `SecretAntStore` (get by name, names). DONE against SecretAnt 0.1.5, tested on a real store file in a temporary folder; audit is NOT offered because SecretAnt 0.1.5 has none (revisit when it ships one). Not run against a store holding the real secrets, and the OS-bound unlock (`ReadUnlock::Os`) is not exercised here | nothing |
| C9 | Self-hosted-runner row: the real-target tests (what `examples/deploy.rs` did by hand: create, setting, secret, delete-secret, restore, then delete the Worker and check the account's Workers are unchanged) run in CI against the D6 test account. The account id comes from the environment (`CLOUDFLARE_ACCOUNT_ID`), never a file, so CI can substitute; the token comes from the secrets store (PM's `with-secret`, env `CLOUDFLARE_API_TOKEN`); throwaway Worker names only, cleanup always, a leftover Worker fails the run. Cargo feature or test gate that is NOT `#[ignore]` (portfolio rule 5.1g/5.1h) | WORKFLOW DONE, NOT RUN: `.github/workflows/real-cloudflare.yml` (0.0.67, #66) is `workflow_dispatch` only, main ref only, environment `real-cloudflare`, label `[self-hosted, Windows, X64]`; the nightly schedule and push-to-main are a commented block to enable once a runner is registered. No runner exists and the secret `CLOUDFLARE_API_TOKEN` and variable `CLOUDFLARE_ACCOUNT_ID` are not set yet; the workflow has never run. Needs: pm-ants to say a runner exists; CireSnave's approval for the secret; [ASK] before any run that needs the vault |
| C8 | Local serving and TLS, split into C8a to C8e below (WebServAnt 0.4.4 published 2026-11-10) | WebServAnt published |
| C8a | `local` feature (optional `webservant` 0.4.4 dependency) and the read-back: map `RunningSite::served_certificate(name)` and `certificates().status()` to `TlsStatus` (names, `not_after`, issuer, last renewal), so the `ReadTls` answer comes from a real handshake, not from the store. Tested with a self-signed pair from `rcgen` on a loopback port, no network. Note: webservant 0.4.4 pinned httpant `~0.5.22` beside our `httpant-client` 0.7.1; since webservant 0.4.12 (#62) one httpant line (0.7.10) compiles, read from `cargo tree -d --features local` showing no duplicate httpant crate | nothing |
| C8b | `LocalTarget` (a `Target`): `Create` and `SetSetting` build a `webservant::Settings`/`Site` (files folder, name, optional proxy), `observe` reads the settings back from the running site, `locate` finds it by app id; loopback only by default. Conformance suite runs against it with a fixed `Settings` and a loopback site, no certificate authority  DONE in 0.0.51 (stacked on 0.0.50); refuses any other setting name; secrets/domains/ReadTls/Restore are No | C8a |
| C8c | `Restore` for `LocalTarget`: snapshot is the `Settings` in force; restore stops the site and starts it with the snapshot's, or stops it when the app did not exist (only when its marker is ours) DONE in 0.0.52 (stacked on 0.0.51) | C8b |
| C8d | (DONE: fake-CA slice in 0.0.53, one real staging run by the PM on 2026-11-16) Automatic TLS: `Acme` settings, a reachability check wrapping `Site::check_reachable()` (one issuance against Let's Encrypt STAGING with a throwaway store), a failed renewal reported by `ReadTls` as `Renewal::Failed`; fake CA first (webservant's own test CA), then a staging run by hand | C8b; a staging run needs a public name and open ports 80/443 and a go from the PM ([ASK] first). **Run against real Let's Encrypt staging on 2026-11-16 by the PM, on a rented Debian server (OVH VPS), not from a home connection:** `reachable: one issuance succeeded`, exit 0, at ff59a98. It found the example set `BIND` before `ACME_CONTACT` (refused); fixed in the example, with a test. **Still unshown:** a run from a home network; that the authority used is staging is shown only by the directory URL the example now prints, which is the constant the default uses, not read back from the target |
| C8e | (generator DONE, see changelog.d; nothing run on a real systemd or Windows host) The on-boot path: a service definition (systemd unit, Windows service) generated and shown, never installed without an approved digest; SupervisorAnt does not exist, so this is ours and says so | C8c |

Open on board 320: D6 (test account) does not block C1 to C4 or the build of C5; it blocks only C5's real run and the shapes. D7 (ConfigurAnt additions) is not needed by C1 to C6
(projection is built). D8 (ReleaseAnt and installer files) is not needed.

## First-release readiness follow-ups (PM ruling 2026-12-05; EXPECTATIONS 6.24)

No first-release board item until F1, F2 and F3 are done. Evidence for the gaps: `docs/FRESH-EYES-TRIAL.md`.

| Row | What | Waits on |
|---|---|---|
| F1 | The adapter contract IN the README: `Target` method signatures (defaulted ones too), the types an adapter builds or matches, `conformance::run` / `run_with` arguments, how to read a failure. Due 2026-12-11 | done |
| F2 | A third fresh-eyes agent writes an adapter from the README ALONE | done: passed first attempt (trial 3) |
| F3 | The real-Cloudflare tests run (C9) | a self-hosted runner (board 467). Ask again 2026-12-11 |
| F4 | State what a Worker project must minimally contain, and what happens to `vars` already in its `wrangler` config | done |
| F5 | State how the `wrangler` config name relates to the app id | done |
| F6 | Redeploy changed code: `AppManifest::code_version` and `Op::DeployCode` (fake and Cloudflare-with-fake-wrangler only; not yet run on a real account) | done |
| F7 | Roll back from a later process: `RollbackPoint::to_json` / `from_json` (tested with the fake target only) | done |
| F8 | The README names `examples/deploy.rs` and `examples/preflight.rs`; the trial agent reported them as not available from the dependency and README: say how to get and run them | done |

## Planned: design promises that have no code yet (pm-ants TASK 2026-12-25)

Each row is something a doc says WebHostAnt does that the code does not do. The doc line now says "planned, not built" and names the row. A row is planned, not scheduled: it waits for a consumer or the PM to want it.

| Row | What the doc promises (where) | Built today |
|---|---|---|
| P1 | Manual-paste fallback when SecretAnt is absent: list only the names needed (CONSUMER-CONTRACT 2a) | a plan lists secret names; values come from any `Secrets` source |
| P2 | Audit events, with no secret value in them; "an audit event per use" (CONSUMER-CONTRACT 3.1, DESIGN 7.3, 8.3, 10) | none are emitted |
| P3 | Presence is believed only after a control URL answers from the same machine (CONSUMER-CONTRACT 3.2, DESIGN 4.3) | an unreachable host is an `Err`, never `Absent` |
| P4 | The `Edge` trait: `ensure_certificate`, `status`, `renew_now`, an event stream (DESIGN 5.3, EDGE-AND-AGNOSTICISM) | `Target::tls_status` only |
| P5 | A provider that fails its conformance run is refused (EDGE-AND-AGNOSTICISM) | `Unverified` until the consumer calls `trust_operations`; no code reads a conformance result |
| P6 | The bind step reports "pending DNS" as a named error (DOMAINS-DESIGN) | the host's answer and the read-back |
| P7 | Secret rotation: push, restart, read health, then revoke the old one (DESIGN 7.3) | `SetSecret` and `DeleteSecret` only |
| P8 | WebHostAnt as a ConfigurAnt module: `list_choices`, `validate`, `on_change` (DESIGN 6.2) | a schema fragment, `project_settings`, `secret_sources` |
| P9 | Upgrade flow (refuse a downgrade, back up and read the backup back, keep it); deploy beside the old and switch after health; keep the old certificate until the new name is verified (DESIGN 9.1, 9.2) | none of these |
