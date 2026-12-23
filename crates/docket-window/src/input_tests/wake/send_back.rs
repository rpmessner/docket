use super::{SAMPLE, Session, isolated, messages, stub, watch_shot};
use docket_core::pull::sent_back::{Attempt, Delivery, Record, list};
use std::io::Write;

const URL: &str = "https://github.com/demo/alpha/pull/7";
const BUTTON: &str = "Send back for a fix";

pub(super) const HC_ROSTER: &str = r#"if test -f "$TMPDIR/fix-roster"; then
  case "$*" in
    'ls --json') exec /bin/cat "$TMPDIR/fix-roster" ;;
    'get t1 --json') /bin/mv "$TMPDIR/fix-next-roster" "$TMPDIR/fix-roster"; exit 3 ;;
    'get '*) exec /bin/cat "$TMPDIR/fix-$2" ;;
  esac
fi
"#;

fn open(width: f32, listing: &str) -> Session {
    let mut s = Session::sized(width, 720.);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    stub(s.dir.path(), &format!("echo '{listing}'"));
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "repos = ['{0}/alpha']\n[coordinators]\n'{0}/alpha' = 't99'",
        s.dir.path().display()
    )
    .expect("config");
    super::install(&mut s, super::Model::read(config.path()));
    s.draw();
    if s.visible("needs you alpha") {
        s.hit("needs you alpha");
    } else {
        s.hit("Decisions");
    }
    s.draw();
    if !s.visible("Refresh") {
        s.hit("Pull requests");
    }
    s.draw();
    s
}

#[test]
fn approval_does_not_create_an_answered_card() {
    if !isolated("send_back::approval_does_not_create_an_answered_card") {
        return;
    }
    let mut counts = Vec::new();
    for width in [658., 1198.] {
        let mut s = open(width, SAMPLE);
        let (store, _) = s.ask(None);
        let before = store.list().unwrap().len();
        s.hit("Approve");
        s.draw();
        assert!(!s.visible("Approve"));
        s.assert_ink("pull row", |t| t.closed);
        watch_shot(&mut s, &format!("approved-{width}"));
        s.reveal("Answered", "›");
        s.hit("Answered");
        s.draw();
        watch_shot(&mut s, &format!("answered-{width}"));
        counts.push((before, store.list().unwrap().len()));
    }
    assert!(counts.iter().all(|(a, b)| a == b));
}

#[test]
fn combined_send_back() {
    if !isolated("send_back::combined_send_back") {
        return;
    }
    let mut s = Session::sized(658., 689.);
    let failed = SAMPLE.replace("SUCCESS", "FAILURE");
    let beta = failed.replace("alpha", "beta");
    stub(
        s.dir.path(),
        &format!("case \"$PWD\" in */beta) echo '{beta}';; *) echo '{failed}';; esac"),
    );
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "repos = ['{0}/alpha','{0}/beta']\n[coordinators]\n'{0}/beta' = 't99'",
        s.dir.path().display()
    )
    .expect("config");
    super::install(&mut s, super::Model::read(config.path()));
    s.draw();
    s.hit("Project picker");
    s.draw();
    s.hit("All projects");
    s.draw();
    s.hit("Pull requests");
    s.draw();
    let send = s.bounds(BUTTON).center();
    assert!(s.bounds("Pull beta #7").contains(&send));
    s.hit(BUTTON);
    s.draw();
    assert_eq!(s.state().decisions, "Pulls");
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    assert_eq!(list(Some(URL)).expect("alpha").len(), 0);
    assert_eq!(
        list(Some(&URL.replace("alpha", "beta")))
            .expect("beta")
            .len(),
        1
    );
    assert!(messages().contains("beta #7 sent back"));
}

#[test]
fn menu_requests_one_fix() {
    if !isolated("send_back::menu_requests_one_fix") {
        return;
    }
    let mut s = open(658., &SAMPLE.replace("SUCCESS", "FAILURE"));
    s.right("pull row");
    assert!(s.visible("menu Send back for a fix"));
    assert!(!s.visible("menu Approve"));
    s.hit("menu Send back for a fix");
    s.draw();
    assert_eq!(list(Some(URL)).expect("sent back").len(), 1);
    assert!(messages().contains("alpha #7 sent back"));
}

