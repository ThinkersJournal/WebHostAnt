kind: **BREAKING**: take ConfigurAnt 0.15.0, SecretAnt 0.3.9, WebServAnt 0.7.0; tests for README claims that had none
---
Dependencies moved to crates.io newest: configurant 0.15.0, secretant 0.3.9, webservant 0.7.0, httpant-client 0.10.10, tokio 1.55.0. The only source change is reading ConfigurAnt's `Config::value` through `.expose()`. `docs/UPGRADING.md` says what a caller's own `configurant` and `secretant` dependencies must be.

New tests for README claims that were not asserted anywhere, each shown to fail first by breaking the behaviour in a scratch copy: the default `tls_status` refuses, a default snapshot of an absent app is empty, a manifest without `code_version` plans nothing for a code-only change, plan text names a secret and never shows a value, a rollback point is not signed, `service` never starts a program, an unhealthy probe fails a Cloudflare apply (the old tests all passed `|_| true`), Render and Local refuse `DeployCode`, and the certificate authority is Let's Encrypt staging unless the settings say otherwise.

The three `rust,ignore` README snippets are now `no_run` doctests, so they compile with their features on.
