kind: **BREAKING**: new `Error::InvalidRollbackPoint`, `Step::DeployCode`, `Op::DeployCode`, `Observed::code_version`, `Error::InvalidCodeVersion`
---
A code-only change used to give an empty plan. A consumer now names its code with `AppManifest::code_version`; a plan redeploys when the target records
another name or none. Cloudflare records it in the plain var `WEBHOSTANT_CODE`; Render and the local target answer `No`. The conformance suite checks it
for a target that answers `Yes`. Exhaustive matches on `Step`, `Op` or `Error`, and struct literals of `Observed`, need the new item. Verified with the
fake target and a fake `wrangler`, not on a real account. Also: `Cargo.lock` moves off the yanked `pin-project-lite 0.2.17`.

A rollback point can now be kept: `RollbackPoint::to_json` / `from_json`, used by a later process. A point from another target changes nothing,
and a loaded point that would delete the app needs `allow_delete`.

The README now states the adapter contract: every `Target` method, the types an adapter builds or matches, the conformance scenarios, `run` / `run_with` and how to read a failure. The examples compile as doctests (`cargo test --doc`, 6 passed). It also states the minimal Worker project, how the app id relates to the `wrangler` name, what to keep out of `vars`, and how to run the examples. ROADMAP F1, F2, F4, F5, F8.

The optional `configurant` requirement moves to 0.9.0 (BREAKING upstream: PersistAnt 0.19 types, and a database URL with no TLS mode now requires TLS).

`HANDOFF.md` is no longer tracked.