#[test]
fn failing() {
    if !isolated("send_back::failing") {
        return;
    }
    let mut s = open(658., &SAMPLE.replace("SUCCESS", "FAILURE"));
    assert!(!s.visible("Approve"));
    s.assert_ink("pull row", |t| t.colors[2]);
    watch_shot(&mut s, "before-658");
    s.hit(BUTTON);
    s.draw();
    assert!(!s.visible(BUTTON));
    s.assert_ink("send-back receipt", |t| t.colors[2]);
    watch_shot(&mut s, "after-658");
    assert_eq!(
        messages(),
        format!(
            "send --json --if working t99 [docket] alpha #7 sent back: checks failed: Tests at abcdef1. Run: docket pull sent-back {URL}\n"
        )
    );
    let records = list(Some(URL)).expect("history");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].delivery, Delivery::Sent("lead".into()));
    assert_eq!(s.state().pulls_by_repo[&s.dir.path().join("alpha")], 0);
    assert!(
        docket_core::pull::Approval::read(URL)
            .expect("approval")
            .is_none()
    );
    assert!(!s.dir.path().join("alpha/questions").exists());
    assert_eq!(
        records[0].checks[0].link.as_deref(),
        Some("https://example.org/tests")
    );
    let mut fresh = open(658., &SAMPLE.replace("SUCCESS", "FAILURE"));
    assert!(fresh.visible("send-back receipt"));
    assert!(!fresh.visible(BUTTON) && !fresh.visible("Send again"));
    refresh(&mut fresh, SAMPLE);
    assert!(fresh.visible("Already sent back") && !fresh.visible("Approve"));
    for listing in [
        SAMPLE.replace("SUCCESS", "PENDING"),
        SAMPLE.replace("false", "true"),
    ] {
        refresh(&mut fresh, &listing);
        assert!(!fresh.visible(BUTTON));
    }
    refresh(
        &mut fresh,
        &SAMPLE
            .replace("SUCCESS", "FAILURE")
            .replace("abcdef1", "1234567"),
    );
    assert!(!fresh.visible("send-back receipt"));
    fresh.hit(BUTTON);
    fresh.draw();
    assert_eq!(list(Some(URL)).expect("heads").len(), 2);
    assert!(messages().contains("at 1234567."));
}

fn external_send_back(s: &Session, delivery: Delivery) -> Record {
    let record = Record {
        pull: URL.into(),
        head: crate::pulls::tests::HEAD.into(),
        at: "2026-12-21T13:06:00Z".into(),
        conflicts_with: Some("main".into()),
        checks: Vec::new(),
        design_gaps: Vec::new(),
        delivery,
    };
    let root = s.dir.path().join("alpha");
    drop(Attempt::publish(&root, &record, None).expect("another writer saved a request"));
    record
}

#[test]
fn stale_card_sends_after_loading_an_undelivered_request() {
    if !isolated("send_back::stale_card_sends_after_loading_an_undelivered_request") {
        return;
    }
    let mut s = open(658., &SAMPLE.replace("MERGEABLE", "CONFLICTING"));
    let recorded = external_send_back(&s, Delivery::Failed("lead".into()));
    let root = s.dir.path().join("alpha");
    assert_eq!(
        Attempt::publish(&root, &recorded, None)
            .unwrap_err()
            .to_string(),
        "Send-back changed. Refresh pull requests."
    );
    s.hit(BUTTON);
    s.draw();
    assert!(messages().contains("#7 sent back: conflicts with main"));
    assert!(!s.visible(BUTTON) && !s.visible("Send again"));
    assert_eq!(
        list(Some(URL)).unwrap()[0].delivery,
        Delivery::Sent("lead".into())
    );
}

