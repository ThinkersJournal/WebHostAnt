# Mutation testing record

`cargo mutants --all-features` over `src/host.rs`, `manifest.rs`, `probe.rs`, `conformance.rs`, `target.rs` and `fake.rs`, at `main` 9a7c2bc (0.4.2); the later columns are re-runs at 0.4.5 and after, 2026-12-16.
The full crate has 817 mutants and was not run to the end (about a minute each behind the build slots); this scope is 261 mutants.

| Result | Count |
|---|---|
| caught | 186 |
| unviable | 39 |
| missed | 34 |
| timeout (an infinite loop, so detected: `probe.rs:67` twice) | 2 |

What was done with the 34 missed:

- **15 outside `conformance.rs`: killed** by the `survivor_tests` modules (0.4.3). Re-run of those mutants: 44 caught, 4 unviable, 0 missed.
- **7 in `conformance.rs` killed** by new faults in `FakeTarget`. `changed_code_is_redeployed` replaced by `()`: `Fault::CodeNotRecorded` (re-run: 6 of 8 caught). `:166`, `:230`, `:703` (the re-plan after a code deploy, the second plan after an apply, the second plan with a domain): `Fault::ForgetsAfterReadBack`. `:447` and `:465` (the resume check): `Fault::ForgetsProgress`. `:181` (`plan_is_inert`): `FakeTarget::already_holding`. Re-run of the five functions touched (40 mutants): 35 caught, 5 missed, and the 5 are the ones below.
- **12 in `conformance.rs` remain**, all equivalent: none can be tripped by an adapter while `Host` is correct. The reasoning is from reading each check against `Host` and `FakeTarget`, not a proof. "Equivalent" means `Host` fails or refuses first, so no adapter reaches the line the mutant changes. The re-run above agrees for `:162`, `:216`, `:217`, `:680`, `:692`: they were missed even with the new faults in place.

## Equivalent while `Host` is correct (12)

| Mutant | Why no adapter can reach it |
|---|---|
| `:162` guard `o.code_version == Some(version)` is `true` | `Host`'s read-back already fails an apply whose code version is wrong, so the check never sees a mismatch. |
| `:216`, `:217` `||` becomes `&&` in `apply_is_proven_and_idempotent` | `Host`'s read-back already fails an apply whose settings, secret names or health are wrong. |
| `:286` `missing_secret_acts_nothing` is `()`; `:300` guard `&name == secret` is `true` | `Host` raises `MissingSecret` before it calls the target, and the profile has one secret, so the name is always that secret. Only a target that changes by itself over time could trip the check. |
| `:415` `undo_is_stated_up_front` is `()`; `:432` guard `rollback_point.is_some() != can` is `false` | `Host::can_roll_back`, `Plan::undoable` and whether an `Applied` carries a rollback point are all derived from the target's own `supports(Restore)`, so they cannot disagree with it. |
| `:480` `gone` is `true`; `:537` guard `gone(&host)` is `true` | `Host::rollback` compares presence with the snapshot before it answers `Restored`, so a target that did not remove the app is already `Unknown`. |
| `:551` `rollback_never_claims_more_than_it_knows` is `()` | `Unknown` comes from `Host::rollback`'s own read-back on an unreachable host, not from the adapter. |
| `:680`, `:692` domain guards are `true` | `Host`'s read-back already fails an apply whose bound domains are wrong. |

If someone wants the conformance suite itself held to a mutation score, the way to kill these is a test that mutates `Host`, not a new adapter fault. Never commit `mutants.out`.
