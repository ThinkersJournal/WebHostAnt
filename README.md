# WebHostAnt

Put a web app on a host, and prove it is there. **Early: the contract and a conformance suite exist, and so does a Cloudflare adapter, but a container deploy is unproven
and the tests against a real account have not run on the current code** (`cloudflare::CloudflareTarget`; every operation is `Unverified`, which means a plan that uses it is refused until you list it with `trust_operations`; see the Cloudflare example).
**A code change is deployed only when you name it**: give `AppManifest::code_version` a version label you choose, and nothing else counts as a code change (see "Put it on Cloudflare Workers").
Not ready for developer use until it passes the fresh-eyes trial (people or agents who have not seen the project use only this README, and what blocks them is fixed; the record is `docs/FRESH-EYES-TRIAL.md`). See `ROADMAP.md` and `docs/`.

## Add it

Not yet released on crates.io (only a `0.0.0` placeholder is there), so depend on a copy of the source: `webhostant = { path = "../WebHostAnt" }`. It uses Rust edition 2024
(it declares Rust 1.95 as its minimum, which the optional `secretant` and `configurant` features need; built and tested with Rust 1.100.1) and compiles a TLS stack for its health probe.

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
    // The full URL of your health path. `my-app` is the Worker's name; use your own workers.dev subdomain (the name Cloudflare gave your account for `workers.dev`, shown in the dashboard's Workers section).
    let probe = HealthProbe::new()
        .into_probe(|app| format!("https://{app}.YOUR-SUBDOMAIN.workers.dev/health"));

    // Nothing is trusted by default: a plan that needs an `Unverified` operation fails with `Error::Unsupported`.
    // List the operations you accept running (`Op::Restore` is putting a snapshot back, which a rollback needs). `./worker` is your Worker project's directory.
    let target = CloudflareTarget::new(ProcessRunner::default(), "./worker", probe)
        .trust_operations(&[Op::Create, Op::SetSetting, Op::SetSecret, Op::Restore]);

    let mut host = Host::new(target);
    let app = AppManifest::new("my-app").setting("BASE_URL").secret("API_TOKEN");
    let config = Config::from([("BASE_URL".to_string(), "https://example.org".to_string())]);

    let plan = host.plan(&app, &config)?; // read-only
    print!("{plan}");
    println!("digest: {}", plan.digest());

    // Run once and read the plan. The digest is a fingerprint of that plan; to apply exactly it, run again with that digest: `cargo run -- <digest>`.
    let Some(approved) = std::env::args().nth(1) else {
        return Ok(());
    };
    // `EnvSecrets` reads each secret's value from the environment variable of the same name (`API_TOKEN`), so set that variable in your shell before the run that applies.
    let applied = host.apply_approved(&plan, &approved, &EnvSecrets::new())?;
    println!("healthy: {}", applied.read_back.healthy); // always true here: see "A failed health check"

    // To undo this apply, call `host.rollback(&point)`; it answers `Rollback::Restored` (the app is back as it was) only after reading the host back; the `point` is the `RollbackPoint` that `apply` returned.
    if let Some(point) = applied.rollback_point {
        println!("a rollback point for {} is available", point.app_id());
    }
    Ok(())
}
```

**The Worker project.** The smallest one the tests use (with a `wrangler deploy --dry-run`, which deploys nothing) is a script and a `wrangler.toml`:

```toml
name = "my-app"
main = "index.js"
compatibility_date = "2025-01-01"
```

```js
export default { fetch() { return new Response("ok"); } };
```

**Names.** WebHostAnt passes the app id to `wrangler` as `--name`, which `wrangler` uses in place of the `name` in your config. Keep the two equal so that running
`wrangler` yourself reaches the same Worker.

**`vars`.** Every deploy passes `--keep-vars`, so `wrangler` does not first delete the variables already on the Worker. Do not put a name that is also an
`AppManifest` setting in your config's `vars`: a later deploy that sets a different setting passes only that one, and by `wrangler`'s rules the config's value
would come back for the rest (reasoned from those rules, not tried on a real account). A plan never removes a variable it does not name.

**What a plan covers: settings, secrets, domains, and your code when you name it.** WebHostAnt does not read your code. Name it with
`AppManifest::code_version("<commit or release>")` and trust `Op::DeployCode`: a plan then redeploys when the Worker records another name (it keeps it
in the plain var `WEBHOSTANT_CODE`). Without a `code_version`, code is uploaded only by a step that creates the Worker or changes a setting, so changing
only your code gives an empty plan. Render and the local target do not support this operation.
A plan that deletes a secret also needs `Op::DeleteSecret` trusted.

**Keeping a rollback point.** `RollbackPoint::to_json` writes it as text and `RollbackPoint::from_json` reads it back in a later process (tested with the fake target only).
It holds setting values and secret names, never secret values, and is not signed. Text that is not a point is `Error::InvalidRollbackPoint`. A loaded point whose app did
not exist yet would delete the app, so it does nothing until you call `allow_delete`.

A rollback does not undo data in a store, a secret's old value, domain bindings, or (unverified) a container's image or instances. A Worker that WebHostAnt did not
create is `Error::NotOurs` and is never overwritten. A container needs minutes before it answers: see `CloudflareTarget::with_ready_wait`. Two examples ship with the source, not as
part of the library: from the root of a source copy, `cargo run --example preflight` checks your machine for a Cloudflare container deploy (it only reads, and prints no email, account or token; it exits 0 when ready, 1 when not), and `cargo run --example deploy -- <flags>` is the fuller
command-line version (its flags are described at the top of `examples/deploy.rs`).

## A failed health check

`Host::apply` and `apply_approved` read the target back before they return `Ok`, and an app that does not answer its health check is one of the things that fails that
read-back: the call returns an error (`Error::ReadBackMismatch` with `health` among its details, always returned inside `Error::ApplyFailed`). So a program
that uses `?` exits non-zero when the app is not healthy, and `Applied::read_back.healthy` is `true` in every `Ok`. (A test pins this:
`an_app_that_reads_back_unhealthy_fails_the_apply`.) What "healthy" means is the target's answer; on Cloudflare it is the answer of the `HealthProbe` you passed to `CloudflareTarget::new`. The app is left as the apply left it; `ApplyFailed` carries the `rollback_point` (when the target can undo) to pass to `Host::rollback`, or plan and apply again. To look for the health detail, match `Error::ApplyFailed { cause, .. }` (`cause` is a `Box<Error>`: dereference it) and then `Error::ReadBackMismatch { details }` (`details` is a `Vec<String>`) and look for `"health"` in it.

## Other hosts and features

Everything below is **unverified against a real account or a real machine** unless it says otherwise, so each operation is refused (`Error::Unsupported`) until you list it in
`trust_operations`, as for Cloudflare. Enable a feature in `Cargo.toml` (`webhostant = { version = "...", features = ["local"] }`); the docs.rs build turns them all on.
Each snippet below compiled in a fresh-eyes trial (it was checked, not run against a host). Every constructor marked `?` returns a `Result`.

### Render

No feature. `RenderTarget::new(api, image, plan, health_path, probe)` deploys one container image as a Render web service; `plan` is one of `render::WEB_SERVICE_PLANS`
(a `&[&str]`); `health_path` is what Render checks and `probe` is the same kind of closure as for Cloudflare (give it your service's URL for that path).
Settings and secrets are Render environment variables, so **a secret is visible to anyone holding the API key** (`render_target::SECRET_LIMITATION`): use a dedicated
workspace and key. `DeleteSecret` and `DeployCode` are refused. A service is yours only if it carries the `WEBHOSTANT_APP` marker. One deploy runs at the end of an apply and
is waited for. The shapes come from Render's published API description, not from a recorded answer. `cargo run --example render_deploy` (see the top of the file) makes and
deletes one throwaway service. `HttpRest` lives in `webhostant::cloudflare_domains` and is shared by both hosts.

```rust,no_run
use webhostant::cloudflare_domains::HttpRest;
use webhostant::render::{RenderApi, WEB_SERVICE_PLANS};
use webhostant::render_target::RenderTarget;
use webhostant::{HealthProbe, SecretValue};