#[test]
fn delivered_request_replaces_the_stale_send_back_action() {
    if !isolated("send_back::delivered_request_replaces_the_stale_send_back_action") {
        return;
    }
    let mut s = open(658., &SAMPLE.replace("MERGEABLE", "CONFLICTING"));
    let recorded = external_send_back(&s, Delivery::Sent("lead".into()));
    let point = s.bounds(BUTTON).center();
    s.hit(BUTTON);
    for _ in 0..2 {
        assert!(s.visible("send-back receipt"));
        assert!(s.visible("Conflicts with main"));
        assert!(s.visible("Already sent back") && s.visible("Needs new commit"));
        assert!(s.visible("approval slot") && !s.visible("Approve"));
        assert!(!s.visible(BUTTON) && !s.visible("Send again"));
        s.hit("approval slot");
        s.click(point.x.into(), point.y.into());
    }
    assert_eq!(messages(), "");
    assert_eq!(list(Some(URL)).unwrap(), [recorded]);
}

fn refresh(s: &mut Session, listing: &str) {
    stub(s.dir.path(), &format!("echo '{listing}'"));
    s.hit("Refresh");
    s.draw();
}

#[test]
fn approval_moves() {
    if !isolated("send_back::approval_moves") {
        return;
    }
    let head = crate::pulls::tests::HEAD;
    let moved = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    for width in [658., 1198.] {
        let mut s = open(width, SAMPLE);
        let (store, _) = s.ask(None);
        s.hit("Approve");
        s.draw();
        assert!(!s.visible("Approve"));
        let listing = SAMPLE.replace(head, moved);
        stub(
            s.dir.path(),
            &format!("if [ \"$1\" = api ]; then echo 3; else echo '{listing}'; fi"),
        );
        s.hit("Refresh");
        s.draw();
        assert!(s.visible("Approved at an earlier version · 3 new commits"));
        assert_eq!(s.state().pulls_by_repo[&s.dir.path().join("alpha")], 1);
        watch_shot(&mut s, &format!("earlier-{width}"));
        s.hit("Approve");
        s.draw();
        assert!(!s.visible("Approve"));
        for oid in [head, moved] {
            super::super::assert_approved(&store, URL, oid);
        }
    }
}

#[test]
fn approved_then_failing() {
    if !isolated("send_back::approved_then_failing") {
        return;
    }
    let mut s = open(1198., SAMPLE);
    let (store, _) = s.ask(None);
    s.hit("Approve");
    s.draw();
    let before = store.list().expect("questions");
    super::super::assert_approved(&store, URL, crate::pulls::tests::HEAD);
    refresh(&mut s, &SAMPLE.replace("SUCCESS", "FAILURE"));
    assert!(!s.visible("Approve"));
    assert_eq!(s.state().pulls_by_repo[&s.dir.path().join("alpha")], 1);
    watch_shot(&mut s, "before-1198");
    s.hit(BUTTON);
    s.draw();
    watch_shot(&mut s, "after-1198");
    assert!(messages().contains("#7 sent back: checks failed: Tests"));
    assert_eq!(store.list().expect("questions"), before);
    super::super::assert_approved(&store, URL, crate::pulls::tests::HEAD);
    refresh(&mut s, SAMPLE);
    assert!(!s.visible(BUTTON) && !s.visible("Approve"));
}

#[test]
fn conflict_and_failed_delivery() {
    if !isolated("send_back::conflict_and_failed_delivery") {
        return;
    }
    let conflict = SAMPLE.replace("MERGEABLE", "CONFLICTING");
    let mut s = open(658., &conflict);
    let fail = std::env::temp_dir().join("fail");
    std::fs::File::create(&fail).expect("fail");
    s.hit(BUTTON);
    s.draw();
    assert!(messages().contains("conflicts with main at abcdef1"));
    assert_eq!(
        list(Some(URL)).expect("failed")[0].delivery,
        Delivery::Failed("lead".into())
    );
    std::fs::remove_file(fail).expect("restore");
    s.hit("Send again");
    s.draw();
    assert!(!s.visible("Send again"));
    let history = list(Some(URL)).expect("retry");
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].delivery, Delivery::Sent("lead".into()));
    let both = conflict
        .replace("abcdef1", "1234567")
        .replace("SUCCESS", "FAILURE")
        .replace(
            "}]}",
            r#"},{"context":"lint","state":"ERROR","targetUrl":"https://example.org/lint"}]}"#,
        );
    refresh(&mut s, &both);
    s.hit(BUTTON);
    s.draw();
    assert!(messages().contains("conflicts with main, checks failed: Tests, lint at 1234567"));
    assert_eq!(messages().lines().count(), 3);
}

