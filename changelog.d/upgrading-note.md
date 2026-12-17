kind: Docs: an upgrading note
---
`docs/UPGRADING.md` says what a caller changes between 0.1, 0.2, 0.3 and 0.4, read from the changelog. It also corrects two earlier notes: 0.4.3 said its tests killed 14 of the 20 `conformance.rs` survivors (they killed all 15 survivors outside `conformance.rs`; `conformance.rs` had 19), and 0.4.5 said the other 19 survivors could not be tripped by any adapter (11 could not; of the other 7, 0.4.6 kills 6 with new fake faults and the seventh turned out to be guarded by `Host` too; see `docs/MUTATION.md`). No code change.
