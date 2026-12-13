use super::{
    Duration, Path,
    gh::{fetch, parse},
};
use std::{fs, os::unix::fs::PermissionsExt};

// gh 2.106 pr list, sanitized and reduced to the fields we consume.
pub(crate) const SAMPLE: &str = r#"[{"number":7,"body":"","files":[],"title":"Rebuild index","headRefName":"feat/test-1.1-index","url":"https://github.com/demo/alpha/pull/7","createdAt":"2026-12-13T11:24:38Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[{"__typename":"CheckRun","conclusion":"SUCCESS","status":"COMPLETED"}]}]"#;

#[test]
fn refresh_only_starts_from_idle_or_after_a_queued_approval() {
    use super::refresh::{Cache, Effect, Event, State, TABLE, Trigger, step};
    for row in TABLE {
        for &from in row.from {
            let starts =
                step(from, row.event).is_ok_and(|next| next.effects.contains(&Effect::Fetch));
            assert_eq!(
                starts,
                if row.event == Event::Finished {
                    from == State::FollowUp
                } else {
                    from == State::Idle
                }
            );
        }
    }
    let now = super::Instant::now();
    let mut cache = Cache::new(now);
    assert!(cache.request(Trigger::Startup, now));
    assert!(cache.busy());
    for trigger in [
        Trigger::Enter,
        Trigger::Switch,
        Trigger::Manual,
        Trigger::Approved,
        Trigger::Approved,
    ] {
        assert!(!cache.request(trigger, now));
    }
    assert!(cache.finish(Ok(Vec::new()), now));
    assert!(!cache.finish(Ok(Vec::new()), now));
    assert!(!cache.busy());
}

#[test]
fn refresh_backs_off_per_checkout_caps_and_resets_on_success() {
    use super::refresh::{Cache, Trigger};
    let mut now = super::Instant::now();
    let mut cache = Cache::new(now);
    assert!(cache.request(Trigger::Startup, now));
    assert!(!cache.finish(parse(SAMPLE.as_bytes()), now));
    assert_eq!(cache.age(now).as_deref(), Some("read 0s ago"));
    assert!(!cache.request(Trigger::Activate, now));
    now = now.checked_add(Duration::from_secs(60)).expect("minute");
    assert_eq!(cache.age(now).as_deref(), Some("read 1 min ago"));
    assert!(cache.request(Trigger::Tick, now));
    for seconds in [120, 240, 480, 480] {
        assert!(!cache.finish(Err("offline"), now));
        assert_eq!(cache.error, Some("offline"));
        assert_eq!(cache.rows.as_ref().expect("last good").len(), 1);
        now = now
            .checked_add(Duration::from_secs(seconds))
            .expect("deadline");
        let early = now.checked_sub(Duration::from_secs(1)).expect("early");
        for trigger in [
            Trigger::Enter,
            Trigger::Switch,
            Trigger::Activate,
            Trigger::Tick,
        ] {
            assert!(!cache.request(trigger, early));
        }
        assert!(cache.request(Trigger::Tick, now));
    }
    assert!(!cache.finish(Ok(Vec::new()), now));
    assert_eq!(cache.error, None);
    assert!(cache.request(
        Trigger::Tick,
        now.checked_add(Duration::from_secs(60)).expect("minute")
    ));
}

#[test]
fn rollup_and_identity() {
    for (merge, check, expected) in [
        ("MERGEABLE", "SUCCESS", ("Mergeable", None)),
        (
            "CONFLICTING",
            "FAILURE",
            ("Conflicts", Some("Resolve conflicts")),
        ),
        ("MERGEABLE", "FAILURE", ("Failing", Some("Checks failed"))),
        ("MERGEABLE", "", ("Pending", Some("Waiting for checks"))),
        (
            "UNKNOWN",
            "SUCCESS",
            ("Pending", Some("GitHub is checking")),
        ),
    ] {
        let rows = parse(
            SAMPLE
                .replace("MERGEABLE", merge)
                .replace("SUCCESS", check)
                .as_bytes(),
        )
        .expect("gh");
        assert_eq!(rows.first().expect("row").status(), expected);
    }
    let draft = parse(SAMPLE.replace("false", "true").as_bytes()).expect("draft");
    assert_eq!(
        draft.first().expect("row").status(),
        ("Draft", Some("Not ready for review"))
    );
    assert!(parse(b"not json").is_err());
    assert!(parse(SAMPLE.replace("pull/7", "pull/8").as_bytes()).is_err());
}