#[test]
fn watched() {
    if !isolated("send_back::watched") {
        return;
    }
    let mut s = Session::open();
    super::watched_checkouts(&s);
    let root = s.dir.path().join("gamma");
    let before = super::tree(&root);
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "watch = [{root:?}]\nnotifications = false\ncoordinator = 't99'"
    )
    .expect("config");
    let listing = super::watch_listing(false)
        .replace("SUCCESS", "FAILURE")
        .replace("Tests", r"Tests\nnext; $cmd");
    stub(s.dir.path(), &listing);
    super::install(&mut s, super::Model::read(config.path()));
    s.hit(BUTTON);
    s.draw();
    let sent = messages();
    assert_eq!(sent.lines().count(), 1, "{sent:?}");
    assert!(
        sent.contains(
            "send --json t99 [docket] gamma #7 sent back: checks failed: Tests_next_ _cmd"
        ),
        "{sent}"
    );
    assert_eq!(super::tree(&root), before);
    let url = URL.replace("alpha", "gamma");
    assert!(
        docket_core::pull::Approval::read(&url)
            .expect("approval")
            .is_none()
    );
    let records = list(Some(&url)).expect("history");
    let record = &records[0];
    assert_eq!(record.checks[0].name, "Tests\nnext; $cmd");
    assert!(Attempt::publish(&root, record, None).is_err());
    assert!(Attempt::publish(&root, record, Some(record)).is_err());
}

fn fix_terminal(address: &str, name: &str, cwd: &std::path::Path) {
    let cwd = serde_json::to_string(cwd).expect("cwd");
    let mut file = std::fs::File::create(std::env::temp_dir().join(format!("fix-{address}")))
        .expect("terminal file");
    writeln!(
        file,
        r#"{{"address":{address:?},"name":{name:?},"cwd":{cwd},"state":"live",
        "labels":{{"role":"coordinator"}},"foreground":{{"name":"pi"}},
        "status":{{"app":"pi","state":"working"}}}}"#
    )
    .expect("terminal");
}

fn fix_roster(filename: &str, addresses: &[&str]) {
    let terminals: Vec<_> = addresses
        .iter()
        .map(|address| format!(r#"{{"address":{address:?},"state":"live"}}"#))
        .collect();
    let mut file = std::fs::File::create(std::env::temp_dir().join(filename)).expect("roster file");
    writeln!(file, r#"{{"terminals":[{}]}}"#, terminals.join(",")).expect("roster");
}

fn open_without_address_hint() -> Session {
    let mut s = open(1198., &SAMPLE.replace("MERGEABLE", "CONFLICTING"));
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(config, "repos = ['{}/alpha']", s.dir.path().display()).expect("config");
    super::install(&mut s, super::Model::read(config.path()));
    s
}

#[test]
fn send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits() {
    if !isolated("send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits")
    {
        return;
    }
    let mut s = open_without_address_hint();
    fix_terminal("t42", "River lead", &s.dir.path().join("alpha"));
    fix_roster("fix-next-roster", &["t42"]);
    fix_roster("fix-roster", &["t1", "t42"]);
    s.hit(BUTTON);
    s.draw();
    let records = list(Some(URL)).expect("history");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].delivery, Delivery::Sent("River lead".into()));
    let sent = messages();
    assert_eq!(sent.lines().count(), 1);
    assert!(sent.contains("send --json --if working t42 [docket]"));
    let when = records[0]
        .at
        .parse::<jiff::Timestamp>()
        .expect("recorded time")
        .to_zoned(jiff::tz::TimeZone::system())
        .strftime("%b %d, %H:%M");
    assert!(s.visible("send-back receipt"));
    assert!(s.visible(&format!("send-back time {when}")));
    assert!(s.visible("Conflicts with main"));
    assert!(s.visible("Already sent back") && s.visible("Needs new commit"));
    assert!(!s.visible(BUTTON) && !s.visible("Send again"));
}

#[test]
fn send_back_names_conflict_when_two_remote_coordinators_match() {
    if !isolated("send_back::send_back_names_conflict_when_two_remote_coordinators_match") {
        return;
    }
    let mut s = open_without_address_hint();
    fix_roster("fix-roster", &["north/t31", "south/t32", "west/t33"]);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.fix_candidate_fixture("north", "t31", URL);
        shell.machines.fix_candidate_fixture("south", "t32", URL);
        shell.machines.fix_candidate_fixture(
            "west",
            "t33",
            "https://github.com/demo/alpha/pull/70",
        );
    });
    s.hit(BUTTON);
    s.draw();
    assert!(s.visible("Sent back · coordinator conflict: north/t31, south/t32"));
    assert_eq!(messages(), "");
    assert_eq!(
        list(Some(URL)).expect("history")[0].delivery,
        Delivery::Local
    );
    assert!(s.visible("Send again"));
}

