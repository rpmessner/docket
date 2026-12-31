use super::{Session, env, executable, fs, isolated, stub};
use gpui::{MouseDownEvent, MouseUpEvent, PlatformInput};
use serde::Serialize;
use std::path::Path;

pub(super) fn recording_herdr(bin: &Path) {
    executable::install_hc(
        &bin.join("hc"),
        r#"case "$*" in
    'server status --json') echo '{"pid":123}' ;;
    'ls --json') exec /bin/cat "$TMPDIR/resume-list" ;;
    'ls --all --label '*) echo '{"terminals":[]}' ;;
    'get '*) exec /bin/cat "$TMPDIR/resume-$2" ;;
    *) exit 1 ;;
esac"#,
        0o700,
    );
}

#[derive(Serialize)]
struct Terminal<'a> {
    address: String,
    state: &'static str,
    name: &'static str,
    cwd: &'a Path,
    labels: Labels<'a>,
    argv: [&'static str; 1],
    foreground: Program<'a>,
    status: Option<Status>,
}

#[derive(Serialize)]
struct Labels<'a> {
    role: &'a str,
}

#[derive(Serialize)]
struct Program<'a> {
    name: &'a str,
    argv: [String; 1],
}

#[derive(Serialize)]
struct Status {
    app: &'static str,
    state: &'static str,
}

impl<'a> Terminal<'a> {
    fn new(
        address: String,
        name: &'static str,
        cwd: &'a Path,
        role: &'a str,
        program: &'a str,
    ) -> Self {
        Self {
            address,
            state: "live",
            name,
            cwd,
            labels: Labels { role },
            argv: ["/bin/zsh"],
            foreground: Program {
                name: program,
                argv: [format!("/bin/{program}")],
            },
            status: (program == "pi").then_some(Status {
                app: "pi",
                state: "idle",
            }),
        }
    }
}

fn write_listing(file: &str, terminals: &[Terminal<'_>]) {
    #[derive(Serialize)]
    struct Listing<'a> {
        terminals: &'a [Terminal<'a>],
    }
    let bin = env::temp_dir();
    for row in terminals {
        let out = fs::File::create(bin.join(format!("resume-{}", row.address))).unwrap();
        serde_json::to_writer(out, row).unwrap();
    }
    serde_json::to_writer(
        fs::File::create(bin.join(file)).unwrap(),
        &Listing { terminals },
    )
    .unwrap();
}

fn listing(cwd: &Path, role: &str, programs: &[&str]) {
    let terminals = programs
        .iter()
        .enumerate()
        .map(|(index, program)| {
            Terminal::new(
                format!("t{}", index.saturating_add(42)),
                "test-coordinator",
                cwd,
                role,
                program,
            )
        })
        .collect::<Vec<_>>();
    write_listing("resume-list", &terminals);
}

fn show_connections(session: &mut Session) {
    super::reload(session, None);
    session.hit("List");
}

#[test]
fn repo_stopped() {
    if !isolated("resume::repo_stopped") {
        return;
    }
    let mut session = Session::sized(1198., 689.);
    listing(&session.dir.path().join("alpha"), "coordinator", &["zsh"]);
    show_connections(&mut session);
    session.shell.update(&mut session.app, |shell, _| {
        let link = shell
            .model
            .as_ref()
            .unwrap()
            .routes
            .values()
            .next()
            .unwrap();
        assert!(link.route.address().is_none());
        assert_eq!(
            link.state(false),
            docket_core::coordinator::link::State::Choose
        );
    });
    assert!(!session.visible("Resume"));
    session.hit("Coordinator: stopped");
    session.bounds("The terminal is open, but the coordinator isn’t running.");
    session.bounds("Resume");
    crate::input_tests::kit::key(&mut session, "escape");
    assert!(!session.visible("Resume"));
    crate::input_tests::kit::key(&mut session, "enter");
    session.bounds("Resume");
    session.click(560., 175.);
    assert!(!session.visible("Resume"));
}

#[test]
fn repo_live() {
    if !isolated("resume::repo_live") {
        return;
    }
    let mut session = Session::sized(1198., 689.);
    listing(&session.dir.path().join("alpha"), "coordinator", &["pi"]);
    show_connections(&mut session);
    session.bounds("Focus repo coordinator + chat");
    assert!(!session.visible("Coordinator: stopped"));
}

