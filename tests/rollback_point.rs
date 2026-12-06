// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rollback point kept as text and used by a later host (F7).

use webhostant::fake::FakeTarget;
use webhostant::{
    AppManifest, Config, Error, Host, MapSecrets, Presence, Rollback, RollbackPoint, Target,
};

const ID: &str = "kept-app";

fn app() -> AppManifest {
    AppManifest::new(ID).setting("BASE_URL").secret("API_TOKEN")
}

fn deploy(host: &mut Host<FakeTarget>, url: &str) -> String {
    let plan = host
        .plan(
            &app(),
            &Config::from([("BASE_URL".to_string(), url.to_string())]),
        )
        .unwrap();
    let secrets = MapSecrets::new().with("API_TOKEN", "s3cr3t-value");
    let applied = host.apply(&plan, &secrets).unwrap();
    applied.rollback_point.unwrap().to_json()
}

/// The first deploy's point, the second's, and a new host over the same target.
fn two_deploys() -> (String, String, Host<FakeTarget>) {
    let mut host = Host::new(FakeTarget::new());
    let first = deploy(&mut host, "https://one.example");
    let second = deploy(&mut host, "https://two.example");
    (first, second, Host::new(host.into_target()))
}

fn url(host: &Host<FakeTarget>) -> Option<String> {
    host.target()
        .observe(ID)
        .unwrap()
        .settings
        .get("BASE_URL")
        .cloned()
}

fn refused(outcome: Rollback, word: &str) {
    match outcome {
        Rollback::Unknown { reason, .. } => assert!(reason.contains(word), "{reason}"),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn a_kept_point_rolls_back_from_a_new_host() {
    let (_, second, mut host) = two_deploys();
    assert!(!second.contains("s3cr3t-value"), "{second}");
    let point = RollbackPoint::from_json(&second).unwrap();
    assert_eq!(point.to_json(), second);
    assert_eq!(host.rollback(&point), Rollback::Restored);
    assert_eq!(url(&host).as_deref(), Some("https://one.example"));
}

#[test]
fn a_kept_point_that_would_delete_the_app_needs_consent() {
    let (first, _, mut host) = two_deploys();
    let mut point = RollbackPoint::from_json(&first).unwrap();
    refused(host.rollback(&point), "delete");
    assert_eq!(url(&host).as_deref(), Some("https://two.example"));
    point.allow_delete();
    assert_eq!(host.rollback(&point), Rollback::Restored);
    assert_eq!(host.target().locate(ID).unwrap(), Presence::Absent);
}

#[test]
fn a_point_from_another_target_changes_nothing() {
    let (_, second, mut host) = two_deploys();
    let name = format!("\"target\":\"{}\"", host.target().name());
    assert_eq!(second.matches(&name).count(), 1, "{second}");
    let other = second.replace(&name, "\"target\":\"elsewhere\"");
    refused(
        host.rollback(&RollbackPoint::from_json(&other).unwrap()),
        "elsewhere",
    );
    assert_eq!(url(&host).as_deref(), Some("https://two.example"));
}

#[test]
fn text_that_is_not_a_point_is_refused() {
    let (_, good, _) = two_deploys();
    let damaged = [
        ("\"format\":1", "\"format\":2"),
        ("\"app_id\":\"kept-app\"", "\"app_id\":\"--force\""),
        ("\"existed\":true", "\"existed\":null"),
        ("\"secret_names\":[\"API_TOKEN\"]", "\"secret_names\":[7]"),
    ];
    let mut texts = vec!["not json".to_string(), "{}".to_string()];
    for (old, new) in damaged {
        assert_eq!(good.matches(old).count(), 1, "{old} in {good}");
        texts.push(good.replace(old, new));
    }
    for text in texts {
        let got = RollbackPoint::from_json(&text);
        assert!(
            matches!(got, Err(Error::InvalidRollbackPoint { .. })),
            "{text}: {got:?}"
        );
    }
}