fn main() -> Result<(), webhostant::Error> {
    let probe = HealthProbe::new().into_probe(|app| format!("https://{app}.onrender.com/health"));
    let rest = HttpRest::with_base("https://api.render.com/v1", SecretValue::new("<your API key>"));
    let api = RenderApi::new(rest, "<your workspace id>")?;
    let _target = RenderTarget::new(api, "docker.io/me/app:1", WEB_SERVICE_PLANS[0], "/health", probe);
    Ok(())
}
```

### Domains on Cloudflare

No feature. Declare a name with `AppManifest::domain`, give the target `with_domains`, and trust `Op::BindDomain`; `ReadTls` then reports a bound name's certificate. It
never takes a hostname another Worker holds. `HttpRest::new(token)` takes a `SecretValue` and keeps it in memory only. `with_domains` wants `Domains<Box<dyn Rest>>`, so box the transport.

```rust,no_run
use webhostant::cloudflare::{CloudflareTarget, ProcessRunner};
use webhostant::cloudflare_domains::{Domains, HttpRest, Rest};
use webhostant::{AppManifest, HealthProbe, Op, SecretValue};

fn main() -> Result<(), webhostant::Error> {
    let probe = HealthProbe::new().into_probe(|app| format!("https://{app}.example.workers.dev/health"));
    let rest: Box<dyn Rest> = Box::new(HttpRest::new(SecretValue::new("<your API token>")));
    let domains = Domains::new(rest, "<account id>", "<zone id>")?;
    let _target = CloudflareTarget::new(ProcessRunner::default(), "./worker", probe)
        .with_domains(domains)
        .trust_operations(&[Op::BindDomain]);
    let _app = AppManifest::new("my-app").domain("app.example.org");
    Ok(())
}
```

### Serve from this machine (feature `local`)

`webhostant::local_target::LocalTarget` serves a folder with WebServAnt (the `webservant` crate: a web server with static files and automatic HTTPS certificates). It takes three settings, `FILES` (the folder), `BIND` (`ip:port`, optional: without it the site listens on loopback at a free port; loopback unless `allow_non_loopback()`)
and `PROXY` (`/prefix=http://upstream`), and the `ACME_*` settings for automatic certificates (`ACME_CONTACT` is the switch; Let's Encrypt **staging** is the default
authority). It supports `Create`, `SetSetting`, `Restore` and `ReadTls`; secrets, domains and code upload are refused. The site keeps serving for as long as the `LocalTarget` lives; dropping it, or ending the program, stops it, and nothing else does. The app id names the site (one `LocalTarget` holds a site per id, and the id is the name a certificate is asked for). `FILES` is not read when planning, and an apply for a folder that is not there fails; give it as an absolute path, since what a relative one resolves against is WebServAnt's. Without `ACME_CONTACT` the site is plain HTTP. Do not call it from inside an async runtime. Planning
makes no network call by design (it reads the target's own state only); no test pins that. `cargo run --features local --example local_staging` asks whether certificates would work here, against staging only. `webhostant::service` writes a
systemd unit or shows a Windows service definition for starting it on boot; it never runs `systemctl` and installs a file only when given that text's digest.

`plan.digest()` is a `String`; `apply_approved` takes it as `&str` and returns `Error::PlanChanged`, touching nothing, when the plan no longer matches it. With no secrets declared,
pass an empty `MapSecrets::new()`. A `Host` owns its target, so dropping the `Host` stops the site. After an apply you can plan again on the same `Host`: a changed setting plans one
`SetSetting`, and applying it restarts the site. `Observed` and `Snapshot` derive `Debug`, `Clone`, `PartialEq` and `Eq`; `Target` itself needs none of them.

```rust,no_run
# #[cfg(feature = "local")]
# mod demo {
use webhostant::local_target::LocalTarget;
use webhostant::{AppManifest, Config, Host, Op};

fn main() -> Result<(), webhostant::Error> {
    let target = LocalTarget::new()?.trust_operations(&[Op::Create, Op::SetSetting, Op::Restore]);
    let app = AppManifest::new("site").setting("FILES").setting("BIND");
    let config = Config::from([
        ("FILES".to_string(), "site".to_string()),
        ("BIND".to_string(), "127.0.0.1:8080".to_string()),
    ]);
    let mut host = Host::new(target);
    print!("{}", host.plan(&app, &config)?);
    Ok(())
}
# }
# fn main() {}
```

### Secrets from SecretAnt (feature `secretant`)

SecretAnt (the `secretant` crate) is an encrypted secret store.
`SecretAntSecrets::new(closure)` or `SecretAntStore::open(config)` is a `Secrets` source you pass to `apply_approved` in place of `EnvSecrets`. The closure maps a
name to `Option<secretant::SecretValue>`, so add `secretant = "0.3.9"` to your own `Cargo.toml` (the version webhostant uses; `cargo tree -i secretant` shows it) to name that type, and turn on webhostant's `secretant` feature as well. `secretant::SecretValue` and `webhostant::SecretValue` are two different types. A value that is empty
or not UTF-8 counts as missing, and nothing prints a value.

```rust,no_run
# #[cfg(feature = "secretant")]
# {
use secretant::SecretValue;
use webhostant::secretant_source::SecretAntSecrets;

let secrets = SecretAntSecrets::new(|name| {
    (name == "API_TOKEN").then(|| SecretValue::new(b"value".to_vec()))
});
// host.apply_approved(&plan, &plan.digest(), &secrets)?;
# }
```

### Settings from ConfigurAnt (feature `configurant`)

ConfigurAnt (the `configurant` crate) is a schema-first configuration loader.
`project_settings(&config, &app)` takes a `&configurant::config::Config` (a resolved ConfigurAnt configuration; add `configurant = "0.15.0"` to your own `Cargo.toml`, the version webhostant uses, and turn on webhostant's `configurant` feature, to name it) and
returns the `webhostant::Config` that `plan` takes. A schema value is matched by its `env` name, else its key; a value the schema marks secret is an error as a setting.
`secret_sources(&config, &app)` returns a map from each secret's name to where it comes from (a reference such as `vault:TOKEN`), never a value.

```rust,no_run
# #[cfg(feature = "configurant")]
# {
use webhostant::AppManifest;
use webhostant::configurant_source::{project_settings, secret_sources};

fn read(config: &configurant::config::Config) -> Result<(), webhostant::Error> {
    let app = AppManifest::new("a").setting("BASE_URL").secret("API_TOKEN");
    let settings: webhostant::Config = project_settings(config, &app)?;
    let sources = secret_sources(config, &app)?; // BTreeMap<secret name, source reference>
    Ok(())
}
# }
```

## Write an adapter for another host

Implement `webhostant::Target`, then run the conformance suite against it. Everything an adapter needs is in this section.

### The trait

This is every method, defaulted ones included. It compiles as it stands; replace each `todo!()`. All types are at the crate root.

```rust,no_run
use webhostant::conformance::{self, Scenario};
use webhostant::{Error, Observed, Op, Presence, SecretValue, Snapshot, Step, Support, Target, TlsStatus};

struct MyHost;

impl Target for MyHost {
    fn name(&self) -> &str {
        "my-host"
    }
    fn supports(&self, _op: Op) -> Support {
        todo!()
    }
    fn locate(&self, _app_id: &str) -> Result<Presence, Error> {
        todo!()
    }
    fn observe(&self, _app_id: &str) -> Result<Observed, Error> {
        todo!()
    }
    fn apply_step(&mut self, _app_id: &str, _step: &Step, _secret: Option<&SecretValue>) -> Result<(), Error> {
        todo!()
    }
    fn diagnostics(&self) -> String {
        todo!()
    }

    // The four below have defaults. Delete the ones you do not need to change.

    /// Default: does nothing.
    fn finish_apply(&mut self, _app_id: &str) -> Result<(), Error> {
        todo!()
    }
    /// Default: built from `locate` and `observe`, with `handle: None`; `Error::NotOurs` for a foreign app.
    fn snapshot(&self, _app_id: &str) -> Result<Snapshot, Error> {
        todo!()
    }
    /// Default: refuses with `Error::Unsupported`.
    fn restore(&mut self, _app_id: &str, _snapshot: &Snapshot) -> Result<(), Error> {
        todo!()
    }
    /// Default: refuses with `Error::Unsupported`.
    fn tls_status(&self, _app_id: &str) -> Result<TlsStatus, Error> {
        todo!()
    }
}

/// The suite asks for a fresh target in a given starting state. See "The scenarios".
fn build(scenario: Scenario) -> MyHost {
    match scenario {
        Scenario::Empty => todo!(),
        Scenario::HoldsOtherApp => todo!(),
        Scenario::SecretsUnsupported => todo!(),
        Scenario::Unreachable => todo!(),
        Scenario::FailsLastStepOnce => todo!(),
        Scenario::DropsAfterApply => todo!(),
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

What each method must do:

- `supports`: only `Support::Yes` lets a plan use an operation. If you answer `Yes` for `Op::Restore`, override `restore`; for `Op::ReadTls`, override `tls_status`.
  The "does not support" error from those two defaults appears even though your `supports` said `Yes`.
- `locate`: `Absent`, `Ours`, or `NotOurs` (something else is under this id, so mark what you create). A host you cannot reach is an `Err`, never `Absent`.
- `observe`: read from the host itself, without your own marker. The host library calls it only after `locate` said `Ours`.
- `locate` and `observe` must change nothing, and must not add to `diagnostics`.
- `Target` has no `Send`, `Sync` or `'static` bound.
- `apply_step`: make one change. `secret` is `Some` only for `Step::SetSecret`; read it with `SecretValue::expose` (a `&str`) and never log it. The same step may be applied
  twice (the suite re-applies a whole plan, `Create` included), and the second time must succeed and change nothing.
- `Op::DeployCode`: answer `Yes` only if `apply_step` handles `Step::DeployCode` and `observe` then reports that `version` in `code_version`; otherwise answer `No`
  and leave `code_version` as `None`.
- `finish_apply`: called once after all steps succeeded, before the read-back. Override it if your host needs one deploy to make the changes live.
- `snapshot`: read-only; override it only to fill `handle` with something `restore` needs.
- `restore`: put settings and secret names back; if `snapshot.existed` is false, remove the app so `locate` says `Absent`. A deleted or overwritten secret's old
  value is not in the snapshot: leave it, and the host library reports the rollback as `Unknown`. The read-back does not compare domains.
- `tls_status`: `Err` when you cannot reach the host; never an empty status made up. The host library handles absent and foreign apps before calling it.
- `diagnostics`: everything you have logged. Log every change you make (names, never values): the suite searches it for the secret value, and compares it to
  see that a refused apply changed nothing, so an adapter that logs nothing weakens both checks.
- `healthy`: after the suite's apply, `observe` must report `true`.
- Foreign and absent apps: the host library calls `locate` before it plans, applies, rolls back or reads TLS status, and refuses a foreign app itself. An overriding
  `snapshot` must still return `Error::NotOurs` for one, and for an absent app `existed: false` with `Observed::default()`. The README does not ask more of `observe`, `restore` or `apply_step` for these cases because the library does not call them for a foreign app; return `Error::NotOurs` there if you want to be safe. `Op` and `Support` are `Copy` and compare with `==`.

### The types

This function builds or matches every type an adapter touches, so it stops compiling if one changes.

```rust
use webhostant::{Error, Observed, Op, Presence, Renewal, SecretValue, Snapshot, Step, Support, TlsStatus};

fn types(op: Op, step: &Step, secret: &SecretValue) {
    // `supports` is asked about each of these and answers `Yes`, `No` or `Unverified`.
    match op {
        Op::Create | Op::SetSetting | Op::SetSecret | Op::DeleteSecret | Op::DeployCode => {}
        Op::Restore | Op::ReadTls | Op::BindDomain => {}
    }
    let _ = [Support::Yes, Support::No, Support::Unverified];
    let _ = [Presence::Absent, Presence::Ours, Presence::NotOurs];

    // `apply_step` receives one of these; `step.op()` gives its `Op`.
    match step {
        Step::Create => {}
        Step::SetSetting { name, value } => drop((name, value)), // both `String`
        Step::SetSecret { name } => drop((name, secret.expose())),
        Step::DeleteSecret { name } => drop(name),
        Step::DeployCode { version } => drop(version), // upload the code and record this name for it
        Step::BindDomain { name } => drop(name), // bind the host name only: no DNS or certificates
    }

    // `Observed::default()` is the empty one.
    let observed = Observed {
        settings: [("BASE_URL".to_string(), "https://example.org".to_string())].into(), // BTreeMap
        secret_names: ["API_TOKEN".to_string()].into(), // BTreeSet: names, never values
        domains: ["app.example.org".to_string()].into(), // BTreeSet
        code_version: Some("v1".to_string()),           // the recorded name, or None
        healthy: true,                                   // the app answers its health path
    };
    let _ = Snapshot { existed: true, observed, handle: None }; // `handle: Option<String>`, yours
    let _ = TlsStatus {
        names: vec!["app.example.org".to_string()],
        not_after: None, // Option<String>, RFC 3339
        issuer: None,    // Option<String>
        last_renewal: Renewal::Unknown,
    };
    let _ = [Renewal::Succeeded, Renewal::Failed("why".to_string())];

    // Return `Error::Target` for your own failures, an unreachable host included.
    let _ = Error::Target("the host did not answer".to_string());
    // The other two an adapter may return: from `snapshot`, and from a method it refuses.
    let _ = Error::NotOurs { app: "my-app".to_string() };
    let _ = Error::Unsupported { target: "my-host".to_string(), op };
}
```

### The scenarios

`build` is called many times; return a new, independent target each time. The suite's app id is `conformance-app`; its plan is create, set `BASE_URL`, set the
secret `API_TOKEN` (one `apply_step` call each). One check also binds the domain `app.example.org`.

| Scenario | The target you return |
|---|---|
| `Empty` | nothing deployed; every operation you support answers `Yes` |
| `HoldsOtherApp` | `locate` says `NotOurs` for every id |
| `SecretsUnsupported` | nothing deployed; `supports(Op::SetSecret)` is `No` or `Unverified` |
| `Unreachable` | every call to the host that returns a `Result` returns `Err` (`locate`, `observe`, `apply_step`, `tls_status`, ...); `supports` has no `Result`, so it still answers |
| `FailsLastStepOnce` | nothing deployed; the third `apply_step` call fails once, changing nothing; later calls work |
| `DropsAfterApply` | nothing deployed; after three `apply_step` calls have succeeded, every call that returns a `Result` fails (`locate` and `observe` too) |

These are usually built on a fake of your host's API, so the suite needs no account.

### Running the suite and reading a failure

- `conformance::run(make)` takes `make: impl Fn(Scenario) -> T` where `T: Target`, and returns `Vec<conformance::Failure>`. It is synchronous and needs no feature.
- `Failure { check: &'static str, detail: String }`: `check` names the rule that was broken, `detail` says what was seen. One broken method can fail several checks.
- A pass is an empty list and prints nothing. Checks for `Restore`, `ReadTls`, `BindDomain` and `DeployCode` run in full only if you answer `Yes`; otherwise the suite checks, at
  most, that the operation is refused.

If your host takes only certain setting names, or holds no secrets, call `conformance::run_with(&profile, make)`. With `secret: None` the plan has two steps, so
fail the second call in `FailsLastStepOnce` and drop the host after two in `DropsAfterApply`; `Empty` also serves as the unsupported-secrets case.

```rust
use webhostant::conformance::{self, Profile, Scenario};
use webhostant::fake::FakeTarget;
use webhostant::Support;

let profile = Profile {
    setting: ("FILES".to_string(), "site".to_string()), // the one setting the suite sets: (name, value)
    secret: None,                                       // or Some("NAME".to_string())
};
let failures = conformance::run_with(&profile, |scenario| {
    let t = FakeTarget::new().with_secrets_support(Support::No);
    match scenario {
        Scenario::Empty | Scenario::SecretsUnsupported => t,
        Scenario::HoldsOtherApp => t.holding_other_app(),
        Scenario::Unreachable => t.unreachable(),
        Scenario::FailsLastStepOnce => t.failing_step_once(1), // counts from 0
        Scenario::DropsAfterApply => t.going_down_after(2),
    }
});
assert!(failures.is_empty(), "{failures:?}");
```

`webhostant::fake::FakeTarget` is a working in-memory adapter that passes the suite.