#[test]
fn repo_conflict() {
    if !isolated("resume::repo_conflict") {
        return;
    }
    let mut session = Session::sized(1198., 689.);
    listing(
        &session.dir.path().join("alpha"),
        "coordinator",
        &["pi", "pi"],
    );
    show_connections(&mut session);
    session.bounds("A coordinator has not been chosen for alpha.");
    assert!(!session.visible("Focus repo coordinator + chat"));
    assert!(!session.visible("Coordinator: stopped"));
}

#[test]
fn repo_missing() {
    if !isolated("resume::repo_missing") {
        return;
    }
    let mut session = Session::sized(1198., 689.);
    listing(&session.dir.path().join("alpha"), "coordinator", &[]);
    show_connections(&mut session);
    session.bounds("Start repo coordinator + chat");
}

fn global(programs: &[&str]) -> Session {
    let mut session = Session::sized(658., 689.);
    listing(&env::temp_dir(), "global-coordinator", programs);
    super::reload(&mut session, None);
    session.hit("All projects tab");
    session.hit("List");
    session
}

#[test]
fn global_stopped() {
    if !isolated("resume::global_stopped") {
        return;
    }
    let mut session = global(&["zsh"]);
    session.shell.update(&mut session.app, |shell, _| {
        let global = &shell.model.as_ref().unwrap().global;
        let report = serde_json::to_string(&global.route).unwrap();
        assert!(report.starts_with(r#"{"source":"conflict","#));
        assert!(global.route.address().is_none());
    });
    assert!(!session.visible("Resume"));
    session.hit("Global coordinator: stopped");
    session.bounds("The terminal is open, but the coordinator isn’t running.");
    session.bounds("Resume");
}

#[test]
fn global_live() {
    if !isolated("resume::global_live") {
        return;
    }
    let mut session = global(&["pi"]);
    session.bounds("Global coordinator · Live");
    session.bounds("global-focus");
    assert!(!session.visible("Global coordinator: stopped"));
}

#[test]
fn global_conflict() {
    if !isolated("resume::global_conflict") {
        return;
    }
    let mut session = global(&["pi", "pi"]);
    session.bounds("Remove extra role=global-coordinator labels from t42, t43. Keep one.");
    assert!(!session.visible("global-focus"));
    assert!(!session.visible("Global coordinator: stopped"));
}

#[test]
fn global_missing() {
    if !isolated("resume::global_missing") {
        return;
    }
    let mut session = global(&[]);
    session.bounds("global-start");
}

// Dispatch and paint before settling the background executor, so the test can
// inspect the in-flight view without wall-clock sleeps or a real launcher.
fn click_before_completion(session: &mut Session, label: &str) {
    let position = session.bounds(label).center();
    session
        .app
        .update_window(session.handle.into(), |_, window, cx| {
            window.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    position,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            window.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    position,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            cx.set_global(crate::input_tests::Targets::default());
            window.draw(cx).clear(cx);
        })
        .unwrap();
}

fn failed_resume(session: &mut Session, role: &str, expected: &str) {
    let bin = env::temp_dir();
    stub(
        &bin,
        r#"printf '%s\n' "$*" >> "$TMPDIR/resume-calls"
    echo 'Fixture launcher refused to resume' >&2
    exit 1"#,
    );
    fs::rename(bin.join("gh"), bin.join("coordinator-start")).unwrap();
    let panel = session.bounds("footer panel");
    let stopped = session.bounds(&format!("{role}: stopped"));
    assert!(stopped.left() >= panel.left() && stopped.right() <= panel.right());
    session.hit(&format!("{role}: stopped"));
    click_before_completion(session, "Resume");
    session.bounds(&format!("{role}: resuming…"));
    session.bounds("Waiting for Herdr to confirm the coordinator is running.");
    assert!(!session.visible("Resume"));
    assert!(!session.visible("Retry"));
    click_before_completion(session, "Resuming…");
    session.draw();
    session.draw();
    let panel = session.bounds("footer panel");
    let failed = session.bounds(&format!("{role}: resume failed"));
    let limit = session.bounds("build indicator");
    assert!(failed.left() >= panel.left() && failed.right() <= limit.left());
    assert!(limit.right() <= panel.right());
    session.bounds("Fixture launcher refused to resume");
    assert_eq!(
        fs::read_to_string(bin.join("resume-calls")).unwrap(),
        format!("{expected}\n")
    );

    session.hit("Retry");
    session.draw();
    session.bounds(&format!("{role}: resume failed"));
    assert_eq!(
        fs::read_to_string(bin.join("resume-calls")).unwrap(),
        format!("{expected}\n{expected}\n")
    );
}

#[test]
fn repo_resume_and_retry_use_the_existing_launcher() {
    if !isolated("resume::repo_resume_and_retry_use_the_existing_launcher") {
        return;
    }
    let mut session = Session::sized(658., 689.);
    let root = session.dir.path().join("alpha");
    listing(&root, "coordinator", &["zsh"]);
    show_connections(&mut session);
    failed_resume(
        &mut session,
        "Coordinator",
        &format!("--pair --focus {}", root.display()),
    );
}

#[test]
fn global_resume_and_retry_use_the_existing_launcher() {
    if !isolated("resume::global_resume_and_retry_use_the_existing_launcher") {
        return;
    }
    failed_resume(
        &mut global(&["zsh"]),
        "Global coordinator",
        "--global --focus",
    );
}

#[test]
fn repo_resume_refuses_a_shell_that_started_a_foreground_job() {
    if !isolated("resume::repo_resume_refuses_a_shell_that_started_a_foreground_job") {
        return;
    }
    let mut session = Session::sized(1198., 689.);
    let root = session.dir.path().join("alpha");
    let bin = env::temp_dir();
    listing(&root, "coordinator", &["zsh"]);
    show_connections(&mut session);
    session.hit("Coordinator: stopped");
    stub(&bin, "echo called > \"$TMPDIR/resume-calls\"; exit 1");
    fs::rename(bin.join("gh"), bin.join("coordinator-start")).unwrap();
    listing(&root, "coordinator", &["sleep"]);
    session.hit("Resume");
    session.draw();
    session.bounds("Sessions changed. No start command ran.");
    session.bounds("A coordinator has not been chosen for alpha.");
    assert!(!session.visible("Retry"));
    assert!(!bin.join("resume-calls").exists());
}

fn publish_resumed(cwd: &Path, role: &str, reply: &str, paired: bool) {
    let bin = env::temp_dir();
    let mut rows = vec![Terminal::new(
        "t43".into(),
        "resumed-coordinator",
        cwd,
        role,
        "pi",
    )];
    if paired {
        rows.push(Terminal::new(
            "t44".into(),
            "resumed-chat",
            cwd,
            "owner-chat",
            "pi",
        ));
    }
    write_listing("resume-next", &rows);
    stub(
        &bin,
        &format!(
            "/bin/mv \"$TMPDIR/resume-next\" \"$TMPDIR/resume-list\" || exit 1\nprintf '%s\\n' '{reply}'"
        ),
    );
    fs::rename(bin.join("gh"), bin.join("coordinator-start")).unwrap();
}

#[test]
fn repo_resume_shows_live_after_herdr_confirms_it() {
    if !isolated("resume::repo_resume_shows_live_after_herdr_confirms_it") {
        return;
    }
    let mut session = Session::sized(1198., 689.);
    let root = session.dir.path().join("alpha");
    listing(&root, "coordinator", &["zsh"]);
    show_connections(&mut session);
    publish_resumed(
        &root,
        "coordinator",
        "alpha: started at t43\nalpha-chat: started at t44",
        true,
    );
    session.hit("Coordinator: stopped");
    session.hit("Resume");
    session.bounds("Focus repo coordinator + chat");
    assert!(!session.visible("Resume"));
}

#[test]
fn global_resume_shows_live_after_herdr_confirms_it() {
    if !isolated("resume::global_resume_shows_live_after_herdr_confirms_it") {
        return;
    }
    let mut session = global(&["zsh"]);
    publish_resumed(
        &env::temp_dir(),
        "global-coordinator",
        "global: started at t43",
        false,
    );
    session.hit("Global coordinator: stopped");
    session.hit("Resume");
    session.bounds("Global coordinator · Live");
    session.bounds("global-focus");
    assert!(!session.visible("Resume"));
}
