use super::{Model, SAMPLE, Session, install, isolated, messages, stub};
use docket_wire::Detail;
use std::{env, fs, io::Write};

const URL: &str = "https://github.com/demo/alpha/pull/7";
const WARNING: &str = "Approval notice not confirmed";

fn reinstall(s: &mut Session) {
    let model = Model::read(&s.dir.path().join("config.toml"));
    install(s, model);
}

fn open() -> Session {
    let mut s = Session::sized(1198., 720.);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    writeln!(
        fs::File::create(s.dir.path().join("config.toml")).expect("config"),
        "repos = ['{0}/alpha']\n[coordinators]\n'{0}/alpha' = 't99'",
        s.dir.path().display()
    )
    .expect("config");
    reinstall(&mut s);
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

fn approval_notices(s: &mut Session) -> usize {
    s.records()
        .iter()
        .filter(|r| matches!(&r.detail, Detail::NoticeSent { subject } if subject == &format!("pull {URL}")))
        .count()
}

fn exhaust_approval(s: &mut Session) {
    fs::File::create_new(env::temp_dir().join("fail")).unwrap();
    s.hit("Approve");
    s.draw();
    for _ in 0..5 {
        reinstall(s);
        s.draw();
    }
    let attempt = format!("docket pull show {URL} --json");
    assert_eq!(messages().matches(&attempt).count(), 4, "{}", messages());
}

#[test]
fn capped_approval_resends_only_its_notice() {
    if !isolated("approval_retry::capped_approval_resends_only_its_notice") {
        return;
    }
    let mut s = open();
    let root = s.dir.path().join("alpha");
    let line = format!("docket pull show {URL} --json");
    exhaust_approval(&mut s);
    assert!(s.visible(WARNING));
    assert!(s.visible("approval slot"));
    assert!(!s.visible("Approve"));
    assert_eq!(approval_notices(&mut s), 0);
    let store = docket_core::pull::receipt::Store::local(URL, &root, false).unwrap();
    let head = crate::pulls::tests::HEAD;
    let approval = store.approved_at(head).unwrap();

    s.hit("Resend notice");
    s.draw();
    assert!(s.visible(WARNING));
    assert!(s.visible("Resend notice"));
    reinstall(&mut s);
    assert_eq!(messages().matches(&line).count(), 5);

    fs::remove_file(env::temp_dir().join("fail")).unwrap();
    let attempt = docket_core::owner_ops::pull_notice::try_approval_attempt(&root, URL)
        .unwrap()
        .unwrap();
    s.hit("Resend notice");
    s.draw();
    assert_eq!(messages().matches(&line).count(), 5);
    assert!(s.visible(WARNING));
    drop(attempt);
    s.hit("Resend notice");
    s.draw();
    assert!(!s.visible(WARNING));
    assert!(s.visible("Coordinator notified · t99"));
    assert_eq!(messages().matches(&line).count(), 6);
    assert_eq!(approval_notices(&mut s), 1);
    assert_eq!(store.approved_at(head).unwrap(), approval);
    assert_eq!(
        docket_core::owner_ops::notice_book::load(&root)
            .unwrap()
            .other,
        []
    );
}

#[test]
fn review_desk_resends_a_capped_approval() {
    if !isolated("approval_retry::review_desk_resends_a_capped_approval") {
        return;
    }
    let mut s = open();
    let root = s.dir.path().join("alpha");
    exhaust_approval(&mut s);
    let store = docket_core::pull::receipt::Store::local(URL, &root, false).unwrap();
    let head = crate::pulls::tests::HEAD;
    let approval = store.approved_at(head).unwrap();
    s.choose_desk_queue("All decisions");
    s.bounds(WARNING);
    s.bounds("Resend");
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.window_warning(&root))
            .as_deref(),
        Some("An approval notice was not confirmed.\nChoose Resend on the Review desk.")
    );
    fs::remove_file(env::temp_dir().join("fail")).unwrap();
    s.click_target("Resend");
    s.draw();
    assert!(!s.visible(WARNING));
    assert_eq!(approval_notices(&mut s), 1);
    assert_eq!(store.approved_at(head).unwrap(), approval);
}

#[test]
fn resend_rechecks_the_head_even_before_the_card_refreshes() {
    if !isolated("approval_retry::resend_rechecks_the_head_even_before_the_card_refreshes") {
        return;
    }
    let mut s = open();
    exhaust_approval(&mut s);
    assert!(s.visible("Resend notice"));
    fs::remove_file(env::temp_dir().join("fail")).unwrap();
    let pushed = SAMPLE.replace(crate::pulls::tests::HEAD, &"b".repeat(40));
    stub(s.dir.path(), &format!("echo '{pushed}'"));
    let before = messages();
    s.hit("Resend notice");
    s.draw();
    assert_eq!(messages(), before);
    assert!(!s.visible(WARNING));
    assert!(s.visible("Approve"));
}

// Approve while the coordinator's terminal cannot be reached; once it can be,
// the approval reaches the coordinator on its own and the journal records it.
#[test]
fn approval_made_while_unreachable_is_delivered_once_reachable() {
    if !isolated("approval_retry::approval_made_while_unreachable_is_delivered_once_reachable") {
        return;
    }
    let mut s = open();
    let unreachable = env::temp_dir().join("unreachable");
    fs::File::create_new(&unreachable).expect("unreachable");
    s.hit("Approve");
    s.draw();
    // The virtual clock runs the retry backoff while the coordinator is away.
    s.wait(8000);
    assert_eq!(messages(), "");
    assert_eq!(approval_notices(&mut s), 0);

    fs::remove_file(&unreachable).expect("reachable");
    // Re-reading the routes is what notices the coordinator is back.
    reinstall(&mut s);
    s.draw();
    s.wait(8000);
    let line = format!("docket pull show {URL} --json");
    assert_eq!(messages().matches(&line).count(), 1, "{}", messages());
    assert_eq!(approval_notices(&mut s), 1);

    // Later refreshes do not deliver it again.
    reinstall(&mut s);
    s.draw();
    s.wait(8000);
    assert_eq!(messages().matches(&line).count(), 1);
    assert_eq!(approval_notices(&mut s), 1);
}
