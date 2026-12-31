use super::{
    Duration, Path,
    forge::{fetch, parse},
};
use std::fs;

// gh 2.106 pr list, sanitized and reduced to the fields we consume.
pub(crate) const HEAD: &str = "abcdef1234567890abcdef1234567890abcdef12";
pub(crate) mod buttons;
mod cheap_list;
pub(crate) mod open_pulls;
pub(crate) mod project_type;

pub(crate) fn seed_reviews(feed: &mut super::Feed, root: &Path, ids: &[&str]) {
    let mut cache = super::Cache::new(super::Instant::now());
    cache.rows = Some(
        ids.iter()
            .flat_map(|id| parse(SAMPLE.replace("test-1.1", id).as_bytes()).unwrap())
            .collect(),
    );
    feed.listings.insert(root.to_owned(), cache);
}

pub(crate) fn ledger_listing() -> String {
    let rows = [
        (84, "Keep exports in date order", "2026-12-13"),
        (39, "Respect quiet hours on tablets", "2026-12-15"),
    ]
    .map(|(number, title, date)| {
        SAMPLE
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .replace("\"number\":7", &format!("\"number\":{number}"))
            .replace("/pull/7", &format!("/pull/{number}"))
            .replace("2026-12-13", date)
            .replace("Rebuild index", title)
    });
    format!("[{}]", rows.join(","))
}

pub(crate) fn seed_ledger_pulls(feed: &mut super::Feed, root: &Path) {
    let mut cache = super::Cache::new(super::Instant::now());
    cache.rows = Some(parse(ledger_listing().as_bytes()).unwrap());
    feed.listings.insert(root.to_owned(), cache);
}

pub(crate) fn seed_empty_ledger_pulls(feed: &mut super::Feed, root: &Path) {
    let mut cache = super::Cache::new(super::Instant::now());
    cache.rows = Some(vec![]);
    feed.listings.insert(root.to_owned(), cache);
}

pub(crate) fn seed_pull_outage(feed: &mut super::Feed, root: &Path) {
    let mut cache = super::Cache::new(super::Instant::now());
    cache.error = Some("Forge unavailable".into());
    feed.listings.insert(root.to_owned(), cache);
}

pub(crate) fn seed_harbour_pulls(
    feed: &mut super::Feed,
    root: &Path,
    now: super::Instant,
    one_waiting: bool,
) {
    let json = format!(
        r#"[
            {{
                "number": 14,
                "body": "",
                "files": [],
                "title": "Keep evening ferry departures on the board",
                "headRefName": "feat/harbour-1.2-ferry-board",
                "headRefOid": "{HEAD}",
                "baseRefName": "main",
                "url": "https://github.com/demo/harbour/pull/14",
                "createdAt": "2026-12-16T09:15:00Z",
                "isDraft": false,
                "mergeable": "MERGEABLE",
                "statusCheckRollup": [
                    {{"__typename": "CheckRun", "name": "Tests", "detailsUrl": "https://example.org/tests", "conclusion": "SUCCESS", "status": "COMPLETED"}}
                ]
            }},
            {{
                "number": 15,
                "body": "",
                "files": [],
                "title": "Show platform changes in station alerts",
                "headRefName": "feat/harbour-2.1-station-alerts",
                "headRefOid": "{HEAD}",
                "baseRefName": "main",
                "url": "https://github.com/demo/harbour/pull/15",
                "createdAt": "2026-12-17T08:40:00Z",
                "isDraft": false,
                "mergeable": "MERGEABLE",
                "statusCheckRollup": [
                    {{"__typename": "CheckRun", "name": "Tests", "detailsUrl": "https://example.org/tests", "conclusion": "SUCCESS", "status": "COMPLETED"}}
                ]
            }}
        ]"#
    );
    let rows = parse(json.as_bytes()).unwrap();
    let read_at = now.checked_sub(Duration::from_secs(12)).unwrap_or(now);
    let mut cache = super::Cache::new(read_at);
    cache.remote = docket_core::forge::Remote::parse("git@github.com:demo/harbour.git");
    assert!(cache.request(super::Trigger::Manual, read_at));
    assert!(!cache.finish(Ok(rows), read_at));
    cache.approvals.insert(
        "https://github.com/demo/harbour/pull/14".into(),
        super::approval::Saved::Receipt(HEAD.into()),
    );
    if !one_waiting {
        cache.approvals.insert(
            "https://github.com/demo/harbour/pull/15".into(),
            super::approval::Saved::Receipt(HEAD.into()),
        );
    }
    feed.requested = None;
    feed.listings.insert(root.to_owned(), cache);
}

