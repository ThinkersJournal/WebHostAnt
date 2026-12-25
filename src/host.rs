// SPDX-License-Identifier: MIT OR Apache-2.0
//! Plan, apply, read back: the one path every target goes through.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    AppManifest, Config, Error, Migrations, Observed, Op, Presence, Secrets, Snapshot, Step,
    Support, Target, TlsStatus,
};

/// Whether a release changes the consumer's data schema. Only the consumer knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Release {
    /// The consumer did not say. A plan then cannot say whether data can follow a rollback.
    Unknown,
    /// This release changes the schema.
    MigratesSchema,
    /// This release leaves the schema as it was.
    NoSchemaChange,
}

/// What a plan says about data if the code is later rolled back. Stated before apply; rollback itself never touches data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataAfterRollback {
    /// The app declared no data to protect.
    NoData,
    /// Older code runs on the data as it will be.
    Follows,
    /// Older code will refuse the new data: only a backup restore will do.
    NeedsBackupRestore,
    /// The consumer did not say enough to tell.
    Unknown,
}

impl DataAfterRollback {
    fn derive(policy: Option<Migrations>, release: Release) -> Self {
        match (policy, release) {
            (None, _) => Self::Unknown,
            (Some(Migrations::NoData), _) => Self::NoData,
            (Some(_), Release::Unknown) => Self::Unknown,
            (Some(_), Release::NoSchemaChange) => Self::Follows,
            (Some(Migrations::ForwardOnlyOlderRefuses), Release::MigratesSchema) => {
                Self::NeedsBackupRestore
            }
            (Some(_), Release::MigratesSchema) => Self::Follows,
        }
    }

    /// The sentence a plan prints.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::NoData => "this app declares no data, so a rollback has none to lose",
            Self::Follows => "after a rollback, older code will run on the data as it will be",
            Self::NeedsBackupRestore => {
                "after a rollback, older code will REFUSE the new data; only a backup restore will do"
            }
            Self::Unknown => {
                "whether data can follow a rollback is NOT KNOWN; the consumer did not say"
            }
        }
    }
}

/// An inert list of changes. Holds secret names, never values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    app_id: String,
    steps: Vec<Step>,
    undoable: bool,
    data: DataAfterRollback,
}

impl Plan {
    /// Build a plan by hand (tests, tools). `Host::plan` is the normal source.
    pub fn new(app_id: impl Into<String>, steps: Vec<Step>) -> Self {
        Self {
            app_id: app_id.into(),
            steps,
            undoable: false,
            data: DataAfterRollback::Unknown,
        }
    }

    /// Whether the target this plan was made for can put the app back. Always `false` for a hand-built plan: say "cannot undo" unless known.
    pub fn undoable(&self) -> bool {
        self.undoable
    }

    /// What this plan says about data if the code is rolled back.
    pub fn data_after_rollback(&self) -> DataAfterRollback {
        self.data
    }

    /// The app this plan is for.
    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    /// The changes, in order.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// A fingerprint of this plan: the app, the undo note and every step in order, with setting values and secret *names* (never secret values,
    /// which a plan does not hold). Show it with the plan; pass it to [`Host::apply_approved`] to apply only what was approved.
    pub fn digest(&self) -> String {
        let mut h = Sha256::new();
        let mut field = |tag: u8, text: &str| {
            h.update([tag]);
            h.update((text.len() as u64).to_be_bytes());
            h.update(text.as_bytes());
        };
        field(b'v', "webhostant-plan-v1");
        field(b'a', &self.app_id);
        field(b'u', if self.undoable { "1" } else { "0" });
        field(b'D', self.data.sentence());
        for step in &self.steps {
            match step {
                Step::Create => field(b'c', ""),
                Step::SetSetting { name, value } => {
                    field(b's', name);
                    field(b'=', value);
                }
                Step::SetSecret { name } => field(b'k', name),
                Step::DeleteSecret { name } => field(b'x', name),
                Step::BindDomain { name } => field(b'd', name),
                Step::DeployCode { version } => field(b'o', version),
            }
        }
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }

    /// True when the target already matches.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

impl fmt::Display for Plan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.steps.is_empty() {
            return writeln!(f, "{}: nothing to change", self.app_id);
        }
        writeln!(f, "DATA: {}", self.data.sentence())?;
        if !self.undoable {
            writeln!(f, "note: this target cannot undo these changes")?;
        }
        for step in &self.steps {
            match step {
                Step::Create => writeln!(f, "create {}", self.app_id)?,
                Step::SetSetting { name, value } => writeln!(f, "set {name} = {value}")?,
                Step::SetSecret { name } => writeln!(f, "set secret {name} (value not shown)")?,
                Step::DeleteSecret { name } => writeln!(f, "delete secret {name}")?,
                Step::BindDomain { name } => writeln!(f, "bind domain {name}")?,
                Step::DeployCode { version } => writeln!(f, "deploy code {version}")?,
            }
        }
        Ok(())
    }
}

/// What the target showed after an apply, by name. Never a secret value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadBack {
    /// Settings confirmed on the target.
    pub settings: Vec<String>,
    /// Secret names confirmed to exist.
    pub secret_names: Vec<String>,
    /// Domain names confirmed bound.
    pub domains: Vec<String>,
    /// Whether the app answered its health check.
    pub healthy: bool,
}

/// The result of an apply: only returned when the read-back matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    /// How many steps ran.
    pub steps_applied: usize,
    /// What to pass to [`Host::rollback`]. `None` when the target cannot put the app back.
    pub rollback_point: Option<Box<RollbackPoint>>,
    /// What the target showed afterwards.
    pub read_back: ReadBack,
}

/// What happened to one step of an apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    /// It ran.
    Applied,
    /// It was not attempted, because an earlier step failed.
    Skipped,
    /// It was attempted and failed; it may have changed the target partway.
    Failed,
}

/// Where the target stood before an apply began. Holds secret names, never values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollbackPoint {
    app_id: String,
    snapshot: Snapshot,
    attempted: usize,
    target: String,
    /// False only for a loaded point that would delete the app, until [`RollbackPoint::allow_delete`].
    delete_allowed: bool,
}

impl RollbackPoint {
    /// The app this point is for.
    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    /// The state to go back to.
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    /// The point as JSON text, to keep it for a later process. It holds the app id, the target's name, setting names and values and secret
    /// NAMES; never a secret value. It is not signed: keep it where only whoever may deploy the app can write.
    pub fn to_json(&self) -> String {
        let seen = &self.snapshot.observed;
        json!({
            "format": FORMAT,
            "target": self.target,
            "app_id": self.app_id,
            "attempted": self.attempted,
            "existed": self.snapshot.existed,
            "handle": self.snapshot.handle,
            "settings": seen.settings,
            "secret_names": seen.secret_names,
            "domains": seen.domains,
            "code_version": seen.code_version,
            "healthy": seen.healthy,
        })
        .to_string()
    }

