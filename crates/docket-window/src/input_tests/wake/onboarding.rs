use super::{Model, Session, fs, install, isolated, watch_shot};
use docket_core::onboarding::submit;
use std::io::Write as _;

#[test]
fn narrow() {
    if isolated("onboarding::narrow") {
        exercise(658.);
    }
}
#[test]
fn wide() {
    if isolated("onboarding::wide") {
        exercise(1198.);
    }
}

fn reload_on_change(s: &mut Session, path: &std::path::Path) {
    struct Notify(std::sync::mpsc::Sender<()>);
    impl std::task::Wake for Notify {
        fn wake(self: std::sync::Arc<Self>) {
            let _sent = self.0.send(()); // A late wake can outlive the receiver.
        }
    }
    let watch = s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_ref().unwrap().watch.clone().unwrap()
    });
    let (tx, rx) = std::sync::mpsc::channel();
    let waker = std::task::Waker::from(std::sync::Arc::new(Notify(tx)));
    let mut cx = std::task::Context::from_waker(&waker);
    let mut changed = std::pin::pin!(watch.changed());
    let mut result = changed.as_mut().poll(&mut cx);
    let grace = super::super::WATCH_GRACE;
    if result.is_pending() && !grace.is_zero() {
        rx.recv_timeout(grace).expect("onboarding watch wake");
        result = changed.as_mut().poll(&mut cx);
    }
    assert!(
        matches!(result, std::task::Poll::Ready(Ok(()))),
        "{result:?}"
    );
    install(s, Model::read(path));
}

#[test]
fn first_repo_needs_the_same_request_at_click_time() {
    if !isolated("onboarding::first_repo_needs_the_same_request_at_click_time") {
        return;
    }
    let mut s = Session::sized(658., 689.);
    let config = docket_platform::window_config().unwrap();
    let alpha = s.dir.path().join("alpha");
    let beta = s.dir.path().join("beta");
    for repo in [&alpha, &beta] {
        fs::File::create_new(repo.join("docket.toml"))
            .unwrap()
            .write_all(b"prefix='test'")
            .unwrap();
    }
    submit(&alpha, false).unwrap();
    let model = Model::read(&config);
    assert_eq!(model.repos.len(), 0);
    let requester = model.requests.first().unwrap().requester.clone();
    install(&mut s, model);
    let state = s.state();
    assert_eq!(state.requests.len(), 1);
    let review = state.requests.first().unwrap();
    assert_eq!(review.path, alpha);
    assert_eq!(review.prefix, "test");
    assert_eq!(review.tickets, 2);
    assert_eq!(review.requester, requester);
    assert_eq!(review.state, "Requested");
    s.hit("1 repo request");
    s.hit("menu Review alpha");
    submit(&alpha, true).unwrap();
    submit(&beta, false).unwrap();
    s.hit("Add");
    assert!(!config.exists());
    reload_on_change(&mut s, &config);
    s.hit("1 repo request");
    s.hit("menu Review beta");
    s.hit("Add");
    reload_on_change(&mut s, &config);
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    assert!(s.state().requests.is_empty());
    assert!(!s.visible("1 repo request"));
    assert_eq!(
        docket_core::coordinator::Config::read().unwrap().repos,
        [beta]
    );
}

fn exercise(width: f32) {
    let mut s = Session::sized(width, 689.);
    let config = docket_platform::window_config().unwrap();
    let alpha = s.dir.path().join("alpha");
    let beta = s.dir.path().join("beta");
    for repo in [&alpha, &beta] {
        fs::File::create_new(repo.join("docket.toml"))
            .unwrap()
            .write_all(b"prefix='test'")
            .unwrap();
    }
    let shot = |s: &mut Session, name: &str| watch_shot(s, &format!("request-{width}-{name}"));
    install(&mut s, Model::read(&config));
    submit(&alpha, false).unwrap();
    reload_on_change(&mut s, &config);
    s.hit("1 repo request");
    s.hit("menu Review alpha");
    s.hit("Decline");
    assert!(!config.exists());
    assert!(submit(&alpha, false).is_err());
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    writeln!(
        fs::File::create_new(&config).unwrap(),
        "repos = ['{}'] # preserve\nnotifications = false",
        alpha.display()
    )
    .unwrap();
    install(&mut s, Model::read(&config));
    submit(&beta, false).unwrap();
    reload_on_change(&mut s, &config);
    shot(&mut s, "pending");
    s.hit("1 repo request");
    s.hit("menu Review beta");
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    shot(&mut s, "detail");
    s.hit("Add");
    let text = fs::read_to_string(&config).unwrap();
    assert!(text.contains("# preserve\nnotifications = false"));
    assert!(text.contains(beta.to_str().unwrap()));
    reload_on_change(&mut s, &config);
    shot(&mut s, "added");
    s.hit("beta");
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
}
