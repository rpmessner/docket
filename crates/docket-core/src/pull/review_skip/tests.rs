use super::{Skip, judge};

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OTHER: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn line(json: &str) -> String {
    format!("- Stage log: {json}\n")
}

fn stage(from: &str, to: &str) -> String {
    line(&format!(
        r#"{{"kind":"stage","from":"{from}","to":"{to}","graph":"allowed"}}"#
    ))
}

fn skipped(value: &str) -> String {
    line(&format!(
        r#"{{"kind":"event","event":"skipped","skipped":"review","setting":"review","value":"{value}"}}"#
    ))
}

fn review(result: &str, head: &str) -> String {
    line(&format!(
        r#"{{"kind":"check","check":"review","head":"{head}","result":"{result}"}}"#
    ))
}

#[test]
fn a_risky_skip_with_no_review_is_open() {
    let log = stage("start", "build") + &skipped("risky") + &stage("build", "publish");
    assert_eq!(judge(&log, HEAD), Skip::Open);
}

#[test]
fn no_skip_or_another_skip_value_is_settled() {
    assert_eq!(judge(&stage("start", "build"), HEAD), Skip::Settled);
    for value in ["never", "always"] {
        let log = stage("start", "build") + &skipped(value);
        assert_eq!(judge(&log, HEAD), Skip::Settled, "{value}");
    }
    assert_eq!(judge("", HEAD), Skip::Settled);
}

#[test]
fn a_review_pass_at_the_head_settles_it_but_not_at_another_head_or_failing() {
    let base = stage("start", "build") + &skipped("risky");
    assert_eq!(
        judge(&(base.clone() + &review("pass", HEAD)), HEAD),
        Skip::Settled
    );
    assert_eq!(
        judge(&(base.clone() + &review("pass", OTHER)), HEAD),
        Skip::Open
    );
    assert_eq!(judge(&(base + &review("findings", HEAD)), HEAD), Skip::Open);
}

#[test]
fn a_started_review_names_the_head_it_covers() {
    let started = line(&format!(
        r#"{{"kind":"stage","from":"build","to":"review","graph":"allowed","reason":"coordinator started review","evidence":"branch HEAD {HEAD}"}}"#
    ));
    let log = stage("start", "build") + &skipped("risky") + &started;
    assert_eq!(judge(&log, HEAD), Skip::Settled);
    assert_eq!(judge(&log, OTHER), Skip::Open);
    // Sent back to build afterwards: the started review no longer counts.
    let log = log + &stage("review", "build");
    assert_eq!(judge(&log, HEAD), Skip::Open);
}

#[test]
fn an_unreadable_line_is_unreadable() {
    assert_eq!(judge("- Stage log: {not json\n", HEAD), Skip::Unreadable);
    let log =
        stage("start", "build") + &skipped("risky") + &line(r#"{"kind":"stage","to":"build"}"#);
    assert_eq!(judge(&log, HEAD), Skip::Unreadable);
}