    /// Read back what [`RollbackPoint::to_json`] wrote. Pass it to [`Host::rollback`] on a host over the same kind of target, configured for
    /// the same account: only the target's name can be checked.
    ///
    /// A point taken before the app existed rolls back by DELETING it, however much was deployed since the file was written, so a loaded one
    /// does nothing until [`RollbackPoint::allow_delete`] is called.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let bad = |reason: &str| Error::InvalidRollbackPoint {
            reason: reason.to_string(),
        };
        let v: Value = serde_json::from_str(text).map_err(|_| bad("it is not JSON"))?;
        if v["format"].as_u64() != Some(FORMAT) {
            return Err(bad("its format is not one this version reads"));
        }
        let plain =
            |s: &str| !s.is_empty() && !s.starts_with('-') && !s.chars().any(char::is_control);
        let name = |key: &str| {
            v[key]
                .as_str()
                .filter(|s| plain(s))
                .map(str::to_string)
                .ok_or_else(|| bad(&format!("`{key}` is missing or not a name")))
        };
        let optional = |key: &str| match &v[key] {
            Value::Null => Ok(None),
            _ => name(key).map(Some),
        };
        let flag = |key: &str| {
            v[key]
                .as_bool()
                .ok_or_else(|| bad(&format!("`{key}` is missing or not true or false")))
        };
        let names = |key: &str| {
            v[key]
                .as_array()
                .and_then(|a| {
                    a.iter()
                        .map(|x| x.as_str().filter(|s| plain(s)).map(str::to_string))
                        .collect::<Option<BTreeSet<_>>>()
                })
                .ok_or_else(|| bad(&format!("`{key}` is missing or not a list of names")))
        };
        let settings = v["settings"]
            .as_object()
            .and_then(|o| {
                o.iter()
                    .map(|(k, x)| match x.as_str() {
                        Some(s) if plain(k) => Some((k.clone(), s.to_string())),
                        _ => None,
                    })
                    .collect::<Option<BTreeMap<_, _>>>()
            })
            .ok_or_else(|| bad("`settings` is missing or not names and text values"))?;
        let attempted = v["attempted"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| bad("`attempted` is missing or not a count"))?;
        let existed = flag("existed")?;
        Ok(Self {
            app_id: name("app_id")?,
            target: name("target")?,
            attempted,
            delete_allowed: existed,
            snapshot: Snapshot {
                existed,
                handle: optional("handle")?,
                observed: Observed {
                    settings,
                    secret_names: names("secret_names")?,
                    domains: names("domains")?,
                    code_version: optional("code_version")?,
                    healthy: flag("healthy")?,
                },
            },
        })
    }

    /// Agree that rolling back this loaded point may delete the app. Changes nothing for a point whose app existed.
    pub fn allow_delete(&mut self) {
        self.delete_allowed = true;
    }
}

/// The version of the JSON [`RollbackPoint::to_json`] writes.
const FORMAT: u64 = 1;

/// The result of a rollback. Never `Restored` unless the target's own state was read back and matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rollback {
    /// The target now matches the snapshot, as read back.
    Restored,
    /// Nothing had been applied, so there was nothing to undo.
    Unchanged,
    /// The state is genuinely not known: the restore failed, the host could not be reached, or the read-back did not match.
    Unknown {
        /// Why it is not known.
        reason: String,
        /// What differed, by name, when the read-back ran and did not match.
        details: Vec<String>,
    },
}

impl Rollback {
    fn unknown(reason: impl Into<String>) -> Self {
        Rollback::Unknown {
            reason: reason.into(),
            details: Vec::new(),
        }
    }
}

/// A target plus the plan/apply/read-back discipline.
#[derive(Debug)]
pub struct Host<T: Target> {
    target: T,
}

impl<T: Target> Host<T> {
    /// Wrap a target.
    pub fn new(target: T) -> Self {
        Self { target }
    }

    /// The target, read-only.
    pub fn target(&self) -> &T {
        &self.target
    }

    /// Consume the host and return the target.
    pub fn into_target(self) -> T {
        self.target
    }

    fn require(&self, step: &Step) -> Result<(), Error> {
        if self.target.supports(step.op()) == Support::Yes {
            Ok(())
        } else {
            Err(Error::Unsupported {
                target: self.target.name().to_string(),
                op: step.op(),
            })
        }
    }

    /// Work out what would change. Inert: takes `&self` and only reads.
    pub fn plan(&self, manifest: &AppManifest, config: &Config) -> Result<Plan, Error> {
        self.plan_release(manifest, config, Release::Unknown)
    }

    /// Like [`Host::plan`], and states whether data can follow a rollback, from the manifest's [`Migrations`] and what the consumer says about this release.
    pub fn plan_release(
        &self,
        manifest: &AppManifest,
        config: &Config,
        release: Release,
    ) -> Result<Plan, Error> {
        if let Some(bad) = manifest
            .domains
            .iter()
            .find(|d| !crate::manifest::valid_domain(d))
        {
            return Err(Error::InvalidDomain { name: bad.clone() });
        }
        if let Some(bad) = manifest
            .code_version
            .as_ref()
            .filter(|v| !crate::manifest::valid_code_version(v))
        {
            return Err(Error::InvalidCodeVersion {
                version: bad.clone(),
            });
        }
        if let Some(name) = manifest
            .absent_secrets
            .iter()
            .find(|n| manifest.secrets.contains(n))
        {
            return Err(Error::SecretBothWays { name: name.clone() });
        }
        let presence = self.target.locate(&manifest.id)?;
        let mut steps = Vec::new();
        let observed = match presence {
            Presence::NotOurs => {
                return Err(Error::NotOurs {
                    app: manifest.id.clone(),
                });
            }
            Presence::Absent => {
                steps.push(Step::Create);
                Observed::default()
            }
            Presence::Ours => self.target.observe(&manifest.id)?,
        };
        for name in &manifest.settings {
            let value = config
                .get(name)
                .ok_or_else(|| Error::MissingSetting { name: name.clone() })?;
            if observed.settings.get(name) != Some(value) {
                steps.push(Step::SetSetting {
                    name: name.clone(),
                    value: value.clone(),
                });
            }
        }
        for name in &manifest.secrets {
            if !observed.secret_names.contains(name) {
                steps.push(Step::SetSecret { name: name.clone() });
            }
        }
        for name in &manifest.absent_secrets {
            if observed.secret_names.contains(name) {
                steps.push(Step::DeleteSecret { name: name.clone() });
            }
        }
        if let Some(version) = &manifest.code_version
            && observed.code_version.as_ref() != Some(version)
        {
            steps.push(Step::DeployCode {
                version: version.clone(),
            });
        }
        for name in &manifest.domains {
            if !observed.domains.contains(name) {
                steps.push(Step::BindDomain { name: name.clone() });
            }
        }
        for step in &steps {
            self.require(step)?;
        }
        Ok(Plan {
            app_id: manifest.id.clone(),
            steps,
            undoable: self.can_roll_back(),
            data: DataAfterRollback::derive(manifest.migrations, release),
        })
    }

