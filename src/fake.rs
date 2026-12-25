// SPDX-License-Identifier: MIT OR Apache-2.0
//! An in-memory target, for the README example, consumers' tests and the conformance suite's own tests.
//!
//! It is not a real host. The `Fault` variants are deliberate defects: the conformance suite must fail on each.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    Error, Observed, Op, Presence, Renewal, SecretValue, Snapshot, Step, Support, Target, TlsStatus,
};

/// A deliberate defect, to prove the conformance suite can see it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// Behaves correctly.
    None,
    /// `apply_step` reports success and does nothing.
    SilentNoop,
    /// Writes secret values into its log.
    LeaksSecret,
    /// `locate` creates the app, so planning changes the target.
    ActsDuringPlan,
    /// When unreachable, `locate` says `Absent` instead of failing.
    UnreachableIsAbsent,
    /// `restore` reports success and does nothing.
    RestoreDoesNothing,
    /// A bind step reports success and binds nothing.
    DomainNotBound,
    /// A deploy-code step reports success and records no version.
    CodeNotRecorded,
    /// From the third `observe` on, settings, secret names, domains and the code version read back empty, as if the host lost them after the read-back.
    ForgetsAfterReadBack,
    /// `locate` always says `Absent` and `observe` reads everything back empty, so progress is never visible.
    ForgetsProgress,
    /// `tls_status` answers with an empty status when the host cannot be reached.
    TlsEmptyInsteadOfError,
    /// Reports an app it did not create as its own, so a plan goes ahead over it.
    OverwritesForeign,
    /// Says it supports setting secrets when it does not.
    ClaimsUnsupportedIsSupported,
}

/// An in-memory target.
#[derive(Debug)]
pub struct FakeTarget {
    fault: Fault,
    holds_other_app: bool,
    unreachable: bool,
    secrets_support: Support,
    present: Cell<bool>,
    observed_count: Cell<usize>,
    healthy: bool,
    settings: BTreeMap<String, String>,
    secret_values: BTreeMap<String, SecretValue>,
    domains: BTreeSet<String>,
    code_version: Option<String>,
    log: Vec<String>,
    calls: usize,
    steps_done: usize,
    fail_call: Option<usize>,
    down_after: Option<usize>,
}

impl FakeTarget {
    /// An empty, correct target.
    pub fn new() -> Self {
        Self {
            fault: Fault::None,
            holds_other_app: false,
            unreachable: false,
            secrets_support: Support::Yes,
            present: Cell::new(false),
            observed_count: Cell::new(0),
            healthy: false,
            settings: BTreeMap::new(),
            secret_values: BTreeMap::new(),
            domains: BTreeSet::new(),
            code_version: None,
            log: Vec::new(),
            calls: 0,
            steps_done: 0,
            fail_call: None,
            down_after: None,
        }
    }

    /// Make the `n`th call to `apply_step` (counting from 0) fail once; later calls work.
    pub fn failing_step_once(mut self, n: usize) -> Self {
        self.fail_call = Some(n);
        self
    }

    /// Make the host unreachable once `n` steps have been applied, as if the network dropped mid-deploy.
    pub fn going_down_after(mut self, n: usize) -> Self {
        self.down_after = Some(n);
        self
    }

    /// Give it a deliberate defect.
    pub fn with_fault(mut self, fault: Fault) -> Self {
        self.fault = fault;
        self
    }

    /// Make it hold some other app under every id.
    pub fn holding_other_app(mut self) -> Self {
        self.holds_other_app = true;
        self
    }

    /// Make it already hold an app under every id, with this one setting and (when given) this secret, healthy and answering as its own.
    pub fn already_holding(mut self, setting: (&str, &str), secret: Option<&str>) -> Self {
        self.present.set(true);
        self.healthy = true;
        self.settings
            .insert(setting.0.to_string(), setting.1.to_string());
        if let Some(name) = secret {
            self.secret_values
                .insert(name.to_string(), SecretValue::new("held"));
        }
        self
    }

    /// Make every call to the host fail, as if the network were down.
    pub fn unreachable(mut self) -> Self {
        self.unreachable = true;
        self
    }

    /// Declare what it says about setting secrets.
    pub fn with_secrets_support(mut self, support: Support) -> Self {
        self.secrets_support = support;
        self
    }
}

impl Default for FakeTarget {
    fn default() -> Self {
        Self::new()
    }
}

impl Target for FakeTarget {
    fn name(&self) -> &str {
        "fake"
    }

    fn supports(&self, op: Op) -> Support {
        match op {
            Op::SetSecret | Op::DeleteSecret
                if self.fault == Fault::ClaimsUnsupportedIsSupported =>
            {
                Support::Yes
            }
            Op::SetSecret | Op::DeleteSecret => self.secrets_support,
            Op::Create
            | Op::SetSetting
            | Op::Restore
            | Op::ReadTls
            | Op::BindDomain
            | Op::DeployCode => Support::Yes,
        }
    }

    fn locate(&self, _app_id: &str) -> Result<Presence, Error> {
        if self.unreachable {
            return if self.fault == Fault::UnreachableIsAbsent {
                Ok(Presence::Absent)
            } else {
                Err(Error::Target("host unreachable".to_string()))
            };
        }
        if self.fault == Fault::ActsDuringPlan {
            self.present.set(true);
        }
        if self.fault == Fault::ForgetsProgress {
            return Ok(Presence::Absent);
        }
        Ok(
            if self.holds_other_app && self.fault != Fault::OverwritesForeign {
                Presence::NotOurs
            } else if self.present.get() {
                Presence::Ours
            } else {
                Presence::Absent
            },
        )
    }

