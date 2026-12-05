kind: **BREAKING**: new `Step::DeployCode`, `Op::DeployCode`, `Observed::code_version`, `Error::InvalidCodeVersion`
---
A code-only change used to give an empty plan. A consumer now names its code with `AppManifest::code_version`; a plan redeploys when the target records
another name or none. Cloudflare records it in the plain var `WEBHOSTANT_CODE`; Render and the local target answer `No`. The conformance suite checks it
for a target that answers `Yes`. Exhaustive matches on `Step`, `Op` or `Error`, and struct literals of `Observed`, need the new item. Verified with the
fake target and a fake `wrangler`, not on a real account. Also: `Cargo.lock` moves off the yanked `pin-project-lite 0.2.17`.
