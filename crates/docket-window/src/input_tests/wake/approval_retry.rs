use super::{Model, SAMPLE, Session, install, isolated, messages, stub};
use docket_wire::Detail;
use std::{env, fs, io::Write};

const URL: &str = "https://github.com/demo/alpha/pull/7";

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
