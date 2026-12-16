kind: Declare Rust 1.95 and build docs.rs with every feature; document Render, domains, local serving, SecretAnt and ConfigurAnt
---
`rust-version = "1.95"` (checked: builds on 1.95 with every feature, refused on 1.94; the optional `secretant` and `configurant` features need it), `[package.metadata.docs.rs] all-features`, and a refreshed crate description. The README gains "A failed health check" (an unhealthy read-back already fails the apply; a new test, `an_app_that_reads_back_unhealthy_fails_the_apply`, pins it) and "Other hosts and features". No behaviour change.
