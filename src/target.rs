// SPDX-License-Identifier: MIT OR Apache-2.0
//! The interface a host adapter implements.

use std::collections::{BTreeMap, BTreeSet};

use crate::{Error, SecretValue};

/// An operation a target may or may not support.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Op {
    /// Create the app on the target.
    Create,
    /// Set a plain setting.
    SetSetting,
    /// Set a secret.
    SetSecret,
    /// Delete a secret the app must not have.
    DeleteSecret,
    /// Put the app back to a [`Snapshot`] taken earlier.
    Restore,
    /// Read the app's domain and certificate status.
    ReadTls,
    /// Bind a host name to the app.
    BindDomain,
    /// Upload the app's code again and record which version it is.
    DeployCode,
}

/// What a target declares for an operation. Only `Yes` satisfies a plan; `Unverified` is the default for anything not proven.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    /// Proven.
    Yes,
    /// Known not to work.
    No,
    /// Not proven either way.
    Unverified,
}

/// One change a plan would make. Secrets are named, never valued.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Create the app.
    Create,
    /// Set a plain setting to a value.
    SetSetting {
        /// Setting name.
        name: String,
        /// Its new value.
        value: String,
    },
    /// Set a secret; the value is supplied at apply time.
    SetSecret {
        /// Secret name.
        name: String,
    },
    /// Delete a secret by name. A host that keeps secrets across a deploy (Cloudflare does) never drops one by itself.
    DeleteSecret {
        /// Secret name.
        name: String,
    },
    /// Bind a host name to the app. Nothing else: no DNS records, no certificate material.
    BindDomain {
        /// The host name.
        name: String,
    },
    /// Upload the code the target is configured with and record `version` as what is deployed.
    DeployCode {
        /// The consumer's name for this code ([`crate::AppManifest::code_version`]).
        version: String,
    },
}

impl Step {
    /// The operation this step needs.
    pub fn op(&self) -> Op {
        match self {
            Step::Create => Op::Create,
            Step::SetSetting { .. } => Op::SetSetting,
            Step::SetSecret { .. } => Op::SetSecret,
            Step::DeleteSecret { .. } => Op::DeleteSecret,
            Step::BindDomain { .. } => Op::BindDomain,
            Step::DeployCode { .. } => Op::DeployCode,
        }
    }
}

/// What a target holds under an app id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// Nothing under that id.
    Absent,
    /// This app.
    Ours,
    /// Something else is there.
    NotOurs,
}

/// What a target reports about the app, read from the target itself.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Observed {
    /// Current plain settings.
    pub settings: BTreeMap<String, String>,
    /// Names of secrets that exist (never values).
    pub secret_names: BTreeSet<String>,
    /// Host names bound to the app.
    pub domains: BTreeSet<String>,
    /// The code version the target records as deployed, or `None` if it records none.
    pub code_version: Option<String>,
    /// Whether the app answers its health path.
    pub healthy: bool,
}

/// What a target held before an apply, so it can be put back. Secret names only, never values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    /// Whether the app existed at all.
    pub existed: bool,
    /// Its settings and secret names then.
    pub observed: Observed,
    /// An adapter-private handle (Cloudflare: the previous version id), if the target has one.
    pub handle: Option<String>,
}

/// How the last certificate renewal went, as the target reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Renewal {
    /// It succeeded.
    Succeeded,
    /// It failed; the target's own words, with no secret in them.
    Failed(String),
    /// The target does not say.
    Unknown,
}

/// The app's domain and certificate status, read from the target itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsStatus {
    /// Host names bound to the app.
    pub names: Vec<String>,
    /// When the certificate stops being valid, as the target reports it (RFC 3339 text), if it says.
    pub not_after: Option<String>,
    /// Who issued the certificate, if the target says.
    pub issuer: Option<String>,
    /// How the last renewal went.
    pub last_renewal: Renewal,
}

