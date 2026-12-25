//! Which repos the one-second tick lists pull requests for.
use super::*;
use crate::pulls::tests::{SAMPLE, stub};

fn log(s: &Session) -> std::path::PathBuf {
    s.dir.path().join("gh.log")
}

/// A stub `gh` that records every call and answers each listing with `rows`.
fn counting(s: &Session, rows: &str) {
    let log = log(s);
    stub(
        s.dir.path(),
        &format!("echo \"$@\" >> '{}'\necho '{rows}'", log.display()),
    );
}

fn lists(s: &Session, repo: &str) -> usize {
    fs::read_to_string(log(s)).map_or(0, |text| {
        text.lines()
            .filter(|line| line.starts_with("pr list") && line.contains(&format!("demo/{repo}")))
            .count()
    })
}

fn start(s: &mut Session) {
    s.shell
        .update(&mut s.app, |shell, cx| shell.start_pulls(cx));
    s.app.run_until_parked();
}

/// Run `seconds` one-second ticks, letting every read finish before the next.
fn tick(s: &mut Session, seconds: u64) {
    for _ in 0..seconds {
        s.app.advance_clock(Duration::from_secs(1));
        s.shell.update(&mut s.app, |shell, cx| {
            shell.fetch_pulls(crate::pulls::Trigger::Tick, cx);
        });
        s.app.run_until_parked();
    }
}

fn park(s: &mut Session, name: &str) {
    let root = s.dir.path().join(name);
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().expect("model");
        model.parked.insert(root);
        shell.pulls.configure(model);
    });
}

#[test]
fn a_parked_repo_is_never_listed_in_the_background() {
    let mut s = Session::open();
    counting(&s, "[]");
    park(&mut s, "alpha");
    start(&mut s);
    tick(&mut s, 600);
    assert_eq!(lists(&s, "alpha"), 0, "parked: no startup read, no tick");
    assert!(lists(&s, "beta") > 0);
    let alpha = s.dir.path().join("alpha");
    assert!(
        s.shell
            .read_with(&s.app, |shell, _| shell.pulls.settled(&alpha)),
        "a repo that is never read must not hold up readers that wait for a first listing"
    );
}

#[test]
fn the_repo_on_screen_reads_every_minute_and_an_off_screen_one_every_five() {
    let mut s = Session::open();
    counting(&s, "[]");
    start(&mut s);
    assert_eq!((lists(&s, "alpha"), lists(&s, "beta")), (1, 1));
    tick(&mut s, 600);
    // Alpha is the selected repo: at 0 s and then once a minute.
    assert_eq!(lists(&s, "alpha"), 11);
    // Beta is off screen with nothing waiting on it: 0 s, 300 s, 600 s.
    assert_eq!(lists(&s, "beta"), 3);
}

#[test]
fn opening_the_pull_requests_screen_reads_the_repo_at_once() {
    let mut s = Session::open();
    counting(&s, "[]");
    start(&mut s);
    tick(&mut s, 30);
    assert_eq!(lists(&s, "beta"), 1);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.repo = 1;
        shell.pulls.navigate(crate::Event::ShowPulls);
        shell.refresh_pulls(cx);
    });
    s.app.run_until_parked();
    assert_eq!(lists(&s, "beta"), 2, "no waiting for the slow period");
}

#[test]
fn go_pickup_reads_in_review_for_an_open_pull_in_a_repo_whose_screen_is_closed() {
    let mut s = Session::open();
    counting(&s, "[]");
    let beta = s.dir.path().join("beta");
    docket_core::Repository::load(&beta)
        .expect("load")
        .edit_go("test-1.1", true, Some(docket_core::Role::Owner))
        .expect("go");
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().expect("model");
        let repo = docket_core::Repository::load(&beta).expect("reload");
        model.repos[1].health = crate::model::Health::Readable(Box::new(repo));
    });
    start(&mut s);
    tick(&mut s, 400);
    let before = lists(&s, "beta");
    // The pull request opens while the screen is closed on beta.
    counting(&s, &SAMPLE.replace("demo/alpha", "demo/beta"));
    tick(&mut s, 61);
    assert!(
        lists(&s, "beta") > before,
        "a go-ready repo reads each minute"
    );
    let pickup = s.shell.read_with(&s.app, |shell, _| {
        let model = shell.model.as_ref().expect("model");
        let repo = model.repos[1].readable().expect("readable");
        let ticket = repo.get("test-1.1").expect("ticket");
        model.pickup(&shell.pulls, &beta, ticket, false, None).state
    });
    assert_eq!(pickup, docket_core::pickup::Pickup::WaitingOnYou);
}
