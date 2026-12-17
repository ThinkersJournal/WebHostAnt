kind: Docs and tests: the mutation record, fake faults, coderipper repin
---
`docs/MUTATION.md` records the 2026-12-16 mutation run over the core contract files (261 mutants), what killed the survivors and why 12 `conformance.rs` survivors cannot be reached by an adapter. New `fake::Fault::ForgetsAfterReadBack` and `ForgetsProgress` and `FakeTarget::already_holding` kill 6 more survivors (re-run: 35 of 40 caught, the 5 missed are the Host-guarded ones). CI: the portfolio workflow is pinned at coderipper v0.52.4. No behaviour change in the library.