    /// What the target says about the app's domains and certificate. Read-only. An app that is absent or not ours, an unreachable host and a
    /// target that cannot report this are errors; an empty status is never made up.
    pub fn tls_status(&self, app_id: &str) -> Result<TlsStatus, Error> {
        if self.target.supports(Op::ReadTls) != Support::Yes {
            return Err(Error::Unsupported {
                target: self.target.name().to_string(),
                op: Op::ReadTls,
            });
        }
        match self.target.locate(app_id)? {
            Presence::Ours => self.target.tls_status(app_id),
            Presence::NotOurs => Err(Error::NotOurs {
                app: app_id.to_string(),
            }),
            Presence::Absent => Err(Error::Target("the app is not deployed".to_string())),
        }
    }

    /// Whether this target can put an app back after an apply.
    pub fn can_roll_back(&self) -> bool {
        self.target.supports(Op::Restore) == Support::Yes
    }

    /// Apply `plan` only if its [`Plan::digest`] is the one that was approved; otherwise `Error::PlanChanged` and nothing is touched.
    pub fn apply_approved(
        &mut self,
        plan: &Plan,
        approved_digest: &str,
        secrets: &dyn Secrets,
    ) -> Result<Applied, Error> {
        if plan.digest() != approved_digest {
            return Err(Error::PlanChanged);
        }
        self.apply(plan, secrets)
    }

    /// Make the plan so, then read the target's own state back. `Ok` means the read-back matched, not that a command returned.
    ///
    /// Everything that can be checked without acting (ownership, support, secrets present) is checked first, so a refusal changes nothing.
    pub fn apply(&mut self, plan: &Plan, secrets: &dyn Secrets) -> Result<Applied, Error> {
        if self.target.locate(&plan.app_id)? == Presence::NotOurs {
            return Err(Error::NotOurs {
                app: plan.app_id.clone(),
            });
        }
        let mut values = Vec::with_capacity(plan.steps.len());
        for step in &plan.steps {
            self.require(step)?;
            values.push(match step {
                Step::SetSecret { name } => Some(
                    secrets
                        .get(name)
                        .ok_or_else(|| Error::MissingSecret { name: name.clone() })?,
                ),
                _ => None,
            });
        }
        // Read-only, and before the first change, so a refusal here still changes nothing.
        let snapshot = if self.can_roll_back() {
            Some(self.target.snapshot(&plan.app_id)?)
        } else {
            None
        };
        let target_name = self.target.name().to_string();
        let point = |attempted: usize| {
            snapshot.as_ref().map(|s| {
                Box::new(RollbackPoint {
                    app_id: plan.app_id.clone(),
                    snapshot: s.clone(),
                    attempted,
                    target: target_name.clone(),
                    delete_allowed: true,
                })
            })
        };
        let mut outcomes = vec![StepOutcome::Skipped; plan.steps.len()];
        for (i, (step, value)) in plan.steps.iter().zip(&values).enumerate() {
            if let Err(cause) = self.target.apply_step(&plan.app_id, step, value.as_ref()) {
                outcomes[i] = StepOutcome::Failed;
                return Err(Error::ApplyFailed {
                    steps: outcomes,
                    cause: Box::new(cause),
                    rollback_point: point(i + 1),
                });
            }
            outcomes[i] = StepOutcome::Applied;
        }
        if let Err(cause) = self.target.finish_apply(&plan.app_id) {
            return Err(Error::ApplyFailed {
                steps: outcomes,
                cause: Box::new(cause),
                rollback_point: point(plan.steps.len()),
            });
        }
        match self.verify(plan) {
            Ok(read_back) => Ok(Applied {
                steps_applied: plan.steps.len(),
                rollback_point: point(plan.steps.len()),
                read_back,
            }),
            Err(cause) => Err(Error::ApplyFailed {
                steps: outcomes,
                cause: Box::new(cause),
                rollback_point: point(plan.steps.len()),
            }),
        }
    }

    /// Put the app back to where it stood before the apply that produced `point`, then read the target back.
    ///
    /// The answer is never a bare `Ok`: `Restored` only when the target's own state matches the snapshot; otherwise `Unknown`. Code, settings and
    /// secret names are restored; a secret overwritten by the apply cannot be read back, so its old value is not restored and shows as a difference.
    pub fn rollback(&mut self, point: &RollbackPoint) -> Rollback {
        if point.attempted == 0 {
            return Rollback::Unchanged;
        }
        if point.target != self.target.name() {
            return Rollback::unknown(format!(
                "this point was taken on target `{}`, not this one; nothing was changed",
                point.target
            ));
        }
        if !point.delete_allowed {
            return Rollback::unknown(
                "this loaded point would delete the app; nothing was changed. Call `allow_delete` if that is what you want",
            );
        }
        if !self.can_roll_back() {
            return Rollback::unknown("this target cannot restore");
        }
        match self.target.locate(&point.app_id) {
            Ok(Presence::NotOurs) => {
                return Rollback::unknown("the target now holds something that is not this app");
            }
            Ok(_) => {}
            Err(e) => return Rollback::unknown(format!("could not reach the target: {e}")),
        }
        if let Err(e) = self.target.restore(&point.app_id, &point.snapshot) {
            return Rollback::unknown(format!("restore failed: {e}"));
        }
        self.check_restored(point)
    }

    fn check_restored(&self, point: &RollbackPoint) -> Rollback {
        let presence = match self.target.locate(&point.app_id) {
            Ok(p) => p,
            Err(e) => return Rollback::unknown(format!("could not read the target back: {e}")),
        };
        let want = &point.snapshot;
        let mut bad = Vec::new();
        match (want.existed, presence) {
            (false, Presence::Absent) => {}
            (false, _) => bad.push("app is still present".to_string()),
            (true, Presence::Ours) => {
                let now = match self.target.observe(&point.app_id) {
                    Ok(o) => o,
                    Err(e) => {
                        return Rollback::unknown(format!("could not read the target back: {e}"));
                    }
                };
                for name in want.observed.settings.keys().chain(now.settings.keys()) {
                    if want.observed.settings.get(name) != now.settings.get(name) {
                        bad.push(format!("setting {name}"));
                    }
                }
                for name in want
                    .observed
                    .secret_names
                    .symmetric_difference(&now.secret_names)
                {
                    bad.push(format!("secret {name}"));
                }
                if want.observed.code_version != now.code_version {
                    bad.push("code version".to_string());
                }
                bad.sort();
                bad.dedup();
            }
            (true, _) => bad.push("app is not present".to_string()),
        }
        if bad.is_empty() {
            Rollback::Restored
        } else {
            Rollback::Unknown {
                reason: "the target does not match the snapshot after restoring".to_string(),
                details: bad,
            }
        }
    }