/// A place an app can be put. `locate` and `observe` take `&self` so planning cannot change a target.
///
/// There is no `Send`, `Sync` or `'static` bound: a target that holds an `Rc` is a valid target.
///
/// ```
/// use std::rc::Rc;
/// use webhostant::{Error, Observed, Op, Presence, Step, Support, Target};
///
/// struct NotSend(Rc<()>);
/// impl Target for NotSend {
///     fn name(&self) -> &str { "not-send" }
///     fn supports(&self, _op: Op) -> Support { Support::No }
///     fn locate(&self, _id: &str) -> Result<Presence, Error> { Ok(Presence::Absent) }
///     fn observe(&self, _id: &str) -> Result<Observed, Error> { Ok(Observed::default()) }
///     fn apply_step(&mut self, _id: &str, _s: &Step, _v: Option<&webhostant::SecretValue>) -> Result<(), Error> { Ok(()) }
///     fn diagnostics(&self) -> String { String::new() }
/// }
/// let _ = NotSend(Rc::new(()));
/// ```
///
/// Nor is there a `'static` bound: a target may borrow from its caller (`Rc<()>` is `'static`, so this one is the proof).
///
/// ```
/// use std::rc::Rc;
/// use webhostant::{Error, Observed, Op, Presence, Step, Support, Target};
///
/// struct Borrowing<'a>(&'a Rc<()>);
/// impl Target for Borrowing<'_> {
///     fn name(&self) -> &str { "borrowing" }
///     fn supports(&self, _op: Op) -> Support { Support::No }
///     fn locate(&self, _id: &str) -> Result<Presence, Error> { Ok(Presence::Absent) }
///     fn observe(&self, _id: &str) -> Result<Observed, Error> { Ok(Observed::default()) }
///     fn apply_step(&mut self, _id: &str, _s: &Step, _v: Option<&webhostant::SecretValue>) -> Result<(), Error> { Ok(()) }
///     fn diagnostics(&self) -> String { String::new() }
/// }
/// let owner = Rc::new(());
/// let target = Borrowing(&owner);
/// assert_eq!(target.name(), "borrowing");
/// ```
pub trait Target {
    /// A short stable name, for messages.
    fn name(&self) -> &str;
    /// Whether this target supports an operation.
    fn supports(&self, op: Op) -> Support;
    /// What is under this app id.
    fn locate(&self, app_id: &str) -> Result<Presence, Error>;
    /// The app's state as the target reports it. Only meaningful when `locate` says `Ours`.
    fn observe(&self, app_id: &str) -> Result<Observed, Error>;
    /// Make one change. `secret` is `Some` only for `Step::SetSecret`.
    fn apply_step(
        &mut self,
        app_id: &str,
        step: &Step,
        secret: Option<&SecretValue>,
    ) -> Result<(), Error>;
    /// Called once by [`crate::Host::apply`] after every step has been applied and before the read-back, so a target that batches work (Render:
    /// one deploy for all the variable changes) can finish it. Not called when a step failed. The default does nothing. A failure is an apply
    /// failure like a failed step: the changes were made, the host may not be serving them, and a rollback point is returned.
    fn finish_apply(&mut self, _app_id: &str) -> Result<(), Error> {
        Ok(())
    }
    /// What is held now, so a later [`Target::restore`] can put it back. Read-only: it takes `&self`, so it cannot apply a step.
    /// The default reads `locate` and `observe`.
    ///
    /// Through a shared reference a step cannot be applied (this does not compile):
    ///
    /// ```compile_fail
    /// use webhostant::{Step, Target};
    /// fn snapshot_and_change<T: Target>(target: &T) {
    ///     let _ = target.snapshot("app");
    ///     let _ = target.apply_step("app", &Step::Create, None);
    /// }
    /// ```
    ///
    /// The control: the same body compiles once the reference is `&mut`.
    ///
    /// ```
    /// use webhostant::{Step, Target};
    /// fn snapshot_and_change<T: Target>(target: &mut T) {
    ///     let _ = target.snapshot("app");
    ///     let _ = target.apply_step("app", &Step::Create, None);
    /// }
    /// ```
    fn snapshot(&self, app_id: &str) -> Result<Snapshot, Error> {
        Ok(match self.locate(app_id)? {
            Presence::Ours => Snapshot {
                existed: true,
                observed: self.observe(app_id)?,
                handle: None,
            },
            Presence::Absent => Snapshot {
                existed: false,
                observed: Observed::default(),
                handle: None,
            },
            Presence::NotOurs => {
                return Err(Error::NotOurs {
                    app: app_id.to_string(),
                });
            }
        })
    }
    /// Put the app back to `snapshot`. Only called when `supports(Op::Restore)` is `Yes`. Code, settings and secret names only: a secret's old
    /// value cannot be read back, and data stores are never touched. The default refuses.
    fn restore(&mut self, _app_id: &str, _snapshot: &Snapshot) -> Result<(), Error> {
        Err(Error::Unsupported {
            target: self.name().to_string(),
            op: Op::Restore,
        })
    }
    /// The app's domain and certificate status. Only called when `supports(Op::ReadTls)` is `Yes` and `locate` says `Ours`. The default refuses.
    fn tls_status(&self, _app_id: &str) -> Result<TlsStatus, Error> {
        Err(Error::Unsupported {
            target: self.name().to_string(),
            op: Op::ReadTls,
        })
    }
    /// Everything the target has logged so far. The conformance suite searches this for leaked secrets.
    fn diagnostics(&self) -> String;
}