pub(crate) fn seed_empty_pulls(feed: &mut super::Feed, root: &Path, now: super::Instant) {
    let read_at = now.checked_sub(Duration::from_secs(12)).unwrap_or(now);
    let mut cache = super::Cache::new(read_at);
    cache.remote = docket_core::forge::Remote::parse("git@github.com:demo/harbour.git");
    assert!(cache.request(super::Trigger::Manual, read_at));
    assert!(!cache.finish(Ok(Vec::new()), read_at));
    feed.requested = None;
    feed.listings.insert(root.to_owned(), cache);
}

pub(crate) fn seed_stale_pulls(
    feed: &mut super::Feed,
    root: &Path,
    now: super::Instant,
    reason: &'static str,
) {
    let mut cache = super::Cache::new(now);
    cache.remote = docket_core::forge::Remote::parse("git@github.com:demo/harbour.git");
    assert!(cache.request(super::Trigger::Manual, now));
    assert!(!cache.finish(Err(reason), now));
    feed.requested = None;
    feed.listings.insert(root.to_owned(), cache);
}

pub(crate) fn seed_repo_pull(
    feed: &mut super::Feed,
    root: &Path,
    project: &str,
    now: super::Instant,
    waiting: bool,
) {
    let json = SAMPLE.replace("alpha", project);
    let rows = parse(json.as_bytes()).unwrap();
    let read_at = now.checked_sub(Duration::from_secs(12)).unwrap_or(now);
    let mut cache = super::Cache::new(read_at);
    cache.remote = docket_core::forge::Remote::parse(&format!("git@github.com:demo/{project}.git"));
    assert!(cache.request(super::Trigger::Manual, read_at));
    assert!(!cache.finish(Ok(rows), read_at));
    if !waiting {
        cache.approvals.insert(
            fixture_url(project, 7),
            super::approval::Saved::Receipt(HEAD.into()),
        );
    }
    feed.requested = None;
    feed.listings.insert(root.to_owned(), cache);
}

pub(crate) fn seed_status_approval(feed: &mut super::Feed, root: &Path, at: jiff::Timestamp) {
    use docket_core::pull::receipt::{Allowed, MergeEvaluation, ProjectType, TypedPolicy};
    seed_repo_pull(feed, root, "alpha", super::Instant::now(), true);
    let rows = feed.listings.get_mut(root).unwrap().rows.as_mut().unwrap();
    let row = &mut rows[0];
    row.merge_info = Some(
        MergeEvaluation {
            pull: &row.url,
            head: &row.head_ref_oid,
            project_type: ProjectType::Production,
            typed: TypedPolicy::NotApplicable,
            verdict: Ok(Allowed::Owner(at)),
        }
        .into(),
    );
}

pub(crate) const SAMPLE: &str = r#"[{"number":7,"body":"","files":[],"title":"Rebuild index","headRefName":"feat/test-1.1-index","headRefOid":"abcdef1234567890abcdef1234567890abcdef12","baseRefName":"main","url":"https://github.com/demo/alpha/pull/7","createdAt":"2026-12-13T11:24:38Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[{"__typename":"CheckRun","name":"Tests","detailsUrl":"https://example.org/tests","conclusion":"SUCCESS","status":"COMPLETED"}]}]"#;

