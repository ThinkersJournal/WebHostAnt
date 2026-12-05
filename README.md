# WebHostAnt

Put a web app on a host, and prove it is there. **Early: the contract and a conformance suite exist, and so does a Cloudflare adapter, but a container deploy is unproven
and the tests against a real account have not run on the current code** (`cloudflare::CloudflareTarget`; every operation is `Unverified` until opted in).
**Known gap: a code-only change is never deployed.** Changing only your code gives an empty plan (see "Put it on Cloudflare Workers").
Not ready for developer use until it passes the fresh-eyes trial. See `ROADMAP.md` and `docs/`.

## Add it

Not yet released on crates.io (only a `0.0.0` placeholder is there), so depend on a copy of the source: `webhostant = { path = "../WebHostAnt" }`. It uses Rust edition 2024
(built with Rust 1.100.1; no minimum version is declared) and compiles a TLS stack for its health probe.

## Try it with no account

This is a whole `src/main.rs`; run it with `cargo run`. `FakeTarget` is an in-memory host.

```rust
use webhostant::fake::FakeTarget;
use webhostant::{AppManifest, Config, Host, MapSecrets};

fn main() -> Result<(), webhostant::Error> {
    let app = AppManifest::new("my-app").setting("BASE_URL").secret("API_TOKEN");
    let config = Config::from([("BASE_URL".to_string(), "https://example.invalid".to_string())]);
    let mut host = Host::new(FakeTarget::new());
    let plan = host.plan(&app, &config)?; // changes nothing: shows what would change
    print!("{plan}"); // secrets appear by name only
    let applied = host.apply(&plan, &MapSecrets::new().with("API_TOKEN", "s3cret"))?;
    // `Ok` means the target's own state matched the plan, not just that a command returned.
    assert!(applied.read_back.healthy);
    println!("applied {} steps; healthy", applied.steps_applied);
    Ok(())
}
```

It prints:

```text
DATA: whether data can follow a rollback is NOT KNOWN; the consumer did not say
create my-app
set BASE_URL = https://example.invalid
set secret API_TOKEN (value not shown)
applied 3 steps; healthy
```

The `DATA:` line is about your app's database if you later roll the code back. Say what your data allows with `AppManifest::migrations(..)` and plan with
`Host::plan_release(..)`; until you do, the answer is "not known".

## Put it on Cloudflare Workers

You need your own Worker project (a directory with its `wrangler` config and code: WebHostAnt deploys it, it does not write it), `wrangler` on the `PATH`
(checked with 4.141.0) and logged in (`wrangler login`, or `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`). Your app should answer `200` on a health path.
Containers also need Docker, and a container deploy is **unproven** here. Try a throwaway Worker first.

```rust,no_run
use webhostant::cloudflare::{CloudflareTarget, ProcessRunner};
use webhostant::{AppManifest, Config, EnvSecrets, HealthProbe, Host, Op};

fn main() -> Result<(), webhostant::Error> {
    // The full URL of your health path. `my-app` is the Worker's name; use your own workers.dev subdomain.
    let probe = HealthProbe::new()
        .into_probe(|app| format!("https://{app}.YOUR-SUBDOMAIN.workers.dev/health"));

    // Nothing is trusted by default: a plan that needs an `Unverified` operation fails with `Error::Unsupported`.
    // List the operations you accept running. `./worker` is your Worker project's directory.
    let target = CloudflareTarget::new(ProcessRunner::default(), "./worker", probe)
        .trust_operations(&[Op::Create, Op::SetSetting, Op::SetSecret, Op::Restore]);

    let mut host = Host::new(target);
    let app = AppManifest::new("my-app").setting("BASE_URL").secret("API_TOKEN");
    let config = Config::from([("BASE_URL".to_string(), "https://example.org".to_string())]);

    let plan = host.plan(&app, &config)?; // read-only
    print!("{plan}");
    println!("digest: {}", plan.digest());

    // Run once and read the plan. To apply it, run again with that digest: `cargo run -- <digest>`.
    let Some(approved) = std::env::args().nth(1) else {
        return Ok(());
    };
    // `EnvSecrets` reads each secret's value from the environment variable of the same name (`API_TOKEN`).
    let applied = host.apply_approved(&plan, &approved, &EnvSecrets::new())?;
    println!("healthy: {}", applied.read_back.healthy); // check this: it is your health URL's answer

    // To undo this apply, call `host.rollback(&point)`; it answers `Rollback::Restored` only after reading the host back.
    if let Some(point) = applied.rollback_point {
        println!("a rollback point for {} is available", point.app_id());
    }
    Ok(())
}
```

