use super::{
    Duration, Path,
    forge::{fetch, parse},
};
use std::{fs, os::unix::fs::PermissionsExt};

// gh 2.106 pr list, sanitized and reduced to the fields we consume.
pub(crate) const HEAD: &str = "abcdef1234567890abcdef1234567890abcdef12";
pub(crate) mod buttons;

pub(crate) fn seed_reviews(feed: &mut super::Feed, root: &Path, ids: &[&str]) {
    let mut cache = super::Cache::new(super::Instant::now());
    cache.rows = Some(
        ids.iter()
            .flat_map(|id| parse(SAMPLE.replace("test-1.1", id).as_bytes()).unwrap())
            .collect(),
    );
    feed.listings.insert(root.to_owned(), cache);
}

pub(crate) const SAMPLE: &str = r#"[{"number":7,"body":"","files":[],"title":"Rebuild index","headRefName":"feat/test-1.1-index","headRefOid":"abcdef1234567890abcdef1234567890abcdef12","baseRefName":"main","url":"https://github.com/demo/alpha/pull/7","createdAt":"2026-12-13T11:24:38Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[{"__typename":"CheckRun","name":"Tests","detailsUrl":"https://example.org/tests","conclusion":"SUCCESS","status":"COMPLETED"}]}]"#;

#[test]
fn checkout_heading_survives_every_read_state() {
    use super::refresh::{Cache, Trigger};
    let now = super::Instant::now();
    let mut cache = Cache::new(now);
    cache.remote = docket_core::forge::Remote::parse("git@github.com:demo/alpha.git");
    let check = |cache: &Cache| {
        assert_eq!(
            cache.heading(),
            (
                "demo/alpha on GitHub ↗".into(),
                Some("https://github.com/demo/alpha/pulls".into())
            )
        );
    };
    for result in [
        Err("offline"),
        Ok(vec![]),
        parse(SAMPLE.as_bytes()),
        Err("offline"),
    ] {
        assert!(cache.request(Trigger::Manual, now));
        check(&cache);
        assert!(!cache.finish(result, now));
        check(&cache);
    }
}

#[test]
fn changing_remote_drops_rows_but_keeps_one_reader() {
    use super::refresh::{Cache, Trigger};
    let now = super::Instant::now();
    let mut cache = Cache::new(now);
    let alpha = super::Remote::parse("git@github.com:demo/alpha.git");
    cache.retarget(&alpha, true);
    assert!(cache.request(Trigger::Startup, now));
    assert!(!cache.finish(parse(SAMPLE.as_bytes()), now));
    assert!(cache.request(Trigger::Manual, now));
    assert!(!cache.request(Trigger::Approved, now));
    cache.approvals.insert(
        "https://github.com/demo/alpha/pull/7".into(),
        super::approval::Saved::Receipt(HEAD.into()),
    );
    cache.retarget(&alpha, false);
    assert!(cache.approvals.is_empty());
    assert!(cache.rows.is_none());
    cache.retarget(&super::Remote::parse("git@github.com:demo/beta.git"), false);
    assert!(cache.rows.is_none());
    assert!(!cache.request(Trigger::Startup, now));
    assert!(cache.discard(now));
    cache.retarget(&super::Remote::Missing, false);
    assert!(!cache.discard(now));
    assert!(!cache.busy());
}

#[test]
fn tracked_remote_then_origin_or_missing() {
    use std::process::Command;
    let dir = tempfile::tempdir().expect("checkout");
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .current_dir(dir.path())
                .args(args)
                .status()
                .expect("git")
                .success()
        );
    };
    git(&["init", "-q", "-b", "feature"]);
    let heading = || super::forge::heading(&super::forge::checkout(dir.path()));
    assert_eq!(heading(), ("No remote".into(), None));
    git(&["remote", "add", "origin", "git@elsewhere.test:demo/app.git"]);
    assert_eq!(
        heading(),
        (
            "elsewhere.test is not supported yet (GitHub only)".into(),
            None
        )
    );
    git(&[
        "remote",
        "add",
        "upstream",
        "ssh://git@github.com/demo/app.git",
    ]);
    git(&["config", "branch.feature.remote", "upstream"]);
    git(&["config", "branch.feature.merge", "refs/heads/main"]);
    assert_eq!(
        heading().1.as_deref(),
        Some("https://github.com/demo/app/pulls")
    );
}