#[test]
fn verified_close_removes_the_row_even_if_an_older_read_finishes_late() {
    let mut shell = crate::Shell::empty(None);
    let root = Path::new("alpha");
    seed_reviews(&mut shell.pulls, root, &["test-1.1"]);
    let now = super::Instant::now();
    let cache = shell.pulls.listings.get_mut(root).unwrap();
    assert!(cache.request(super::Trigger::Startup, now));
    let request =
        serde_json::from_str(r#"{"pull_finished":"https://github.com/demo/alpha/pull/7"}"#)
            .unwrap();
    let _reply = shell.request(request);
    let cache = shell.pulls.listings.get_mut(root).unwrap();
    assert!(cache.rows.as_ref().unwrap().is_empty());
    assert!(!cache.finish(parse(SAMPLE.as_bytes()), now));
    assert!(cache.rows.as_ref().unwrap().is_empty());
    assert!(cache.request(super::Trigger::Manual, now));
    assert_eq!(crate::Shell::previous_pulls(cache).len(), 1);
    assert!(!cache.finish(parse(SAMPLE.as_bytes()), now));
    assert_eq!(
        cache.rows.as_ref().unwrap().len(),
        1,
        "a newer listing can reopen the pull"
    );
}

#[test]
fn recovered_checkout_keeps_the_successful_pull_poll() {
    use super::Trigger;
    let root = std::path::PathBuf::from("/checkout");
    let now = super::Instant::now();
    let mut feed = super::Feed::default();
    let mut cache = super::Cache::new(now);
    assert!(cache.request(Trigger::Startup, now));
    assert!(!cache.finish(Ok(vec![]), now));
    feed.listings.insert(root.clone(), cache);
    let mut model = crate::model::Model::default();
    model.repos.push(crate::model::Checkout {
        root: root.clone(),
        health: crate::model::Health::Unreadable {
            reason: "partial write".into(),
            since: "now".into(),
        },
    });
    feed.configure(&model);
    assert!(!feed.checked(&root));
    model.repos[0].health = crate::model::Health::Watched;
    feed.configure(&model);
    let cache = feed
        .listings
        .entry(root)
        .or_insert_with(|| super::Cache::new(now));
    assert!(!cache.request(Trigger::Startup, now));
    assert!(!cache.request(Trigger::Tick, now));
    assert!(cache.request(Trigger::Tick, now + Duration::from_secs(60)));
}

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
    cache.retarget(&alpha, true, None);
    assert!(cache.request(Trigger::Startup, now));
    assert!(!cache.finish(parse(SAMPLE.as_bytes()), now));
    assert!(cache.request(Trigger::Manual, now));
    assert!(!cache.request(Trigger::Approved, now));
    cache.approvals.insert(
        "https://github.com/demo/alpha/pull/7".into(),
        super::approval::Saved::Receipt(HEAD.into()),
    );
    cache.retarget(&alpha, false, None);
    assert!(cache.approvals.is_empty());
    assert!(cache.rows.is_none());
    cache.retarget(
        &super::Remote::parse("git@github.com:demo/beta.git"),
        false,
        None,
    );
    assert!(cache.rows.is_none());
    assert!(!cache.request(Trigger::Startup, now));
    assert!(cache.discard(now));
    cache.retarget(&super::Remote::Missing, false, None);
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
                    Event::Superseded | Event::Throttled => false,
                    Event::Request | Event::Manual | Event::Published =>
                        matches!(from, State::Idle | State::Limited),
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
        assert_eq!(cache.error.as_deref(), Some("offline"));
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
        let state = pull.decision(false, super::decision::Scope::Allowed);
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

#[test]
fn collision_origin_does_not_change_pull_readiness() {
    use super::decision::State;

    for (field, expected) in [
        ("", None),
        (r#""isCrossRepository":null,"#, None),
        (r#""isCrossRepository":false,"#, Some(false)),
        (r#""isCrossRepository":true,"#, Some(true)),
    ] {
        let sample = SAMPLE.replacen(
            r#""isDraft":false"#,
            &format!(r#"{field}"isDraft":false"#),
            1,
        );
        let rows = parse(sample.as_bytes()).expect("review row");
        let row = rows.first().expect("row");
        assert_eq!(row.status(), (State::Mergeable, None));
        assert_eq!(row.collision_pin().map(|pin| pin.cross_repo), expected);
    }
}

pub(crate) const ATLAS_REMOTE: &str = "https://github.com/example/atlas";

pub(super) fn fixture_url(project: &str, number: u64) -> String {
    format!("https://github.com/demo/{project}/pull/{number}")
}

pub(crate) fn stub(dir: &Path, body: &str) {
    crate::executable::install(&dir.join("gh"), &format!("#!/bin/sh\n{body}\n"), 0o700);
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
            &format!("case \"$*\" in *body*changedFiles*) echo '{json}';; *) exit 1;; esac"),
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
fn rate_limit_blocks_even_publication_until_reset() {
    use super::refresh::{Cache, Trigger};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let remote = super::Remote::parse("git@github.com:demo/alpha.git");
    let now = super::Instant::now();
    let mut cache = Cache::new(now);
    let reset = jiff::Timestamp::now()
        .checked_add(Duration::from_secs(600))
        .unwrap();
    stub(
        root,
        &format!(
            r#"echo "$1" >> calls
if [ "$1" = api ]; then echo '{{"resources":{{"graphql":{{"remaining":0,"reset":{}}}}}}}'; exit; fi
echo 'GraphQL: API rate limit already exceeded' >&2; exit 1"#,
            reset.as_second()
        ),
    );
    assert!(cache.request(Trigger::Startup, now));
    assert!(!cache.request(Trigger::Approved, now));
    let result = super::forge::list(
        remote.repo().unwrap(),
        root,
        Some(root.as_os_str()),
        NO_DEADLINE,
        Some((&cache.limit, cache.manual)),
    );
    let again = cache.finish(result, now);
    let time = reset
        .to_zoned(jiff::tz::TimeZone::system())
        .strftime("%H:%M")
        .to_string();
    assert_eq!(
        cache.error.as_deref(),
        Some(format!("GitHub rate limit reached. Pull requests refresh again at {time}.").as_str())
    );
    assert!(!again);
    let mut manual = cache.clone();
    assert!(manual.request(Trigger::Manual, now));
    let deadline = jiff::Timestamp::from_second(reset.as_second()).unwrap();
    for trigger in [Trigger::Approved, Trigger::Tick, Trigger::Enter] {
        assert!(!cache.request_at(
            trigger,
            now,
            deadline.checked_sub(Duration::from_secs(1)).unwrap()
        ));
    }
    assert_eq!(
        fs::read_to_string(root.join("calls")).unwrap(),
        "pr\napi\napi\n"
    );
    stub(root, "echo $1 >> calls; echo '[]'");
    assert!(cache.request_at(Trigger::Tick, now, deadline));
    let rows = fetch(
        remote.repo().unwrap(),
        root,
        Some(root.as_os_str()),
        NO_DEADLINE,
    );
    assert!(!cache.finish(rows, now));
    assert_eq!(cache.error, None);
    assert_eq!(
        fs::read_to_string(root.join("calls")).unwrap(),
        "pr\napi\napi\npr\n"
    );
}

#[test]
fn primary_with_points_left_retries_in_a_minute() {
    use super::refresh::{Cache, Trigger};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let remote = super::Remote::parse("git@github.com:demo/alpha.git");
    let now = super::Instant::now();
    let mut cache = Cache::new(now);
    let reset = jiff::Timestamp::now().as_second().saturating_add(1800);
    stub(
        root,
        &format!(
            r#"if [ "$1" = api ]; then echo '{{"resources":{{"graphql":{{"remaining":3190,"reset":{reset}}}}}}}'; exit; fi
echo 'GraphQL: API rate limit exceeded' >&2; exit 1"#
        ),
    );
    assert!(cache.request(Trigger::Startup, now));
    let result = super::forge::list(
        remote.repo().unwrap(),
        root,
        Some(root.as_os_str()),
        NO_DEADLINE,
        Some((&cache.limit, cache.manual)),
    );
    assert!(!cache.finish(result, now));
    let mut manual = cache.clone();
    assert!(
        cache.request_at(
            Trigger::Tick,
            now,
            jiff::Timestamp::now()
                .checked_add(Duration::from_secs(61))
                .unwrap()
        )
    );
    assert_eq!(cache.error.as_deref(), Some(super::forge::LIMITED));
    assert!(manual.request(Trigger::Manual, now));
    stub(root, "echo $1 >> calls; echo '[]'");
    let result = super::forge::list(
        remote.repo().unwrap(),
        root,
        Some(root.as_os_str()),
        NO_DEADLINE,
        Some((&manual.limit, manual.manual)),
    );
    assert!(!manual.finish(result, now));
    assert_eq!(manual.error, None);
    assert_eq!(fs::read_to_string(root.join("calls")).unwrap(), "pr\n");
    assert!(!manual.limit.active(jiff::Timestamp::now()));
}

#[test]
fn secondary_limit_pauses_other_checkouts_and_reads_the_quota_only_for_the_log() {
    use super::refresh::{Cache, Trigger};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let remote = super::Remote::parse("git@github.com:demo/alpha.git");
    let now = super::Instant::now();
    let mut cache = Cache::new(now);
    let mut other = Cache::with_limit(now, std::sync::Arc::clone(&cache.limit));
    stub(
        root,
        "echo $1 >> calls; echo 'You have exceeded a secondary rate limit.' >&2; echo 'Retry-After: 30' >&2; exit 1",
    );
    let before = jiff::Timestamp::now();
    assert!(cache.request(Trigger::Startup, now));
    let poll = || {
        super::forge::list(
            remote.repo().unwrap(),
            root,
            Some(root.as_os_str()),
            NO_DEADLINE,
            Some((&other.limit, false)),
        )
    };
    assert!(!cache.finish(poll(), now));
    assert!(
        cache
            .error
            .as_deref()
            .unwrap()
            .starts_with("GitHub rate limit reached.")
    );
    // A job already queued on the worker must check again before starting gh.
    assert!(poll().is_err());
    // Two reads for the log (quota, refused bucket); it does not set the delay (`Retry-After` does).
    assert_eq!(
        fs::read_to_string(root.join("calls")).unwrap(),
        "pr\napi\napi\n"
    );
    assert!(!other.request_at(
        Trigger::Enter,
        now,
        before.checked_add(Duration::from_secs(28)).unwrap()
    ));
    let after = jiff::Timestamp::now()
        .checked_add(Duration::from_secs(31))
        .unwrap();
    assert!(other.request_at(Trigger::Enter, now, after));
    assert!(cache.request_at(Trigger::Tick, now, after));
    stub(root, &format!("echo $1 >> calls; echo '{SAMPLE}'"));
    let rows = fetch(
        remote.repo().unwrap(),
        root,
        Some(root.as_os_str()),
        NO_DEADLINE,
    );
    assert!(!cache.finish(rows, now));
    assert_eq!(cache.error, None);
    assert_eq!(cache.rows.unwrap().len(), 1);
    assert_eq!(
        fs::read_to_string(root.join("calls")).unwrap(),
        "pr\napi\napi\npr\n"
    );
}

#[test]
fn repeated_limits_grow_once_per_attempt_and_a_late_success_cannot_clear_them() {
    let limit = super::throttle::RateLimit::default();
    let denied = b"GraphQL: API rate limit exceeded";
    let first = limit.begin(false).unwrap();
    let late = limit.begin(false).unwrap();
    assert!(limit.observe(first, denied, || None, |_, _| {}));
    limit.success(late);
    assert!(limit.begin(false).is_none());
    let mut queried = false;
    assert!(limit.observe(
        late,
        denied,
        || {
            queried = true;
            None
        },
        |_, _| {}
    ));
    assert!(!queried);
    let at = |seconds| {
        jiff::Timestamp::now()
            .checked_add(Duration::from_secs(seconds))
            .unwrap()
    };
    assert!(limit.active(at(55)));
    assert!(!limit.active(at(61)));
    let retry = limit.begin(true).unwrap();
    assert!(limit.observe(retry, denied, || None, |_, _| {}));
    assert!(limit.active(at(115)));
    assert!(!limit.active(at(121)));
    limit.success(limit.begin(true).unwrap());
    assert!(limit.observe(limit.begin(false).unwrap(), denied, || None, |_, _| {}));
    assert!(!limit.active(at(61)));
}

#[test]
fn gh_failures_are_bounded_and_redacted() {
    let dir = tempfile::tempdir().expect("dir");
    let root = dir.path();
    let remote = super::Remote::parse("git@github.com:demo/alpha.git");
    let limit = super::throttle::RateLimit::default();
    let run = |timeout| {
        super::forge::list(
            remote.repo().expect("repo"),
            root,
            Some(root.as_os_str()),
            timeout,
            Some((&limit, false)),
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
        (
            "echo 'network failure checking secondary rate limit' >&2; exit 1",
            "GitHub unavailable or offline",
        ),
        (
            "echo 'dial tcp: no such host' >&2; exit 1",
            "GitHub unavailable or offline",
        ),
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
struct VisualPullSpec<'a> {
    repo: &'a str,
    number: u64,
    title: &'a str,
    branch: &'a str,
    ticket: &'a str,
    mergeable: &'a str,
    screenshots: usize,
    sent_back: bool,
}

fn visual_system_pull(spec: &VisualPullSpec<'_>) -> super::Pull {
    use super::design::Evidence;
    use docket_core::{
        design_review::{Capture, Change},
        pull::sent_back::Delivery,
    };
    use std::sync::Arc;

    let data = SAMPLE
        .replace("\"number\":7", &format!("\"number\":{}", spec.number))
        .replace("Rebuild index", spec.title)
        .replace("feat/test-1.1-index", spec.branch)
        .replace(
            "https://github.com/demo/alpha/pull/7",
            &format!("https://github.com/demo/{}/pull/{}", spec.repo, spec.number),
        )
        .replace("MERGEABLE", spec.mergeable);
    let mut p = parse(data.as_bytes()).unwrap().pop().unwrap();
    p.screenshots = spec.screenshots;
    if spec.screenshots > 0 {
        let r = Arc::make_mut(&mut p.review);
        r.tickets.push(spec.ticket.into());
        for i in 0..(spec.screenshots / 2) {
            let key = format!("{}/change-{i}", spec.ticket);
            r.changes.push(Change {
                key: key.clone(),
                description: Some(format!("Sync status strip {i}")),
            });
            for side in ["Before", "After"] {
                r.images.push(Capture {
                    key: key.clone(),
                    side,
                    url: format!("https://example.org/{side}-{i}.png"),
                });
            }
        }
        p.evidence = Evidence::Checked;
    }
    if spec.sent_back {
        let mut record = p.request_fix();
        record.delivery = Delivery::Sent("t2j6".into());
        p.sent_back = Some(record);
    }
    p
}

pub(crate) fn visual_system_fixture(
    feed: &mut super::Feed,
    harbor: &Path,
    beacon: &Path,
    now: super::Instant,
) {
    use super::{Receipt, Trigger, approval::Saved};

    let mut h_cache = super::Cache::new(now);
    h_cache.remote = docket_core::forge::Remote::parse("git@github.com:demo/harbor.git");
    assert!(h_cache.request(Trigger::Startup, now));
    let p42 = visual_system_pull(&VisualPullSpec {
        repo: "harbor",
        number: 42,
        title: "Stream delta snapshots over TLS",
        branch: "feat/harb-1.2-delta",
        ticket: "harb-1.2",
        mergeable: "MERGEABLE",
        screenshots: 4,
        sent_back: false,
    });
    let p41 = visual_system_pull(&VisualPullSpec {
        repo: "harbor",
        number: 41,
        title: "Verify resume tokens after sleep",
        branch: "feat/harb-1.3-resume",
        ticket: "harb-1.3",
        mergeable: "MERGEABLE",
        screenshots: 0,
        sent_back: false,
    });
    let p40 = visual_system_pull(&VisualPullSpec {
        repo: "harbor",
        number: 40,
        title: "Compact stale mirror segments",
        branch: "fix/harb-1.4-compact",
        ticket: "harb-1.4",
        mergeable: "CONFLICTING",
        screenshots: 0,
        sent_back: true,
    });
    let p41_url = p41.url.clone();
    let p41_head = p41.head_ref_oid.clone();
    assert!(!h_cache.finish(Ok(vec![p42, p41, p40]), now));
    h_cache
        .approvals
        .insert(p41_url.clone(), Saved::Receipt(p41_head));
    feed.receipts.insert(p41_url, Receipt::Sent("t2j6".into()));
    feed.listings.insert(harbor.to_owned(), h_cache);

    let mut b_cache = super::Cache::new(now);
    b_cache.remote = docket_core::forge::Remote::parse("git@github.com:demo/beacon.git");
    assert!(b_cache.request(Trigger::Startup, now));
    let p18 = visual_system_pull(&VisualPullSpec {
        repo: "beacon",
        number: 18,
        title: "Group quiet-hour notifications",
        branch: "feat/beac-1.1-digest",
        ticket: "beac-1.1",
        mergeable: "MERGEABLE",
        screenshots: 0,
        sent_back: false,
    });
    assert!(!b_cache.finish(Ok(vec![p18]), now));
    feed.listings.insert(beacon.to_owned(), b_cache);
}

#[test]
fn linked_cache_classifies_unrecorded_stacked_and_other_target() {
    use super::decision::{Scope, State};
    use super::refresh::Cache;
    let now = super::Instant::now();
    let remote = super::Remote::parse("https://github.com/silverleaf/darkroom.git");
    let link = docket_core::CodeLink {
        branch_policy: Ok(docket_core::BranchPolicy::default()),
        configured: "./darkroom".into(),
        branch: "develop".into(),
        prefix: Some("photo".into()),
        checkout: Ok(std::path::PathBuf::from("/tmp/darkroom")),
        remote: Some(remote.clone()),
    };
    let make = |n: u64, head: &str, base: &str| {
        let mut p = parse(SAMPLE.as_bytes()).unwrap().pop().unwrap();
        p.number = n;
        p.url = format!("https://github.com/silverleaf/darkroom/pull/{n}");
        p.head_ref_name = head.into();
        p.base_ref_name = base.into();
        p
    };
    let mut cache = Cache::new(now);
    cache.retarget(&remote, false, Some(&link));
    let rows = vec![
        make(9, "deps/decoder", "develop"), // unrecorded on develop
        make(10, "feat/unrec-child", "deps/decoder"), // recorded targeting unrecorded -> OtherTarget
        make(14, "feat/album", "develop"),            // recorded on develop -> Allowed
        make(15, "feat/export", "feat/album"),        // recorded stacked on #14 -> Stacked
        make(16, "feat/print", "feat/export"),        // recorded stacked on #15 -> Stacked
        make(17, "release/2.4", "main"),              // recorded off-target -> OtherTarget
        make(20, "cycle/a", "cycle/b"),               // recorded cycle -> OtherTarget
        make(21, "cycle/b", "cycle/a"),               // recorded cycle -> OtherTarget
    ];
    for n in [10, 14, 15, 16, 17, 20, 21] {
        cache
            .recorded
            .insert_url(&format!("https://github.com/silverleaf/darkroom/pull/{n}"));
    }
    cache.rows = Some(rows);
    let rows = cache.rows.as_ref().unwrap();
    assert_eq!(cache.scope(&rows[0]), Scope::Unrecorded);
    assert_eq!(cache.decision(&rows[0]), State::Unrecorded);
    assert!(!cache.waiting(&rows[0]));

    assert_eq!(cache.scope(&rows[1]), Scope::OtherTarget);
    assert_eq!(cache.scope(&rows[2]), Scope::Allowed);
    assert!(cache.waiting(&rows[2]));

    assert_eq!(cache.scope(&rows[3]), Scope::Stacked);
    assert_eq!(cache.decision(&rows[3]), State::Stacked);
    assert!(!cache.waiting(&rows[3]));

    assert_eq!(cache.scope(&rows[4]), Scope::Stacked);
    assert_eq!(cache.scope(&rows[5]), Scope::OtherTarget);
    assert_eq!(cache.scope(&rows[6]), Scope::OtherTarget);
    assert_eq!(cache.scope(&rows[7]), Scope::OtherTarget);

    // Unlinked repos ignore recorded and target branch.
    let mut unlinked = Cache::new(now);
    unlinked.retarget(&remote, false, None);
    unlinked.rows = cache.rows.clone();
    for p in unlinked.rows.as_ref().unwrap() {
        assert_eq!(unlinked.scope(p), Scope::Allowed);
        assert!(unlinked.waiting(p));
    }
}

#[test]
fn ticket_reviews_count_branch_title_and_ticket_files_not_the_body() {
    let row = |number: u64, branch: &str, title: &str, body: &str, files: &str| {
        format!(
            r#"{{"number":{number},"body":"{body}","files":[{files}],"title":"{title}","headRefName":"{branch}","headRefOid":"{HEAD}","baseRefName":"main","url":"https://github.com/demo/app/pull/{number}","createdAt":"2026-12-13T11:24:38Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[]}}"#
        )
    };
    let json = format!(
        "[{},{},{},{}]",
        row(
            21,
            "feat/other",
            "Unrelated",
            "Tickets: test-1.1. See test-1.2.",
            ""
        ),
        row(22, "feat/test-1.3-index", "Unrelated", "", ""),
        row(23, "feat/other", "Ship test-1.4", "", ""),
        row(
            24,
            "feat/other",
            "Docs",
            "",
            r#"{"path":"tickets/test-1.5.md","changeType":"MODIFIED"}"#
        ),
    );
    let root = Path::new("/repo");
    let mut feed = super::Feed::default();
    let mut cache = super::Cache::new(super::Instant::now());
    cache.rows = Some(parse(json.as_bytes()).unwrap());
    feed.listings.insert(root.to_owned(), cache);
    let reviews = feed.ticket_reviews(root);
    assert_eq!(reviews.get("test-1.1"), None);
    assert_eq!(reviews.get("test-1.2"), None);
    assert_eq!(reviews.get("test-1.3"), Some(&22));
    assert_eq!(reviews.get("test-1.4"), Some(&23));
    assert_eq!(reviews.get("test-1.5"), Some(&24));
}

#[derive(serde::Deserialize)]
struct Line {
    kind: String,
    repo: String,
    message: String,
    retry_after: Option<i64>,
    rate_limit: Option<String>,
    refused: Option<String>,
}

fn refusal_lines(dir: &Path) -> Vec<Line> {
    fs::read_to_string(dir.join("events.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn a_primary_refusal_logs_githubs_message_and_both_quotas() {
    let dir = tempfile::tempdir().unwrap();
    let (root, log) = (dir.path().join("repo"), dir.path().join("log"));
    fs::create_dir(&root).unwrap();
    let remote = super::Remote::parse("git@github.com:demo/alpha.git");
    let limit = super::throttle::RateLimit::journaling(log.clone());
    let reset = jiff::Timestamp::now().as_second() + 600;
    stub(
        &root,
        &format!(
            r#"if [ "$1" = api ] && [ "$2" = graphql ]; then printf 'HTTP/2.0 200 OK\nX-Ratelimit-Resource: graphql\nX-Ratelimit-Used: 5000\nX-Ratelimit-Remaining: 0\nX-Ratelimit-Reset: 18\n\n{{"errors":[{{"type":"RATE_LIMIT","code":"graphql_rate_limit"}}]}}'; exit; fi
if [ "$1" = api ]; then echo '{{"resources":{{"graphql":{{"limit":5000,"used":5000,"remaining":0,"reset":{reset}}},"core":{{"limit":5000,"used":12,"remaining":4988,"reset":77}}}}}}'; exit; fi
echo 'GraphQL: API rate limit already exceeded for user ID 42.' >&2; exit 1"#
        ),
    );
    let run = || {
        super::forge::list(
            remote.repo().unwrap(),
            &root,
            Some(root.as_os_str()),
            NO_DEADLINE,
            Some((&limit, false)),
        )
    };
    assert_eq!(
        run().err(),
        Some(super::forge::LIMITED.to_owned()).as_deref()
    );
    // The window is open: the next attempt does not read again, so no second line.
    assert!(run().is_err());
    let lines = refusal_lines(&log);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].kind, "github_refused");
    assert_eq!(lines[0].repo, "demo/alpha");
    assert_eq!(
        lines[0].message,
        "API rate limit already exceeded for user ID 42."
    );
    assert_eq!(lines[0].retry_after, None);
    assert_eq!(
        lines[0].refused.as_deref(),
        Some(
            "resource=graphql used=5000 remaining=0 reset=18 type=RATE_LIMIT code=graphql_rate_limit"
        )
    );
    assert_eq!(
        lines[0].rate_limit.as_deref(),
        Some(
            format!(
                "graphql used=5000 remaining=0 reset={reset}; core used=12 remaining=4988 reset=77"
            )
            .as_str()
        )
    );
}

#[test]
fn a_secondary_refusal_logs_retry_after_even_when_the_quota_is_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    let (root, log) = (dir.path().join("repo"), dir.path().join("log"));
    fs::create_dir(&root).unwrap();
    let remote = super::Remote::parse("git@github.com:demo/alpha.git");
    let limit = super::throttle::RateLimit::journaling(log.clone());
    stub(
        &root,
        "echo 'You have exceeded a secondary rate limit.' >&2; echo 'Retry-After: 30' >&2; exit 1",
    );
    let result = super::forge::list(
        remote.repo().unwrap(),
        &root,
        Some(root.as_os_str()),
        NO_DEADLINE,
        Some((&limit, false)),
    );
    assert!(result.is_err());
    let lines = refusal_lines(&log);
    assert_eq!(lines.len(), 1);
    assert_eq!(
        lines[0].message,
        "You have exceeded a secondary rate limit."
    );
    assert_eq!(lines[0].retry_after, Some(30));
    assert_eq!(lines[0].rate_limit, None);
}