    fn verify(&self, plan: &Plan) -> Result<ReadBack, Error> {
        if self.target.locate(&plan.app_id)? != Presence::Ours {
            return Err(Error::ReadBackMismatch {
                details: vec!["app is not present".to_string()],
            });
        }
        let observed = self.target.observe(&plan.app_id)?;
        let mut read_back = ReadBack {
            healthy: observed.healthy,
            ..ReadBack::default()
        };
        let mut bad = Vec::new();
        for step in &plan.steps {
            match step {
                // Checked below, with health.
                Step::Create | Step::DeployCode { .. } => {}
                Step::SetSetting { name, value } => {
                    if observed.settings.get(name) == Some(value) {
                        read_back.settings.push(name.clone());
                    } else {
                        bad.push(format!("setting {name}"));
                    }
                }
                Step::SetSecret { name } => {
                    if observed.secret_names.contains(name) {
                        read_back.secret_names.push(name.clone());
                    } else {
                        bad.push(format!("secret {name}"));
                    }
                }
                Step::DeleteSecret { name } => {
                    if observed.secret_names.contains(name) {
                        bad.push(format!("secret {name} still present"));
                    }
                }
                Step::BindDomain { name } => {
                    if observed.domains.contains(name) {
                        read_back.domains.push(name.clone());
                    } else {
                        bad.push(format!("domain {name}"));
                    }
                }
            }
        }
        for step in &plan.steps {
            if let Step::DeployCode { version } = step
                && observed.code_version.as_ref() != Some(version)
            {
                bad.push("code version".to_string());
            }
        }
        if !observed.healthy {
            bad.push("health".to_string());
        }
        if bad.is_empty() {
            Ok(read_back)
        } else {
            Err(Error::ReadBackMismatch { details: bad })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakeTarget;
    use crate::{Config, MapSecrets};

    fn app() -> AppManifest {
        AppManifest::new("digest-app")
            .setting("BASE_URL")
            .secret("API_TOKEN")
    }

    fn config(url: &str) -> Config {
        Config::from([("BASE_URL".to_string(), url.to_string())])
    }

    #[test]
    fn the_same_plan_has_the_same_digest_and_a_changed_plan_does_not() {
        let host = Host::new(FakeTarget::new());
        let a = host.plan(&app(), &config("https://a.example.org")).unwrap();
        let again = host.plan(&app(), &config("https://a.example.org")).unwrap();
        let b = host.plan(&app(), &config("https://b.example.org")).unwrap();
        assert_eq!(a.digest(), again.digest());
        assert_ne!(a.digest(), b.digest());
        assert_eq!(a.digest().len(), 64);
    }

    #[test]
    fn a_tampered_plan_is_refused_and_the_target_is_untouched() {
        let mut host = Host::new(FakeTarget::new());
        let plan = host.plan(&app(), &config("https://a.example.org")).unwrap();
        let approved = plan.digest();
        let mut tampered = plan.clone();
        tampered.steps.push(Step::SetSetting {
            name: "EVIL".into(),
            value: "1".into(),
        });
        let secrets = MapSecrets::new().with("API_TOKEN", "t");
        assert_eq!(
            host.apply_approved(&tampered, &approved, &secrets),
            Err(Error::PlanChanged)
        );
        assert_eq!(host.target.locate("digest-app").unwrap(), Presence::Absent);
    }

    #[test]
    fn the_approved_plan_applies() {
        let mut host = Host::new(FakeTarget::new());
        let plan = host.plan(&app(), &config("https://a.example.org")).unwrap();
        let secrets = MapSecrets::new().with("API_TOKEN", "t");
        let applied = host
            .apply_approved(&plan, &plan.digest(), &secrets)
            .unwrap();
        assert!(applied.read_back.healthy);
    }

    #[test]
    fn a_code_only_change_is_planned_and_an_unrecordable_name_is_refused() {
        let mut host = Host::new(crate::fake::FakeTarget::new());
        let one = AppManifest::new("digest-app").code_version("abc123");
        let plan = host.plan(&one, &Config::new()).unwrap();
        host.apply(&plan, &crate::MapSecrets::new()).unwrap();
        assert!(host.plan(&one, &Config::new()).unwrap().is_empty());
        let two = AppManifest::new("digest-app").code_version("def456");
        assert_eq!(
            host.plan(&two, &Config::new()).unwrap().steps(),
            [Step::DeployCode {
                version: "def456".into()
            }]
        );
        let long = "a".repeat(65);
        for bad in ["", "a b", "a:b", "a&b", long.as_str()] {
            let manifest = AppManifest::new("digest-app").code_version(bad);
            assert!(
                matches!(
                    host.plan(&manifest, &Config::new()),
                    Err(Error::InvalidCodeVersion { .. })
                ),
                "{bad}"
            );
        }
    }

    #[test]
    fn without_a_code_version_a_changed_code_gives_an_empty_plan() {
        // README: the library cannot see code, so a manifest that names no `code_version` plans nothing for a code-only change.
        let mut host = Host::new(crate::fake::FakeTarget::new());
        let one = AppManifest::new("digest-app").code_version("abc123");
        let plan = host.plan(&one, &Config::new()).unwrap();
        host.apply(&plan, &crate::MapSecrets::new()).unwrap();
        let unnamed = AppManifest::new("digest-app");
        let again = host.plan(&unnamed, &Config::new()).unwrap();
        assert!(again.is_empty(), "{:?}", again.steps());
    }

    #[test]
    fn the_plan_text_names_a_secret_and_never_shows_a_value() {
        let host = Host::new(FakeTarget::new());
        let plan = host.plan(&app(), &config("https://a.example.org")).unwrap();
        let text = plan.to_string();
        assert!(
            text.contains("set secret API_TOKEN (value not shown)"),
            "{text}"
        );
        // The plan holds names only: the value is read at apply time, so it cannot be in any text the plan makes.
        let debug = format!("{plan:?}");
        assert!(!debug.contains("s3cr3t"), "{debug}");
        let secrets = MapSecrets::new().with("API_TOKEN", "s3cr3t-plan-value");
        let mut host = Host::new(FakeTarget::new());
        let plan = host.plan(&app(), &config("https://a.example.org")).unwrap();
        host.apply_approved(&plan, &plan.digest(), &secrets)
            .unwrap();
        assert!(!plan.to_string().contains("s3cr3t-plan-value"));
    }

    fn without_token() -> AppManifest {
        AppManifest::new("digest-app").without_secret("API_TOKEN")
    }

    fn deployed_with_token() -> Host<FakeTarget> {
        let mut host = Host::new(FakeTarget::new());
        let plan = host.plan(&app(), &config("https://a.example.org")).unwrap();
        let secrets = MapSecrets::new().with("API_TOKEN", "t");
        host.apply_approved(&plan, &plan.digest(), &secrets)
            .unwrap();
        host
    }

    #[test]
    fn a_secret_the_app_must_not_have_is_deleted_and_read_back_gone() {
        let mut host = deployed_with_token();
        let plan = host.plan(&without_token(), &Config::new()).unwrap();
        assert_eq!(
            plan.steps(),
            [Step::DeleteSecret {
                name: "API_TOKEN".into()
            }]
        );
        assert!(plan.to_string().contains("delete secret API_TOKEN"));
        host.apply_approved(&plan, &plan.digest(), &MapSecrets::new())
            .unwrap();
        // Idempotent: nothing is left to delete.
        assert!(
            host.plan(&without_token(), &Config::new())
                .unwrap()
                .is_empty()
        );
        assert!(
            !host
                .target()
                .observe("digest-app")
                .unwrap()
                .secret_names
                .contains("API_TOKEN")
        );
    }

    #[test]
    fn nothing_is_deleted_that_the_host_does_not_hold() {
        let host = Host::new(FakeTarget::new());
        let plan = host.plan(&without_token(), &Config::new()).unwrap();
        assert_eq!(plan.steps(), [Step::Create]);
    }

    #[test]
    fn a_delete_is_part_of_the_digest_and_a_secret_cannot_be_wanted_and_unwanted() {
        let host = deployed_with_token();
        let plan = host.plan(&without_token(), &Config::new()).unwrap();
        let mut edited = plan.clone();
        edited.steps.clear();
        assert_ne!(plan.digest(), edited.digest());
        let both = AppManifest::new("digest-app")
            .secret("API_TOKEN")
            .without_secret("API_TOKEN");
        assert_eq!(
            host.plan(&both, &Config::new()),
            Err(Error::SecretBothWays {
                name: "API_TOKEN".into()
            })
        );
    }

    #[test]
    fn an_app_that_reads_back_unhealthy_fails_the_apply() {
        // `healthy: false` never comes back in an `Ok`: the read-back refuses it, so a program that uses `?` fails.
        struct Down(FakeTarget);
        impl Target for Down {
            fn name(&self) -> &str {
                "down"
            }
            fn supports(&self, op: Op) -> Support {
                self.0.supports(op)
            }
            fn locate(&self, id: &str) -> Result<Presence, Error> {
                self.0.locate(id)
            }
            fn observe(&self, id: &str) -> Result<crate::Observed, Error> {
                let mut seen = self.0.observe(id)?;
                seen.healthy = false;
                Ok(seen)
            }
            fn diagnostics(&self) -> String {
                self.0.diagnostics()
            }
            fn apply_step(
                &mut self,
                id: &str,
                step: &Step,
                secret: Option<&crate::SecretValue>,
            ) -> Result<(), Error> {
                self.0.apply_step(id, step, secret)
            }
        }
        let mut host = Host::new(Down(FakeTarget::new()));
        let plan = host.plan(&app(), &config("https://a.example.org")).unwrap();
        let secrets = MapSecrets::new().with("API_TOKEN", "t");
        match host.apply_approved(&plan, &plan.digest(), &secrets) {
            Err(Error::ApplyFailed { cause, .. }) => match *cause {
                Error::ReadBackMismatch { details } => {
                    assert!(details.contains(&"health".to_string()), "{details:?}")
                }
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_delete_the_host_ignores_is_a_read_back_mismatch() {
        // A target that reports success and keeps the secret must not pass the read-back.
        struct Keeps(FakeTarget);
        impl Target for Keeps {
            fn name(&self) -> &str {
                "keeps"
            }
            fn supports(&self, op: Op) -> Support {
                self.0.supports(op)
            }
            fn locate(&self, id: &str) -> Result<Presence, Error> {
                self.0.locate(id)
            }
            fn observe(&self, id: &str) -> Result<crate::Observed, Error> {
                self.0.observe(id)
            }
            fn diagnostics(&self) -> String {
                self.0.diagnostics()
            }
            fn apply_step(
                &mut self,
                id: &str,
                step: &Step,
                secret: Option<&crate::SecretValue>,
            ) -> Result<(), Error> {
                match step {
                    Step::DeleteSecret { .. } => Ok(()),
                    _ => self.0.apply_step(id, step, secret),
                }
            }
        }
        let mut host = Host::new(Keeps(FakeTarget::new()));
        let plan = host.plan(&app(), &config("https://a.example.org")).unwrap();
        let secrets = MapSecrets::new().with("API_TOKEN", "t");
        host.apply_approved(&plan, &plan.digest(), &secrets)
            .unwrap();
        let del = host.plan(&without_token(), &Config::new()).unwrap();
        match host.apply_approved(&del, &del.digest(), &MapSecrets::new()) {
            Err(Error::ApplyFailed { cause, .. }) => {
                assert!(matches!(*cause, Error::ReadBackMismatch { .. }))
            }
            other => panic!("{other:?}"),
        }
    }

    fn data_plan(policy: Option<Migrations>, release: Release) -> Plan {
        let mut a = AppManifest::new("digest-app").setting("BASE_URL");
        if let Some(p) = policy {
            a = a.migrations(p);
        }
        Host::new(FakeTarget::new())
            .plan_release(&a, &config("https://a.example.org"), release)
            .unwrap()
    }

    #[test]
    fn each_policy_and_release_gives_its_one_statement() {
        use Migrations::*;
        use Release::*;
        let cases = [
            (None, MigratesSchema, DataAfterRollback::Unknown),
            (None, NoSchemaChange, DataAfterRollback::Unknown),
            (Some(NoData), MigratesSchema, DataAfterRollback::NoData),
            (Some(Reversible), Unknown, DataAfterRollback::Unknown),
            (Some(Reversible), MigratesSchema, DataAfterRollback::Follows),
            (Some(Reversible), NoSchemaChange, DataAfterRollback::Follows),
            (
                Some(ForwardOnlyOlderTolerates),
                MigratesSchema,
                DataAfterRollback::Follows,
            ),
            (
                Some(ForwardOnlyOlderRefuses),
                NoSchemaChange,
                DataAfterRollback::Follows,
            ),
            (
                Some(ForwardOnlyOlderRefuses),
                Unknown,
                DataAfterRollback::Unknown,
            ),
            (
                Some(ForwardOnlyOlderRefuses),
                MigratesSchema,
                DataAfterRollback::NeedsBackupRestore,
            ),
        ];
        for (policy, release, want) in cases {
            assert_eq!(
                data_plan(policy, release).data_after_rollback(),
                want,
                "{policy:?} + {release:?}"
            );
        }
    }

    #[test]
    fn plain_plan_says_not_known_and_prints_a_data_line_first() {
        let host = Host::new(FakeTarget::new());
        let plan = host.plan(&app(), &config("https://a.example.org")).unwrap();
        assert_eq!(plan.data_after_rollback(), DataAfterRollback::Unknown);
        assert!(plan.to_string().starts_with("DATA: "));
    }

    #[test]
    fn a_refusing_migration_never_prints_follows() {
        let plan = data_plan(
            Some(Migrations::ForwardOnlyOlderRefuses),
            Release::MigratesSchema,
        );
        let text = plan.to_string();
        assert!(text.contains("REFUSE"));
        assert!(!text.contains("will run on the data"));
    }

    #[test]
    fn an_approved_plan_with_the_warning_edited_away_is_refused() {
        let mut host = Host::new(FakeTarget::new());
        let plan = data_plan(
            Some(Migrations::ForwardOnlyOlderRefuses),
            Release::MigratesSchema,
        );
        let approved = plan.digest();
        let mut edited = plan.clone();
        edited.data = DataAfterRollback::Follows;
        assert_ne!(edited.digest(), approved);
        let secrets = MapSecrets::new().with("API_TOKEN", "t");
        assert_eq!(
            host.apply_approved(&edited, &approved, &secrets),
            Err(Error::PlanChanged)
        );
    }
}

#[cfg(test)]
mod survivor_tests {
    use super::*;
    use crate::fake::FakeTarget;
    use crate::{AppManifest, Config, MapSecrets};

    fn manifest() -> AppManifest {
        AppManifest::new("surv-app")
            .setting("BASE_URL")
            .secret("API_TOKEN")
    }

    fn config() -> Config {
        Config::from([("BASE_URL".to_string(), "https://a.example.org".to_string())])
    }

    #[test]
    fn a_plan_and_a_rollback_point_report_the_app_they_are_for() {
        let mut host = Host::new(FakeTarget::new());
        let plan = host.plan(&manifest(), &config()).unwrap();
        assert_eq!(plan.app_id(), "surv-app");
        let applied = host
            .apply_approved(
                &plan,
                &plan.digest(),
                &MapSecrets::new().with("API_TOKEN", "t"),
            )
            .unwrap();
        assert_eq!(applied.rollback_point.unwrap().app_id(), "surv-app");
    }

    #[test]
    fn a_failed_first_step_keeps_a_point_that_records_one_attempt() {
        let mut host = Host::new(FakeTarget::new().failing_step_once(0));
        let plan = host.plan(&manifest(), &config()).unwrap();
        match host.apply_approved(
            &plan,
            &plan.digest(),
            &MapSecrets::new().with("API_TOKEN", "t"),
        ) {
            Err(Error::ApplyFailed {
                rollback_point: Some(point),
                ..
            }) => {
                assert_eq!(point.attempted, 1);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_rollback_point_with_a_bad_setting_name_is_refused() {
        let mut host = Host::new(FakeTarget::new());
        let secrets = MapSecrets::new().with("API_TOKEN", "t");
        let first = host.plan(&manifest(), &config()).unwrap();
        host.apply_approved(&first, &first.digest(), &secrets)
            .unwrap();
        // The second apply's point holds the first deploy's settings.
        let later = Config::from([("BASE_URL".to_string(), "https://b.example.org".to_string())]);
        let second = host.plan(&manifest(), &later).unwrap();
        let applied = host
            .apply_approved(&second, &second.digest(), &secrets)
            .unwrap();
        let text = applied.rollback_point.unwrap().to_json();
        assert!(text.contains("\"BASE_URL\""), "{text}");
        assert!(RollbackPoint::from_json(&text).is_ok());
        let bad = text.replace("\"BASE_URL\"", "\"-bad\"");
        assert!(matches!(
            RollbackPoint::from_json(&bad),
            Err(Error::InvalidRollbackPoint { .. })
        ));
    }

    #[test]
    fn the_library_answers_an_absent_or_foreign_app_before_asking_the_target_for_tls() {
        // README: "The host library handles absent and foreign apps before calling `tls_status`." A target that counts its calls shows it.
        use std::cell::Cell;
        struct Spy(FakeTarget, Cell<u32>);
        impl Target for Spy {
            fn name(&self) -> &str {
                "spy"
            }
            fn supports(&self, op: Op) -> Support {
                self.0.supports(op)
            }
            fn locate(&self, id: &str) -> Result<Presence, Error> {
                self.0.locate(id)
            }
            fn observe(&self, id: &str) -> Result<crate::Observed, Error> {
                self.0.observe(id)
            }
            fn diagnostics(&self) -> String {
                self.0.diagnostics()
            }
            fn apply_step(
                &mut self,
                id: &str,
                step: &Step,
                secret: Option<&crate::SecretValue>,
            ) -> Result<(), Error> {
                self.0.apply_step(id, step, secret)
            }
            fn tls_status(&self, _id: &str) -> Result<crate::TlsStatus, Error> {
                self.1.set(self.1.get() + 1);
                Err(Error::Target("asked the target".to_string()))
            }
        }
        let absent = Host::new(Spy(FakeTarget::new(), Cell::new(0)));
        assert!(
            matches!(absent.tls_status("surv-app"), Err(Error::Target(m)) if m.contains("not deployed"))
        );
        assert_eq!(
            absent.target().1.get(),
            0,
            "an absent app is answered by the library"
        );
        let foreign = Host::new(Spy(FakeTarget::new().holding_other_app(), Cell::new(0)));
        assert!(matches!(
            foreign.tls_status("surv-app"),
            Err(Error::NotOurs { .. })
        ));
        assert_eq!(
            foreign.target().1.get(),
            0,
            "a foreign app is answered by the library"
        );
        // Control: an app that is ours does reach the target.
        let ours = Host::new(Spy(
            FakeTarget::new().already_holding(("A", "1"), None),
            Cell::new(0),
        ));
        assert!(
            matches!(ours.tls_status("surv-app"), Err(Error::Target(m)) if m == "asked the target")
        );
        assert_eq!(ours.target().1.get(), 1);
    }

    #[test]
    fn a_secret_deleted_by_the_apply_cannot_be_put_back_so_the_rollback_says_unknown() {
        // README: a deleted or overwritten secret's old value is not in the snapshot, so the rollback is reported as `Unknown`, naming the secret.
        let mut host = Host::new(
            FakeTarget::new()
                .already_holding(("BASE_URL", "https://a.example.org"), Some("API_TOKEN")),
        );
        let drop = AppManifest::new("surv-app")
            .setting("BASE_URL")
            .without_secret("API_TOKEN");
        let plan = host.plan(&drop, &config()).unwrap();
        let applied = host
            .apply_approved(&plan, &plan.digest(), &MapSecrets::new())
            .unwrap();
        match host.rollback(&applied.rollback_point.unwrap()) {
            Rollback::Unknown { details, .. } => {
                assert!(
                    details.iter().any(|d| d.contains("API_TOKEN")),
                    "{details:?}"
                );
            }
            other => panic!("the old secret value cannot come back, got {other:?}"),
        }
    }

    #[test]
    fn the_rollback_read_back_does_not_compare_domains() {
        // README: "The read-back does not compare domains." A domain bound by the apply is still bound after the rollback, and the rollback says Restored.
        let mut host = Host::new(FakeTarget::new());
        let base = host.plan(&manifest(), &config()).unwrap();
        let secrets = MapSecrets::new().with("API_TOKEN", "t");
        host.apply_approved(&base, &base.digest(), &secrets)
            .unwrap();
        let with_domain = manifest().domain("app.example.org");
        let plan = host.plan(&with_domain, &config()).unwrap();
        let applied = host
            .apply_approved(&plan, &plan.digest(), &secrets)
            .unwrap();
        let back = host.rollback(&applied.rollback_point.unwrap());
        assert!(matches!(back, Rollback::Restored), "{back:?}");
        let seen = host.target().observe("surv-app").unwrap();
        assert!(
            seen.domains.contains("app.example.org"),
            "{:?}",
            seen.domains
        );
    }

    #[test]
    fn a_rollback_point_is_not_signed_so_an_edited_one_loads_and_says_what_was_edited() {
        // README: "a point is not signed". The claim is a warning to keep the file where only the deployer can write: an edited value is
        // accepted, so nothing here may be read as proof of who wrote the file.
        let mut host = Host::new(FakeTarget::new());
        let secrets = MapSecrets::new().with("API_TOKEN", "t");
        let first = host.plan(&manifest(), &config()).unwrap();
        host.apply_approved(&first, &first.digest(), &secrets)
            .unwrap();
        let later = Config::from([("BASE_URL".to_string(), "https://b.example.org".to_string())]);
        let second = host.plan(&manifest(), &later).unwrap();
        let applied = host
            .apply_approved(&second, &second.digest(), &secrets)
            .unwrap();
        let text = applied.rollback_point.unwrap().to_json();
        let edited = text.replace("https://", "https://edited-");
        assert_ne!(edited, text, "{text}");
        let loaded = RollbackPoint::from_json(&edited).expect("an edited point still loads");
        assert!(loaded.to_json().contains("https://edited-"), "{edited}");
    }
}

#[cfg(test)]
mod readme_claim_tests {
    use super::*;
    use crate::fake::FakeTarget;
    use crate::{AppManifest, Config, MapSecrets};
    use std::cell::Cell;

    /// A `FakeTarget` that counts `observe` calls and records, for each applied step, whether a secret value came with it.
    struct Spy {
        inner: FakeTarget,
        observed: Cell<usize>,
        applied: Vec<(Step, bool)>,
    }

    impl Spy {
        fn new(inner: FakeTarget) -> Self {
            Spy {
                inner,
                observed: Cell::new(0),
                applied: Vec::new(),
            }
        }
    }

    impl Target for Spy {
        fn name(&self) -> &str {
            "spy"
        }
        fn supports(&self, op: Op) -> Support {
            self.inner.supports(op)
        }
        fn locate(&self, id: &str) -> Result<Presence, Error> {
            self.inner.locate(id)
        }
        fn observe(&self, id: &str) -> Result<crate::Observed, Error> {
            self.observed.set(self.observed.get() + 1);
            self.inner.observe(id)
        }
        fn apply_step(
            &mut self,
            id: &str,
            step: &Step,
            secret: Option<&crate::SecretValue>,
        ) -> Result<(), Error> {
            self.applied.push((step.clone(), secret.is_some()));
            self.inner.apply_step(id, step, secret)
        }
        fn diagnostics(&self) -> String {
            self.inner.diagnostics()
        }
    }

    fn manifest() -> AppManifest {
        AppManifest::new("my-app")
            .setting("BASE_URL")
            .secret("API_TOKEN")
    }

    fn config() -> Config {
        Config::from([(
            "BASE_URL".to_string(),
            "https://example.invalid".to_string(),
        )])
    }

    #[test]
    fn the_try_it_program_prints_the_text_the_readme_shows_and_applies_three_steps() {
        // README "Try it": the `text` block under the program.
        let mut host = Host::new(FakeTarget::new());
        let plan = host.plan(&manifest(), &config()).unwrap();
        assert_eq!(
            plan.to_string(),
            "DATA: whether data can follow a rollback is NOT KNOWN; the consumer did not say\n\
             create my-app\n\
             set BASE_URL = https://example.invalid\n\
             set secret API_TOKEN (value not shown)\n"
        );
        let applied = host
            .apply(&plan, &MapSecrets::new().with("API_TOKEN", "s3cret"))
            .unwrap();
        assert_eq!(applied.steps_applied, 3);
        assert!(applied.read_back.healthy);
    }

    #[test]
    fn a_secret_value_reaches_the_target_only_with_a_set_secret_step() {
        // `Target::apply_step`: "`secret` is `Some` only for `Step::SetSecret`".
        let mut host = Host::new(Spy::new(FakeTarget::new()));
        let plan = host.plan(&manifest(), &config()).unwrap();
        host.apply(&plan, &MapSecrets::new().with("API_TOKEN", "s3cret"))
            .unwrap();
        let seen = &host.target().applied;
        assert_eq!(seen.len(), 3, "{seen:?}");
        for (step, had_value) in seen {
            assert_eq!(
                *had_value,
                matches!(step, Step::SetSecret { .. }),
                "{step:?}"
            );
        }
    }

    #[test]
    fn observe_is_not_called_for_an_absent_app_or_a_foreign_one() {
        // `Target::observe`: "Only meaningful when `locate` says `Ours`."
        let host = Host::new(Spy::new(FakeTarget::new()));
        let plan = host.plan(&manifest(), &config()).unwrap();
        assert_eq!(host.target().observed.get(), 0, "absent: planning");

        let mut foreign = Host::new(Spy::new(FakeTarget::new().holding_other_app()));
        assert!(matches!(
            foreign.plan(&manifest(), &config()),
            Err(Error::NotOurs { .. })
        ));
        assert!(matches!(
            foreign.apply(&plan, &MapSecrets::new().with("API_TOKEN", "t")),
            Err(Error::NotOurs { .. })
        ));
        assert_eq!(foreign.target().observed.get(), 0, "foreign");
    }

    #[test]
    fn observe_is_called_once_the_app_is_ours() {
        // The control for the test above: the same spy does count an `observe` of an app that is ours.
        let host = Host::new(Spy::new(
            FakeTarget::new().already_holding(("BASE_URL", "https://example.invalid"), None),
        ));
        host.plan(&manifest(), &config()).unwrap();
        assert!(host.target().observed.get() >= 1);
    }
}

#[cfg(test)]
mod untested_row_tests {
    use super::*;
    use crate::fake::FakeTarget;
    use crate::{AppManifest, Config, MapSecrets, Migrations, Renewal, TlsStatus};
    use std::cell::Cell;

    /// A `FakeTarget` with counters and switches: how often `locate` ran, how often `restore` ran, a target that cannot restore, one that reads
    /// back unhealthy, and one whose certificate is bad.
    struct Spy {
        inner: FakeTarget,
        locates: Cell<usize>,
        restores: usize,
        no_restore: bool,
        unhealthy: bool,
        bad_certificate: bool,
    }

    impl Spy {
        fn new(inner: FakeTarget) -> Self {
            Spy {
                inner,
                locates: Cell::new(0),
                restores: 0,
                no_restore: false,
                unhealthy: false,
                bad_certificate: false,
            }
        }
    }

    impl Target for Spy {
        fn name(&self) -> &str {
            self.inner.name()
        }
        fn supports(&self, op: Op) -> Support {
            if self.no_restore && op == Op::Restore {
                Support::No
            } else {
                self.inner.supports(op)
            }
        }
        fn locate(&self, id: &str) -> Result<Presence, Error> {
            self.locates.set(self.locates.get() + 1);
            self.inner.locate(id)
        }
        fn observe(&self, id: &str) -> Result<crate::Observed, Error> {
            let mut seen = self.inner.observe(id)?;
            if self.unhealthy {
                seen.healthy = false;
            }
            Ok(seen)
        }
        fn apply_step(
            &mut self,
            id: &str,
            step: &Step,
            secret: Option<&crate::SecretValue>,
        ) -> Result<(), Error> {
            self.inner.apply_step(id, step, secret)
        }
        fn restore(&mut self, id: &str, snapshot: &Snapshot) -> Result<(), Error> {
            self.restores += 1;
            self.inner.restore(id, snapshot)
        }
        fn tls_status(&self, id: &str) -> Result<TlsStatus, Error> {
            if self.bad_certificate {
                return Ok(TlsStatus {
                    names: Vec::new(),
                    not_after: Some("2000-01-01T00:00:00Z".to_string()),
                    issuer: None,
                    last_renewal: Renewal::Failed("expired".to_string()),
                });
            }
            self.inner.tls_status(id)
        }
        fn diagnostics(&self) -> String {
            self.inner.diagnostics()
        }
    }

    fn manifest() -> AppManifest {
        AppManifest::new("claim-app")
            .setting("BASE_URL")
            .secret("API_TOKEN")
    }

    fn config() -> Config {
        Config::from([("BASE_URL".to_string(), "https://a.example.org".to_string())])
    }

    fn secrets() -> MapSecrets {
        MapSecrets::new().with("API_TOKEN", "t")
    }

    #[test]
    fn an_invalid_domain_is_refused_before_the_target_is_touched() {
        // DOCS-CLAIMS 35 (DOMAINS-DESIGN): the name is checked "before the target is touched".
        let host = Host::new(Spy::new(FakeTarget::new()));
        let bad = manifest().domain("not a domain!");
        assert!(matches!(
            host.plan(&bad, &config()),
            Err(Error::InvalidDomain { .. })
        ));
        assert_eq!(host.target().locates.get(), 0);
        // The control: a valid name does reach the target.
        host.plan(&manifest().domain("app.example.org"), &config())
            .unwrap();
        assert!(host.target().locates.get() >= 1);
    }

    #[test]
    fn a_domain_bound_but_not_declared_is_left_alone_and_the_plan_never_unbinds() {
        // DOCS-CLAIMS 38: "left alone and reported; the plan never unbinds".
        let mut host = Host::new(FakeTarget::new());
        let with = manifest().domain("app.example.org");
        let first = host.plan(&with, &config()).unwrap();
        host.apply(&first, &secrets()).unwrap();
        let without = host.plan(&manifest(), &config()).unwrap();
        assert!(without.is_empty(), "{without}");
        assert!(
            host.target()
                .observe("claim-app")
                .unwrap()
                .domains
                .contains("app.example.org")
        );
    }

    #[test]
    fn a_plan_that_needs_a_backup_restore_is_information_and_still_applies() {
        // DOCS-CLAIMS 32: `NeedsBackupRestore` "is information, not a block".
        let mut host = Host::new(FakeTarget::new());
        let data = manifest().migrations(Migrations::ForwardOnlyOlderRefuses);
        let plan = host
            .plan_release(&data, &config(), Release::MigratesSchema)
            .unwrap();
        assert_eq!(plan.data, DataAfterRollback::NeedsBackupRestore);
        let applied = host.apply(&plan, &secrets()).unwrap();
        assert!(applied.read_back.healthy);
    }

    #[test]
    fn a_target_that_cannot_restore_says_so_in_the_plan_and_returns_no_rollback_point() {
        // DOCS-CLAIMS 55: the plan prints "this target cannot undo these changes" and `apply` returns no rollback point.
        let mut able = Host::new(Spy::new(FakeTarget::new()));
        let plan = able.plan(&manifest(), &config()).unwrap();
        assert!(!plan.to_string().contains("cannot undo"), "{plan}");
        assert!(
            able.apply(&plan, &secrets())
                .unwrap()
                .rollback_point
                .is_some()
        );

        let mut unable = Spy::new(FakeTarget::new());
        unable.no_restore = true;
        let mut host = Host::new(unable);
        let plan = host.plan(&manifest(), &config()).unwrap();
        assert!(
            plan.to_string()
                .contains("note: this target cannot undo these changes"),
            "{plan}"
        );
        assert!(
            host.apply(&plan, &secrets())
                .unwrap()
                .rollback_point
                .is_none()
        );
    }

    #[test]
    fn a_rollback_onto_a_host_that_now_holds_something_else_restores_nothing() {
        // README-CLAIMS 140: a foreign app is not rolled back over.
        let mut ours = Host::new(Spy::new(FakeTarget::new()));
        let plan = ours.plan(&manifest(), &config()).unwrap();
        let point = ours
            .apply(&plan, &secrets())
            .unwrap()
            .rollback_point
            .unwrap();
        let mut foreign = Host::new(Spy::new(FakeTarget::new().holding_other_app()));
        let back = foreign.rollback(&point);
        assert!(matches!(back, Rollback::Unknown { .. }), "{back:?}");
        assert_eq!(foreign.target().restores, 0);
    }

    #[test]
    fn a_failed_health_check_leaves_the_app_as_the_apply_left_it() {
        // README-CLAIMS 52: no automatic rollback after a failed health check.
        let mut down = Spy::new(FakeTarget::new());
        down.unhealthy = true;
        let mut host = Host::new(down);
        let plan = host.plan(&manifest(), &config()).unwrap();
        match host.apply(&plan, &secrets()) {
            Err(Error::ApplyFailed {
                rollback_point: Some(_),
                ..
            }) => {}
            other => panic!("{other:?}"),
        }
        assert_eq!(host.target().restores, 0);
        let seen = host.target().inner.observe("claim-app").unwrap();
        assert_eq!(
            seen.settings.get("BASE_URL").map(String::as_str),
            Some("https://a.example.org")
        );
    }

    #[test]
    fn the_read_back_does_not_ask_whether_the_certificate_is_valid() {
        // DOCS-CLAIMS 40: certificate state stays in `tls_status`, not in `verify`.
        let mut bad = Spy::new(FakeTarget::new());
        bad.bad_certificate = true;
        let mut host = Host::new(bad);
        let plan = host.plan(&manifest(), &config()).unwrap();
        host.apply(&plan, &secrets()).unwrap();
        // The control: the certificate really is reported bad where it is asked for.
        let status = host.tls_status("claim-app").unwrap();
        assert!(matches!(status.last_renewal, Renewal::Failed(_)));
    }

    #[test]
    fn the_default_snapshot_of_an_app_that_is_not_ours_is_refused() {
        // README-CLAIMS 141: the default `snapshot` answers `NotOurs` for a foreign app (a rollback point is never taken of someone else's app).
        let foreign = FakeTarget::new().holding_other_app();
        assert!(matches!(
            Target::snapshot(&foreign, "claim-app"),
            Err(Error::NotOurs { .. })
        ));
    }

    #[test]
    fn a_setting_the_manifest_does_not_name_is_never_removed_by_a_plan() {
        // README-CLAIMS 24: "A plan never removes a variable it does not name."
        let mut host = Host::new(FakeTarget::new().already_holding(("OTHER", "kept"), None));
        let plan = host.plan(&manifest(), &config()).unwrap();
        assert!(!format!("{:?}", plan.steps()).contains("OTHER"), "{plan}");
        host.apply(&plan, &secrets()).unwrap();
        let seen = host.target().observe("claim-app").unwrap();
        assert_eq!(
            seen.settings.get("OTHER").map(String::as_str),
            Some("kept")
        );
    }
}