#[test]
fn refresh_only_starts_from_idle_or_after_a_queued_approval() {
    use super::refresh::{Cache, Effect, Event, State, TABLE, Trigger, step};
    for row in TABLE {
        for &from in row.from {
            let starts =
                step(from, row.event).is_ok_and(|next| next.effects.contains(&Effect::Fetch));
            assert_eq!(
                starts,
                match row.event {
                    Event::Finished => from == State::FollowUp,
                    Event::Superseded => false,
                    Event::Request | Event::Published => from == State::Idle,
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
fn advisory_rollup() {
    use super::decision::{Event, State, action};
    use std::io::Write as _;
    let dir = tempfile::tempdir().unwrap();
    for (name, result, other, expected) in [
        ("mac", "FAILURE", "SUCCESS", State::Mergeable),
        ("mac", "FAILURE", "FAILURE", State::Failing),
        ("mac", "", "SUCCESS", State::Mergeable),
        ("mac", "FAILURE", "PENDING", State::Pending),
        ("Mac", "FAILURE", "SUCCESS", State::Failing),
    ] {
        writeln!(
            fs::File::create(dir.path().join("docket.toml")).unwrap(),
            "prefix = 'test'\nadvisory_checks = ['mac']"
        )
        .unwrap();
        let json = SAMPLE
            .replace("Tests", name)
            .replace("SUCCESS", result)
            .replace(
                "}]}]",
                &format!(r#"}},{{"context":"Linux","state":"{other}"}}]}}]"#),
            );
        stub(dir.path(), &format!("echo '{json}'"));
        let rows = fetch(
            super::Remote::parse("git@github.com:demo/alpha.git")
                .repo()
                .unwrap(),
            dir.path(),
            Some(dir.path().as_os_str()),
            NO_DEADLINE,
        )
        .unwrap();
        let pull = rows.first().unwrap();
        let state = pull.decision(false);
        assert_eq!(state, expected);
        assert_eq!(
            action(state, None),
            Some(if expected == State::Failing {
                Event::SendBack
            } else {
                Event::Approve
            })
        );
        assert_eq!(
            pull.request_fix().checks.len(),
            usize::from(expected == State::Failing)
        );
    }
}

#[test]
fn rollup_uses_the_conclusion_even_when_status_lags() {
    use super::decision::State;
    let completed = r#"{"status":"COMPLETED","conclusion":"SUCCESS"}"#;
    // SAMPLE already includes one successful check.
    let others = [completed; 9].join(",");
    for (check, expected) in [
        (
            r#"{"status":"IN_PROGRESS","conclusion":"SUCCESS","completedAt":"2026-12-16T12:00:00Z"}"#,
            State::Mergeable,
        ),
        (
            r#"{"status":"IN_PROGRESS","conclusion":"FAILURE"}"#,
            State::Failing,
        ),
        (
            r#"{"status":"IN_PROGRESS","conclusion":"NEUTRAL"}"#,
            State::Mergeable,
        ),
        (
            r#"{"status":"IN_PROGRESS","conclusion":"SKIPPED"}"#,
            State::Mergeable,
        ),
        (
            r#"{"status":"IN_PROGRESS","conclusion":null}"#,
            State::Pending,
        ),
        (
            r#"{"status":"IN_PROGRESS","conclusion":""}"#,
            State::Pending,
        ),
        (r#"{"status":"QUEUED","conclusion":null}"#, State::Pending),
        (r#"{"status":"QUEUED","conclusion":""}"#, State::Pending),
        (r#"{"state":"SUCCESS"}"#, State::Mergeable),
        (r#"{"state":"FAILURE"}"#, State::Failing),
    ] {
        let start = r#""statusCheckRollup":["#;
        let json = SAMPLE.replace(start, &format!("{start}{check},{others},"));
        let rows = parse(json.as_bytes()).unwrap();
        assert_eq!(rows.first().unwrap().status().0, expected, "{check}");
    }
}

#[test]
fn rollup_and_identity() {
    use super::decision::State;
    for (merge, check, expected) in [
        ("MERGEABLE", "SUCCESS", (State::Mergeable, None)),
        (
            "CONFLICTING",
            "FAILURE",
            (State::Conflicts, Some("Resolve conflicts")),
        ),
        (
            "MERGEABLE",
            "FAILURE",
            (State::Failing, Some("Checks failed")),
        ),
        (
            "MERGEABLE",
            "",
            (State::Pending, Some("Waiting for checks")),
        ),
        (
            "UNKNOWN",
            "SUCCESS",
            (State::Pending, Some("GitHub is checking")),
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
        (State::Draft, Some("Not ready for review"))
    );
    assert!(parse(b"not json").is_err());
    assert!(parse(SAMPLE.replace("pull/7", "pull/8").as_bytes()).is_err());
}

pub(super) fn fixture_url(project: &str, number: u64) -> String {
    format!("https://github.com/demo/{project}/pull/{number}")
}

pub(crate) fn stub(dir: &Path, body: &str) {
    use std::io::Write;
    let file = dir.join("gh");
    writeln!(fs::File::create(&file).expect("file"), "#!/bin/sh\n{body}").expect("stub");
    fs::set_permissions(file, fs::Permissions::from_mode(0o700)).expect("chmod");
}

// These fixtures test gh responses, not how quickly the scheduler runs the stub.
const NO_DEADLINE: Duration = Duration::MAX;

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
        ("fix/test-1.1-index", "test-1", "test-2", Some("test-1.1")),
        ("fix/test-3", "test-1, test-1", "test-2", Some("test-1")),
        (
            "feature/index",
            "foreign-1",
            "test-2, test-1.1, test-2.",
            None,
        ),
        ("feature/index", "test-1.12", "test-3", None),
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
            super::Remote::parse("git@github.com:demo/alpha.git")
                .repo()
                .expect("repo"),
            dir.path(),
            Some(dir.path().as_os_str()),
            NO_DEADLINE,
        )
        .expect("read");
        assert_eq!(rows.first().expect("pull").ticket_hint(&repo), expected);
    }
    let closed = parse(
        SAMPLE
            .replace("feat/test-1.1-index", "fix/test-3-index")
            .as_bytes(),
    )
    .expect("closed");
    assert_eq!(closed.first().expect("pull").ticket_hint(&repo), None);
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
    assert_eq!(
        rows.first().expect("pull").ticket_hint(&repo),
        Some("test-1.15")
    );
    let rows = parse(sample.replace("test-1.15", "test-xyz").as_bytes()).expect("top level");
    assert_eq!(
        rows.first().expect("pull").ticket_hint(&repo),
        Some("test-xyz")
    );
}

#[cfg(target_os = "macos")]
#[test]
fn pull_list_command_includes_both_homebrew_locations() {
    let remote = super::Remote::parse("git@github.com:demo/alpha.git");
    let cmd = docket_core::forge::open_pulls(remote.repo().expect("repo"));
    let (_, path) = cmd
        .get_envs()
        .find(|(key, _)| *key == "PATH")
        .expect("child PATH");
    let dirs: Vec<_> = std::env::split_paths(path.expect("search path")).collect();
    for dir in ["/opt/homebrew/bin", "/usr/local/bin"] {
        assert_eq!(
            dirs.iter()
                .filter(|p| p.as_path() == Path::new(dir))
                .count(),
            1
        );
    }
}

#[test]
fn gh_failures_are_bounded_and_redacted() {
    let dir = tempfile::tempdir().expect("dir");
    let root = dir.path();
    let remote = super::Remote::parse("git@github.com:demo/alpha.git");
    let run = |timeout| {
        fetch(
            remote.repo().expect("repo"),
            root,
            Some(root.as_os_str()),
            timeout,
        )
        .err()
    };
    assert_eq!(run(NO_DEADLINE), Some("gh not installed"));
    for (body, message) in [
        (
            "echo 'no git remotes found' >&2; exit 1",
            "No GitHub remote",
        ),
        ("echo private >&2; exit 1", "GitHub unavailable or offline"),
        ("echo private", "Invalid gh response"),
    ] {
        stub(root, body);
        assert_eq!(run(NO_DEADLINE), Some(message));
    }

    stub(root, "exit 4");
    assert_eq!(run(NO_DEADLINE), Some("Sign in with gh auth login"));
    stub(root, "exec /bin/dd if=/dev/zero bs=1048576 count=17");
    assert_eq!(run(NO_DEADLINE), Some("gh response too large"));
    // Keep the pipes open past a nonzero budget, without a descendant holding them.
    stub(root, "exec /bin/sleep 10");
    assert_eq!(run(Duration::from_millis(100)), Some("GitHub timed out"));
}
