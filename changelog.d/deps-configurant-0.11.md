kind: **BREAKING**: ConfigurAnt 0.11 and SecretAnt 0.2 types in the public API
---
ConfigurAnt 0.10.0 to 0.11.0 and SecretAnt 0.1.5 to 0.2.6. Types of both are in the public API of the `configurant` and `secretant` features, so a caller
who names them must move too. ConfigurAnt 0.11's `file` secret source refuses an empty secret file (`SourceFailure::Empty`) unless the caller opts in with
`FileSource::allow_empty(true)` or `CONFIGURANT_ALLOW_EMPTY_SECRETS=1`. Also: HTTPAnt client 0.9.10, WebServAnt 0.5.3, serde_json 1.0.157
(RUSTSEC-2026-0649/0650), sha2 0.11.3, and `Cargo.lock` updated. No source change was needed. Verified locally on Windows with all features: tests, clippy,
fmt, doc and cargo deny.