#[test]
fn send_back_prefers_matching_local_checkout_to_remote_coordinators() {
    if !isolated("send_back::send_back_prefers_matching_local_checkout_to_remote_coordinators") {
        return;
    }
    let mut s = open_without_address_hint();
    fix_terminal("t42", "River lead", &s.dir.path().join("alpha"));
    fix_roster("fix-roster", &["north/t31", "south/t32", "t42"]);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.fix_candidate_fixture("north", "t31", URL);
        shell.machines.fix_candidate_fixture("south", "t32", URL);
    });
    s.hit(BUTTON);
    s.draw();
    assert!(messages().contains("send --json --if working t42 [docket]"));
    assert_eq!(
        list(Some(URL)).expect("history")[0].delivery,
        Delivery::Sent("River lead".into())
    );
}

#[test]
fn no_coordinator() {
    if !isolated("send_back::no_coordinator") {
        return;
    }
    let mut s = open(658., &SAMPLE.replace("SUCCESS", "FAILURE"));
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(config, "repos = ['{}/alpha']", s.dir.path().display()).expect("config");
    super::install(&mut s, super::Model::read(config.path()));
    s.hit(BUTTON);
    s.draw();
    assert_eq!(messages(), "");
    assert_eq!(list(Some(URL)).expect("local")[0].delivery, Delivery::Local);
    assert!(s.visible("Send again"));
}

#[test]
fn leaves_in_review_and_retires_pull_hold() {
    if !isolated("send_back::leaves_in_review_and_retires_pull_hold") {
        return;
    }
    let listing = SAMPLE
        .replace("SUCCESS", "FAILURE")
        .replace("feat/index", "feat/test-1.1-index");
    let mut s = open(658., &listing);
    let root = s.dir.path().join("alpha");
    let mut repo = docket_core::Repository::load(&root).expect("repo");
    repo.edit_go("test-1.1", true, Some(docket_core::Role::Owner))
        .expect("go");
    let hold = repo
        .hold("test-1.1", "Await merge", URL, "t99", &[])
        .expect("pull hold");
    s.shell.update(&mut s.app, |shell, _| {
        if let Some(model) = &mut shell.model {
            model
                .holds
                .entry(root.clone())
                .or_default()
                .insert("test-1.1".into(), hold);
        }
    });
    assert!(root.join(".git/docket/hold/test-1.1").exists());
    let before = s.shell.read_with(&s.app, |shell, _| {
        (
            shell.pulls.branch_pull(&root, "test-1.1"),
            shell.pulls.ticket_reviews(&root).get("test-1.1").copied(),
        )
    });
    assert_eq!(before, (Some(7), Some(7)));

    s.hit(BUTTON);
    s.draw();

    assert!(messages().contains("alpha #7 sent back: checks failed: Tests at abcdef1."));
    assert!(!root.join(".git/docket/hold/test-1.1").exists());
    let after = s.shell.read_with(&s.app, |shell, _| {
        let has_hold = shell
            .model
            .as_ref()
            .and_then(|m| m.holds.get(&root))
            .is_some_and(|h| h.contains_key("test-1.1"));
        (
            shell.pulls.branch_pull(&root, "test-1.1"),
            shell.pulls.ticket_reviews(&root).get("test-1.1").copied(),
            has_hold,
        )
    });
    assert_eq!(after, (None, None, false));
}