pub(crate) fn stub(dir: &Path, body: &str) {
    use std::io::Write;
    let file = dir.join("gh");
    writeln!(fs::File::create(&file).expect("file"), "#!/bin/sh\n{body}").expect("stub");
    fs::set_permissions(file, fs::Permissions::from_mode(0o700)).expect("chmod");
}
#[test]
fn first_source_with_open_local_tickets_wins() {
    use std::io::Write;
    let dir = tempfile::tempdir().expect("repo");
    let tickets = dir.path().join("tickets");
    fs::create_dir(&tickets).expect("tickets");
    let template = include_str!("../../../docket-core/tests/fixtures/canonical.ticket");
    for id in ["test-1", "test-1.1", "test-2", "test-3"] {
        let mut text = template.replace("test-1", id);
        if id == "test-3" {
            text = text
                .replace("status: open", "status: closed")
                .replace("closed: null", "closed: 2026-12-13");
        }
        fs::File::create_new(tickets.join(format!("{id}.md")))
            .expect("ticket")
            .write_all(text.as_bytes())
            .expect("write");
    }
    let repo = super::Repository::load(dir.path()).expect("repo");
    let sample = SAMPLE.replace(r#""files":[]"#, r#""files":[{"path":"tickets/test-2.md","changeType":"DELETED"},{"path":"other/test-2.md","changeType":"ADDED"},{"path":"tickets/test-1.1.md","changeType":"MODIFIED"},{"path":"tickets/test-1.md","changeType":"ADDED"}]"#);
    for (branch, title, body, expected) in [
        ("fix/test-1.1-index", "test-1", "test-2", vec!["test-1.1"]),
        ("fix/test-3", "test-1, test-1", "test-2", vec!["test-1"]),
        (
            "feature/index",
            "foreign-1",
            "test-2, test-1.1, test-2.",
            vec!["test-2", "test-1.1"],
        ),
        (
            "feature/index",
            "test-1.12",
            "test-3",
            vec!["test-1.1", "test-1"],
        ),
    ] {
        let json = sample
            .replace("feat/test-1.1-index", branch)
            .replace("Rebuild index", title)
            .replace(r#""body":"""#, &format!(r#""body":"{body}""#));
        stub(
            dir.path(),
            &format!("case \"$*\" in *body*files*) echo '{json}';; *) exit 1;; esac"),
        );
        let rows = fetch(
            dir.path(),
            Some(dir.path().as_os_str()),
            Duration::from_secs(2),
        )
        .expect("read");
        let result = rows.first().expect("pull").candidates(&repo);
        assert_eq!(
            result.open.iter().map(|t| t.id).collect::<Vec<_>>(),
            expected
        );
    }
    let closed = parse(
        SAMPLE
            .replace("feat/test-1.1-index", "fix/test-3-index")
            .as_bytes(),
    )
    .expect("closed");
    let result = closed.first().expect("pull").candidates(&repo);
    assert_eq!(result.open.len(), 0);
    assert_eq!(result.closed.expect("explain closure").id, "test-3");
}

#[test]
fn only_added_local_paths_can_supply_an_unmerged_ticket() {
    use std::io::Write;
    let dir = tempfile::tempdir().expect("repo");
    let tickets = dir.path().join("tickets");
    fs::create_dir(&tickets).expect("tickets");
    fs::File::create_new(tickets.join("test-1.md"))
        .expect("ticket")
        .write_all(include_bytes!(
            "../../../docket-core/tests/fixtures/canonical.ticket"
        ))
        .expect("write");
    let repo = super::Repository::load(dir.path()).expect("repo");
    let sample = SAMPLE.replace("feat/test-1.1-index", "no-match").replace(r#""files":[]"#, r#""files":[{"path":"tickets/test-1.15.md","changeType":"ADDED"},{"path":"tickets/test-1.17.md","changeType":"MODIFIED"},{"path":"tickets/other-2.md","changeType":"ADDED"}]"#);
    let rows = parse(sample.as_bytes()).expect("child");
    let result = rows.first().expect("pull").candidates(&repo);
    assert_eq!(result.open.len(), 1);
    assert_eq!(result.no_parent.len(), 0);
    assert_eq!(
        result.open.first().expect("candidate").label(),
        "test-1.15 (new in this pull request; recorded on test-1)"
    );
    let rows = parse(sample.replace("test-1.15", "test-xyz").as_bytes()).expect("top level");
    let result = rows.first().expect("pull").candidates(&repo);
    assert_eq!(result.no_parent, ["test-xyz"]);
    assert_eq!(result.open.len(), 0);
}

#[test]
fn gh_failures_are_bounded_and_redacted() {
    let dir = tempfile::tempdir().expect("dir");
    let root = dir.path();
    let run = || fetch(root, Some(root.as_os_str()), Duration::from_millis(300)).err();
    assert_eq!(run(), Some("gh not installed"));
    for (body, message) in [
        ("exit 4", "Sign in with gh auth login"),
        (
            "echo 'no git remotes found' >&2; exit 1",
            "No GitHub remote",
        ),
        ("echo private >&2; exit 1", "GitHub unavailable or offline"),
        ("exec /bin/sleep 5", "GitHub timed out"),
        ("echo private", "Invalid gh response"),
    ] {
        stub(root, body);
        assert_eq!(run(), Some(message));
    }
}
