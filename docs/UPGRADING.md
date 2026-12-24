# Upgrading webhostant

What a caller has to change between versions. Read from `CHANGELOG.md`; the versions are the ones in its headings. A version not listed here needs no change from a caller.
Before 1.0 the second number is the major one, so each `0.n.0` below is a breaking release.

## To the release that takes ConfigurAnt 0.15.0, SecretAnt 0.3.9 and WebServAnt 0.7.0 (from 0.5.1)

- **Only with the `configurant` feature.** `project_settings` and `secret_sources` take ConfigurAnt 0.15's `Config` (whose `value` now returns a wrapper read with `.expose()`), so your own `configurant` dependency must be 0.15 as well.
- **Only with the `secretant` feature.** `SecretAntSecrets` and `SecretAntStore` use SecretAnt 0.3.9's `SecretValue`, so your own `secretant` dependency must be 0.3.9 as well.
- **Only with the `local` feature.** WebServAnt moves to 0.7.0 (internal). Also moved: httpant-client 0.10.10 and tokio 1.55.0. No other change for a caller.

## To the release that takes ConfigurAnt 0.14.1 (from 0.4.7)

- **Only with the `configurant` feature.** ConfigurAnt moves from 0.11.0 to 0.14.1 and `project_settings` and `secret_sources` take its `Config`, so your own `configurant` dependency must be 0.14 as well. ConfigurAnt 0.14 is breaking for its `persistant` feature, which webhostant does not use.
- Also moved: httpant-client 0.10.2 (internal), tokio 1.54.2, rcgen 0.14.12 (tests only). No change for a caller.

## To 0.4 (from 0.3)

- **Only with the `configurant` or `secretant` feature.** ConfigurAnt moves from 0.10.0 to 0.11.0 and SecretAnt from 0.1.5 to 0.2.6, and types of both are in the public API
  (`project_settings` takes a ConfigurAnt `Config`; `SecretAntSecrets::new` takes a closure over SecretAnt's `SecretValue`). Your own `configurant` and `secretant`
  dependencies must be on the same release line as the ones webhostant uses, or the types do not match.
- ConfigurAnt 0.11's `file` secret source refuses an empty secret file unless you opt in with `FileSource::allow_empty(true)` or `CONFIGURANT_ALLOW_EMPTY_SECRETS=1`.
- Without those features: no change.

## To 0.3 (from 0.2)

- **Only with the `configurant` feature.** ConfigurAnt moves to 0.10.0 (the same type-match rule as above). Its `persistant` 0.21.0 is breaking for MySQL and MariaDB:
  old and new versions do not share the batch lock, so do not run both against one database during a rollout.

## To 0.2 (from 0.1)

- New items on public enums and structs, so exhaustive code needs an arm or a field: `Step::DeployCode`, `Op::DeployCode`, `Error::InvalidRollbackPoint`,
  `Error::InvalidCodeVersion`, and `Observed::code_version`. A struct literal of `Observed` must now give `code_version`; a `match` on `Step`, `Op` or `Error`
  without a wildcard arm must handle the new variants. A custom `Target` that cannot upload code answers `Support::No` for `Op::DeployCode`.
- A code-only change used to give an empty plan. Now name your code with `AppManifest::code_version("<commit or release>")` and trust `Op::DeployCode`; a plan then
  redeploys when the target records another name or none. Without a `code_version`, nothing changes.
- New, not breaking: `RollbackPoint::to_json` and `from_json` keep a rollback point for a later process.

## To 0.1 (from 0.0.x)

- **Only with the `configurant` feature.** ConfigurAnt moves from 0.7.2 to 0.8.11, and `project_settings` and `secret_sources` take ConfigurAnt types, so your application
  must use the same release line.
- New, not breaking: `configurant_source::CONFIGURANT_FRAGMENT`, a schema fragment naming WebHostAnt's own options.

## Not breaking, worth knowing

- 0.4.2: the crate declares `rust-version = "1.95"`; an older compiler is refused with a clear message. docs.rs builds with every feature.
- Every release: a `Target` method added with a default body (such as `finish_apply`) does not break a custom `Target`.
