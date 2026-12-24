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

## Re-run at 4aa9c55 (0.5.1 plus the audit's new tests), 2026-12-24

Same scope (`host.rs`, `manifest.rs`, `probe.rs`, `conformance.rs`, `target.rs`, `fake.rs`, `--all-features`), own `CARGO_TARGET_DIR`, baseline passed first (123 s build, 43 s test), `--list` gave 276 mutants, output kept outside the repo.
Printed result **at 4aa9c55**: **276 tested in 2 h: 219 caught, 16 missed, 39 unviable, 2 timeouts.** The two timeouts are `probe.rs:67` (`||` to `&&`, `>=` to `<`), expected to be infinite loops, but **unconfirmed**: the run's automatic limit was 217 s against a 43 s baseline test, and a rerun at 5ea0b71 with `--timeout 900` (baseline 46 s) of the six `wait_until_healthy` mutants gave 3 caught, 2 unviable and 1 timeout: `:67:17` (`||` to `&&`) is **caught** with the longer limit (the 217 s timeout was too short, not a hang), and `:67:26` (`>=` to `<`) **still times out at 900 s**, twenty times the baseline, so it is treated as an infinite loop but has not been seen to end.

The 16 missed: 12 are the equivalent-while-`Host`-is-correct set above (line numbers moved by ten: `:172`, `:226`, `:227`, `:296`, `:310`, `:425`, `:442`, `:490`, `:547`, `:561`, `:690`, `:702`), and four are new to this record:

| Mutant | Disposition |
|---|---|
| `conformance.rs:72` `Debug for Profile` is `Ok(Default::default())` | Killed: `debug_of_a_profile_shows_the_setting_and_whether_there_is_a_secret_but_not_its_name`. |
| `fake.rs:201:17` delete `healthy` from the read-back of a target that forgets progress | Killed: `a_target_that_forgets_progress_still_reads_back_healthy_once_created`. |
| `fake.rs:201:45` `&&` to `\|\|` in the same read-back | Equivalent: with `Fault::ForgetsProgress` alone, `present` and `healthy` are set and cleared together (`Create`, `restore`), so the two forms never differ. |
| `conformance.rs:530` `failed_apply_can_be_rolled_back` is `()` | Equivalent while `Host` is correct, for the reason of `:480`/`:537`: `Host` builds the rollback point and its own read-back answers `Unknown` for an app that is still there. |

Counts are for 4aa9c55. The two kills came later, in tests at 5ea0b71, each shown to fail with the behaviour broken by hand in a scratch copy; the 276 were not re-run, so there is no combined number. The 14 equivalents (12 old, 2 new) are reasoned from reading the checks against `Host` and `FakeTarget`, not proven.
