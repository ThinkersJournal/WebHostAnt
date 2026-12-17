# Mutation testing record

`cargo mutants --all-features` over `src/host.rs`, `manifest.rs`, `probe.rs`, `conformance.rs`, `target.rs` and `fake.rs`, at `main` 9a7c2bc (0.4.2), 2026-12-16.
The full crate has 817 mutants and was not run to the end (about a minute each behind the build slots); this scope is 261 mutants.

| Result | Count |
|---|---|
| caught | 186 |
| unviable | 39 |
| missed | 34 |
| timeout (an infinite loop, so detected: `probe.rs:67` twice) | 2 |

What was done with the 34 missed:

- **15 outside `conformance.rs`: killed** by the `survivor_tests` modules (0.4.3). Re-run of those mutants: 44 caught, 4 unviable, 0 missed.
- **1 in `conformance.rs` killed** (0.4.4 or later): `changed_code_is_redeployed` replaced by `()`, by the new `fake::Fault::CodeNotRecorded`. Re-run of that function: 6 of 8 caught.
- **18 in `conformance.rs` remain**, below. The reasoning is from reading each check against `Host` and `FakeTarget`, not from a run that proves it. "Equivalent" means: while `Host` is correct, `Host` fails or refuses first, so no adapter reaches the line the mutant changes.

## Equivalent while `Host` is correct (11)

| Mutant | Why no adapter can reach it |
|---|---|
| `:162` guard `o.code_version == Some(version)` is `true` | `Host`'s read-back already fails an apply whose code version is wrong, so the check never sees a mismatch. |
| `:216`, `:217` `\|\|` becomes `&&` in `apply_is_proven_and_idempotent` | `Host`'s read-back already fails an apply whose settings, secret names or health are wrong. |
| `:286` `missing_secret_acts_nothing` is `()`; `:300` guard `&name == secret` is `true` | `Host` raises `MissingSecret` before it calls the target, and the profile has one secret, so the name is always that secret. Only a target that changes by itself over time could trip the check. |
| `:415` `undo_is_stated_up_front` is `()` | `Host::can_roll_back` and `Plan::undoable` are derived from the target's own `supports(Restore)`, so they cannot disagree with it. |
| `:480` `gone` is `true`; `:537` guard `gone(&host)` is `true` | `Host::rollback` compares presence with the snapshot before it answers `Restored`, so a target that did not remove the app is already `Unknown`. |
| `:551` `rollback_never_claims_more_than_it_knows` is `()` | `Unknown` comes from `Host::rollback`'s own read-back on an unreachable host, not from the adapter. |
| `:680`, `:692` domain guards are `true` | `Host`'s read-back already fails an apply whose bound domains are wrong. |

## Open: a broken adapter could trip these, and no fault is written yet (7)

| Mutant | The fault that would kill it |
|---|---|
| `:166` guard `again.is_empty()` is `true` (re-plan after a code deploy) | an adapter whose `observe` stops reporting the code version after the apply read-back |
| `:181` guard `plan.is_empty()` is `false` (`plan_is_inert`) | an adapter that says an empty target already holds the app, so the plan is empty |
| `:230` guard `!p.is_empty()` is `false` (second plan after apply) | an adapter whose `observe` changes after the read-back, so a second plan is not empty |
| `:432` guard `rollback_point.is_some() != can` is `false` | an adapter that supports `Restore` but returns no snapshot |
| `:447` `failed_apply_is_visible_and_resumable` is `()`; `:465` guard `again.steps().len() >= total` is `false` | an adapter whose `observe` forgets the finished steps after a failed apply, so a re-plan repeats them |
| `:703` guard `p.is_empty()` is `true` (second plan with a domain) | an adapter that reports the bound domain differently on a later `observe` |

These are the next rows if anyone wants the conformance suite itself held to a mutation score. Never commit `mutants.out`.