    fn observe(&self, _app_id: &str) -> Result<Observed, Error> {
        if self.unreachable {
            return Err(Error::Target("host unreachable".to_string()));
        }
        let seen = self.observed_count.get() + 1;
        self.observed_count.set(seen);
        if self.fault == Fault::ForgetsProgress
            || (self.fault == Fault::ForgetsAfterReadBack && seen > 2)
        {
            return Ok(Observed {
                healthy: self.present.get() && self.healthy,
                ..Observed::default()
            });
        }
        Ok(Observed {
            settings: self.settings.clone(),
            secret_names: self.secret_values.keys().cloned().collect::<BTreeSet<_>>(),
            domains: self.domains.clone(),
            code_version: self.code_version.clone(),
            healthy: self.present.get() && self.healthy,
        })
    }

    fn apply_step(
        &mut self,
        _app_id: &str,
        step: &Step,
        secret: Option<&SecretValue>,
    ) -> Result<(), Error> {
        let call = self.calls;
        self.calls += 1;
        if self.fail_call == Some(call) {
            self.fail_call = None;
            return Err(Error::Target("injected failure".to_string()));
        }
        if self.unreachable {
            return Err(Error::Target("host unreachable".to_string()));
        }
        if self.holds_other_app && self.fault != Fault::OverwritesForeign {
            return Err(Error::Target("holds another app".to_string()));
        }
        if self.fault == Fault::SilentNoop {
            return Ok(());
        }
        match step {
            Step::Create => {
                self.present.set(true);
                self.healthy = true;
                self.log.push("created".to_string());
            }
            Step::SetSetting { name, value } => {
                self.settings.insert(name.clone(), value.clone());
                self.log.push(format!("set {name}"));
            }
            Step::BindDomain { name } => {
                if self.fault != Fault::DomainNotBound {
                    self.domains.insert(name.clone());
                }
                self.log.push(format!("bound {name}"));
            }
            Step::DeployCode { version } => {
                if self.fault != Fault::CodeNotRecorded {
                    self.code_version = Some(version.clone());
                }
                self.log.push("deployed code".to_string());
            }
            Step::DeleteSecret { name } => {
                self.secret_values.remove(name);
                self.log.push("delete secret".to_string());
            }
            Step::SetSecret { name } => {
                let value = secret
                    .ok_or_else(|| Error::Target(format!("no value for {name}")))?
                    .expose()
                    .to_string();
                if self.fault == Fault::LeaksSecret {
                    self.log.push(format!("set secret {name}={value}"));
                } else {
                    self.log.push("set secret".to_string());
                }
                self.secret_values
                    .insert(name.clone(), SecretValue::new(value));
            }
        }
        self.steps_done += 1;
        if self.down_after == Some(self.steps_done) {
            self.unreachable = true;
        }
        Ok(())
    }

    fn tls_status(&self, _app_id: &str) -> Result<TlsStatus, Error> {
        if self.fault == Fault::TlsEmptyInsteadOfError && self.unreachable {
            return Ok(TlsStatus {
                names: Vec::new(),
                not_after: None,
                issuer: None,
                last_renewal: Renewal::Unknown,
            });
        }
        if self.unreachable {
            return Err(Error::Target("host unreachable".to_string()));
        }
        Ok(TlsStatus {
            names: vec!["app.example.invalid".to_string()],
            not_after: Some("2099-01-01T00:00:00Z".to_string()),
            issuer: Some("Fake CA".to_string()),
            last_renewal: Renewal::Succeeded,
        })
    }

    fn restore(&mut self, _app_id: &str, snapshot: &Snapshot) -> Result<(), Error> {
        if self.unreachable {
            return Err(Error::Target("host unreachable".to_string()));
        }
        if self.fault == Fault::RestoreDoesNothing {
            return Ok(());
        }
        if snapshot.existed {
            self.settings = snapshot.observed.settings.clone();
            // A secret's old value cannot be read back, so only the name set is restored.
            let keep = &snapshot.observed.secret_names;
            self.secret_values.retain(|name, _| keep.contains(name));
        } else {
            self.present.set(false);
            self.healthy = false;
            self.settings.clear();
            self.secret_values.clear();
        }
        self.log.push("restored".to_string());
        Ok(())
    }

    fn diagnostics(&self) -> String {
        self.log.join("\n")
    }
}

#[cfg(test)]
mod survivor_tests {
    use super::*;

    #[test]
    fn it_names_itself_fake() {
        assert_eq!(FakeTarget::new().name(), "fake");
    }

    #[test]
    fn a_target_that_forgets_progress_still_reads_back_healthy_once_created() {
        // The read-back it gives while "forgetting" keeps `healthy`: an app that was created answers true, and nothing else is remembered.
        let mut t = FakeTarget::new().with_fault(Fault::ForgetsProgress);
        assert!(!t.observe("a").unwrap().healthy);
        t.apply_step("a", &Step::Create, None).unwrap();
        let seen = t.observe("a").unwrap();
        assert!(seen.healthy);
        assert!(seen.settings.is_empty());
    }

    #[test]
    fn an_app_seen_but_not_deployed_is_not_healthy() {
        let t = FakeTarget::new().with_fault(Fault::ActsDuringPlan);
        assert_eq!(t.locate("a").unwrap(), Presence::Ours);
        assert!(!t.observe("a").unwrap().healthy);
    }

    #[test]
    fn a_host_holding_another_app_refuses_to_write() {
        let mut t = FakeTarget::new().holding_other_app();
        assert!(t.apply_step("a", &Step::Create, None).is_err());
    }
}