**What a plan covers: settings, secrets and domains, not your code.** Code is uploaded only by a step that creates the Worker or changes a setting. Once the Worker
exists, changing only your code gives an empty plan and nothing is deployed; there is no operation for that yet. The app id is passed to `wrangler` as `--name`.
A plan that deletes a secret also needs `Op::DeleteSecret` trusted. A rollback point lives in memory only: it cannot be saved and used by a later run.

A rollback does not undo data in a store, a secret's old value, domain bindings, or (unverified) a container's image or instances. A Worker that WebHostAnt did not
create is `Error::NotOurs` and is never overwritten. A container needs minutes before it answers: see `CloudflareTarget::with_ready_wait`. `examples/preflight.rs`
checks your machine and `examples/deploy.rs` is the fuller command-line version.

## Write an adapter for another host

Implement `webhostant::Target`, then run the conformance suite against it. This compiles as it stands; replace each `todo!()`.

```rust,no_run
use webhostant::conformance::{self, Scenario};
use webhostant::{Error, Observed, Op, Presence, SecretValue, Step, Support, Target};

struct MyHost;

impl Target for MyHost {
    fn name(&self) -> &str {
        "my-host"
    }
    /// Only `Support::Yes` lets a plan use an operation; answer `No` or `Unverified` otherwise.
    fn supports(&self, _op: Op) -> Support {
        todo!()
    }
    /// `Absent`, `Ours`, or `NotOurs` (something else under this id: mark what you create so you can tell).
    /// A host you cannot reach is an `Err`, never `Absent`. Must not change anything.
    fn locate(&self, _app_id: &str) -> Result<Presence, Error> {
        todo!()
    }
    /// Read from the host itself: settings (without your own marker), secret NAMES, domains, health.
    fn observe(&self, _app_id: &str) -> Result<Observed, Error> {
        todo!()
    }
    /// Make one change. `secret` is `Some` only for `Step::SetSecret`.
    fn apply_step(
        &mut self,
        _app_id: &str,
        _step: &Step,
        _secret: Option<&SecretValue>,
    ) -> Result<(), Error> {
        todo!()
    }
    /// Everything you have logged. The suite searches it for a leaked secret.
    fn diagnostics(&self) -> String {
        todo!()
    }
}

/// The suite asks for a fresh target in a given starting state.
fn build(scenario: Scenario) -> MyHost {
    match scenario {
        Scenario::Empty => todo!("nothing deployed"),
        Scenario::HoldsOtherApp => todo!("something that is not ours under every app id"),
        Scenario::SecretsUnsupported => todo!("nothing deployed; SetSecret is not Yes"),
        Scenario::Unreachable => todo!("every call to the host fails"),
        Scenario::FailsLastStepOnce => todo!("the third apply_step call fails once, then works"),
        Scenario::DropsAfterApply => todo!("every call fails once three steps have been applied"),
    }
}

fn main() {
    let failures = conformance::run(build); // an empty list means the adapter keeps the contract
    for f in &failures {
        println!("{}: {}", f.check, f.detail);
    }
    assert!(failures.is_empty());
}
```

`Target` also has `finish_apply`, `snapshot`, `restore` and `tls_status`, with defaults. The default `restore` and `tls_status` refuse with an "unsupported" error, so override
each one for which you answer `Yes` (`Op::Restore`, `Op::ReadTls`); the suite exercises whatever you claim. Return `Error::Target(message)` for your own failures.
The other types (`Step`, `Observed`, `Snapshot`, `TlsStatus`) are in the API documentation (`cargo doc --open`). A passing run prints nothing.
`webhostant::fake::FakeTarget` is a working in-memory adapter that passes the suite. If your host takes only certain setting names or holds no secrets, use
`conformance::run_with` and a `conformance::Profile`. The suite fails on a plan that acts, an apply that reports success without acting, a leaked secret, an
overwritten foreign app, and an unsupported operation that does not error.
