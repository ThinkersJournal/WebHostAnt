kind: README and packaging: first-release readiness
---
The README now covers adding the crate, a runnable example with its output, a Cloudflare Workers program and an adapter skeleton (all compiled as doctests), and states that a code-only change is not deployed. Repository working files are excluded from the published package. Adds `docs/FIRST-RELEASE.md` and `docs/FRESH-EYES-TRIAL.md`.

Packaging change: the `exclude` line in `Cargo.toml` removes repository working files from the published package. Adds `ROADMAP.md` rows F1 to F8.
