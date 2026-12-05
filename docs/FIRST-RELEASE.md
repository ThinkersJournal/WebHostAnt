# First release readiness (EXPECTATIONS 6.24), 2026-12-04

`webhostant` 0.1.0 (`main` 84135857) would be the first real release: crates.io holds only `0.0.0`. Nothing here publishes anything. Trial record: `docs/FRESH-EYES-TRIAL.md`.

## Does a stranger get the promised result?

| Promise (README) | Answer | What exists | Missing, or not shown |
|---|---|---|---|
| Run the example with no account | Yes (trial 2, output identical) | `FakeTarget` example, compiled and run as a doctest | Nothing seen |
| "Put a web app on a host" (Cloudflare Workers) | **Partly** | Settings, secrets, create, rollback through `wrangler`; trial 2 built the program | Never run by a trial. **Changed code alone is never deployed** (empty plan). A container deploy is unproven. Needs the user's own Worker project; its minimum contents are not described. Every operation must be opted into |
| "Prove it is there" | **Partly** | Settings and secret names are read back; `healthy` reports the health URL's answer | `healthy: false` does not by itself fail the program |
| Roll back | Partly | Restore ran for real by hand and in the PM's test run | Only within the same process; not data, old secret values, domains or container images |
| Write an adapter and check it | Yes, with effort (trial 2, third attempt) | `Target`, conformance suite, `FakeTarget` | The README does not list the types; trial 2 learned them from compiler errors. `cargo doc` was not tried by a trial |
| Anything else shipped (Render, local serving and TLS, domains, `secretant`, `configurant`) | Not promised | Code and tests | Not mentioned in the README, so not trialled. No `[package.metadata.docs.rs]`: docs.rs would build default features only, hiding the feature-gated modules |

No minimum Rust version is declared (`rust-version` absent).

## Defect found and fixed in this pass

`cargo package --list` included `HANDOFF.md`, `.github/`, `.coderipper.toml`, `changelog.d/` and `tools/`. `Cargo.toml` now excludes them; `cargo package` verifies.

## Real-Cloudflare tests on `main` 84135857: they did NOT run

- `real-cloudflare.yml` has 0 runs (control: `CI` has runs), and the repository has 0 registered runners (board 467).
- CI run 47363228698 is green on Windows and Linux. Its `real_cloudflare` test shows `ok` because without `WEBHOSTANT_REAL_TARGET=1` it prints a line and returns; nothing touched Cloudflare.
- The last real run is the PM's, by hand, at 69a22a0 (2026-11-09, 5 passed; `docs/REAL-TARGET-TESTS.md`). Since then `src/cloudflare.rs` and `tests/real_cloudflare.rs` each gained one line, and `host.rs`, `target.rs`, `manifest.rs` 16 lines between them (not re-run).
- `docs/RELEASE-CHECKLIST.md` asks for a by-hand run before a release that touches `src/cloudflare.rs`. Whether that applies to this first release is the PM's call.

## Lines the PM edits at publish (not edited here)

- `README.md`: the "Early: ..." status paragraph and the "Known gap" line (keep what is still true).
- `README.md`: "Not ready for developer use until it passes the fresh-eyes trial."
- `README.md`: "Not yet released on crates.io ... `path = "../WebHostAnt"`" becomes `webhostant = "<released version>"`.
- `Cargo.toml` `description`: "Cloudflare adapter exists but is unverified against a real account" disagrees with the README (it has been run by hand).
- `easyants-card.toml`: `status` and `status_label` ("Name reserved, not released").

## Lane's advice

The README now leads a stranger through the example and an adapter. I would not call "put a web app on a host" delivered while a code change cannot be deployed: either add that operation first, or release saying so plainly (the README now does).

— lane: webhostant
