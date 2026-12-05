kind: README: the adapter contract
---
The README now states the adapter contract: every `Target` method, the types an adapter builds or matches, the conformance scenarios, `run` / `run_with` and how to read a failure. The examples compile as doctests (`cargo test --doc`, 6 passed). It also states the minimal Worker project, how the app id relates to the `wrangler` name, what to keep out of `vars`, and how to run the examples. ROADMAP F1, F2, F4, F5, F8.