#[cfg(test)]
mod survivor_tests {
    use super::*;

    struct Minimal;
    impl Target for Minimal {
        fn name(&self) -> &str {
            "minimal"
        }
        fn supports(&self, _op: Op) -> Support {
            Support::No
        }
        fn locate(&self, _app_id: &str) -> Result<Presence, Error> {
            Ok(Presence::Absent)
        }
        fn observe(&self, _app_id: &str) -> Result<Observed, Error> {
            Ok(Observed::default())
        }
        fn apply_step(
            &mut self,
            _id: &str,
            _step: &Step,
            _secret: Option<&SecretValue>,
        ) -> Result<(), Error> {
            Ok(())
        }
        fn diagnostics(&self) -> String {
            String::new()
        }
    }

    #[test]
    fn the_default_restore_refuses() {
        let snapshot = Snapshot {
            existed: false,
            observed: Observed::default(),
            handle: None,
        };
        assert!(matches!(
            Minimal.restore("a", &snapshot),
            Err(Error::Unsupported {
                op: Op::Restore,
                ..
            })
        ));
    }

    #[test]
    fn observed_and_snapshot_derive_what_the_readme_says() {
        // README: `Observed` and `Snapshot` derive `Debug`, `Clone`, `PartialEq` and `Eq`. This stops compiling if one is dropped.
        fn has<T: std::fmt::Debug + Clone + PartialEq + Eq>() {}
        has::<Observed>();
        has::<Snapshot>();
    }

    #[test]
    fn the_default_finish_apply_does_nothing_and_succeeds() {
        // `Target::finish_apply`: "The default does nothing." A default that failed would fail every apply of a target that does not override it.
        assert_eq!(Minimal.finish_apply("a"), Ok(()));
    }

    #[test]
    fn the_default_tls_status_refuses() {
        assert!(matches!(
            Minimal.tls_status("a"),
            Err(Error::Unsupported {
                op: Op::ReadTls,
                ..
            })
        ));
    }

    #[test]
    fn the_default_snapshot_of_an_absent_app_is_empty_and_has_no_handle() {
        let snapshot = Minimal.snapshot("a").unwrap();
        assert!(!snapshot.existed);
        assert_eq!(snapshot.observed, Observed::default());
        assert!(snapshot.handle.is_none());
    }
}
