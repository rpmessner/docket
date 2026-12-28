use super::{Model, Session, fs};
use crate::{
    executable,
    pulls::tests::{SAMPLE, stub},
};
use std::io::Write;
use std::{env, path::Path, process::Command, time::Instant};

mod approval_retry;
mod backlog;
mod chrome;
mod marked_pull;
mod onboarding;
mod reflow;
mod resume;
mod scoped;
mod send_back;
mod slots;
mod timeout;

// Run against a recording hc without touching the parent test runner's PATH.
pub(super) fn isolated(test: &str) -> bool {
    isolated_case(test, &format!("input_tests::wake::{test}"))
}

pub(crate) fn isolated_case(test: &str, case: &str) -> bool {
    if env::var_os("DOCKET_WAKE_TEST").is_some() {
        super::isolate_herdr();
        let first = env::split_paths(&env::var_os("PATH").expect("path"))
            .next()
            .expect("bin");
        assert_eq!(first, env::temp_dir());
        assert!(first.join("hc").is_file());
        return true;
    }
    // Keep the renamed runner on its own filesystem: copying a running test
    // binary into /tmp can race parallel child spawns with ETXTBSY.
    let bin = if test == "coordinator_controls" {
        tempfile::tempdir_in(env::current_exe().unwrap().parent().unwrap())
    } else {
        tempfile::tempdir()
    }
    .expect("bin");
    if test.starts_with("resume::") {
        resume::recording_herdr(bin.path());
    } else {
        recording_herdr(bin.path());
    }
    recording_desktop(bin.path());
    run_isolated(test, case, &bin)
}

fn recording_herdr(bin: &Path) {
    executable::install_hc(
        &bin.join("hc"),
        &[send_back::HC_ROSTER, r#"if test "$*" = 'ls --json' && test -f "$TMPDIR/listings"; then echo ls >> "$TMPDIR/listings"; fi
if test "$1 $2" = 'get t99' && test -f "$TMPDIR/unreachable"; then exit 1; fi
if test -f "$TMPDIR/scoped"; then
  if test "$1" = ls && test -f "$TMPDIR/slow-list"; then
    /bin/mv "$TMPDIR/slow-list" "$TMPDIR/delayed" || exit 1
    /bin/sleep 0.30 || exit 1
  fi
  read -r repo < "$TMPDIR/scoped"
  case "$1" in
    ls) echo '{"terminals":[{"address":"t99","state":"live"},{"address":"t41","state":"live"},{"address":"t42","state":"live"},{"address":"t55","state":"live"}]}'; exit 0 ;;
    get) labels='"role":"coordinator"'; state=live
      case "$2" in
        t88) state=finished ;;
        t41) labels="$labels,"'"scope":"test-1"'; test ! -f "$TMPDIR/ended-a" || state=finished ;;
        t42) labels="$labels,"'"scope":"test-2"' ;;
        t55) labels='"ticket":"test-1.1"'; test -f "$TMPDIR/build" || state=finished ;;
      esac
      echo '{"address":"'"$2"'","state":"'"$state"'","cwd":"'"$repo"'","labels":{'"$labels"'},"foreground":{"name":"pi"},"status":{"app":"pi","state":"working"}}'; exit 0 ;;
  esac
fi
if test -f "$TMPDIR/dead-label"; then
  read -r repo < "$TMPDIR/dead-label"
  case "$*" in
    'ls --json') echo '{"terminals":[{"address":"t99","state":"live"},{"address":"t42","state":"live"}]}'; exit 0 ;;
    'get t42 --json') echo '{"address":"t42","state":"live","cwd":"'"$repo"'","labels":{"role":"coordinator"},"status":{"app":"pi","state":"blocked"}}'; exit 0 ;;
  esac
fi
if test -f "$TMPDIR/global-ended"; then
  case "$*" in
    'ls --all --label role=global-coordinator --json') echo '{"terminals":[{"address":"t90","state":"finished"}]}'; exit 0 ;;
    'get t90 --json') echo '{"address":"t90","state":"finished","labels":{"role":"global-coordinator"},"exit_code":143,"finished_ms":1000}'; exit 0 ;;
  esac
fi
if test -f "$TMPDIR/global"; then
  if test "$1 $2" = 'get t99' && test -f "$TMPDIR/slow-focus"; then
    /bin/sleep 0.85 && /bin/mv "$TMPDIR/slow-focus" "$TMPDIR/focus-read" || exit 1
  fi
  role=global-coordinator
  state=working
  test ! -f "$TMPDIR/resting" || state=done
  test ! -f "$TMPDIR/both" || role=coordinator,global-coordinator
  case "$1" in
    ls) if test -f "$TMPDIR/several"; then echo '{"terminals":[{"address":"t99","state":"live"},{"address":"t98","state":"live"}]}'; exit 0; fi ;;
    get) echo '{"cwd":"'"$TMPDIR"'","labels":{"role":"'"$role"'"},"address":"'"$2"'","status":{"app":"pi","state":"'"$state"'"},"foreground":{"name":"pi"},"state":"live"}'; exit 0 ;;
  esac
fi
if test -f "$TMPDIR/ended"; then
  read -r repo < "$TMPDIR/ended"
  read -r ended_ms < "$TMPDIR/ended-ms"
  case "$*" in
    'ls --all --label role=coordinator --json') echo '{"terminals":[{"address":"t37","state":"finished"},{"address":"t38","state":"finished"}]}'; exit 0 ;;
    'get t37 --json') echo '{"address":"t37","state":"finished","cwd":"'"$repo"'","labels":{"role":"coordinator"},"exit_code":143,"finished_ms":1000}'; exit 0 ;;
    'get t38 --json') code=129; test ! -f "$TMPDIR/normal" || code=0
      test ! -f "$TMPDIR/other" || repo="$TMPDIR"
      echo '{"address":"t38","state":"finished","cwd":"'"$repo"'","labels":{"role":"coordinator"},"exit_code":'"$code"',"finished_ms":'"$ended_ms"'}'; exit 0 ;;
  esac
fi
case "$1" in
ls) if test -f "$TMPDIR/parallel"; then echo '{"terminals":[{"address":"t99","state":"live"},{"address":"t55","state":"live"}]}'; elif test -f "$TMPDIR/two"; then echo '{"terminals":[{"address":"t42","state":"live"},{"address":"t43","state":"live"}]}'; elif test -f "$TMPDIR/root" && test -f "$TMPDIR/chat"; then echo '{"terminals":[{"address":"t44","state":"live"},{"address":"t42","state":"live"}]}'; elif test -f "$TMPDIR/root"; then echo '{"terminals":[{"address":"t99","state":"finished"},{"address":"t42","state":"live"}]}'; elif test -f "$TMPDIR/build"; then echo '{"terminals":[{"address":"t55","state":"live"}]}'; elif test -f "$TMPDIR/offline"; then exit 1; else echo '{"terminals":[{"address":"t99","state":"live"}]}'; fi ;;
label) echo "$*" >> "$TMPDIR/labels"; if test "$3" = role=; then touch "$TMPDIR/unlabelled-$2"; else touch "$TMPDIR/selected-$2"; fi; exec "$0" get "$2" --json ;;
get) if test -f "$TMPDIR/root"; then
  read -r root < "$TMPDIR/root"
  if test "$2" = t44; then
    echo '{"address":"t44","state":"live","cwd":"'"$root"'","labels":{"role":"owner-chat"},"status":{"app":"pi","state":"idle"}}'
    exit 0
  fi
  test "$2" = t42 || test "$2" = t43 || exit 11
  labels='{"role":"coordinator"}'
  test ! -f "$TMPDIR/unlabelled-$2" || test -f "$TMPDIR/selected-$2" || labels='{}'
  echo '{"address":"'"$2"'","state":"live","labels":'"$labels"',"foreground":{"cwd":"'"$root"'","name":"pi"},"status":{"app":"pi","state":"done"}}'
  exit 0
fi
if test "$2" = t55; then
  tickets=test-1.1
  if test -s "$TMPDIR/build"; then read -r tickets < "$TMPDIR/build"; fi
  status=null
  test ! -f "$TMPDIR/turn-ended" || status='{"state":"done"}'
  echo '{"state":"live","labels":{"ticket":"'"$tickets"'"},"status":'"$status"'}'
  exit 0
fi
test ! -f "$TMPDIR/idle" || STATUS=idle
echo '{"cwd":"'"$TMPDIR"'","labels":{},"address":"t99","name":"lead","status":{"app":"pi","state":"'"${STATUS:-working}"'"},"foreground":{"name":"pi"},"state":"live"}' ;;
send) if test -f "$TMPDIR/resume" && test -f "$TMPDIR/idle"; then
  /bin/mv "$TMPDIR/idle" "$TMPDIR/resumed" || exit 1
  if test "$4" = idle; then
    echo "refused $*" >> "$TMPDIR/messages"
    exit 10
  fi
fi
if test -f "$TMPDIR/busy"; then echo refused >> "$TMPDIR/messages"; exit 10; fi; echo "$*" >> "$TMPDIR/messages"; test ! -f "$TMPDIR/fail" || exit 1; echo '{}' ;;
esac"#].concat(),
        0o700,
    );
}

fn recording_desktop(bin: &Path) {
    stub(
        bin,
        r#"test "$*" = status || exit 1
: > "$TMPDIR/app-status"
test ! -f "$TMPDIR/app-down""#,
    );
    fs::rename(bin.join("gh"), bin.join("herdr-app")).expect("app");
}

pub(super) fn run_isolated(test: &str, case: &str, bin: &tempfile::TempDir) -> bool {
    let mut executable = env::current_exe().expect("runner");
    if test == "coordinator_controls" {
        let dir = bin.path().join("running docket");
        fs::create_dir(&dir).unwrap();
        let docket = dir.join("docket");
        fs::hard_link(&executable, &docket).unwrap();
        executable = docket;
        stub(bin.path(), "exit 1");
        fs::rename(bin.path().join("gh"), bin.path().join("docket")).unwrap();
    }
    let mut runner = if test == "scoped::decision_backlog" {
        let mut child = Command::new("/bin/sh");
        child
            .args(["-c", r#"ulimit -Sn 256 && exec "$@""#, "backlog"])
            .arg(executable);
        child
    } else {
        Command::new(executable)
    };
    if test.starts_with("steps::") {
        runner.env_clear().env("HOME", bin.path());
        if let Some(dir) = env::var_os("DOCKET_STEP_SHOTS") {
            runner.env("DOCKET_STEP_SHOTS", dir);
        }
    }
    if test.starts_with("onboarding::") {
        super::isolated_homes(&mut runner, bin.path());
    } else {
        runner.envs(super::scratch_homes(bin.path()));
    }
    runner.env_remove("HC_TERMINAL_ID");
    if test.starts_with("filing_terminal") || test == "mixed_filing_terminal" {
        runner.env("HC_TERMINAL_ID", "t99");
    } else if test == "other_filing_terminal" {
        runner.env("HC_TERMINAL_ID", "t42");
    }
    let output = runner
        .args(["--exact", case])
        .env("DOCKET_WAKE_TEST", "1")
        .env(
            "STATUS",
            if matches!(test, "pulls" | "approved_merge" | "send_back::watched") {
                "done"
            } else {
                "working"
            },
        )
        .env("HOME", bin.path())
        .env("TMPDIR", bin.path())
        .env(
            "PATH",
            env::join_paths([bin.path(), Path::new("/usr/bin")]).expect("path"),
        )
        .output()
        .expect("run");
    assert!(output.status.success(), "{output:?}");
    assert!(
        std::str::from_utf8(&output.stdout)
            .expect("test output")
            .contains("1 passed")
    );
    false
}
fn tree(dir: &Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    for entry in fs::read_dir(dir).expect("tree") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            files.extend(tree(&path));
            files.insert(path, Vec::new());
        } else {
            files.insert(path.clone(), fs::read(path).expect("read"));
        }
    }
    files
}

fn watch_shot(s: &mut Session, name: &str) {
    if let Some(dir) = env::var_os("DOCKET_WATCH_SHOTS") {
        s.save_offscreen_fixture(dir, &format!("watch-{name}"));
    }
}

fn watched_checkouts(s: &Session) {
    for name in ["gamma", "delta"] {
        let root = s.dir.path().join(name);
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .arg(&root)
                .status()
                .expect("git")
                .success()
        );
        assert!(
            Command::new("git")
                .current_dir(&root)
                .args([
                    "remote",
                    "add",
                    "origin",
                    &format!("git@github.com:demo/{name}.git")
                ])
                .status()
                .expect("remote")
                .success()
        );
        super::kit::cache_origin(&root);
    }
}

fn assert_pull_only(s: &mut Session) {
    s.app.update(|cx| {
        let targets = &cx.global::<super::Targets>().0;
        assert!(targets.contains_key("Pull requests"));
        for label in [
            "Answered",
            "Questions",
            "Work approvals",
            "Start repo coordinator + chat",
            "Use this one",
            "choose t42",
            "choose t43",
        ] {
            assert!(
                !targets.contains_key(label),
                "unexpected {label}: {:?}",
                targets.keys()
            );
        }
    });
    s.shell.update(&mut s.app, |shell, _| {
        assert!(
            shell
                .decision_transition(crate::Event::ShowGo, None)
                .is_err()
        );
    });
}

#[test]
fn watched_connections_never_offer_start_or_choice() {
    if !isolated("watched_connections_never_offer_start_or_choice") {
        return;
    }
    let mut s = Session::sized(1198., 720.);
    watched_checkouts(&s);
    let root = s.dir.path().join("gamma");
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "watch = [{root:?}]\nnotifications = false\ncoordinator_start = '/bin/false'"
    )
    .expect("write");
    stub(s.dir.path(), "echo '[]'");
    for ambiguous in [false, true] {
        if ambiguous {
            coordinator_at(&root);
            fs::File::create_new(env::temp_dir().join("two")).expect("two");
        }
        install(&mut s, Model::read(config.path()));
        s.draw();
        assert_pull_only(&mut s);
        s.shell.update(&mut s.app, |shell, _| {
            assert_eq!(shell.connection_text(&root, false), None);
            assert_eq!(shell.connection_text(&root, true), None);
        });
    }
}

#[test]
fn watched_repo_with_an_open_step_shows_only_pulls() {
    if !isolated("watched_repo_with_an_open_step_shows_only_pulls") {
        return;
    }
    let mut s = Session::sized(1198., 720.);
    watched_checkouts(&s);
    let root = s.dir.path().join("gamma");
    writeln!(
        fs::File::create_new(root.join("docket.toml")).unwrap(),
        "prefix='test'"
    )
    .unwrap();
    fs::create_dir(root.join("tickets")).unwrap();
    let steps = docket_core::steps::Steps::open(&root).unwrap();
    steps
        .create(None, "Connect the display", "I will check it", None, "t99")
        .unwrap();
    assert_eq!(steps.list().unwrap().len(), 1);
    let mut config = tempfile::NamedTempFile::new().unwrap();
    writeln!(config, "watch = [{root:?}]\nnotifications = false").unwrap();
    stub(s.dir.path(), "echo '[]'");
    let model = Model::read(config.path());
    assert!(!model.steps.contains_key(&root));
    install(&mut s, model);
    s.draw();
    assert_pull_only(&mut s);
    s.app.update(|cx| {
        let targets = &cx.global::<super::Targets>().0;
        for label in ["Your steps", "Divider"] {
            assert!(!targets.contains_key(label), "unexpected {label}");
        }
    });
    s.shell.update(&mut s.app, |shell, _| {
        assert!(
            shell
                .decision_transition(crate::Event::ShowSteps, None)
                .is_err()
        );
    });
}

#[test]
fn watch_only_startup() {
    if !isolated("watch_only_startup") {
        return;
    }
    let mut s = Session::sized(658., 720.);
    watched_checkouts(&s);
    let root = s.dir.path().join("gamma");
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "watch = ['{}']\nnotifications = false",
        root.display()
    )
    .expect("write");
    let model = Model::read(config.path());
    assert!(model.notices.is_empty(), "{:?}", model.notices);
    assert!(model.questions.is_empty());
    stub(
        s.dir.path(),
        &format!("echo '{}'", SAMPLE.replace("alpha", "gamma")),
    );
    install(&mut s, model);
    s.draw();
    assert_eq!(s.state().screen, "Pulls");
    assert_pull_only(&mut s);
    s.check_selectable("Watched for pull requests only.", "Watched");
    s.hit("Approve");
    s.draw();
    assert_eq!(s.state().pulls_by_repo[&root], 0);
    assert_eq!(messages(), "");
}

fn watch_listing(with_new_pull: bool) -> String {
    let original = SAMPLE.replace("alpha", "gamma");
    let gamma = if with_new_pull {
        let next = original
            .replace("pull/7", "pull/8")
            .replace("number\":7", "number\":8")
            .replace("Rebuild index", "Refresh daily rewards")
            .replace("test-1.1-index", "daily-rewards");
        format!(
            "{},{}",
            next.trim_end_matches(']'),
            original.trim_start_matches('[')
        )
    } else {
        original
    };
    format!(
        "case $4 in */gamma) printf '%s' '{gamma}' ;; */delta) printf '%s' '{}' ;; *) echo '[]' ;; esac",
        SAMPLE.replace("alpha", "delta")
    )
}

#[test]
fn watched_close_rechecks_pull_scope() {
    if !isolated("watched_close_rechecks_pull_scope") {
        return;
    }
    let mut s = Session::open();
    watched_checkouts(&s);
    let root = s.dir.path().join("gamma");
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "watch = [{root:?}]\nnotifications = false\ncoordinator = 't99'"
    )
    .expect("write");
    stub(s.dir.path(), &watch_listing(false));
    install(&mut s, Model::read(config.path()));
    assert_eq!(s.state().pulls_by_repo[&root], 1);
    coordinator_at(&root);
    stub(
        s.dir.path(),
        r#"case "$2" in
list) echo '[]' ;;
view) echo '{"state":"CLOSED"}' ;;
esac"#,
    );
    s.wait(120_000);
    s.shell.update(&mut s.app, crate::Shell::activate_pulls);
    s.draw();
    assert_eq!(
        messages(),
        "send --json t42 [docket] gamma #7 closed without merge\n"
    );
}

#[test]
fn watched_merge_stays_with_the_approval_recipient() {
    if !isolated("watched_merge_stays_with_the_approval_recipient") {
        return;
    }
    let mut s = Session::open();
    watched_checkouts(&s);
    let root = s.dir.path().join("gamma");
    let mut config = tempfile::NamedTempFile::new().unwrap();
    writeln!(
        config,
        "watch = [{root:?}]\nnotifications = false\ncoordinator = 't99'"
    )
    .unwrap();
    stub(s.dir.path(), &watch_listing(false));
    install(&mut s, Model::read(config.path()));
    s.hit("Approve");
    s.draw();
    let approval = messages();
    assert!(approval.contains("t99") && approval.contains("docket pull show"));
    coordinator_at(&root);
    stub(
        s.dir.path(),
        r#"case "$2" in
list) echo '[]' ;;
view) echo '{"state":"MERGED"}' ;;
esac"#,
    );
    s.wait(120_000);
    s.shell.update(&mut s.app, crate::Shell::activate_pulls);
    s.draw();
    assert_eq!(messages(), approval);
}

#[test]
fn watched_approval() {
    if !isolated("watched_approval") {
        return;
    }
    let mut s = Session::sized(1198., 720.);
    watched_checkouts(&s);
    let root = s.dir.path().join("gamma");
    let before = tree(&root);
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(config, "repos = ['{0}/alpha','{0}/beta']\nwatch = ['{0}/alpha','{0}/gamma','{0}/delta']\nnotifications = false\n[coordinators]\n'{0}/gamma' = 't99'", s.dir.path().display()).expect("write");
    let model = Model::read(config.path());
    assert_eq!(model.repos.len(), 4);
    assert!(model.repos[0].readable().is_some());
    assert!(model.repos[2].message().is_none());
    assert!(model.notices.is_empty(), "{:?}", model.notices);
    assert_eq!(
        model
            .routing
            .resolve(&root, &docket_core::herdr::snapshot()),
        docket_core::coordinator::Route::NotConfigured
    );
    stub(s.dir.path(), &watch_listing(false));
    install(&mut s, model);
    s.hit("gamma");
    assert_eq!(s.state().screen, "Pulls");
    s.hit("Approve");
    s.draw();
    assert_eq!(s.state().pulls_by_repo[&root], 0);
    assert_eq!(messages().lines().count(), 1);
    assert!(messages().contains("docket pull show https://github.com/demo/gamma/pull/7 --json"));
    assert!(s.records().iter().any(|r| matches!(&r.detail, docket_wire::Detail::NoticeSent { subject } if subject == "pull https://github.com/demo/gamma/pull/7")));
    let listing = watch_listing(true);
    for width in [658., 1198.] {
        let mut fresh = Session::sized(width, 720.);
        fresh
            .app
            .simulate_window_scale_factor_change(fresh.handle.into(), 1.);
        stub(fresh.dir.path(), &listing);
        install(&mut fresh, Model::read(config.path()));
        fresh.draw();
        fresh.shell.update(&mut fresh.app, |shell, _| {
            shell.set_split(Some(55)).expect("split");
        });
        fresh.draw();
        watch_shot(&mut fresh, &format!("strip-{width}"));
        fresh.hit("gamma");
        fresh.draw();
        assert_eq!(fresh.state().pulls_by_repo[&root], 1);
        assert_eq!(fresh.state().screen, "Pulls");
        assert_pull_only(&mut fresh);
        fresh.shell.update(&mut fresh.app, |shell, _| {
            assert_eq!(
                shell.connection_text(&root, false).as_deref(),
                Some("Coordinator: lead")
            );
            assert!(!shell.split_visible());
            assert!(!shell.tickets_visible());
            assert!(shell.set_split(Some(60)).is_err());
            assert!(shell.transition(crate::Event::ShowQuestions, None).is_err());
            assert!(shell.transition(crate::Event::ShowBacklog, None).is_err());
        });
        watch_shot(&mut fresh, &format!("selected-{width}"));
        fresh.hit("pull row");
        assert_eq!(fresh.state().screen, "PullReading");
        fresh.hit("Close");
        fresh.hit("alpha");
        fresh.shell.update(&mut fresh.app, |shell, cx| {
            shell.travel(gpui::NavigationDirection::Back, cx);
        });
        assert_eq!(fresh.state().repo.as_deref(), Some("gamma"));
        fresh.shell.update(&mut fresh.app, |shell, cx| {
            shell.travel(gpui::NavigationDirection::Forward, cx);
        });
        assert_eq!(fresh.state().repo.as_deref(), Some("alpha"));
        assert_eq!(fresh.state().split_basis_points, 5500);
        fresh.shell.update(&mut fresh.app, |shell, _| {
            assert_eq!(shell.split_visible(), width > 860.);
        });
    }
    assert_eq!(messages().lines().count(), 1);
    assert_eq!(tree(&root), before);
    watched_head_change(&mut s, &root);
    assert_eq!(tree(&root), before);
}

fn watched_head_change(s: &mut Session, root: &Path) {
    let url = "https://github.com/demo/gamma/pull/7";
    assert!(docket_core::pull::Approval::read(url).unwrap().is_none());
    let head = crate::pulls::tests::HEAD;
    let receipts = docket_core::pull::receipt::Store::local(url, root, true).unwrap();
    assert!(receipts.publish(head).is_err());
    let moved = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    stub(s.dir.path(), &watch_listing(false).replace(head, moved));
    s.hit("Refresh");
    s.draw();
    assert_eq!(s.state().pulls_by_repo[root], 1);
    assert!(s.visible("Approved at an earlier version · changed since you approved"));
    s.hit("Approve");
    s.draw();
    assert_eq!(s.state().pulls_by_repo[root], 0);
    for oid in [head, moved] {
        assert_eq!(
            receipts.check(oid),
            docket_core::pull::receipt::Verdict::OwnerApproved
        );
    }
}
fn messages() -> String {
    let path = env::temp_dir().join("messages");
    if path.exists() {
        fs::read_to_string(path).expect("messages")
    } else {
        String::new()
    }
}
fn reload(s: &mut Session, coordinator: Option<&str>) {
    let mut model = Model {
        routing: docket_core::coordinator::Config {
            repos: vec![s.dir.path().join("alpha")],
            coordinator: coordinator.map(str::to_owned),
            ..Default::default()
        },
        ..Model::default()
    };
    model.add_repo(docket_core::Repository::load(&s.dir.path().join("alpha")).expect("repo"));
    install(s, model);
}
pub(super) fn reload_override(s: &mut Session) {
    let root = s.dir.path().join("alpha");
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "repos = ['{0}']\ncoordinator = 't11'\n[coordinators]\n'{0}' = 't99'",
        root.display()
    )
    .expect("write config");
    install(s, Model::read(config.path()));
}
pub(super) fn install(s: &mut Session, mut model: Model) {
    // Dispatch fixtures need room unless testing the unset control itself.
    model.limits.global.get_or_insert(8);
    install_with_limits(s, model);
}
fn install_with_limits(s: &mut Session, mut model: Model) {
    let builds = model.refresh_routes();
    s.shell.update(&mut s.app, |shell, cx| {
        shell.set_builds(builds);
        shell.pulls.path = Some(s.dir.path().into());
        assert!(shell.install(model, Instant::now(), cx));
    });
    s.draw();
}
fn timeline_click(s: &mut Session, id: &str, action: &str) {
    let row = s.bounds(id);
    s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
        position: row.center(),
        ..Default::default()
    }));
    s.draw();
    let target = format!("{id} {action}");
    let button = s.bounds(&target);
    assert!(row.contains(&button.center()));
    assert!(button.right() <= row.right());
    let before = s.state().ticket_selection;
    s.hit(&target);
    assert_eq!(s.state().tickets, "Timeline");
    assert_eq!(s.state().ticket_selection, before);
}

fn approve_epic(root: &Path) {
    docket_core::Repository::load(root)
        .unwrap()
        .edit_go("test-1", true, Some(docket_core::Role::Owner))
        .unwrap();
}

#[test]
fn filing_terminal() {
    if !isolated("filing_terminal") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    reload_override(&mut s);
    let own = docket_core::Repository::write(&root, |repo| {
        super::proposed_task(repo, "Remember folder".into(), None)
    })
    .unwrap();
    reload_override(&mut s);
    assert_eq!(messages(), "");
    docket_core::Repository::load(&root)
        .unwrap()
        .edit_go(&own.id, true, Some(docket_core::Role::Owner))
        .unwrap();
    for _ in 0..3 {
        reload_override(&mut s);
    }
    assert!(messages().contains(&format!("t99 [docket] ready: {}", own.id)));
    assert!(!root.join(".git/docket/filers").join(own.id).exists());
}

#[test]
fn wayfinder_go_sends_no_ready_wake() {
    if !isolated("wayfinder_go_sends_no_ready_wake") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    reload_override(&mut s);
    let map = docket_core::Repository::write(&root, |repo| {
        super::proposed_task(repo, "Map research".into(), None)
    })
    .unwrap();
    let plain = docket_core::Repository::write(&root, |repo| {
        super::proposed_task(repo, "Plain build".into(), None)
    })
    .unwrap();
    let ticket = root.join("tickets").join(format!("{}.md", map.id));
    let source = fs::read_to_string(&ticket).unwrap();
    assert!(source.contains("labels: []"), "{source}");
    fs::File::create(&ticket)
        .unwrap()
        .write_all(
            source
                .replace("labels: []", "labels: [wayfinder:research]")
                .as_bytes(),
        )
        .unwrap();
    reload_override(&mut s);
    let mut repo = docket_core::Repository::load(&root).unwrap();
    repo.edit_go(&map.id, true, Some(docket_core::Role::Owner))
        .unwrap();
    repo.edit_go(&plain.id, true, Some(docket_core::Role::Owner))
        .unwrap();
    for _ in 0..3 {
        reload_override(&mut s);
    }
    // The new-ticket decision notice names every filed ticket; only ready wakes are barred.
    let ready: Vec<_> = messages()
        .lines()
        .filter(|line| line.contains("[docket] ready:"))
        .map(str::to_owned)
        .collect();
    assert!(
        ready.iter().any(|line| line.contains(&plain.id)),
        "{ready:?}"
    );
    assert!(
        ready.iter().all(|line| !line.contains(&map.id)),
        "{ready:?}"
    );
}

fn approve_while_idle() -> (Session, String) {
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    reload_override(&mut s);
    let id = docket_core::Repository::write(&root, |repo| {
        let mut ticket = repo.new_task("Remember folder".into(), None)?;
        ticket.ticket_type = docket_core::TicketType::Chore;
        ticket.body =
            "## For you\nRemember folder\n## How to check\nReopen it\n## Visual change\nNo\n"
                .into();
        Ok(ticket)
    })
    .unwrap()
    .id;
    let filer = root.join(".git/docket/filers").join(&id);
    assert_eq!(fs::read_to_string(&filer).unwrap(), "t99");
    reload_override(&mut s);
    assert!(!filer.exists());
    s.wait(180_000);
    assert_eq!(messages(), "");
    fs::File::create_new(env::temp_dir().join("idle")).unwrap();
    docket_core::Repository::load(&root)
        .unwrap()
        .edit_go(&id, true, Some(docket_core::Role::Owner))
        .unwrap();
    reload_override(&mut s);
    assert_eq!(messages(), "");
    reload_override(&mut s);
    (s, id)
}

#[test]
fn filing_terminal_idle() {
    if !isolated("filing_terminal_idle") {
        return;
    }
    let (mut s, id) = approve_while_idle();
    let line = format!("send --json --if idle t99 [docket] ready: {id}\n");
    assert_eq!(messages(), line);
    fs::remove_file(env::temp_dir().join("idle")).unwrap();
    reload_override(&mut s);
    s.wait(8000);
    assert_eq!(messages(), line);
}

#[test]
fn filing_terminal_resumes_during_send() {
    if !isolated("filing_terminal_resumes_during_send") {
        return;
    }
    fs::File::create_new(env::temp_dir().join("resume")).unwrap();
    let (mut s, id) = approve_while_idle();
    let refused = format!("refused send --json --if idle t99 [docket] ready: {id}\n");
    s.wait(900);
    assert_eq!(messages(), refused);
    s.wait(200);
    let delivered = format!("{refused}send --json --if working t99 [docket] ready: {id}\n");
    assert_eq!(messages(), delivered);
    s.wait(8000);
    assert_eq!(messages(), delivered);
}

#[test]
fn filing_terminal_builds_before_retry() {
    if !isolated("filing_terminal_builds_before_retry") {
        return;
    }
    fs::File::create_new(env::temp_dir().join("resume")).unwrap();
    let (mut s, id) = approve_while_idle();
    let refused = format!("refused send --json --if idle t99 [docket] ready: {id}\n");
    assert_eq!(messages(), refused);
    writeln!(
        fs::File::create_new(env::temp_dir().join("build")).unwrap(),
        "{id}"
    )
    .unwrap();
    fs::File::create_new(env::temp_dir().join("parallel")).unwrap();
    s.wait(1100);
    reload_override(&mut s);
    s.wait(8000);
    assert_eq!(messages(), refused);
    assert!(s.state().coordinator_warnings.is_empty());
}

#[test]
fn mixed_filing_terminal() {
    if !isolated("mixed_filing_terminal") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    reload_override(&mut s);
    let file = |title: &str| {
        docket_core::Repository::write(&root, |repo| super::proposed_task(repo, title.into(), None))
            .unwrap()
    };
    let own = file("Remember folder");
    let unknown = file("Remember tab");
    let dir = root.join(".git/docket/filers");
    let mut corrupt = tempfile::NamedTempFile::new_in(&dir).unwrap();
    corrupt.write_all(&[0xff]).unwrap();
    corrupt.persist(dir.join(&unknown.id)).unwrap();
    reload_override(&mut s);
    assert_eq!(
        messages(),
        format!(
            "send --json --if working t99 [docket] needs your decision in Go: {}\n",
            unknown.id
        )
    );
    assert!(!dir.join(own.id).exists());
    assert!(!dir.join(unknown.id).exists());
}

#[test]
fn other_filing_terminal() {
    if !isolated("other_filing_terminal") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    reload_override(&mut s);
    let other = docket_core::Repository::write(&root, |repo| {
        super::proposed_task(repo, "Remember tab".into(), None)
    })
    .unwrap();
    reload_override(&mut s);
    assert!(messages().contains(&format!(
        "t99 [docket] needs your decision in Go: {}",
        other.id
    )));
    assert!(!root.join(".git/docket/filers").join(other.id).exists());
}

#[test]
fn new_decision_batch() {
    if !isolated("new_decision_batch") {
        return;
    }
    let mut s = Session::open();
    let (tx, rx) = std::sync::mpsc::channel();
    s.shell.update(&mut s.app, |shell, _| {
        shell.alerts = crate::alerts::Alerts::new(move |notice| {
            tx.send(notice.body.clone()).unwrap();
            Ok(())
        });
    });
    reload_override(&mut s);
    let root = s.dir.path().join("alpha");
    for title in ["Remember folder", "Remember tab"] {
        docket_core::Repository::write(&root, |repo| {
            super::proposed_task(repo, title.into(), None)
        })
        .unwrap();
    }
    assert!(!root.join(".git/docket/filers").exists());
    reload_override(&mut s);
    reload_override(&mut s);
    assert_eq!(
        rx.try_iter().collect::<Vec<_>>(),
        ["2 new tickets need your decision in Work approvals"]
    );
    let ids = docket_core::Repository::load(&root)
        .unwrap()
        .new_tickets()
        .iter()
        .map(|t| t.id.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(
        messages(),
        format!("send --json --if working t99 [docket] needs your decision in Go: {ids}\n")
    );
}

#[test]
fn triage() {
    if !isolated("triage") {
        return;
    }
    let mut s = Session::open();
    approve_epic(&s.dir.path().join("alpha"));
    fs::OpenOptions::new()
        .append(true)
        .open(s.dir.path().join("alpha/tickets/test-1.md"))
        .expect("parent")
        .write_all(b"\n## Notes\n- 2026-12-12 owner: still wanted\n")
        .expect("note");
    reload_override(&mut s);
    s.hit("Timeline");
    let path = s.dir.path().join("alpha/tickets/test-1.1.md");
    let ticket = || fs::read_to_string(&path).expect("ticket");
    let original = ticket();
    timeline_click(&mut s, "test-1", "Close as stale");
    timeline_click(&mut s, "test-1", "Confirm close");
    timeline_click(&mut s, "test-1", "Dismiss");
    assert_eq!(
        messages(),
        "send --json --if working t99 [docket] ready: test-1.1\n"
    );
    assert!(
        fs::read_to_string(s.dir.path().join("alpha/tickets/test-1.md"))
            .expect("parent")
            .contains("status: open")
    );
    for (label, action, expected) in [
        ("Still wanted", "still-wanted", "owner: still wanted"),
        ("Move to Backlog", "park", "status: deferred"),
        ("Close as stale", "close-stale", "close_reason: \"stale\""),
    ] {
        timeline_click(&mut s, "test-1.1", label);
        if action == "park" {
            assert_eq!(ticket(), original);
            timeline_click(&mut s, "test-1.1", "Park");
        }
        if action == "close-stale" {
            assert_eq!(ticket(), original);
            timeline_click(&mut s, "test-1.1", "Confirm close");
        }
        assert!(ticket().contains(expected), "{action}: {}", ticket());
        reload_override(&mut s);
        assert_eq!(
            messages()
                .lines()
                .filter(|l| *l
                    == format!("send --json --if working t99 [docket] triage: test-1.1 {action}"))
                .count(),
            1
        );
        let track = s.bounds("test-1.1 track");
        let undo = s.bounds("test-1.1 Undo");
        assert!(undo.top() > track.bottom());
        timeline_click(&mut s, "test-1.1", "Undo");
        assert_eq!(ticket(), original);
        reload_override(&mut s);
    }
    assert_eq!(
        messages().lines().filter(|l| l.contains("triage:")).count(),
        6
    );
    assert_eq!(
        messages()
            .lines()
            .filter(|l| l.ends_with("test-1.1 undo"))
            .count(),
        3
    );
}

#[test]
fn triage_build_refusal() {
    if !isolated("triage_build_refusal") {
        return;
    }
    for live in [false, true] {
        let mut s = Session::open();
        let root = s.dir.path().join("alpha");
        approve_epic(&root);
        if live {
            fs::File::create_new(env::temp_dir().join("build")).expect("live build");
        } else {
            fs::File::create_new(env::temp_dir().join("offline")).expect("offline");
            docket_core::Repository::write(&root, |repo| {
                let mut ticket = repo.get("test-1.1").expect("child").clone();
                ticket.transition(docket_core::status::Event::Start, "");
                Ok(ticket)
            })
            .expect("start");
        }
        reload_override(&mut s);
        let path = root.join("tickets/test-1.1.md");
        let before = fs::read(&path).expect("before");
        s.hit("Timeline");
        timeline_click(&mut s, "test-1.1", "Close as stale");
        timeline_click(&mut s, "test-1.1", "Confirm close");
        timeline_click(&mut s, "test-1.1", "Dismiss");
        assert_eq!(fs::read(&path).expect("after"), before);
        assert_eq!(messages(), "");
    }
}

#[test]
fn triage_stale_claim() {
    if !isolated("triage_stale_claim") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    docket_core::Repository::write(&root, |repo| {
        let mut ticket = repo.get("test-1.1").expect("child").clone();
        ticket.transition(docket_core::status::Event::Start, "");
        Ok(ticket)
    })
    .expect("claim");
    reload_override(&mut s);
    s.shell.update(&mut s.app, |shell, _| {
        shell.live = Some(std::collections::BTreeSet::new());
    });
    s.hit("Timeline");
    timeline_click(&mut s, "test-1.1", "Close as stale");
    timeline_click(&mut s, "test-1.1", "Confirm close");
    assert!(
        fs::read_to_string(root.join("tickets/test-1.1.md"))
            .expect("ticket")
            .contains("close_reason: \"stale\"")
    );
    assert_eq!(
        messages(),
        "send --json --if working t99 [docket] triage: test-1.1 close-stale\n"
    );
}

#[test]
fn triage_stays_in_its_checkout_and_leaves_the_reader_alone() {
    for width in [548., 1198., 1400.] {
        let mut s = Session::sized(width, 689.);
        approve_epic(&s.dir.path().join("alpha"));
        s.hit("Timeline");
        if width > 860. {
            s.hit("test-1");
            assert_eq!(s.state().decisions, "Ticket");
        }
        timeline_click(&mut s, "test-1.1", "Still wanted");
        s.bounds("test-1.1 Undo");
        s.hit("beta");
        s.bounds("test-1.1 Still wanted");
        s.hit("alpha");
        timeline_click(&mut s, "test-1.1", "Undo");
        s.bounds("test-1.1 Still wanted");
    }
}

#[test]
fn timeline_tab_order_at_both_widths() {
    for width in [1198., 658.] {
        let mut s = Session::sized(width, 897.);
        s.hit("Timeline");
        s.draw();
        check_timeline_tabs(&mut s);
    }
}

fn check_timeline_tabs(s: &mut Session) {
    for id in ["test-1", "test-1.1"] {
        let title = s.bounds(&format!("{id} title"));
        for label in [
            "Still wanted",
            "Move to Backlog",
            "Close as stale",
            "Copy number",
        ] {
            s.list_key("tab");
            s.draw();
            s.bounds(&format!("Tooltip {label}"));
            // Focus reveals the actions in reserved space: the title does not move.
            let shown = s.bounds(&format!("{id} title"));
            assert_eq!(shown, title);
            for action in ["Still wanted", "Move to Backlog", "Close as stale"] {
                assert!(s.bounds(&format!("{id} {action}")).left() > shown.right());
            }
        }
    }
}

#[test]
fn timeline_tab_after_switch() {
    let mut s = Session::sized(1198., 897.);
    for tab in ["List", "Graph", "Backlog tab"] {
        s.hit(tab);
        s.draw();
        s.hit("Timeline");
        s.draw();
        check_timeline_tabs(&mut s);
    }
}

#[test]
fn timeline_tab_after_resize() {
    let mut s = Session::sized(658., 897.);
    s.hit("Timeline");
    s.draw();
    assert!(!s.visible("Divider"));
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            w.resize(gpui::size(gpui::px(1198.), gpui::px(897.)));
            w.bounds_changed(cx);
        })
        .unwrap();
    s.draw();
    let x = s.bounds("Divider").center().x;
    check_timeline_tabs(&mut s);
    s.list_key("f6");
    s.list_key("left");
    assert_eq!(s.bounds("Divider").center().x, x - gpui::px(10.));
}

#[test]
fn triage_tab_order() {
    let mut s = Session::sized(520., 620.);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.navigate(crate::Event::ShowTimeline, cx);
    });
    s.draw();
    let row = s.bounds("test-1");
    for label in [
        "Still wanted",
        "Move to Backlog",
        "Close as stale",
        "Copy number",
    ] {
        s.list_key("tab");
        s.draw();
        assert_eq!(row, s.bounds("test-1"));
        let tip = s.bounds(&format!("Tooltip {label}"));
        let track = s.bounds("test-1 track");
        assert!(
            tip.bottom() <= track.top() || tip.right() <= track.left(),
            "{label} {tip:?} {track:?}"
        );
    }
}

#[test]
fn narrow_triage() {
    let mut s = Session::sized(520., 620.);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.navigate(crate::Event::ShowTimeline, cx);
    });
    s.draw();
    s.list_key("tab");
    s.draw();
    s.list_key("enter");
    s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").expect("key"),
    }));
    s.draw();
    assert!(
        fs::read_to_string(s.dir.path().join("alpha/tickets/test-1.md"))
            .expect("parent")
            .contains("owner: still wanted")
    );
}

#[test]
fn advisory_wake() {
    if !isolated("advisory_wake") {
        return;
    }
    let mut s = Session::open();
    writeln!(
        fs::File::create_new(s.dir.path().join("alpha/docket.toml")).unwrap(),
        "prefix = 'test'\nadvisory_checks = ['mac','docs']"
    )
    .unwrap();
    let first = SAMPLE.replace("Tests", "mac").replace("SUCCESS", "FAILURE");
    stub(s.dir.path(), &format!("echo '{first}'"));
    reload_override(&mut s);
    for json in [
        &first,
        &first.replace("mac", "docs"),
        &first.replace("abcdef12", "12345678"),
    ] {
        stub(s.dir.path(), &format!("echo '{json}'"));
        s.wait(120_000);
        s.shell.update(&mut s.app, crate::Shell::activate_pulls);
        s.draw();
    }
    let log = messages();
    assert_eq!(log.matches("advisory check mac failed").count(), 2, "{log}");
    assert_eq!(log.matches("advisory check docs failed").count(), 1);
    assert!(
        log.contains(super::ALPHA_PULL)
            && log.contains(super::HEAD)
            && log.contains("File a ticket")
    );
}

#[test]
fn pulls() {
    if !isolated("pulls") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    reload_override(&mut s);
    let refresh = |s: &mut Session, body: &str| {
        stub(s.dir.path(), body);
        s.wait(120_000);
        s.shell.update(&mut s.app, crate::Shell::activate_pulls);
        s.draw();
    };
    refresh(&mut s, "exit 1");
    assert_eq!(messages(), "");
    let gone = r#"case "$2" in
list) echo '[]' ;;
view) echo "$*" >> "$TMPDIR/checks"; echo '{"state":"MERGED"}' ;;
esac"#;
    refresh(&mut s, gone);
    refresh(&mut s, gone);
    assert_eq!(messages(), "");
    refresh(
        &mut s,
        &format!(
            "echo '{}'",
            SAMPLE
                .replace("/7\"", "/8\"")
                .replace("number\":7", "number\":8")
        ),
    );
    refresh(&mut s, &gone.replace("MERGED", "CLOSED"));
    assert_eq!(
        messages(),
        "send --json t99 [docket] alpha #8 closed without merge\n"
    );
    assert_eq!(
        fs::read_to_string(env::temp_dir().join("checks"))
            .expect("checks")
            .lines()
            .count(),
        2
    );
}
#[test]
fn pull_refresh_records_pin_changes_without_reading_capacity() {
    #[derive(serde::Deserialize)]
    struct Pin {
        pull: String,
        head: String,
        target: String,
        base: String,
    }
    if !isolated("pull_refresh_records_pin_changes_without_reading_capacity") {
        return;
    }
    let mut s = Session::open();
    let base = "b".repeat(40);
    let next_head = "c".repeat(40);
    let next_base = "d".repeat(40);
    let first = SAMPLE.replace(
        "\"baseRefName\":\"main\"",
        &format!("\"baseRefName\":\"main\",\"baseRefOid\":\"{base}\",\"isCrossRepository\":false"),
    );
    stub(s.dir.path(), &format!("echo '{first}'"));
    reload_override(&mut s);
    let moved = first
        .replace(super::HEAD, &next_head)
        .replace(&base, &next_base)
        .replace("\"main\"", "\"release\"");
    stub(s.dir.path(), &format!("echo '{moved}'"));
    s.wait(120_000);
    s.shell.update(&mut s.app, crate::Shell::activate_pulls);
    s.draw();

    let data = docket_platform::data_dir().expect("isolated data");
    let rows = fs::read_to_string(data.join("pull-observations/demo/alpha/7.jsonl"))
        .expect("observed listing pins");
    let pins: Vec<Pin> = rows
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let expected = [
        (super::HEAD, "main", base.as_str()),
        (next_head.as_str(), "release", next_base.as_str()),
    ];
    assert_eq!(pins.len(), expected.len(), "{rows}");
    for (pin, (head, target, base)) in pins.iter().zip(expected) {
        assert_eq!(pin.pull, "https://github.com/demo/alpha/pull/7");
        assert_eq!(pin.head, head);
        assert_eq!(pin.target, target);
        assert_eq!(pin.base, base);
    }
    assert!(!data.join("wait-history.jsonl").exists());
}

#[test]
fn held_merge() {
    enum Timing {
        MergeFirst,
        RetireFirst,
        OpenAgain,
    }
    use Timing::{MergeFirst, OpenAgain, RetireFirst};
    if !isolated("held_merge") {
        return;
    }
    let url = "https://github.com/demo/alpha/pull/7";
    for (by, waits_on, timing, expected) in [
        ("t42", url, MergeFirst, 1),
        ("t99", "https://github.com/demo/alpha/pull/8", MergeFirst, 1),
        ("t99", url, MergeFirst, 0),
        ("t42", url, RetireFirst, 1),
        ("t99", url, RetireFirst, 0),
        ("t99", url, OpenAgain, 1),
    ] {
        let mut s = Session::open();
        let root = s.dir.path().join("alpha");
        docket_core::Repository::load(&root)
            .unwrap()
            .edit_go("test-1.1", true, Some(docket_core::Role::Owner))
            .unwrap();
        docket_core::Repository::load(&root)
            .unwrap()
            .hold("test-1.1", "Await merge", waits_on, by, &[])
            .unwrap();
        stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
        reload_override(&mut s);
        s.draw();
        s.reveal("Pull requests", "›");
        s.hit("Pull requests");
        s.draw();
        let merged =
            "case \"$2\" in list) echo '[]' ;; view) echo '{\"state\":\"MERGED\"}' ;; esac";
        if matches!(timing, MergeFirst) {
            stub(s.dir.path(), merged);
        }
        let before = messages();
        s.hit("Approve");
        s.draw();
        let refresh = |s: &mut Session| {
            s.wait(120_000);
            s.shell.update(&mut s.app, crate::Shell::activate_pulls);
            s.draw();
        };
        if matches!(timing, RetireFirst) {
            stub(s.dir.path(), merged);
        }

        docket_core::Repository::load(&root)
            .unwrap()
            .release("test-1.1")
            .unwrap();
        close(&root, "test-1.1");
        if matches!(timing, OpenAgain) {
            // A successful open listing without the hold replaces the snapshot.
            refresh(&mut s);
            stub(s.dir.path(), merged);
        }
        refresh(&mut s);
        let all = messages();
        let sent = all.strip_prefix(&before).unwrap();
        assert_eq!(sent.matches("[docket pull] Approved.").count(), 1, "{sent}");
        assert_eq!(
            sent.matches("[docket] alpha #7 is merged.").count(),
            expected,
            "{sent}"
        );
    }
}

#[test]
fn approved_merge() {
    if !isolated("approved_merge") {
        return;
    }
    let mut s = Session::open();
    let _question = s.ask(None);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    reload_override(&mut s);
    s.draw();
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s.draw();
    let gone = r#"case "$2" in
list) echo '[]' ;;
view) echo '{"state":"MERGED"}' ;;
esac"#;
    stub(s.dir.path(), gone);
    s.hit("Approve");
    s.draw();
    let first = messages();
    assert_eq!(
        first.matches("[docket] alpha #7 is merged.").count(),
        1,
        "{first}"
    );
    for body in [&format!("echo '{SAMPLE}'"), gone] {
        stub(s.dir.path(), body);
        s.wait(120_000);
        s.shell.update(&mut s.app, crate::Shell::activate_pulls);
        s.draw();
    }
    let sent = messages();
    assert_eq!(sent.matches("[docket pull] Approved.").count(), 1, "{sent}");
    assert_eq!(
        sent.matches("[docket] alpha #7 is merged.").count(),
        1,
        "{sent}"
    );
    assert_eq!(sent.lines().count(), 2);
}

#[test]
fn epic() {
    if !isolated("epic") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .expect("git")
            .success()
    );
    let mut repo = docket_core::Repository::load(&root).expect("repo");
    repo.edit_go("test-1", true, Some(docket_core::Role::Owner))
        .expect("approve epic");
    s.shell.update(&mut s.app, |shell, _| shell.model = None);
    reload_override(&mut s);
    assert_eq!(messages(), "");
    for id in ["test-1.2", "test-1.3"] {
        docket_core::Repository::write(&root, |repo| {
            let mut ticket = repo.get("test-1.1").expect("child").clone();
            ticket.id = id.into();
            Ok(ticket)
        })
        .expect("add child");
    }
    reload_override(&mut s);
    assert_eq!(messages(), "");
    reload_override(&mut s);
    assert_eq!(
        messages(),
        "send --json --if working t99 [docket] ready: test-1.2 test-1.3\n"
    );
}

fn batch_records(s: &mut Session) -> Vec<String> {
    s.records()
        .into_iter()
        .filter_map(|r| {
            use docket_wire::{BatchScope, Detail};
            if let Detail::BatchGo {
                scope: BatchScope::Epic,
                ..
            } = &r.detail
            {
                assert_eq!(r.epic.as_deref(), Some("test-1"));
            }
            matches!(r.detail, Detail::BatchGo { .. } | Detail::BatchUndo { .. })
                .then(|| serde_json::to_string(&r.detail).expect("detail"))
        })
        .collect()
}

fn preview_all(s: &mut Session) {
    let position = s.shell.update(&mut s.app, |shell, _| {
        *shell
            .graph
            .graph_targets
            .get("All epics · Approve 2")
            .expect("batch button")
    });
    s.dispatch(super::PlatformInput::MouseMove(super::MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.draw();
    assert_eq!(batch_records(s), Vec::<String>::new());
}

#[test]
fn history_restores_map_scroll_and_graph_camera() {
    use gpui::NavigationDirection::{Back, Forward};
    if !isolated("history_restores_map_scroll_and_graph_camera") {
        return;
    }
    let mut s = board_fixture(1198., 20);
    s.hit("Cross-blocked");
    s.hit("tile-test-2");
    assert_eq!(s.state().epic.as_deref(), Some("test-2"));
    s.side(Back);
    assert_eq!(s.state().graph_mode.as_deref(), Some("map"));
    s.side(Forward);
    assert_eq!(s.state().epic.as_deref(), Some("test-2"));
    s.graph();
    assert_eq!(s.state().epic.as_deref(), Some("test-2"));
    s.hit("Epic map");
    s.hit("All");
    let visits = s.state().history_length;
    let offset = wheel_map(&mut s);
    let tile = (5..=20)
        .find(|i| {
            let y = s.bounds(&format!("tile-test-{i}")).center().y;
            y > gpui::px(310.) && y < gpui::px(500.)
        })
        .expect("visible tile");
    s.hit(&format!("tile-test-{tile}"));
    let fit = s.state().zoom;
    s.wheel(210.);
    s.draw();
    let focused = s.state();
    assert_ne!(focused.zoom, fit);
    assert_eq!(focused.history_length, visits.saturating_add(1));
    s.hit("Next epic");
    let next = s.state().epic;
    assert_ne!(next, focused.epic);
    s.side(Back);
    assert_eq!(s.state().epic, focused.epic);
    assert_eq!(s.state().zoom, focused.zoom);
    assert_eq!(s.state().pan, focused.pan);
    s.side(Back);
    assert_eq!(s.state().map_scroll, Some(offset));
    s.side(Forward);
    assert_eq!(s.state().zoom, focused.zoom);
    s.side(Forward);
    assert_eq!(s.state().epic, next);
}

#[test]
fn graph_first_history() {
    use gpui::NavigationDirection::{Back, Forward};
    if !isolated("graph_first_history") {
        return;
    }
    let mut s = board_fixture(1198., 5);
    let start = s.state().history_position;
    s.graph();
    let first = s.state();
    assert_eq!(first.history_position, start.saturating_add(1));
    assert_eq!(first.epic.as_deref(), Some("test-1"));
    s.graph();
    assert_eq!(s.state().history_length, first.history_length);
    s.wheel(210.);
    s.draw();
    let zoom = s.state().zoom;
    assert_ne!(zoom, first.zoom);
    s.hit("Epic map");
    let map = s.state();
    assert_eq!(map.history_position, start.saturating_add(2));
    s.side(Back);
    assert_eq!(s.state().epic, first.epic);
    s.graph();
    s.side(Forward);
    assert_eq!(s.state().graph_mode.as_deref(), Some("map"));
    s.list_key("escape");
    assert_eq!(s.state().epic, first.epic);
    assert_eq!(s.state().history_position, start.saturating_add(3));
    s.side(Back);
    assert_eq!(s.state().graph_mode.as_deref(), Some("map"));
    s.hit("tile-test-2");
    assert_eq!(s.state().epic.as_deref(), Some("test-2"));
    s.side(Back);
    s.list_key("escape");
    assert_eq!(s.state().epic, first.epic);
    assert_eq!(s.state().zoom, zoom);
    s.side(Forward);
    assert_eq!(s.state().epic, first.epic);
    s.hit("Board");
    assert_eq!(s.state().graph_mode.as_deref(), Some("map"));
}

#[test]
fn graph_first() {
    if !isolated("graph_first") {
        return;
    }
    for width in [658., 1198.] {
        let mut s = board_fixture(width, 5);
        let tickets = s.dir.path().join("alpha/tickets");
        let first = fs::read_to_string(tickets.join("test-1.1.md")).expect("task");
        let second = first
            .replace("test-1.1", "test-1.2")
            .replace("blocked_by: []", "blocked_by: [\"test-1.1\"]");
        fs::File::create_new(tickets.join("test-1.2.md"))
            .unwrap()
            .write_all(second.as_bytes())
            .unwrap();
        reload_override(&mut s);
        s.graph();
        if let Some(dir) = env::var_os("DOCKET_GRAPH_SHOTS") {
            s.save_offscreen_fixture(dir, &format!("graph-{width}"));
        }
        assert_eq!(s.state().epic.as_deref(), Some("test-1"));
        assert!(s.visible("test-1.1") && s.visible("test-1.2"));
        assert!(s.shell.update(&mut s.app, |shell, _| {
            shell.graph.has_edge("test-1.1", "test-1.2")
        }));
        s.hit("Epic map");
        s.hit("tile-test-2");
        let fit = s.state().zoom;
        s.wheel(210.);
        s.draw();
        let before = s.state();
        assert_eq!(before.epic.as_deref(), Some("test-2"));
        assert_ne!(before.zoom, fit);
        s.graph();
        assert_eq!(s.state().epic, before.epic);
        assert_eq!(s.state().zoom, before.zoom);
        s.hit("Epic map");
        s.list_key("escape");
        assert_eq!(s.state().epic, before.epic);
        assert_eq!(s.state().zoom, before.zoom);
        assert_eq!(s.state().pan, before.pan);
        s.hit("Epic map");
        s.hit("Board");
        assert!(s.visible("tile-test-2"));
        s.graph();
        assert_eq!(s.state().epic, before.epic);
        assert_eq!(s.state().zoom, before.zoom);
    }
}

fn finish_graph_child(s: &mut Session, epic: &str) {
    let tickets = s.dir.path().join("alpha/tickets");
    let done = fs::read_to_string(tickets.join("test-4.1.md")).expect("finished child");
    fs::File::create(tickets.join(format!("{epic}.1.md")))
        .expect("child")
        .write_all(done.replace("test-4", epic).as_bytes())
        .expect("finish");
    reload_override(s);
}

#[test]
fn graph_arrows_count_only_reachable_epics() {
    if !isolated("graph_arrows_count_only_reachable_epics") {
        return;
    }
    let mut s = board_fixture(1198., 6);
    finish_graph_child(&mut s, "test-6");
    s.graph();
    let first = s.visible("1 of 2");
    s.hit("1 of 2");
    for i in 1..=6 {
        assert_eq!(s.visible(&format!("Jump to test-{i}")), matches!(i, 1 | 5));
    }
    s.list_key("escape");
    let mut reached = vec![s.state().epic];
    for _ in 0..6 {
        s.hit("Next epic");
        let epic = s.state().epic;
        if reached.last() == Some(&epic) {
            break;
        }
        reached.push(epic);
    }
    assert_eq!(reached, [Some("test-1".into()), Some("test-5".into())]);
    assert!(s.visible(&format!("2 of {}", reached.len())));
    assert!(first);
    s.hit("Epic map");
    s.hit("Active");
    for i in 1..=6 {
        assert_eq!(s.visible(&format!("tile-test-{i}")), matches!(i, 1 | 5));
    }
}

#[test]
fn graph_arrows_stop_at_category_ends() {
    if !isolated("graph_arrows_stop_at_category_ends") {
        return;
    }
    for width in [658., 1198.] {
        let mut s = map_fixture(width, 5);
        s.hit("Active");
        s.hit("tile-test-1");
        for (id, arrow, key) in [
            ("test-1", "Previous epic", "left"),
            ("test-5", "Next epic", "right"),
        ] {
            let before = s.state();
            assert_eq!(before.epic.as_deref(), Some(id));
            s.hit(arrow);
            s.list_key(key);
            assert_eq!(s.state().epic, before.epic);
            assert_eq!(s.state().history_length, before.history_length);
            if let Some(dir) = env::var_os("DOCKET_ARROW_SHOTS") {
                s.save_offscreen_fixture(dir, &format!("{width}-{id}"));
            }
            if id == "test-1" {
                s.list_key("right");
            }
        }
        s.hit("Previous epic");
        assert_eq!(s.state().epic.as_deref(), Some("test-1"));
        s.hit("Epic map");
        s.hit("All");
        s.hit("tile-test-2");
        s.hit("1 of 1");
        assert!(s.visible("Only epic in this category"));
        s.list_key("escape");
        for arrow in ["Previous epic", "Next epic"] {
            s.hit(arrow);
            assert_eq!(s.state().epic.as_deref(), Some("test-2"));
        }
    }
}

#[test]
fn graph_arrows_follow_the_open_epic_after_it_finishes() {
    if !isolated("graph_arrows_follow_the_open_epic_after_it_finishes") {
        return;
    }
    let mut s = board_fixture(1198., 5);
    add_map_blockers(&mut s);
    s.hit("Project picker");
    s.hit("All projects");
    s.graph();
    assert!(s.state().all_projects);
    s.hit("tile-test-5");
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    s.hit("Next epic");
    assert_eq!(s.state().epic.as_deref(), Some("test-5"));
    s.hit("Previous epic");
    assert_eq!(s.state().epic.as_deref(), Some("test-1"));
    finish_graph_child(&mut s, "test-1");
    assert_eq!(s.state().epic.as_deref(), Some("test-1"));
    s.hit("Next epic");
    assert_eq!(s.state().epic.as_deref(), Some("test-4"));
    s.list_key("left");
    assert_eq!(s.state().epic.as_deref(), Some("test-1"));
}

#[test]
fn epic_map() {
    if !isolated("epic_map") {
        return;
    }
    for width in [1198., 658., 480.] {
        for count in [1, 2] {
            let mut small = map_fixture(width, count);
            assert_eq!(small.state().graph_mode.as_deref(), Some("focus"));
            assert_eq!(small.state().epic.as_deref(), Some("test-1"));
            small.hit("Epic map");
            small.hit(&format!("tile-test-{count}"));
            assert_eq!(small.state().epic, Some(format!("test-{count}")));
            small.list_key("escape");
            assert_eq!(small.state().graph_mode.as_deref(), Some("map"));
            small.hit("Active");
            resume_graph(&mut small);
            small.graph();
            assert_reset(&mut small);
        }
        let mut s = map_fixture(width, 20);
        let root = s.dir.path().join("alpha");
        check_map(&mut s);
        s.click_graph("Approve 17");
        verify_map_batch(&root, &mut s);
        // Undo parks the 17 tasks, so the Active map no longer scrolls.
        assert_eq!(s.state().backlog_by_repo[&root], 18);
        let mut active = map_fixture(width, 20);
        active.hit("Active");
        scroll_map(&mut active);
    }
}

#[test]
fn board_map() {
    if !isolated("board_map") {
        return;
    }
    for width in [1198., 658., 480.] {
        let mut s = board_fixture(width, 20);
        assert_reset(&mut s);
        for i in 1..=20 {
            assert!(s.visible(&format!("tile-test-{i}")), "{width} {i}");
        }
        for (label, id) in [
            ("Active", 1),
            ("Cross-blocked", 2),
            ("Idle", 3),
            ("Finished", 4),
            ("All", 1),
        ] {
            s.hit(label);
            assert_eq!(s.state().graph_filter, Some(label.to_ascii_lowercase()));
            assert!(s.visible(&format!("tile-test-{id}")));
            assert_eq!(
                s.visible("tile-test-2"),
                matches!(label, "All" | "Cross-blocked")
            );
        }
        // All has enough rows for this offset in both tile layouts.
        let offset = wheel_map(&mut s);
        s.graph();
        s.hit("Epic map");
        assert_eq!(s.state().map_scroll, Some(offset));
        s.hit("Board");
        assert_eq!(s.state().map_scroll, Some(offset));
        // Graph's shorter rows may hit the bottom before Board does. That
        // layout clamp must not overwrite the owner's position on return.
        s.hit("Active");
        let offset = wheel_map(&mut s);
        s.graph();
        s.hit("Epic map");
        s.hit("Board");
        assert_eq!(s.state().map_scroll, Some(offset));
        s.hit("Cross-blocked");
        s.graph();
        assert_eq!(s.state().graph_filter.as_deref(), Some("cross-blocked"));
        s.hit("Board");
        s.hit("tile-test-2");
        assert_eq!(s.state().epic.as_deref(), Some("test-2"));
        s.hit("Blocked only");
        assert!(s.visible("test-2.1"));
        s.hit("Blocked only");
        s.graph();
        assert_eq!(s.state().epic.as_deref(), Some("test-2"));
        s.hit("Board");
        assert!(s.visible("test-2.1"));
        s.list_key("escape");
        assert_eq!(s.state().graph_filter.as_deref(), Some("cross-blocked"));
        s.list_key("tab");
        s.list_key("enter");
        assert_eq!(s.state().epic.as_deref(), Some("test-2"));
        s.hit("Epic map");
        s.hit("List");
        reload_override(&mut s);
        s.hit("Board");
        assert_eq!(s.state().graph_filter.as_deref(), Some("cross-blocked"));
        s.hit("Board");
        assert_reset(&mut s);
        for n in [1, 2] {
            let mut small = board_fixture(width, n);
            assert!(small.visible("test-1.1"));
            assert_eq!(small.visible("test-2.1"), n == 2);
            small.hit("Board");
            assert_reset(&mut small);
            small.hit("tile-test-1");
            assert!(!small.visible("test-2.1"));
        }
    }
}

fn add_unassigned_board_task(tickets: &Path) {
    let task = fs::read_to_string(tickets.join("test-1.1.md")).expect("task");
    fs::File::create_new(tickets.join("test-5.md"))
        .expect("unassigned ticket")
        .write_all(
            task.replace("test-1.1", "test-5")
                .replace("parent: test-1", "parent: null")
                .as_bytes(),
        )
        .expect("unassigned task");
}

#[test]
fn board_section_headings_share_the_outer_left_edge() {
    for width in [658., 1198.] {
        let mut s = board_fixture(width, 4);
        add_unassigned_board_task(&s.dir.path().join("alpha/tickets"));
        reload_override(&mut s);
        s.hit("Board");
        s.hit("All");
        s.draw();
        // The probe is inside the All chip's 1 px border.
        let left = s.bounds("All").left() - gpui::px(1.);
        let headings = [
            "Active",
            "Cross-blocked",
            "Idle",
            "Finished",
            "Outside epics",
        ];
        let edges = headings.map(|name| s.bounds(&format!("Board heading {name}")).left());
        assert_eq!(edges, [left; 5], "{width}px: {headings:?}");
    }
}

#[test]
fn board_finished_and_unassigned() {
    if !isolated("board_finished_and_unassigned") {
        return;
    }
    let mut s = board_fixture(658., 4);
    let tickets = s.dir.path().join("alpha/tickets");
    let template = fs::read_to_string(tickets.join("test-4.1.md")).expect("done");
    for i in 2..=6 {
        fs::File::create_new(tickets.join(format!("test-4.{i}.md")))
            .expect("ticket")
            .write_all(
                template
                    .replace("test-4.1", &format!("test-4.{i}"))
                    .as_bytes(),
            )
            .expect("task");
    }
    add_unassigned_board_task(&tickets);
    reload_override(&mut s);
    s.graph();
    s.hit("Epic map");
    s.hit("tile-test-2");
    let last = s.state().epic;
    assert_ne!(last.as_deref(), Some("test-1"));
    s.hit("Board");
    s.hit("Active");
    s.hit("tile-@none");
    assert!(s.visible("test-5"));
    assert!(!s.visible("test-1.1"));
    s.graph();
    assert_eq!(s.state().epic, last);
    s.side(gpui::NavigationDirection::Back);
    assert!(s.visible("test-5"));
    s.graph();
    assert_eq!(s.state().epic, last);
    s.hit("Board");
    s.hit("Finished");
    s.hit("tile-test-4");
    assert!(!s.visible("View all"));
    s.hit("Show Done");
    s.hit("View all");
    assert_eq!(s.state().screen, "List");
    s.shell.update(&mut s.app, |shell, _| {
        assert!(!shell.list_contains("test-1.1"));
        for i in 1..=6 {
            assert!(shell.list_contains(&format!("test-4.{i}")));
        }
    });
    s.hit("Board");
    assert_eq!(s.state().epic.as_deref(), Some("test-4"));
    assert!(s.visible("View all"));
}

#[test]
fn board_after_graph_link() {
    if !isolated("board_after_graph_link") {
        return;
    }
    for width in [1198., 658.] {
        let mut s = map_fixture(width, 5);
        s.hit("needs-test-2-test-1.1");
        s.hit("Board");
        assert_eq!(s.state().graph_highlight.as_deref(), Some("test-1"));
        assert!(s.visible("tile-test-1"));
        assert!(!s.visible("needs-test-2-test-1.1"));
        assert!(!s.visible("graph-back"));
        s.graph();
        s.hit("graph-back");
        assert_eq!(s.state().graph_highlight.as_deref(), Some("test-2"));
        s.hit("Cross-blocked");
        s.hit("needs-test-2-test-1.1");
        s.hit("Board");
        assert_eq!(s.state().epic.as_deref(), Some("test-1"));
        assert!(s.visible("test-1.1"));
        assert!(!s.visible("test-2.1"));
        s.graph();
        s.list_key("escape");
        assert_eq!(s.state().graph_highlight.as_deref(), Some("test-2"));
        s.hit("needs-test-2-test-1.1");
        s.hit("Board");
        s.list_key("escape");
        assert!(s.visible("tile-test-2"));
        s.graph();
        assert!(!s.visible("graph-back"));
        assert_eq!(s.state().graph_filter.as_deref(), Some("cross-blocked"));
    }
}

#[test]
fn epic_links() {
    if !isolated("epic_links") {
        return;
    }
    for width in [1198., 658.] {
        let mut s = map_fixture(width, 5);
        s.hit("needs-test-2-test-1.1");
        assert_eq!(s.state().graph_highlight.as_deref(), Some("test-1"));
        s.list_key("escape");
        assert_eq!(s.state().graph_highlight.as_deref(), Some("test-2"));
        add_map_blockers(&mut s);
        s.hit("Cross-blocked");
        assert!(!s.visible("needs-test-2-port-1"));
        s.hit("more-test-2");
        s.hit("needs-test-2-port-1");
        assert_eq!(s.state().repo.as_deref(), Some("alpha"));
        assert_eq!(s.state().graph_mode.as_deref(), Some("map"));
        assert!(
            s.state().graph_blockers["test-2"]
                .iter()
                .any(|b| b.repo.as_deref() == Some("beta"))
        );
        s.hit("needs-test-2-test-1.1");
        assert_eq!(s.state().epic.as_deref(), Some("test-1"));
        s.hit("graph-back");
        assert!(s.visible("needs-test-2-port-1"));
        assert_eq!(s.state().graph_filter.as_deref(), Some("cross-blocked"));
        s.hit("Active");
        s.hit("needs-test-5-test-2.1");
        assert_eq!(s.state().epic.as_deref(), Some("test-2"));
        s.hit("needs-test-2-test-1.1");
        assert_eq!(s.state().graph_highlight.as_deref(), Some("test-1"));
        s.hit("graph-back");
        assert_eq!(s.state().epic.as_deref(), Some("test-2"));
        s.list_key("escape");
        assert_eq!(s.state().graph_highlight.as_deref(), Some("test-5"));
        assert_eq!(s.state().graph_filter.as_deref(), Some("active"));
        for (filter, tile) in [("Idle", "tile-test-3"), ("Finished", "tile-test-4")] {
            s.hit(filter);
            s.hit(tile);
            // Focus a source outside the filter without changing the return map.
            s.shell.update(&mut s.app, |shell, _| {
                shell.epic_map(None, Some("test-2")).expect("focus source");
            });
            s.draw();
            s.hit("needs-test-2-test-1.1");
            assert_eq!(s.state().epic.as_deref(), Some("test-1"));
            s.list_key("escape");
            assert_eq!(s.state().epic.as_deref(), Some("test-2"));
            s.hit("Epic map");
            assert_eq!(s.state().graph_filter, Some(filter.to_ascii_lowercase()));
            assert!(s.visible(tile));
        }
    }
}

#[test]
fn scrolled_epic_links() {
    use gpui::{MouseMoveEvent, PlatformInput, ScrollDelta, ScrollEvent, point, px};
    if !isolated("scrolled_epic_links") {
        return;
    }
    for width in [1198., 658.] {
        let mut s = map_fixture(width, 20);
        let position = point(px(150.), px(400.));
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        s.dispatch(PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-960.))),
            ..Default::default()
        }));
        s.draw();
        let target = "needs-test-2-test-1.1";
        let viewport = s.bounds("overview viewport");
        let link = s.bounds(target);
        if !viewport.contains(&link.center()) {
            s.dispatch(PlatformInput::Scroll(ScrollEvent {
                position: viewport.center(),
                delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - link.center().y)),
                ..Default::default()
            }));
            s.draw();
        }
        let offset = s.state().map_scroll.expect("scroll");
        assert!(offset < 0.);
        assert!(
            viewport.contains(&s.bounds(target).center()),
            "{width}: {link:?} outside {viewport:?}"
        );
        s.hit(target);
        s.draw();
        assert_eq!(s.state().graph_highlight.as_deref(), Some("test-1"));
        assert!(s.state().map_scroll.expect("revealed") > offset);
        assert!(s.bounds("tile-test-1").center().y > px(210.));
        s.list_key("escape");
        assert_eq!(s.state().map_scroll, Some(offset));
        assert_eq!(s.state().graph_highlight.as_deref(), Some("test-2"));
    }
}

fn add_map_blockers(s: &mut Session) {
    let alpha = s.dir.path().join("alpha");
    let beta = s.dir.path().join("beta");
    for (root, id, parent, blocker) in [
        (&beta, "port-1", "null", "[]"),
        (&alpha, "test-2.2", "test-2", "[\"port-1\"]"),
        (&alpha, "test-5.2", "test-5", "[\"test-2.1\"]"),
    ] {
        let text = include_str!("../../../docket-core/tests/fixtures/canonical.ticket")
            .replace("test-1", id)
            .replace("parent: null", &format!("parent: {parent}"))
            .replace("blocked_by: []", &format!("blocked_by: {blocker}"));
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .expect("new")
            .write_all(text.as_bytes())
            .expect("write");
    }
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "repos = ['{}', '{}']",
        alpha.display(),
        beta.display()
    )
    .expect("config");
    install(s, Model::read(config.path()));
}

fn map_fixture(width: f32, count: usize) -> Session {
    let mut s = board_fixture(width, count);
    s.graph();
    if count >= 3 {
        s.hit("Epic map");
    }
    s
}

fn board_fixture(width: f32, count: usize) -> Session {
    let mut s = Session::sized(width, 600.);
    stub(s.dir.path(), "echo '[]'");
    let tickets = s.dir.path().join("alpha/tickets");
    let template = fs::read_to_string(tickets.join("test-1.md")).expect("epic");
    for i in 2..=count {
        let id = format!("test-{i}");
        let epic = template.replace("test-1", &id);
        fs::File::create_new(tickets.join(format!("{id}.md")))
            .expect("new epic")
            .write_all(epic.as_bytes())
            .expect("epic");
        let task = epic
            .replace("type: epic", "type: task")
            .replace(&id, &format!("{id}.1"))
            .replace("parent: null", &format!("parent: {id}"));
        let task = match i {
            2 => task.replace("blocked_by: []", "blocked_by: [\"test-1.1\"]"),
            3 => {
                task.replace("status: open", "status: deferred")
                    + "\n## Notes\n- 2026-12-13 owner: Backlog\n"
            }
            4 => task
                .replace("status: open", "status: closed")
                .replace("closed: null", "closed: 2026-12-13")
                .replace("close_reason: null", "close_reason: Done"),
            _ => task,
        };
        fs::File::create_new(tickets.join(format!("{id}.1.md")))
            .expect("new task")
            .write_all(task.as_bytes())
            .expect("task");
    }
    reload_override(&mut s);
    s
}

pub(super) fn harbor_board(width: f32) -> Session {
    use docket_core::{Repository, Role::Owner};
    let mut s = board_fixture(width, 2);
    let root = s.dir.path().join("alpha");
    let path = root.join("tickets/test-1.1.md");
    let task = fs::read_to_string(path).unwrap();
    for index in 2..=8 {
        let id = format!("test-1.{index}");
        let text = task
            .replace("test-1.1", &id)
            .replace("Read me", &format!("Harbor task {index}"));
        let text = if index <= 3 {
            text.replace("status: open", "status: in_progress")
        } else {
            text
        };
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    let mut repo = Repository::load(&root).unwrap();
    for id in ["test-1", "test-1.8", "test-2"] {
        repo.edit_go(id, true, Some(Owner)).unwrap();
    }
    reload_override(&mut s);
    s.shell.update(&mut s.app, |shell, _| {
        shell.live = Some(["test-1.2".into(), "test-1.3".into()].into());
    });
    s.draw();
    s.hit("Board");
    s
}

#[test]
fn board_epic_park_reviews_counts_then_undo_restores_the_group() {
    if !isolated("board_epic_park_reviews_counts_then_undo_restores_the_group") {
        return;
    }
    for width in [1198., 658.] {
        let mut s = harbor_board(width);
        let root = s.dir.path().join("alpha");
        let read = || docket_core::Repository::load(&root).unwrap();
        s.hit("park epic test-1");
        for text in [
            "7 tickets move with this epic.",
            "1 separately approved ticket stays approved.",
            "2 builds already running are not stopped.",
        ] {
            assert!(s.visible(text), "{width}: {text}");
        }
        s.hit("confirm park epic test-1");
        assert_eq!(read().backlog().len(), 8);
        assert_eq!(read().go_source("test-1.8").unwrap().id, "test-1.8");
        reload_override(&mut s);
        assert!(!s.visible("tile-test-1"));
        s.hit("undo-epic-park");
        assert!(read().backlog().is_empty());
        assert_eq!(read().go_source("test-1.7").unwrap().id, "test-1");
        assert_eq!(read().go_source("test-2").unwrap().id, "test-2");
    }
}

#[test]
fn board_epic_park_escape_returns_keyboard_focus_to_the_action() {
    if !isolated("board_epic_park_escape_returns_keyboard_focus_to_the_action") {
        return;
    }
    let mut s = harbor_board(658.);
    let root = s.dir.path().join("alpha");
    s.hit("park epic test-1");
    assert!(s.visible("confirm park epic test-1"));
    s.list_key("escape");
    assert!(!s.visible("confirm park epic test-1"));
    assert!(s.visible("park epic test-1"), "{:?}", s.state());
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            assert!(s.shell.read(cx).epic_park.row_focused(&root, "test-1", w));
        })
        .unwrap();
    s.list_key("enter");
    assert!(s.visible("confirm park epic test-1"), "{:?}", s.state());
    s.list_key("enter");
    assert_eq!(
        docket_core::Repository::load(&root)
            .unwrap()
            .backlog()
            .len(),
        8
    );
}

#[test]
fn board_epic_park_stale_undo_keeps_the_group_parked() {
    if !isolated("board_epic_park_stale_undo_keeps_the_group_parked") {
        return;
    }
    let mut s = harbor_board(1198.);
    let root = s.dir.path().join("alpha");
    s.hit("park epic test-1");
    s.hit("confirm park epic test-1");
    reload_override(&mut s);
    docket_core::Repository::note(&root, "test-1.4", "owner", "Review later").unwrap();
    s.hit("undo-epic-park");
    assert!(s.visible("Couldn’t restore the epic. Review the current Backlog."));
    let repo = docket_core::Repository::load(&root).unwrap();
    assert_eq!(repo.backlog().len(), 8);
    assert!(repo.get("test-1.4").unwrap().body.contains("Review later"));
}

#[test]
fn backlog_epic_card_brings_back_only_unchanged_members() {
    if !isolated("backlog_epic_card_brings_back_only_unchanged_members") {
        return;
    }
    for width in [1198., 658.] {
        let mut s = harbor_board(width);
        let root = s.dir.path().join("alpha");
        s.hit("park epic test-1");
        s.hit("confirm park epic test-1");
        reload_override(&mut s);
        s.hit("Backlog tab");
        assert!(s.visible("backlog group test-1 count 7"));
        assert!(s.visible("backlog row test-1.4"));
        docket_core::Repository::note(&root, "test-1.4", "owner", "Review later").unwrap();
        s.hit("Bring back epic");
        assert!(s.visible("Backlog tab"));
        assert!(s.visible("undo-epic-restore"));
        assert!(s.visible("Skipped: Harbor task 4."));
        let repo = docket_core::Repository::load(&root).unwrap();
        assert_eq!(repo.go_source("test-1.7").unwrap().id, "test-1");
        assert_eq!(repo.go_source("test-1.8").unwrap().id, "test-1.8");
        assert_eq!(
            repo.backlog()
                .iter()
                .map(|row| row.ticket.id.as_str())
                .collect::<Vec<_>>(),
            ["test-1.4"]
        );
    }
}

#[test]
fn type_hierarchy() {
    use crate::theme::Theme;
    let light = Theme::parse(
        "background='#eff1f5'\nforeground='#4c4f69'\nlighter_background='#e6e9ef'\nselection='#ccd0da'\nlight_foreground='#5c5f77'\naccent='#1e66f5'\nblue='#1e66f5'\nyellow='#df8e1d'\nred='#d20f39'\ngreen='#40a02b'",
    );
    for width in [658., 1198.] {
        for (name, theme) in [("dark", Theme::default()), ("light", light)] {
            let mut s = board_fixture(width, 5);
            for (view, target) in [
                ("Board", "tile-test-1"),
                ("Work approvals", "read go test-1.1"),
                ("Backlog tab", "read backlog test-3.1"),
            ] {
                if width < 860. && view != "Board" {
                    s.hit(if view == "Work approvals" {
                        "Decisions"
                    } else {
                        "Tickets"
                    });
                }
                if view == "Work approvals" {
                    s.reveal(view, "›");
                }
                s.hit(view);
                s.shell.update(&mut s.app, |shell, cx| {
                    shell.model.as_mut().unwrap().theme = theme.pinned();
                    cx.notify();
                });
                s.draw();
                assert!(s.visible(target), "{name} {width}: {target}");
                if let Some(dir) = env::var_os("DOCKET_TYPE_SHOTS") {
                    let png = s.shell.update(&mut s.app, |shell, _| shell.shot().unwrap());
                    let file = format!("{name}-{width}-{}.png", view.replace(" tab", ""));
                    fs::File::create_new(Path::new(&dir).join(file))
                        .unwrap()
                        .write_all(&png)
                        .unwrap();
                }
            }
        }
    }
}

fn resume_graph(s: &mut Session) {
    let before = s.state();
    s.hit("Board");
    reload_override(s);
    s.graph();
    if before.graph_mode.as_deref() == Some("map") && s.state().epic.is_some() {
        s.hit("Epic map");
    }
    let after = s.state();
    assert_eq!(after.graph_mode, before.graph_mode);
    assert_eq!(after.graph_filter, before.graph_filter);
    assert_eq!(after.map_scroll, before.map_scroll);
    assert_eq!(
        (after.epic, after.zoom, after.pan),
        (before.epic, before.zoom, before.pan)
    );
}

fn assert_reset(s: &mut Session) {
    let state = s.state();
    assert_eq!(state.graph_mode.as_deref(), Some("map"));
    assert_eq!(state.graph_filter.as_deref(), Some("all"));
    assert_eq!(state.map_scroll, Some(0.));
    assert_eq!(state.epic, None);
}

fn check_map(s: &mut Session) {
    assert_eq!(s.state().graph_mode.as_deref(), Some("map"));
    for i in 1..=20 {
        assert!(s.visible(&format!("tile-test-{i}")), "{i}");
    }
    for (label, id) in [
        ("Cross-blocked", 2),
        ("Idle", 3),
        ("Finished", 4),
        ("All", 1),
        ("Active", 1),
    ] {
        s.hit(label);
        assert_eq!(s.state().graph_filter, Some(label.to_ascii_lowercase()));
        assert!(s.visible(&format!("tile-test-{id}")));
        assert_eq!(
            s.shell
                .update(&mut s.app, |shell, _| shell.graph.frame_pending()),
            matches!(label, "All" | "Active")
        );
        assert_eq!(
            s.visible("tile-test-2"),
            matches!(label, "All" | "Cross-blocked")
        );
    }
}
fn verify_map_batch(root: &Path, s: &mut Session) {
    assert_eq!(
        docket_core::Repository::load(root)
            .expect("marked")
            .ready_go(None, None)
            .len(),
        17
    );
    let receipt = s.bounds("Approved 17");
    assert!(
        receipt.size.width > gpui::px(50.) && receipt.right() < s.bounds("Undo Approved 17").left()
    );
    s.hit("Undo Approved 17");
    assert_eq!(
        docket_core::Repository::load(root)
            .expect("undone")
            .ready_go(None, None)
            .len(),
        0
    );
}
fn wheel_map(s: &mut Session) -> f32 {
    use gpui::{MouseMoveEvent, PlatformInput, ScrollDelta, ScrollEvent, point, px};
    let position = point(px(150.), px(400.));
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.dispatch(PlatformInput::Scroll(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-160.))),
        ..Default::default()
    }));
    s.draw();
    let offset = s.state().map_scroll.expect("offset");
    assert!(offset < 0.);
    offset
}

fn scroll_map(s: &mut Session) {
    use gpui::px;
    let offset = wheel_map(s);
    resume_graph(s);
    let tile = (5..=20)
        .find(|i| {
            let y = s.bounds(&format!("tile-test-{i}")).center().y;
            y > px(310.) && y < px(500.)
        })
        .expect("visible");
    s.hit(&format!("tile-test-{tile}"));
    assert_eq!(s.state().epic, Some(format!("test-{tile}")));
    let fit = s.state().zoom;
    s.wheel(210.);
    s.draw();
    assert_ne!(fit, s.state().zoom);
    resume_graph(s);
    reload_override(s);
    s.hit("Epic map");
    assert_eq!(s.state().graph_filter.as_deref(), Some("active"));
    assert_eq!(s.state().map_scroll, Some(offset));
    resume_graph(s);
    s.list_key("tab");
    s.list_key("tab");
    s.list_key("enter");
    assert_eq!(s.state().graph_mode.as_deref(), Some("focus"));
    let epic = s.state().epic;
    s.graph();
    assert_eq!(s.state().epic, epic);
    s.hit("Epic map");
    s.hit("Idle");
    s.graph();
    assert_eq!(s.state().epic, epic);
    assert_eq!(s.state().graph_filter.as_deref(), Some("idle"));
}

#[test]
fn graph_batch() {
    if !isolated("graph_batch") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    for (id, source) in [("test-2", "test-1"), ("test-2.1", "test-1.1")] {
        let template = fs::read_to_string(root.join(format!("tickets/{source}.md"))).unwrap();
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(template.replace("test-1", "test-2").as_bytes())
            .unwrap();
    }
    reload_override(&mut s);
    s.hit("Pull requests");
    s.graph();
    assert_eq!(s.state().decisions, "Pulls");
    preview_all(&mut s);
    let lock = root.join(".git/.docket-write-lock");
    fs::create_dir(&lock).expect("lock");
    s.list_key("tab");
    s.list_key("enter");
    assert!(s.shell.update(&mut s.app, |shell, _| {
        shell
            .graph
            .batch_error()
            .is_some_and(|e| e.contains("locked"))
    }));
    fs::remove_dir(lock).expect("unlock");
    let tickets = || {
        ["test-1", "test-1.1", "test-2", "test-2.1"]
            .map(|id| fs::read(root.join(format!("tickets/{id}.md"))).expect("ticket"))
    };
    let before = tickets();
    s.click_graph("All epics · Approve 2");
    assert_eq!(tickets(), before);
    assert_eq!(
        s.shell.update(&mut s.app, |shell, _| shell
            .repo()
            .expect("repo")
            .ready_go(None, None)
            .len()),
        2
    );
    reload_override(&mut s);
    reload_override(&mut s);
    assert_eq!(
        messages(),
        "send --json --if working t99 [docket] ready: test-1.1 test-2.1\n"
    );
    let lock = root.join(".git/.docket-write-lock");
    fs::create_dir(&lock).expect("lock");
    s.hit("Undo Approved 2");
    fs::remove_dir(lock).expect("unlock");
    s.hit("Undo Approved 2");
    reload_override(&mut s);
    assert_eq!(
        docket_core::Repository::load(&root)
            .expect("repo")
            .ready_go(None, None)
            .len(),
        0
    );
    assert_eq!(
        docket_core::Repository::load(&root)
            .unwrap()
            .backlog()
            .len(),
        2
    );
    // The remaining batch checks need pre-migration rows again.
    for (id, bytes) in ["test-1", "test-1.1", "test-2", "test-2.1"]
        .into_iter()
        .zip(before)
    {
        fs::File::create(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(&bytes)
            .unwrap();
    }
    reload_override(&mut s);
    s.click_graph("This epic · Approve 1");
    assert_eq!(
        batch_records(&mut s),
        [
            r#"{"kind":"batch_go","scope":"epic","count":0,"ids":[],"reason":"Another write has locked this repo"}"#,
            r#"{"kind":"batch_go","scope":"all","count":2,"ids":["test-1.1","test-2.1"]}"#,
            r#"{"kind":"batch_undo","count":0,"ids":[],"reason":"Another write has locked this repo"}"#,
            r#"{"kind":"batch_undo","count":2,"ids":["test-1.1","test-2.1"]}"#,
            r#"{"kind":"batch_go","scope":"epic","count":1,"ids":["test-1.1"]}"#,
        ]
    );
    check_graph_undo_expiry(s, &root);
}

fn check_graph_undo_expiry(mut s: Session, root: &Path) {
    let can_undo = |s: &mut Session| s.visible("Undo Approved 1");
    assert!(can_undo(&mut s));
    let lock = root.join(".git/.docket-write-lock");
    fs::create_dir(&lock).expect("lock");
    s.click_graph("All epics · Approve 1");
    assert!(!can_undo(&mut s), "next mark attempt retires previous undo");
    fs::remove_dir(lock).expect("unlock");
    assert_eq!(
        docket_core::Repository::load(root)
            .expect("repo")
            .ready_go(None, None)
            .len(),
        1
    );
    s.click_graph("All epics · Approve 1");
    assert!(can_undo(&mut s));
    s.wait(8100);
    s.draw();
    assert!(!can_undo(&mut s));
}

fn coordinator_at(root: &Path) {
    writeln!(
        fs::File::create_new(env::temp_dir().join("root")).expect("file"),
        "{}",
        root.display()
    )
    .expect("cwd");
}

#[test]
fn session_before_start() {
    if !isolated("session_before_start") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "repos = [{root:?}]\ncoordinator_start = '/bin/false'"
    )
    .expect("write");
    install(&mut s, Model::read(config.path()));
    coordinator_at(&root);
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.draw();
    assert_eq!(s.state().coordinators[&root], "t42 (role=coordinator)");
    s.app.update(|cx| {
        assert!(
            !cx.global::<super::Targets>()
                .0
                .contains_key("Start repo coordinator + chat")
        );
    });
}

#[test]
fn session_between_render_and_click() {
    if !isolated("session_between_render_and_click") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    let bin = env::temp_dir();
    stub(&bin, "touch \"$TMPDIR/unexpected\"");
    let launcher = bin.join("probe");
    fs::rename(bin.join("gh"), &launcher).expect("launcher");
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(
        config,
        "repos = [{root:?}]\ncoordinator_start = {launcher:?}"
    )
    .expect("config");
    install(&mut s, Model::read(config.path()));
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.reveal_work_target("Approve");
    s.hit("Approve");
    install(&mut s, Model::read(config.path()));
    coordinator_at(&root);
    s.hit("Start repo coordinator + chat");
    assert!(!bin.join("unexpected").exists());
    assert_eq!(messages(), "send --json t42 [docket] ready: test-1.1\n");
}

#[test]
fn ended_coordinator() {
    if !isolated("ended_coordinator") {
        return;
    }
    let bin = env::temp_dir();
    stub(
        &bin,
        r#"printf '%s\n' "$@" >> "$TMPDIR/calls"
test "$1" = --pair || exit 2
echo "$3" > "$TMPDIR/root"
echo 'alpha: last coordinator t38 ended by hang-up at 12:34'
echo 'alpha: resumed t38 at t42'
: > "$TMPDIR/chat"
echo 'alpha-chat: started at t44'"#,
    );
    fs::rename(bin.join("gh"), bin.join("coordinator-start")).expect("launcher");
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 689.);
        let root = s.dir.path().join("alpha");
        stub(s.dir.path(), "echo '[]'");
        let (tx, rx) = std::sync::mpsc::channel();
        s.shell.update(&mut s.app, |shell, _| {
            shell.alerts = crate::alerts::Alerts::new(move |notice| {
                tx.send(notice.body.clone()).expect("notice");
                Ok(())
            });
        });
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis();
        for (file, value) in [
            ("ended", root.display().to_string()),
            ("ended-ms", now.to_string()),
        ] {
            writeln!(fs::File::create_new(bin.join(file)).unwrap(), "{value}").unwrap();
        }
        fs::File::create(bin.join("normal")).unwrap();
        reload(&mut s, None);
        s.bounds("Start repo coordinator + chat");
        fs::remove_file(bin.join("normal")).unwrap();
        fs::File::create(bin.join("offline")).unwrap();
        reload(&mut s, None);
        fs::remove_file(bin.join("offline")).unwrap();
        coordinator_at(&root);
        reload(&mut s, None);
        s.bounds("Focus repo coordinator + chat");
        assert!(rx.try_recv().is_err());
        fs::remove_file(bin.join("root")).unwrap();
        reload(&mut s, Some("t99"));
        let resume = s.bounds("Resume coordinator");
        assert!(!s.visible("Start a new one"));
        assert!(!s.visible("global-focus"));
        assert!(resume.right() < s.bounds("build indicator").left());
        s.shell.update(&mut s.app, |shell, _| {
            let text = shell.connection_text(&root, true).unwrap();
            assert!(
                text.starts_with("Coordinator ended ") && text.ends_with(" ago · lead (global)")
            );
        });
        watch_shot(&mut s, &format!("ended-global-{width}"));
        assert_eq!(rx.try_recv().unwrap(), "alpha: coordinator ended");
        assert!(!s.visible("lead (global)"));
        s.hit("Resume coordinator");
        s.bounds("Coordinator: t42 · Configured address unavailable: t99");
        s.bounds("Focus repo coordinator + chat");
        fs::remove_file(bin.join("root")).unwrap();
        reload(&mut s, None);
        watch_shot(&mut s, &format!("ended-{width}"));
        s.hit("Resume coordinator");
        s.bounds("Focus repo coordinator + chat");
        assert!(rx.try_recv().is_err());
        assert_eq!(
            fs::read_to_string(bin.join("calls")).unwrap(),
            format!(
                "--pair\n--focus\n{0}\n--pair\n--focus\n{0}\n",
                root.display()
            )
        );
        fs::remove_file(bin.join("root")).unwrap();
        fs::File::create(bin.join("other")).unwrap();
        reload(&mut s, None);
        s.bounds("Resume coordinator");
        assert_eq!(rx.try_recv().unwrap(), "alpha: coordinator ended");
        for file in ["calls", "other", "ended", "ended-ms"] {
            fs::remove_file(bin.join(file)).unwrap();
        }
    }
}

#[test]
fn covered_coordinator_warning() {
    if !isolated("covered_coordinator_warning") {
        return;
    }
    let mut s = Session::sized(658., 689.);
    stub(s.dir.path(), "echo '[]'");
    writeln!(
        fs::File::create(env::temp_dir().join("dead-label")).unwrap(),
        "{}",
        s.dir.path().join("alpha").display()
    )
    .unwrap();
    reload(&mut s, Some("t99"));
    watch_shot(&mut s, "dead-label");
    s.bounds("Global coordinator t99 covers alpha · t42 cannot receive notices. Remove its role=coordinator label.");
    s.bounds("Start repo coordinator + chat");
    assert!(!s.visible("global-focus"));
}

#[test]
fn compact_board() {
    if !isolated("compact_board") {
        return;
    }
    fs::File::create(env::temp_dir().join("global-ended")).unwrap();
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 689.);
        stub(s.dir.path(), "echo '[]'");
        reload(&mut s, None);
        watch_shot(&mut s, &format!("board-{width}"));
        let card = s.bounds("test-1.1");
        assert!(card.top() < gpui::px(243.), "{card:?}");
        assert_eq!(card.left(), gpui::px(26.)); // 7px frame + 16px inset + 3px stripe
        assert!(card.size.width > gpui::px(600.));
        s.bounds("Blocked (0)");
        s.bounds("Building (0)");
        s.bounds("Start repo coordinator + chat");
        assert!(!s.visible("global-resume"));
    }
}

#[test]
fn global_unsupported() {
    if !isolated("global_unsupported") {
        return;
    }
    let bin = env::temp_dir();
    stub(&bin, "echo usage >&2; echo unknown --global >&2; exit 2");
    fs::rename(bin.join("gh"), bin.join("coordinator-start")).unwrap();
    let mut s = Session::sized(658., 689.);
    stub(s.dir.path(), "echo '[]'");
    reload(&mut s, None);
    s.hit("Project picker");
    s.hit("All projects");
    s.hit("global-start");
    s.bounds("Update coordinator-start to manage the global coordinator.");
    assert!(!s.visible("Start repo coordinator + chat"));
}

#[test]
fn global_controls() {
    if !isolated("global_controls") {
        return;
    }
    let bin = env::temp_dir();
    stub(
        &bin,
        r#"echo "$*" >> "$TMPDIR/calls"
case "$*" in
'--global --focus --expect t99') echo 'global: focused t99' ;;
'--global --focus'|'--global --focus --fresh')
 touch "$TMPDIR/global"
 if test -f "$TMPDIR/global-ended" && test "$#" = 2; then
   echo 'global: last coordinator t90 ended by hang-up at noon'
   echo 'global: resumed t90 at t99'
 else echo 'global: started at t99'; fi ;;
*) exit 2 ;;
esac"#,
    );
    fs::rename(bin.join("gh"), bin.join("coordinator-start")).unwrap();
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 689.);
        stub(s.dir.path(), "echo '[]'");
        reload(&mut s, None);
        s.hit("Project picker");
        s.hit("All projects");
        s.bounds("No global coordinator");
        assert!(!s.visible("Start repo coordinator + chat"));
        s.hit("Start global coordinator");
        s.bounds("Global coordinator · Live");
        assert!(!s.visible("Global coordinator: t99"));
        let position = s.bounds("Global coordinator · Live").center();
        s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position,
            ..Default::default()
        }));
        s.draw();
        s.wait(1000);
        s.draw();
        s.bounds("Tooltip Global coordinator · Live · t99");
        // Simulate a loaded host during Focus's live identity check.
        let read = bin.join("focus-read");
        if !read.exists() {
            fs::File::create(bin.join("slow-focus")).unwrap();
        }
        s.hit("global-focus");
        assert!(read.exists());
        watch_shot(&mut s, &format!("present-{width}"));
        for (flag, message) in [
            (
                "several",
                "Remove extra role=global-coordinator labels from t98, t99. Keep one.",
            ),
            (
                "both",
                "t99 has both roles. Remove role=coordinator or role=global-coordinator.",
            ),
        ] {
            fs::File::create(bin.join(flag)).unwrap();
            reload(&mut s, None);
            s.bounds(message);
            assert!(!s.visible("global-focus"));
            fs::remove_file(bin.join(flag)).unwrap();
        }
        fs::File::create(bin.join("global-ended")).unwrap();
        fs::remove_file(bin.join("global")).unwrap();
        reload(&mut s, None);
        s.bounds("Global coordinator ended");
        assert!(!s.visible("global-fresh"));
        watch_shot(&mut s, &format!("global-ended-{width}"));
        s.hit("global-resume");
        s.bounds("Global coordinator · Live");
        assert_eq!(
            fs::read_to_string(bin.join("calls")).unwrap(),
            "--global --focus\n--global --focus --expect t99\n--global --focus\n"
        );
        for file in ["calls", "global", "global-ended"] {
            fs::remove_file(bin.join(file)).unwrap();
        }
    }
}

#[test]
fn old_launcher() {
    if !isolated("old_launcher") {
        return;
    }
    let bin = env::temp_dir();
    let launcher = bin.join("coordinator-start");
    stub(
        &bin,
        r#"echo "$*" >> "$TMPDIR/calls"
if test -f "$TMPDIR/updated"; then
  test "$1" = --pair || exit 1
  shift
  : > "$TMPDIR/chat"
  echo 'harbor-inventory-chat: started at t44'
elif test "$1" = --pair; then
  echo 'usage: coordinator-start [-h] [--global] [--focus] [--expect ADDRESS]' >&2
  read -r flag < "$TMPDIR/flag"
  echo "coordinator-start: error: unrecognized arguments: $flag" >&2
  echo 'extra detail' >&2
  exit 2
fi
test "$1" = --focus && test "$#" = 2 || exit 1
echo "$2" > "$TMPDIR/root"
echo 'harbor-inventory: started at t42'"#,
    );
    fs::rename(bin.join("gh"), &launcher).unwrap();
    let notice = "Chat not started: update coordinator-start for paired sessions.";
    for (width, flag, change) in [
        (658., "--focus", "other-failure"),
        (658., "--pair", "footer"),
        (1198., "--pair", "footer"),
    ] {
        writeln!(fs::File::create_new(bin.join("flag")).unwrap(), "{flag}").unwrap();
        let mut s = Session::sized(width, 689.);
        s.app
            .simulate_window_scale_factor_change(s.handle.into(), 1.);
        stub(s.dir.path(), "echo '[]'");
        let root = s.dir.path().join("harbor-inventory");
        fs::rename(s.dir.path().join("alpha"), &root).unwrap();
        let mut config = tempfile::NamedTempFile::new().unwrap();
        writeln!(
            config,
            "repos = [{root:?}]\ncoordinator_start = {launcher:?}"
        )
        .unwrap();
        install(&mut s, Model::read(config.path()));
        s.hit("Start repo coordinator + chat");
        s.draw();
        if let Some(folder) = env::var_os("FK5_SHOTS") {
            let png = s.shell.update(&mut s.app, |shell, cx| {
                shell.graph.capture_motion = Some(cx.reduce_motion());
                let (reply, bytes) = shell.request(docket_wire::Request::Shot);
                shell.graph.capture_motion = None;
                assert!(!bytes.is_empty(), "{reply:?}");
                bytes
            });
            fs::File::create_new(Path::new(&folder).join(format!("{change}-{width}.png")))
                .unwrap()
                .write_all(&png)
                .unwrap();
        }
        let calls = fs::read_to_string(bin.join("calls")).unwrap();
        fs::remove_file(bin.join("calls")).unwrap();
        fs::remove_file(bin.join("flag")).unwrap();
        if flag == "--focus" {
            s.bounds("coordinator-start: error: unrecognized arguments: --focus");
            s.bounds("Start repo coordinator + chat");
            assert_eq!(calls, format!("--pair --focus {}\n", root.display()));
            continue;
        }
        assert_eq!(
            calls,
            format!("--pair --focus {0}\n--focus {0}\n", root.display())
        );
        s.bounds("Focus repo coordinator + chat");
        s.bounds(notice);
        fs::remove_file(bin.join("root")).unwrap();
        fs::File::create_new(bin.join("updated")).unwrap();
        install(&mut s, Model::read(config.path()));
        s.hit("Start repo coordinator + chat");
        s.bounds("Focus repo coordinator + chat");
        assert!(!s.visible(notice));
        for file in ["calls", "root", "chat", "updated"] {
            fs::remove_file(bin.join(file)).unwrap();
        }
    }
}

#[test]
fn coordinator_controls() {
    if !isolated("coordinator_controls") {
        return;
    }
    let bin = env::temp_dir();
    stub(
        &bin,
        r#"printf '%s\n' "$@" >> "$TMPDIR/calls"
test "$1" = --pair || exit 2
shift
test "$1" = --focus || exit 2
printf '%s\n' "$PATH" "$(command -v docket)" > "$TMPDIR/path"
if test "$2" = --expect; then
  test "$#" = 4 || exit 2
  echo "alpha: already running at $3"
else
  test "$#" = 2 || exit 2
  echo "$2" > "$TMPDIR/root"
  echo 'alpha: started at t42'
fi
if test -f "$TMPDIR/chat"; then echo 'alpha-chat: already running at t44'; else
  : > "$TMPDIR/chat"
  echo 'alpha-chat: started at t44'
fi"#,
    );
    fs::rename(bin.join("gh"), bin.join("coordinator-start")).expect("launcher");
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 689.);
        let root = s.dir.path().join("alpha");
        stub(s.dir.path(), "echo '[]'");
        reload(&mut s, None);
        watch_shot(&mut s, &format!("none-{width}"));
        s.hit("Start repo coordinator + chat");
        watch_shot(&mut s, &format!("connected-{width}"));
        fs::remove_file(bin.join("chat")).expect("chat started");
        let mut expected_path = env::var("PATH").unwrap();
        if docket_platform::herdr::desktop_path().unwrap().is_some() {
            use std::fmt::Write as _;
            write!(
                expected_path,
                ":{}/.local/bin:/opt/homebrew/bin:/usr/local/bin",
                bin.display()
            )
            .unwrap();
            fs::File::create(bin.join("app-down")).unwrap();
            s.hit("Focus repo coordinator + chat");
            s.bounds("Herdr app unavailable. Check the terminal in Herdr.");
            assert!(!bin.join("chat").exists());
            fs::remove_file(bin.join("app-down")).unwrap();
        }
        s.hit("Focus repo coordinator + chat");
        assert!(!s.visible("This launcher cannot focus: update coordinator-start"));
        let exe = env::current_exe().unwrap();
        assert_eq!(
            fs::read_to_string(bin.join("path")).unwrap(),
            format!(
                "{}:{}\n{}\n",
                exe.parent().unwrap().display(),
                expected_path,
                exe.display()
            )
        );
        fs::remove_file(bin.join("root")).expect("gone");
        reload(&mut s, Some("t99"));
        watch_shot(&mut s, &format!("global-{width}"));
        assert!(!s.visible("Coordinator: lead (global)"));
        s.bounds("Global coordinator t99 covers alpha");
        assert!(!s.visible("global-focus"));
        s.bounds("coordinator is deprecated. Use role=global-coordinator.");
        s.hit("Start repo coordinator + chat");
        s.bounds("Coordinator: t42 · Configured address unavailable: t99");
        s.hit("Focus repo coordinator + chat");
        assert_eq!(
            fs::read_to_string(bin.join("calls")).expect("calls"),
            format!(
                "--pair\n--focus\n{0}\n--pair\n--focus\n--expect\nt42\n{0}\n--pair\n--focus\n{0}\n--pair\n--focus\n--expect\nt42\n{0}\n",
                root.display()
            )
        );
        for file in ["calls", "root", "chat"] {
            fs::remove_file(bin.join(file)).expect("reset");
        }
    }
}

#[test]
fn coordinator_failures() {
    if !isolated("coordinator_failures") {
        return;
    }
    let bin = env::temp_dir();
    let mut s = Session::sized(658., 689.);
    let root = s.dir.path().join("alpha");
    stub(s.dir.path(), "echo '[]'");
    let mut config = tempfile::NamedTempFile::new().expect("config");
    let launcher = bin.join("not installed");
    writeln!(
        config,
        "repos = [{root:?}]\ncoordinator_start = {launcher:?}"
    )
    .expect("config");
    install(&mut s, Model::read(config.path()));
    s.hit("Start repo coordinator + chat");
    s.bounds("Launcher not found. Install coordinator-start or set coordinator_start.");
    stub(
        &bin,
        r#"echo "$*" >> "$TMPDIR/calls"
if test "$1" = --pair; then shift; elif test -f "$TMPDIR/chat-failed" || test -f "$TMPDIR/incomplete"; then echo 'alpha: focused t42'; exit 0; fi
if test -f "$TMPDIR/incomplete"; then echo 'alpha: already running at t42'; exit 0; fi
test "$2" = --expect || exit 1
if test -f "$TMPDIR/chat-failed"; then echo 'cannot start chat' >&2; exit 1; fi
if test -f "$TMPDIR/old"; then
  echo 'usage: coordinator-start [--focus] [repo]' >&2
  echo 'unrecognized arguments: --expect' >&2
  exit 2
fi
echo 'Terminal t42 is gone.' >&2
echo 'extra detail' >&2
/bin/mv "$TMPDIR/root" "$TMPDIR/gone"
exit 1"#,
    );
    fs::rename(bin.join("gh"), launcher).expect("launcher");
    coordinator_at(&root);
    install(&mut s, Model::read(config.path()));
    fs::File::create_new(bin.join("old")).expect("old");
    s.hit("Focus repo coordinator + chat");
    s.bounds("This launcher cannot focus: update coordinator-start");
    install(&mut s, Model::read(config.path()));
    assert!(!s.visible("This launcher cannot focus: update coordinator-start"));
    fs::remove_file(bin.join("old")).expect("updated");
    fs::File::create_new(bin.join("chat-failed")).unwrap();
    s.hit("Focus repo coordinator + chat");
    s.bounds("cannot start chat");
    fs::remove_file(bin.join("chat-failed")).unwrap();
    fs::File::create_new(bin.join("incomplete")).unwrap();
    s.hit("Focus repo coordinator + chat");
    s.bounds("This launcher cannot focus: update coordinator-start");
    fs::remove_file(bin.join("incomplete")).unwrap();
    s.hit("Focus repo coordinator + chat");
    s.bounds("Terminal t42 is gone.");
    s.bounds("Start repo coordinator + chat");
    coordinator_at(&root);
    install(&mut s, Model::read(config.path()));
    assert!(!s.visible("Terminal t42 is gone."));
    fs::remove_file(bin.join("root")).expect("gone");
    fs::File::create_new(bin.join("offline")).expect("offline");
    s.hit("Focus repo coordinator + chat");
    s.bounds("Herdr is offline.");
    assert!(!s.visible("Start repo coordinator + chat"));
    assert_eq!(
        fs::read_to_string(bin.join("calls")).expect("calls"),
        format!(
            "--pair --focus --expect t42 {0}\n--focus --expect t42 {0}\n",
            root.display()
        )
        .repeat(3)
            + &format!("--pair --focus --expect t42 {}\n", root.display())
    );
}

#[test]
fn start_live_session() {
    if !isolated("start_live_session") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    let bin = env::temp_dir();
    stub(
        &bin,
        r#"test "$1" = --pair || exit 2
shift
test "$1" = --focus || exit 2
echo "$2" >> "$TMPDIR/launches"
if test -f "$TMPDIR/fail-start"; then echo 'cannot start probe' >&2; exit 1; fi
echo "$2" > "$TMPDIR/root"
echo 'alpha: started at t42'
: > "$TMPDIR/chat"
echo 'alpha-chat: started at t44'"#,
    );
    let launcher = bin.join("launch probe");
    fs::rename(bin.join("gh"), &launcher).expect("launcher");
    stub(s.dir.path(), "echo '[]'");
    let mut config = tempfile::NamedTempFile::new().expect("config");
    writeln!(config, "repos = [{root:?}]\ncoordinator_start = 'wrong'\n[coordinator_starts]\n{root:?} = {launcher:?}").expect("write");
    let load = || Model::read(config.path());
    fs::File::create_new(bin.join("offline")).expect("offline");
    install(&mut s, load());
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.app.update(|cx| {
        assert!(
            !cx.global::<super::Targets>()
                .0
                .contains_key("Start repo coordinator + chat")
        );
    });
    fs::remove_file(bin.join("offline")).expect("online");
    install(&mut s, load());
    s.reveal_work_target("Approve");
    s.hit("Approve");
    install(&mut s, load());
    s.bounds("Runs launch probe");
    assert!(!s.visible("Go start coordinator"));
    s.check_selectable(
        "No coordinator is running for alpha. 1 approval is waiting.",
        "No coordinator",
    );
    s.check_selectable("Runs launch probe", "Runs launch");
    s.app.update(|cx| {
        assert!(
            !cx.global::<super::TextTargets>()
                .0
                .contains_key("Start repo coordinator + chat")
        );
    });
    fs::File::create_new(bin.join("fail-start")).expect("fail");
    s.hit("Start repo coordinator + chat");
    s.bounds("cannot start probe");
    fs::remove_file(bin.join("fail-start")).expect("success");
    s.hit("Start repo coordinator + chat");
    install(&mut s, load());
    assert_eq!(
        fs::read_to_string(bin.join("launches")).expect("launches"),
        format!("{0}\n{0}\n", root.display())
    );
    assert_eq!(messages(), "send --json t42 [docket] ready: test-1.1\n");
}

#[test]
fn unlabelled_requires_click() {
    if !isolated("unlabelled_requires_click") {
        return;
    }
    let mut s = Session::sized(658., 689.);
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    coordinator_at(&root);
    let bin = env::temp_dir();
    fs::File::create_new(bin.join("unlabelled-t42")).unwrap();
    reload(&mut s, None);
    s.bounds("Start repo coordinator + chat");
    assert!(!s.visible("Focus repo coordinator + chat"));
    s.hit("Decisions");
    s.hit("Work approvals");
    assert!(!bin.join("labels").exists());
    s.hit("choose t42");
    assert_eq!(
        fs::read_to_string(bin.join("labels")).unwrap(),
        "label t42 role=coordinator --json\n"
    );
    s.bounds("Focus repo coordinator + chat");
}

#[test]
fn choose_live_session() {
    use docket_core::coordinator::link::State;
    if !isolated("choose_live_session") {
        return;
    }
    let mut s = Session::sized(658., 689.);
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    coordinator_at(&root);
    fs::File::create_new(env::temp_dir().join("two")).expect("two");
    reload(&mut s, Some("t999"));
    let config = s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_ref().expect("model").routing.clone()
    });
    let observe = || {
        config
            .link(&root, &docket_core::herdr::snapshot())
            .expect("configured")
    };
    assert_eq!(observe().state(false), State::Choose);
    s.shell.update(&mut s.app, |shell,_| {
        assert_eq!(shell.connection_text(&root,false).as_deref(),Some("A coordinator has not been chosen for alpha. · Configured address unavailable: t999"));
    });
    assert_eq!(observe().stale, ["t999"]);
    s.hit("Decisions");
    s.hit("Work approvals");
    s.check_selectable("t43 · t43 · pi · age unknown", "t43");
    s.app.update(|cx| {
        assert!(
            !cx.global::<super::TextTargets>()
                .0
                .contains_key("Use this one")
        );
    });
    s.hit("choose t43");
    assert_eq!(
        fs::read_to_string(env::temp_dir().join("labels")).expect("labels"),
        "label t43 role=coordinator --json\nlabel t42 role= --json\n"
    );
    let link = observe();
    assert_eq!(link.route.address(), Some("t43"));
    assert_eq!(link.state(false), State::Own);
    assert_eq!(link.state(true), State::Trouble);
}

fn design_ticket(root: &Path) {
    use docket_core::{Repository, Role};
    fs::File::create_new(root.join("docket.toml"))
        .unwrap()
        .write_all(b"prefix='test'\n")
        .unwrap();
    Repository::write(root, |repo| {
        let mut t = repo.get("test-1.1").unwrap().clone();
        t.labels.push("design".into());
        // A design ticket must answer Visual change with Yes, or docket refuses the write.
        assert!(t.body.contains("## Visual change\nNo"), "{}", t.body);
        t.body = t.body.replace("## Visual change\nNo", "## Visual change\nYes");
        t.title = "Show the weekly forecast and high wind alerts alongside each weather station on the regional overview".into();
        Ok(t)
    }).unwrap();
    Repository::load(root)
        .unwrap()
        .edit_go("test-1.1", true, Some(Role::Owner))
        .unwrap();
}

#[test]
fn design_wake() {
    use docket_core::question::{Action, Questions};
    if !isolated("design_wake") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    design_ticket(&root);
    reload_override(&mut s);
    coordinator_at(&root);
    reload_override(&mut s);
    reload_override(&mut s);
    assert_eq!(messages(), "");
    let store = Questions::open(&root).unwrap();
    let id = super::design::propose(&store, None);
    reload_override(&mut s);
    reload_override(&mut s);
    assert_eq!(messages(), "");
    store
        .change(
            &id,
            Action::Pick(vec!["Peaks".into()]),
            Some(docket_core::Role::Owner),
        )
        .unwrap();
    reload_override(&mut s);
    assert_eq!(messages(), "");
    reload_override(&mut s);
    assert_eq!(messages(), "send --json t42 [docket] ready: test-1.1\n");
}

#[test]
fn design_pickup_rows() {
    if !isolated("design_pickup_rows") {
        return;
    }
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 800.);
        stub(s.dir.path(), "echo '[]'");
        let root = s.dir.path().join("alpha");
        design_ticket(&root);
        let store = docket_core::question::Questions::open(&root).unwrap();
        let question = super::design::propose(&store, None);
        docket_core::Repository::write(&root, |repo| {
            let mut t = repo.get("test-1.1").unwrap().clone();
            t.id = "test-2".into();
            t.title = "Group local reports by region so the team can compare rainfall across the same set of stations".into();
            t.set_go(false, Some(docket_core::Role::Owner))?;
            Ok(t)
        }).unwrap();
        docket_core::Repository::load(&root)
            .unwrap()
            .edit_go("test-2", true, Some(docket_core::Role::Owner))
            .unwrap();
        let config = s.dir.path().join("config.toml");
        writeln!(fs::File::create_new(&config).unwrap(), "repos = [{root:?}]").unwrap();
        let mut model = Model::read(&config);
        model.questions.insert(root.clone(), store.list().unwrap());
        install(&mut s, model);
        s.hit("Backlog tab");
        if width < 880. {
            s.hit("Decisions");
        }
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        s.bounds("View options test-1.1");
        s.bounds("Stuck · nobody on it 1");
        s.bounds("reason test-2");
        s.text_at("No mockup round is running.", 0);
        assert!(!s.visible("View options test-2"));
        pickup_shot(&mut s, width, "callout");
        let state = s.state();
        assert_eq!(state.stalled_by_repo[&root], 1);
        for (id, why) in [("test-1.1", "pending"), ("test-2", "missing")] {
            let row = &state.pickup_by_repo[&root][id];
            assert_eq!(row.pickup, "needs_design");
            assert_eq!(row.reason.as_deref(), Some(why));
        }
        s.hit("View options");
        assert_eq!(s.state().question, Some(question.clone()));
        assert!(store.show(&question).unwrap().header.answer.is_none());
    }
}

#[test]
fn catch_up_once() {
    if !isolated("catch_up_once") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    reload(&mut s, None);
    s.hit("test-1.1");
    s.hit("Approval");
    s.hit("Approve");
    reload(&mut s, None);
    assert_eq!(
        s.state()
            .coordinator_warnings
            .get(&root)
            .map(String::as_str),
        Some("No coordinator is running for alpha. 1 Go mark is waiting.")
    );
    s.check_selectable(
        "No coordinator is running for alpha. 1 approval is waiting.",
        "No coordinator",
    );
    let offline = env::temp_dir().join("offline");
    fs::File::create_new(&offline).expect("offline");
    reload_override(&mut s);
    s.shell.update(&mut s.app, |shell, _| {
        assert_eq!(
            shell.connection_text(&root, false).as_deref(),
            Some("Herdr is unavailable for alpha. 1 approval is waiting.")
        );
    });
    fs::remove_file(offline).expect("online");
    coordinator_at(&root);
    let two = env::temp_dir().join("two");
    fs::File::create_new(&two).expect("two");
    reload_override(&mut s);
    assert_eq!(
        s.state().coordinator_warnings[&root],
        "Two agent sessions are running for alpha (t42, t43). Choose one in Go."
    );
    assert_eq!(messages(), "");
    fs::remove_file(two).expect("unique");
    reload_override(&mut s);
    reload_override(&mut s);
    assert!(s.state().coordinator_warnings.is_empty());
    assert_eq!(messages(), "send --json t42 [docket] ready: test-1.1\n");
}

#[test]
fn failed_answer_warns_only_on_its_checkout_after_switching_mid_delivery() {
    use docket_wire::{Action, Reply, Request, Response};
    let mut s = Session::sized(658., 689.);
    let alpha = s.dir.path().join("alpha");
    let beta = s.dir.path().join("beta");
    let (_, id) = s.ask(None);
    s.hit("Decisions");
    s.shell.update(&mut s.app, |shell, cx| {
        let reply = shell
            .request(Request::Send(Action::Answer(id, Response::Accept)))
            .0;
        assert!(matches!(reply, Reply::State(_)), "{reply:?}");
        let model = shell.model.as_mut().expect("model");
        // Checkouts can share a question ID and revision, but never a delivery result.
        model
            .questions
            .insert(beta.clone(), model.questions[&alpha].clone());
        model.routing.repos = vec![alpha.clone(), beta.clone()];
        model.routes = model
            .routing
            .links(&Ok(docket_core::herdr::Snapshot::default()));
        shell.deliver_using(cx, |_, _, _, _, _| {
            (
                "coordinator".into(),
                Err(docket_core::question::delivery::DeliveryError::Refused(
                    "offline".into(),
                )),
            )
        });
        shell.request(Request::Send(Action::Repo("beta".into())));
    });
    s.app.run_until_parked();
    s.draw();
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    for repo in ["alpha", "beta"] {
        let state = s.state();
        assert_eq!(state.undelivered_answers.len(), 1);
        assert_eq!(state.undelivered_answers.get(&alpha), Some(&1));
        assert_eq!(state.coordinator_warnings.len(), 1);
        assert!(state.coordinator_warnings[&alpha].contains("1 answer is waiting"));
        let mark = s.bounds("warning alpha");
        assert!(s.bounds("repo frame alpha").contains(&mark.center()));
        assert!(s.bounds("alpha").right() <= mark.origin.x);
        assert!(mark.right() <= s.bounds("needs you alpha").origin.x);
        s.hit(repo);
        if repo == "alpha" {
            let panel = s.bounds("footer panel");
            let warning = s.bounds("coordinator warning");
            let builds = s.bounds("build indicator");
            assert!(
                warning.right() < builds.left() || warning.bottom() < builds.top(),
                "warning {warning:?} overlaps Limit {builds:?}"
            );
            for cell in [warning, builds] {
                assert!(
                    cell.left() >= panel.left()
                        && cell.right() <= panel.right()
                        && cell.top() >= panel.top()
                        && cell.bottom() <= panel.bottom(),
                    "{cell:?} outside {panel:?}"
                );
            }
        } else {
            s.app.update(|cx| {
                assert!(
                    !cx.global::<super::Targets>()
                        .0
                        .contains_key("coordinator warning")
                );
            });
        }
    }
}

#[test]
fn parked_project_stays_quiet_with_a_live_coordinator() {
    if !isolated("parked_project_stays_quiet_with_a_live_coordinator") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let (store, id) = s.ask(None);
    let root = s.dir.path().join("alpha").canonicalize().unwrap();
    let mut config = tempfile::NamedTempFile::new().unwrap();
    writeln!(
        config,
        "repos=[{root:?}]\nparked=[{root:?}]\ncoordinator='t99'"
    )
    .unwrap();
    let alerts = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = std::sync::Arc::clone(&alerts);
    s.shell.update(&mut s.app, |shell, _| {
        shell.alerts = crate::alerts::Alerts::new(move |_| {
            count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Ok(())
        });
    });
    install(&mut s, Model::read(config.path()));
    assert!(!s.visible("Start repo coordinator + chat"));
    assert!(!s.visible("global-focus"));
    assert!(!s.visible("global-start"));
    s.shell.update(&mut s.app, |shell, cx| {
        assert!(shell.connection_text(&root, false).is_none());
        assert!(shell.coordinator_warning(&root).is_none());
        crate::Shell::wake(
            &root,
            Some("t99"),
            docket_core::question::delivery::Wake::Ready(vec!["test-1.1".into()]),
            cx,
        );
    });
    s.hit("Questions");
    s.hit("Accept");
    s.draw();
    assert!(store.show(&id).unwrap().header.answer.is_some());
    assert_eq!(messages(), "");
    assert_eq!(alerts.load(std::sync::atomic::Ordering::Relaxed), 0);
}

#[test]
fn unlisted_repo_has_no_wake_target() {
    use docket_core::question::delivery::Wake;
    if !isolated("unlisted_repo_has_no_wake_target") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().expect("model");
        model.routing.repos = vec![s.dir.path().join("beta")];
        model.routing.coordinator = Some("t99".into());
        model.routing.coordinator_start = Some("launcher".into());
        let snapshot = docket_core::herdr::snapshot();
        assert!(model.routing.link(&root, &snapshot).is_none());
        model.routes = model.routing.links(&snapshot);
        assert!(!model.routes.contains_key(&root));
        for wake in [
            Wake::Ready(vec!["test-1".into()]),
            Wake::Merged("alpha".into(), 7),
            Wake::Closed("alpha".into(), 7),
            Wake::Triage("test-1".into(), None),
            Wake::Unparked("alpha".into()),
        ] {
            crate::Shell::wake(&root, model.coordinator(&root), wake, cx);
        }
        assert!(shell.connection_text(&root, false).is_none());
        assert!(
            shell
                .connection_panel(&root, crate::theme::Theme::default(), cx)
                .is_none()
        );
    });
    s.app.run_until_parked();
    assert_eq!(messages(), "");
}

#[test]
fn failed_answer_is_a_priority_decision() {
    use docket_wire::{Action, Reply, Request, Response};
    let mut s = Session::sized(658., 689.);
    let root = s.dir.path().join("alpha");
    docket_core::Repository::load(&root)
        .unwrap()
        .edit_go("test-1.1", true, Some(docket_core::Role::Owner))
        .unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().repos[0] =
            docket_core::Repository::load(&root).unwrap().into();
        crate::pulls::tests::seed_empty_ledger_pulls(&mut shell.pulls, &root);
    });
    let (_, id) = s.ask_named(None, "test-1.1", "Keep the CSV export?", "test-1.1", "Yes");
    s.hit("Decisions");
    s.shell.update(&mut s.app, |shell, cx| {
        for action in [
            Action::Question(id.clone()),
            Action::Answer(id, Response::Accept),
        ] {
            let reply = shell.request(Request::Send(action)).0;
            assert!(matches!(reply, Reply::State(_)), "{reply:?}");
        }
        let model = shell.model.as_mut().unwrap();
        model.routing.repos = vec![root.clone()];
        model.routes = model
            .routing
            .links(&Ok(docket_core::herdr::Snapshot::default()));
        shell.deliver_using(cx, |_, _, _, _, _| {
            (
                "coordinator".into(),
                Err(docket_core::question::delivery::DeliveryError::Refused(
                    "terminal status changed".into(),
                )),
            )
        });
    });
    s.app.run_until_parked();
    assert_eq!(s.state().undelivered_answers.get(&root), Some(&1));
    s.choose_desk_queue("All decisions");
    s.bounds("Answer not delivered");
    s.bounds("Resend");
    assert!(!s.visible("Open History"));
    s.assert_desk_count(1);

    drop(s.ask_named(None, "test-1.1", "Use UTC?", "test-1.1", "Yes"));
    s.assert_desk_count(2);
    assert!(s.bounds("Answer not delivered").top() < s.bounds("Questions 1").top());
}

#[test]
fn resend_uses_new_coordinator() {
    use docket_wire::{Action, Reply, Request, Response};
    if !isolated("resend_uses_new_coordinator") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    let (_, id) = s.ask(None);
    let offline = env::temp_dir().join("offline");
    fs::File::create_new(&offline).expect("offline");
    reload_override(&mut s);
    let answer = |s: &mut Session, response| {
        s.shell.update(&mut s.app, |shell, cx| {
            for action in [
                Action::Question(id.clone()),
                Action::Answer(id.clone(), response),
            ] {
                let reply = shell.request(Request::Send(action)).0;
                assert!(matches!(reply, Reply::State(_)), "{reply:?}");
            }
            shell.deliver(cx);
        });
        s.app.run_until_parked();
    };
    answer(&mut s, Response::Write("private".into()));
    assert_eq!(s.state().undelivered_answers.get(&root), Some(&1));
    fs::remove_file(offline).expect("online");
    coordinator_at(&root);
    reload_override(&mut s);
    assert_eq!(messages(), "");
    answer(&mut s, Response::Resend);
    assert!(s.state().undelivered_answers.is_empty());
    assert_eq!(
        messages(),
        format!(
            "send --json t42 [docket question {id}] answered. Run: docket question show {id}\n"
        )
    );
}

#[test]
fn review_desk_resends_a_saved_answer() {
    use docket_wire::{Action, Reply, Request, Response};
    if !isolated("review_desk_resends_a_saved_answer") {
        return;
    }
    let mut s = Session::sized(1198., 689.);
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    let (_, id) = s.ask(None);
    coordinator_at(&root);
    reload_override(&mut s);
    if !s.visible("Switch queue") {
        s.hit("Decisions");
    }
    s.shell.update(&mut s.app, |shell, cx| {
        for action in [
            Action::Question(id.clone()),
            Action::Answer(id.clone(), Response::Accept),
        ] {
            let reply = shell.request(Request::Send(action)).0;
            assert!(matches!(reply, Reply::State(_)), "{reply:?}");
        }
        shell.deliver_using(cx, |_, _, _, _, _| {
            (
                "t42".into(),
                Err(docket_core::question::delivery::DeliveryError::Refused(
                    "terminal status changed".into(),
                )),
            )
        });
    });
    s.app.run_until_parked();
    assert_eq!(s.state().undelivered_answers.get(&root), Some(&1));
    let warning = s.bounds("warning alpha");
    s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
        position: warning.center(),
        ..Default::default()
    }));
    s.wait(900);
    s.bounds("Tooltip alpha\nCoordinator: t42 · t42 (role=coordinator) · Configured address unavailable: t99, t11\n\n1 answer was not delivered.\nChoose Resend on the Review desk.");
    s.choose_desk_queue("All decisions");
    s.click_target("Resend");
    s.draw();
    assert!(s.state().undelivered_answers.is_empty());
    assert!(!s.visible("Answer not delivered"));
    assert!(!s.visible("warning alpha"));
    assert_eq!(
        messages()
            .matches(&format!("[docket question {id}] answered."))
            .count(),
        1
    );
}

#[test]
fn replaced_coordinator() {
    if !isolated("replaced_coordinator") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    coordinator_at(&root);
    reload_override(&mut s);
    s.hit("test-1.1");
    s.hit("Approval");
    s.hit("Approve");
    reload_override(&mut s);
    reload_override(&mut s);
    assert!(
        docket_core::Repository::load(&root)
            .expect("repo")
            .go_source("test-1.1")
            .is_some()
    );
    assert_eq!(messages(), "send --json t42 [docket] ready: test-1.1\n");
}

#[test]
fn closed_dependant_labels_its_open_blocker_in_review() {
    if !isolated("closed_dependant_labels_its_open_blocker_in_review") {
        return;
    }
    let mut s = Session::sized(1198., 689.);
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    docket_core::Repository::load(&root)
        .unwrap()
        .edit_go("test-1.1", true, Some(docket_core::Role::Owner))
        .unwrap();
    docket_core::Repository::write(&root, |repo| {
        let mut task = super::proposed_task(repo, "Completed work".into(), Some("test-1".into()))?;
        task.blocked_by.push("test-1.1".into());
        task.transition(docket_core::status::Event::Close, "2026-12-14");
        task.close_reason = Some("Done".into());
        Ok(task)
    })
    .unwrap();
    reload(&mut s, Some("t99"));
    s.graph();
    assert!(s.visible("node test-1.1 in review"));
    watch_shot(&mut s, "review-graph");
    s.hit("Board");
    s.draw();
    assert!(s.visible("board test-1.1 · in review"));
    watch_shot(&mut s, "review-board");
}

#[test]
fn go_wording_on_graph_and_reader() {
    if !isolated("go_wording_on_graph_and_reader") {
        return;
    }
    for width in [658., 1198.] {
        for (mark, label, action) in [
            (Some("test-1"), "Approved via test-1", "Approve separately"),
            (Some("test-1.1"), "Approved", "Remove Go"),
            (None, "", "Approve"),
        ] {
            let mut s = Session::sized(width, 689.);
            stub(s.dir.path(), "echo '[]'");
            let root = s.dir.path().join("alpha");
            if let Some(id) = mark {
                docket_core::Repository::load(&root)
                    .unwrap()
                    .edit_go(id, true, Some(docket_core::Role::Owner))
                    .unwrap();
            }
            reload(&mut s, Some("t99"));
            s.graph();
            for status in ["Approved", "Approved via test-1"] {
                assert_eq!(
                    s.visible(&format!("node test-1.1 {status}")),
                    label == status
                );
            }
            s.hit("test-1.1");
            s.draw();
            for status in ["Approved", "Approved via test-1"] {
                let header = status.replace("via", "through epic");
                assert_eq!(s.visible(&format!("reader {header}")), label == status);
            }
            s.hit("Approval");
            s.draw();
            assert!(s.visible("Move to Backlog"));
            for button in ["Approve separately", "Remove Go", "Approve"] {
                assert_eq!(s.visible(button), action == button);
            }
            if mark == Some("test-1") {
                watch_shot(&mut s, &format!("inherited-{width}"));
                s.hit(action);
                s.draw();
                s.hit("Approval");
                s.draw();
                assert!(s.visible("Remove Go"));
                let mut repo = docket_core::Repository::load(&root).unwrap();
                let owner = Some(docket_core::Role::Owner);
                repo.edit_go("test-1", false, owner).unwrap();
                assert_eq!(repo.go_source("test-1.1").unwrap().id, "test-1.1");
                repo.edit_go("test-1", true, owner).unwrap();
                s.hit("Remove Go");
                s.draw();
                assert!(s.visible("reader Approved through epic test-1"));
                assert!(!s.visible("Approve"));
            }
        }
    }
}

#[test]
fn design_wait_stops_an_ended_trial_from_counting_as_stalled() {
    if !isolated("design_wait_stops_an_ended_trial_from_counting_as_stalled") {
        return;
    }
    fs::File::create_new(env::temp_dir().join("build")).unwrap();
    fs::File::create_new(env::temp_dir().join("turn-ended")).unwrap();
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    docket_core::Repository::load(&root)
        .unwrap()
        .edit_go("test-1.1", true, Some(docket_core::Role::Owner))
        .unwrap();
    reload(&mut s, Some("t99"));
    s.hit("Board");
    if s.visible("tile-test-1") {
        s.hit("tile-test-1");
    }
    let text = "board test-1.1 · No coordinator handoff recorded";
    s.bounds(text);
    s.bounds("1 stalled");
    docket_core::Repository::write(&root, |repo| {
        let mut ticket = repo.get("test-1.1").unwrap().clone();
        ticket.labels.push("design".into());
        Ok(ticket)
    })
    .unwrap();
    reload(&mut s, Some("t99"));
    assert_eq!(
        s.state().pickup_by_repo[&root]["test-1.1"].pickup,
        "needs_design"
    );
    assert!(!s.visible(text));
    assert!(!s.visible("1 stalled"));
}

#[test]
fn unreported_turn_on_go_and_board() {
    if !isolated("unreported_turn_on_go_and_board") {
        return;
    }
    fs::File::create(env::temp_dir().join("build")).unwrap();
    fs::File::create(env::temp_dir().join("turn-ended")).unwrap();
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 800.);
        stub(s.dir.path(), "echo '[]'");
        let root = s.dir.path().join("alpha");
        docket_core::Repository::load(&root)
            .unwrap()
            .edit_go("test-1.1", true, Some(docket_core::Role::Owner))
            .unwrap();
        reload(&mut s, Some("t99"));
        if width < 800. {
            s.hit("Decisions");
        }
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        let state = s.state();
        watch_shot(&mut s, &format!("go-{width}"));
        if width < 800. {
            s.hit("Tickets");
        }
        s.hit("Board");
        if s.visible("tile-test-1") {
            s.hit("tile-test-1");
        }
        watch_shot(&mut s, &format!("board-{width}"));
        assert_eq!(state.pickup_by_repo[&root]["test-1.1"].pickup, "turn_ended");
        assert_eq!(state.stalled_by_repo[&root], 1);
        let repo = docket_core::Repository::load(&root).unwrap();
        let board = s
            .shell
            .update(&mut s.app, |shell, _| shell.dashboard(&repo));
        let [_, ready, _, building, stalled, _] = &board.lanes.headers;
        assert_eq!((ready.count, building.count, stalled.count), (0, 0, 1));
        s.bounds("board test-1.1 · No coordinator handoff recorded");

        stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
        s.wait(120_000);
        s.shell.update(&mut s.app, crate::Shell::activate_pulls);
        s.draw();
        reload(&mut s, Some("t99"));
        let reviewed = s.state();
        assert_eq!(reviewed.stalled_by_repo[&root], 0);
        assert_eq!(
            reviewed.pickup_by_repo[&root]["test-1.1"].pickup,
            "waiting_on_you"
        );
        watch_shot(&mut s, &format!("review-{width}"));
    }
}

#[test]
fn stalled_go_group_and_status_follow_the_same_observation() {
    if !isolated("stalled_go_group_and_status_follow_the_same_observation") {
        return;
    }
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 800.);
        stub(s.dir.path(), "echo '[]'");
        let root = s.dir.path().join("alpha");
        let first = root.join("tickets/test-1.1.md");
        let template = fs::read_to_string(&first).unwrap();
        for (id, title, blocker) in [
            ("test-1.1", "Define invoice fields", ""),
            ("test-1.2", "Land the integration branch", ""),
            ("test-1.3", "Refresh the export index", "test-1.2"),
            ("test-1.4", "Choose an invoice format", ""),
            ("test-1.5", "Preview invoices", "test-1.1"),
        ] {
            fs::File::create(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(
                    template
                        .replace("test-1.1", id)
                        .replace("Read me", title)
                        .replace("Hello.", "Use the fields shared by both exports.")
                        .replace("blocked_by: []", &format!("blocked_by: [{blocker}]"))
                        .as_bytes(),
                )
                .unwrap();
        }
        let mut repo = docket_core::Repository::load(&root).unwrap();
        for id in ["test-1.2", "test-1.3", "test-1.4"] {
            repo.edit_go(id, true, Some(docket_core::Role::Owner))
                .unwrap();
        }
        reload(&mut s, Some("t99"));
        if width < 800. {
            s.hit("Decisions");
        }
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        let state = s.state();
        assert_eq!(state.stalled_by_repo[&root], 2);
        assert_eq!(
            state.stalled[&root]
                .iter()
                .map(|row| row.id.as_str())
                .collect::<Vec<_>>(),
            ["test-1.2", "test-1.4"]
        );
        assert_eq!(state.go_by_repo[&root], 2);
        assert!(s.bounds("read go test-1.5").bottom() < s.bounds("Stuck · nobody on it 2").top());
        assert!(!s.visible("stalled chip"));
        s.bounds("1 waiting on test-1.2");
        watch_shot(&mut s, &format!("stalled-{width}"));
        s.text_at("Nothing is working on this", 0);
        for id in ["test-1.2", "test-1.4"] {
            repo.hold(id, "Revisit scope", "rescope", "t99", &[])
                .unwrap();
        }
        reload(&mut s, Some("t99"));
        assert_eq!(s.state().stalled_by_repo[&root], 0);
        assert!(s.state().stalled[&root].is_empty());
    }
}

#[test]
fn pending_go_clicks() {
    if !isolated("pending_go_clicks") {
        return;
    }
    fs::File::create_new(env::temp_dir().join("build"))
        .unwrap()
        .write_all(b"test-1.3\n")
        .unwrap();
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 1600.);
        stub(s.dir.path(), "echo '[]'");
        let root = s.dir.path().join("alpha");
        let first = root.join("tickets/test-1.1.md");
        let template = fs::read_to_string(&first).unwrap();
        fs::File::create(&first)
            .unwrap()
            .write_all(
                template
                    .replace("Read me", "Define invoice fields")
                    .replace("Hello.", "List the fields used by both exports.")
                    .as_bytes(),
            )
            .unwrap();
        for (id, title) in [
            ("test-1.2", "Export invoices"),
            ("test-1.3", "Preview the export"),
        ] {
            fs::File::create_new(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(
                    template
                        .replace("test-1.1", id)
                        .replace("Read me", title)
                        .replace("Hello.", "Use the shared invoice fields.")
                        .replace("blocked_by: []", "blocked_by: [test-1.1]")
                        .as_bytes(),
                )
                .unwrap();
        }
        reload(&mut s, None);
        if width < 800. {
            s.hit("Decisions");
        }
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        assert_eq!(s.state().go_by_repo[&root], 3);
        watch_shot(&mut s, &format!("decisions-{width}"));
        s.hit("Approve all ready");
        s.hit("Confirm");
        assert_eq!(s.state().go_by_repo[&root], 2);
        s.hit("mark go test-1.2");
        assert_eq!(s.state().go_by_repo[&root], 1);
        s.row_action("test-1.3", "Move to Backlog");
        s.hit("Park");
        reload(&mut s, None);
        assert_eq!(s.state().go_by_repo[&root], 0);
        let repo = docket_core::Repository::load(&root).unwrap();
        assert!(repo.go_source("test-1.2").is_some());
        assert_eq!(repo.ready_go(None, None).len(), 1);
        assert_eq!(repo.backlog()[0].ticket.id, "test-1.3");
    }
}

#[test]
fn go_tab_batch_only_marks_the_reviewed_waiting_set() {
    if !isolated("go_tab_batch_only_marks_the_reviewed_waiting_set") {
        return;
    }
    let mut s = Session::sized(1198., 1400.);
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    let first = root.join("tickets/test-1.1.md");
    let template = fs::read_to_string(&first).unwrap();
    for id in ["test-1.2", "test-1.3"] {
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(template.replace("test-1.1", id).as_bytes())
            .unwrap();
    }
    reload(&mut s, None);
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.row_action("test-1.2", "Move to Backlog");
    s.hit("Park");
    reload(&mut s, None);
    assert_eq!(s.state().go_by_repo[&root], 2);
    s.hit("Approve all ready");
    s.hit("Cancel");
    let marked = || {
        docket_core::Repository::load(&root)
            .unwrap()
            .ready_go(None, None)
            .iter()
            .map(|t| t.id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(marked(), Vec::<String>::new());
    s.hit("Approve all ready");
    fs::OpenOptions::new()
        .append(true)
        .open(&first)
        .unwrap()
        .write_all(b"## Details\nNew information.\n")
        .unwrap();
    s.hit("Confirm");
    s.bounds("Not saved. alpha: Ready work changed. Review Work approvals. Try again.");
    assert_eq!(marked(), Vec::<String>::new());
    fs::File::create(&first)
        .unwrap()
        .write_all(template.replace("## Touches", "## Other").as_bytes())
        .unwrap();
    reload(&mut s, None);
    s.hit("Approve all ready");
    s.bounds("Missing: Touches.");
    assert!(!s.visible("mark go test-1.1"));
    s.hit("Cancel");
    assert_eq!(marked(), Vec::<String>::new());
    fs::File::create(&first)
        .unwrap()
        .write_all(template.as_bytes())
        .unwrap();
    reload(&mut s, None);
    s.hit("Approve all ready");
    s.hit("Confirm");
    assert_eq!(marked(), ["test-1.1", "test-1.3"]);
    reload(&mut s, None);
    s.hit("Undo Go");
    assert_eq!(marked(), Vec::<String>::new());
    assert_eq!(s.state().go_by_repo[&root], 0);
    assert_eq!(s.state().backlog_by_repo[&root], 3);
}

#[test]
fn backlog_approval_refuses_an_unseen_edit() {
    if !isolated("backlog_approval_refuses_an_unseen_edit") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    docket_core::Repository::triage(
        &root,
        "test-1.1",
        docket_core::Triage::Park,
        docket_core::Role::Owner,
    )
    .unwrap();
    reload(&mut s, None);
    s.hit("Backlog tab");
    fs::OpenOptions::new()
        .append(true)
        .open(root.join("tickets/test-1.1.md"))
        .unwrap()
        .write_all(b"Changed scope.\n")
        .unwrap();
    s.hit("backlog Approve test-1.1");
    let repo = docket_core::Repository::load(&root).unwrap();
    assert_eq!(repo.backlog().len(), 1);
    assert!(repo.get("test-1.1").unwrap().own_go().is_none());
}

#[test]
fn backlog_history_never_parks_or_brings_back() {
    use gpui::{
        EntityInputHandler,
        NavigationDirection::{Back, Forward},
    };
    if !isolated("backlog_history_never_parks_or_brings_back") {
        return;
    }
    let mut s = Session::sized(1198., 800.);
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    let ticket = root.join("tickets/test-1.1.md");
    let refresh = |s: &mut Session| {
        let mut model = Model::default();
        model.add_repo(docket_core::Repository::load(&root).expect("alpha"));
        install(s, model);
    };
    s.hit("needs you alpha");
    s.row_action("test-1.1", "Move to Backlog");
    let editor = s.shell.update(&mut s.app, |shell, _| {
        shell.backlog.editor.clone().expect("reason")
    });
    let type_reason = |s: &mut Session, text: &str| {
        s.app
            .update_window(s.handle.into(), |_, w, cx| {
                editor.update(cx, |input, cx| {
                    assert!(input.focus.is_focused(w));
                    input.replace_text_in_range(None, text, w, cx);
                });
            })
            .expect("type reason");
        s.draw();
    };
    type_reason(&mut s, "Wat");
    s.list_key("alt-left");
    assert_eq!(s.state().screen, "Go");
    type_reason(&mut s, "i");
    s.list_key("enter");
    refresh(&mut s);
    assert_eq!(
        docket_core::Repository::load(&root)
            .expect("repo")
            .backlog()
            .first()
            .expect("parked")
            .reason,
        Some("Wait")
    );
    let parked = fs::read(&ticket).expect("parked");
    let sent = messages();
    s.side(Back);
    assert_eq!(s.state().history_position, 0);
    assert_eq!(fs::read(&ticket).expect("still parked"), parked);
    s.side(Forward);
    s.hit("Backlog tab");
    s.hit("read backlog test-1.1");
    assert_eq!(s.state().ticket_selection.as_deref(), Some("test-1.1"));
    s.side(Back);
    assert_eq!(s.state().tickets, "Backlog");
    assert_eq!(s.state().ticket_selection, None);
    s.side(Forward);
    assert_eq!(s.state().ticket_selection.as_deref(), Some("test-1.1"));
    s.hit("Close");
    assert_eq!(fs::read(&ticket).expect("unchanged"), parked);
    assert_eq!(messages(), sent);
    approve_epic(&root);
    refresh(&mut s);
    s.hit("Use epic approval");
    refresh(&mut s);
    let active = fs::read(&ticket).expect("active");
    assert_ne!(active, parked);
    let sent = messages();
    s.side(Back);
    assert_eq!(s.state().tickets, "Backlog");
    assert_eq!(s.state().ticket_selection, None);
    s.side(Forward);
    assert_eq!(s.state().ticket_selection, None);
    assert_eq!(fs::read(&ticket).expect("still active"), active);
    assert_eq!(messages(), sent);
}

#[test]
fn backlog_dates_only_when_recorded() {
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 800.);
        let root = s.dir.path().join("alpha");
        // An older deferred ticket can conflict with a local Go mark.
        docket_core::Repository::load(&root)
            .unwrap()
            .edit_go("test-1.1", true, Some(docket_core::Role::Owner))
            .unwrap();
        let first = root.join("tickets/test-1.1.md");
        let deferred = fs::read_to_string(&first)
            .unwrap()
            .replace("status: open", "status: deferred");
        fs::File::create(first)
            .unwrap()
            .write_all(deferred.as_bytes())
            .unwrap();
        let dated = deferred
            .replace("test-1.1", "test-1.2")
            .replace("Read me", "Check invoices");
        fs::File::create_new(root.join("tickets/test-1.2.md"))
            .unwrap()
            .write_all(
                format!("{dated}\n## Notes\n- 2026-12-13 owner: Backlog: Wait for feedback\n")
                    .as_bytes(),
            )
            .unwrap();
        let mut model = Model::default();
        model.add_repo(docket_core::Repository::load(&root).unwrap());
        install(&mut s, model);
        s.hit("Backlog tab");
        watch_shot(&mut s, &format!("backlog-{width}"));
        s.text_at("2026-12-13", 0);
        s.text_at("test-1.2", 0);
        s.text_at("test-1.1", 0);
        assert!(s.app.update(|cx| {
            !cx.global::<super::TextTargets>()
                .0
                .keys()
                .any(|text| text.contains("date unknown"))
        }));
    }
}

#[test]
fn backlog_round_trip() {
    use gpui::EntityInputHandler;
    if !isolated("backlog_round_trip") {
        return;
    }
    for width in [658., 1198., 1800.] {
        let mut s = Session::sized(width, 800.);
        stub(s.dir.path(), "echo '[]'");
        let root = s.dir.path().join("alpha");
        let beta = s.dir.path().join("beta");
        let refresh = |s: &mut Session| {
            let mut model = Model::default();
            for repo in [&root, &beta] {
                model.add_repo(docket_core::Repository::load(repo).unwrap());
            }
            install(s, model);
        };
        s.hit("needs you alpha");
        s.row_action("test-1.1", "Move to Backlog");
        s.list_key("escape");
        assert_eq!(s.state().go_by_repo[&root], 1);
        s.row_action("test-1.1", "Move to Backlog");
        let editor = s
            .shell
            .update(&mut s.app, |shell, _| shell.backlog.editor.clone().unwrap());
        s.app
            .update_window(s.handle.into(), |_, w, cx| {
                editor.update(cx, |input, cx| {
                    assert!(input.focus.is_focused(w));
                    input.replace_text_in_range(None, "Wait for\nfeedback", w, cx);
                });
            })
            .unwrap();
        s.draw();
        s.list_key("enter");
        refresh(&mut s);
        let state = s.state();
        assert_eq!(state.go_by_repo[&root], 0);
        assert_eq!(state.backlog[&root], ["test-1.1"]);
        assert_eq!(state.backlog_by_repo[&beta], 0);
        let read = || docket_core::Repository::load(&root).unwrap();
        assert_eq!(
            read().backlog().first().unwrap().reason,
            Some("Wait for feedback")
        );
        assert_eq!(read().ready(None, None).len(), 0);
        assert!(docket_core::graph::dashboard(&read(), None).rows.is_empty());
        if width < 800. {
            s.hit("Tickets");
        }
        s.hit("Backlog tab");
        s.hit("read backlog test-1.1");
        assert_eq!(s.state().ticket_selection.as_deref(), Some("test-1.1"));
        s.hit("Close");
        assert_eq!(s.state().tickets, "Backlog");
        s.hit("backlog Approve test-1.1");
        refresh(&mut s);
        assert_eq!(read().ready_go(None, None).len(), 1);
        s.hit("backlog Undo test-1.1");
        refresh(&mut s);
        assert!(read().get("test-1.1").unwrap().own_go().is_none());
        assert!(!s.visible("Use epic approval"));
        assert_eq!(s.state().go_by_repo[&root], 0);
        assert_eq!(s.state().backlog[&root], ["test-1.1"]);
        s.row_action("test-1.1", "Close as stale");
        s.hit("Confirm close");
        refresh(&mut s);
        assert_eq!(
            read().get("test-1.1").unwrap().close_reason.as_deref(),
            Some("stale")
        );
    }
}

#[test]
fn approved_open_pull_is_in_hand_without_a_review_link() {
    if !isolated("approved_open_pull_is_in_hand_without_a_review_link") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    docket_core::Repository::load(&root)
        .unwrap()
        .edit_go("test-1.1", true, Some(docket_core::Role::Owner))
        .unwrap();
    reload_override(&mut s);
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s.hit("Approve");
    s.draw();
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.bounds("In review test-1.1");
    assert!(!s.visible("View PR #7 test-1.1"));
    assert_eq!(s.state().stalled_by_repo[&root], 0);
}

#[test]
fn pickup_pull() {
    if !isolated("pickup_pull") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    docket_core::Repository::load(&root)
        .unwrap()
        .edit_go("test-1.1", true, Some(docket_core::Role::Owner))
        .unwrap();
    reload(&mut s, Some("t99"));
    reload(&mut s, Some("t99"));
    assert_eq!(messages(), "");
    assert_eq!(
        s.state().pickup_by_repo[&root]["test-1.1"].pickup,
        "waiting_on_you"
    );
    stub(
        s.dir.path(),
        r#"case "$2" in
list) echo '[]' ;;
view) echo '{"state":"CLOSED"}' ;;
esac"#,
    );
    s.wait(120_000);
    s.shell.update(&mut s.app, crate::Shell::activate_pulls);
    s.draw();
    reload(&mut s, Some("t99"));
    assert_eq!(messages().matches("ready: test-1.1").count(), 1);
}

#[test]
fn unreadable_pulls_at_merge_approval_do_not_wake_as_unclaimed() {
    if !isolated("unreadable_pulls_at_merge_approval_do_not_wake_as_unclaimed") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    stub(
        s.dir.path(),
        "echo 'GraphQL: API rate limit already exceeded' >&2; exit 1",
    );
    let file = root.join("tickets/test-1.1.md");
    let text = fs::read_to_string(&file).expect("ticket");
    fs::File::create(&file)
        .expect("ticket file")
        .write_all(
            text.replacen("\n---\n", "\nstage: \"merge-approval\"\n---\n", 1)
                .as_bytes(),
        )
        .expect("stage");
    docket_core::Repository::load(&root)
        .unwrap()
        .edit_go("test-1.1", true, Some(docket_core::Role::Owner))
        .unwrap();
    reload(&mut s, Some("t99"));
    s.shell.update(&mut s.app, crate::Shell::activate_pulls);
    s.draw();
    reload(&mut s, Some("t99"));
    reload(&mut s, Some("t99"));
    assert_ne!(
        s.state().pickup_by_repo[&root]["test-1.1"].pickup,
        "unclaimed"
    );
    assert!(!messages().contains("test-1.1"), "{}", messages());
}

fn step_questions(s: &mut Session) {
    let (questions, id) = s.ask(None);
    questions
        .respond(
            &questions.show(&id).unwrap(),
            docket_core::question::Action::Accept,
        )
        .unwrap();
    let _question = s.ask_named(
        None,
        "test-1.1",
        "Ready for the next edition?",
        "test-1.1",
        "Yes",
    );
}
fn step_tickets(alpha: &Path) {
    let template = super::COMPLETE;
    for (id, title, status) in [
        ("test-2", "Verify the first backup", "open"),
        ("test-3", "Retire the old drive", "deferred"),
        ("test-4", "Check the theme in daylight", "deferred"),
        ("test-5", "Move settings to the new layout", "open"),
        ("test-6", "Verify the new display", "open"),
    ] {
        let mut text = template
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("status: open", &format!("status: {status}"));
        if status == "deferred" {
            text.push_str("\n## Notes\n- 2026-12-13 owner: Backlog\n");
        }
        fs::File::create_new(alpha.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
}

fn step_fixture(s: &mut Session) {
    trial_fixture(s, false);
}
fn trial_fixture(s: &mut Session, linked: bool) {
    let alpha = s.dir.path().join("alpha");
    let beta = s.dir.path().join("beta");
    step_questions(s);
    writeln!(
        fs::File::create_new(beta.join("docket.toml")).unwrap(),
        "prefix='{}'",
        if linked { "beta" } else { "test" }
    )
    .unwrap();
    step_tickets(&alpha);
    let rows = [
        (
            Some("test-2"),
            "Attach the backup drive and run the first backup.",
            "I'll verify the archive and schedule nightly runs.",
            Some("just backup --first"),
        ),
        (
            None,
            "Check the new theme in daylight.",
            "I'll publish the palette.",
            None,
        ),
        (
            Some("test-1.1"),
            "Close the app and run the cutover.",
            "I'll compare the old and new indexes.",
            Some("just cutover"),
        ),
        (
            None,
            "Link the shared settings folder.",
            "I'll check that sync picks it up.",
            Some("ln -s ~/Shared/settings ~/.settings"),
        ),
        (
            Some("test-5"),
            "Run the migration in the main checkout.",
            "I'll check the migrated settings.",
            Some("just migrate"),
        ),
        (
            None,
            "Connect the second display.",
            "I'll verify the layout.",
            None,
        ),
        (
            None,
            "Sign in to the preview build.",
            "I'll check the account sync.",
            None,
        ),
        (
            None,
            "Open the sample project.",
            "I'll check the import report.",
            Some("~/Samples/Maps"),
        ),
    ];
    for (root, items) in [(&alpha, &rows[..5]), (&beta, &rows[5..])] {
        let store = docket_core::steps::Steps::open(root).unwrap();
        for &(ticket, what, then, copy) in items {
            store.create(ticket, what, then, copy, "t99").unwrap();
        }
    }
    let mut repo = docket_core::Repository::load(&alpha).unwrap();
    repo.edit_go("test-6", true, Some(docket_core::Role::Owner))
        .unwrap();
    let trial = "Connect the second monitor. You should see the desktop on both screens.";
    if linked {
        let step = docket_core::steps::Steps::open(&alpha)
            .unwrap()
            .create(Some("test-6"), trial, "Check the layout.", None, "t99")
            .unwrap();
        repo.hold(
            "test-6",
            "Waiting on the owner's answer",
            &step.id,
            "t99",
            std::slice::from_ref(&alpha),
        )
        .unwrap();
    } else {
        repo.hold("test-6", trial, "owner", "t99", &[]).unwrap();
    }
    let config = docket_platform::window_config().unwrap();
    assert!(config.starts_with(env::temp_dir()));
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    writeln!(
        fs::File::create(&config).unwrap(),
        "repos = [{alpha:?},{beta:?}]\ncoordinator = 't99'"
    )
    .unwrap();
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    install(s, Model::read(&config));
    s.shell.update(&mut s.app, crate::Shell::start_pulls);
    s.draw();
    s.draw();
}
mod steps;

#[test]
fn two_tickets_one_build() {
    if !isolated("two_tickets_one_build") {
        return;
    }
    fs::File::create_new(env::temp_dir().join("build"))
        .unwrap()
        .write_all(b"test-1.1,test-2\n")
        .unwrap();
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    docket_core::Repository::write(&root, |repo| {
        let mut ticket = repo.get("test-1.1").unwrap().clone();
        ticket.id = "test-2".into();
        Ok(ticket)
    })
    .unwrap();
    let mut repo = docket_core::Repository::load(&root).unwrap();
    for id in ["test-1.1", "test-2"] {
        repo.edit_go(id, true, Some(docket_core::Role::Owner))
            .unwrap();
    }
    reload(&mut s, Some("t99"));
    s.bounds("1 running");
    s.bounds("Limit: 8");
    assert_eq!(s.bounds("test-1.1").origin.x, s.bounds("test-2").origin.x);
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.bounds("building test-1.1");
    s.bounds("building test-2");
    assert!(!s.visible("Choose Set limit for all projects below to let approved work start."));
    assert_eq!(messages(), "");
}

fn pickup_shot(s: &mut Session, width: f32, view: &str) {
    if let Some(dir) = env::var_os("DOCKET_PICKUP_SHOTS") {
        s.save_offscreen_fixture(dir, &format!("{view}-{width}"));
    }
}

fn check_limit_prompt(s: &mut Session, width: f32) {
    s.bounds(if width < 860. {
        "1 running"
    } else {
        "1 running in all projects"
    });
    let label = "Set limit for all projects";
    assert!(s.bounds(label).right() <= gpui::px(width));
    s.bounds("Choose Set limit for all projects below to let approved work start.");
    pickup_shot(s, width, "go");
    s.hit(label);
    s.bounds("Global-Clear");
    s.hit(label);
}

fn check_slot_card_copy(s: &mut Session, width: f32) {
    let copy = s.bounds("Copy number test-1.42");
    let (id, title) = s.app.update(|cx| {
        let text = &cx.global::<super::TextTargets>().0;
        (
            text["test-1.42"].bounds(),
            text["Export the weekly report"].bounds(),
        )
    });
    assert!(
        title.top() > id.top() && u32::from(title.top()) <= u32::from(id.top()).saturating_add(22),
        "{width}px: title {title:?} should start on the line after the ticket ID {id:?}"
    );
    if width < 800. {
        assert!(
            copy.top() < id.top() && copy.left() > title.left(),
            "narrow Copy {copy:?} belongs beside the marks, above the ID {id:?}"
        );
    } else {
        assert!(copy.left() >= id.right() && copy.top() < title.top());
    }
    let selection = s.state().ticket_selection;
    s.copy_number("test-1.42");
    assert_eq!(s.state().ticket_selection, selection);
}

fn check_slot_rows(s: &mut Session, config: &Path, width: f32) {
    let mut full = Model::read(config);
    full.limits.global = Some(1);
    install_with_limits(s, full);
    s.hit("Board");
    s.hit("tile-test-1");
    if width > 1000. {
        s.hit("Hide decisions");
    }
    let [blocked, ready, slot, building] =
        ["Blocked (1)", "Ready (1)", "Slot wait (1)", "Building (1)"].map(|label| s.bounds(label));
    assert!(blocked.right() < ready.left());
    assert!(ready.right() < slot.left());
    assert!(slot.right() < building.left());
    assert_eq!(s.bounds("test-1.42").right(), slot.right());
    assert_eq!(s.bounds("test-2").right(), blocked.right());
    let reason = if width < 800. {
        "Slot wait"
    } else {
        "Waiting for a slot"
    };
    s.bounds(&format!("board test-1.42 · {reason}"));
    pickup_shot(s, width, "full");
    check_slot_card_copy(s, width);
    s.hit("Blocked only");
    s.bounds("test-2");
    assert!(!s.visible("test-1.42"));
    assert!(!s.visible("Slot wait (1)"));
    s.hit("Blocked only");
    install_with_limits(s, Model::read(config));
    pickup_shot(s, width, "board");
    assert!(!s.visible("Slot wait (0)"));
    assert!(!s.visible("Slot wait (1)"));
    s.bounds("board test-1.42 · Builds: set limit");
    assert_eq!(s.bounds("test-1.42").origin.x, s.bounds("test-2").origin.x);
    if width > 1000. {
        s.hit("Show decisions");
    }
}

#[test]
fn pickup_rows() {
    if !isolated("pickup_rows") {
        return;
    }
    fs::File::create_new(env::temp_dir().join("parallel")).unwrap();
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 800.);
        stub(s.dir.path(), "echo '[]'");
        let root = s.dir.path().join("alpha");
        let config = s.dir.path().join("config.toml");
        writeln!(
            fs::File::create_new(&config).unwrap(),
            "repos = [{root:?}]\ncoordinator='t99'\nunclaimed_minutes=0"
        )
        .unwrap();
        for (id, title) in [
            ("test-1.1", "Make the ticket list searchable"),
            ("test-2", "Add keyboard navigation"),
            ("test-3", "Group related notes"),
            ("test-1.42", "Export the weekly report"),
        ] {
            docket_core::Repository::write(&root, |repo| {
                let mut ticket = repo.get("test-1.1").unwrap().clone();
                id.clone_into(&mut ticket.id);
                title.clone_into(&mut ticket.title);
                ticket.set_go(false, Some(docket_core::Role::Owner))?;
                Ok(ticket)
            })
            .unwrap();
            docket_core::Repository::load(&root)
                .unwrap()
                .edit_go(id, true, Some(docket_core::Role::Owner))
                .unwrap();
        }
        let repo = docket_core::Repository::load(&root).unwrap();
        repo.hold(
            "test-2",
            "Try Tab and Shift+Tab in the ticket list.",
            "owner",
            "t99",
            &[],
        )
        .unwrap();
        repo.hold(
            "test-3",
            "Split the notes editor into a separate ticket.",
            "rescope",
            "t99",
            &[],
        )
        .unwrap();
        check_slot_rows(&mut s, &config, width);
        s.hit("Backlog tab");
        // Owner steps are not in the Go count, so there is no count to click.
        if width < 880. {
            s.hit("Decisions");
        }
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        assert_eq!(s.state().tickets, "Backlog");
        for label in [
            "building test-1.1",
            "waiting on you test-2",
            "held test-3",
            "waiting for a slot test-1.42",
        ] {
            s.bounds(label);
        }
        let state = s.state();
        assert_eq!(state.stalled_by_repo[&root], 0);
        assert!(state.pickup_by_repo[&root]["test-1.42"].warning.is_none());
        assert_eq!(
            state.pickup_by_repo[&root]["test-1.42"].pickup,
            "waiting_for_slot"
        );
        check_limit_prompt(&mut s, width);
        let position = s.bounds("building test-1.1").center();
        s.dispatch(gpui::PlatformInput::Scroll(gpui::ScrollEvent {
            position,
            delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(-150.))),
            ..Default::default()
        }));
        s.hit("expand test-3");
        s.hit("read go test-3");
        assert_eq!(s.state().ticket_selection.as_deref(), Some("test-3"));
        if width > 1000. {
            use gpui::NavigationDirection::{Back, Forward};
            let sent = messages();
            s.side(Back);
            assert_eq!(s.state().tickets, "Backlog");
            assert_eq!(s.state().decisions, "Go");
            s.bounds("held test-3");
            s.side(Forward);
            assert_eq!(s.state().ticket_selection.as_deref(), Some("test-3"));
            assert_eq!(messages(), sent);
        }
    }
}

#[test]
fn pickup_edges() {
    if !isolated("pickup_edges") {
        return;
    }
    let mut s = Session::sized(658., 800.);
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    let config = s.dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&config).unwrap(),
        "repos = [{root:?}]\ncoordinator='t99'\nunclaimed_minutes=0\n[builds]\nglobal=2"
    )
    .unwrap();
    let refresh = |s: &mut Session| install(s, Model::read(&config));
    let repo = || docket_core::Repository::load(&root).unwrap();
    let id = "test-1.1";
    repo()
        .edit_go(id, true, Some(docket_core::Role::Owner))
        .unwrap();
    repo()
        .hold(id, "Try the shortcut", "owner", "t99", &[])
        .unwrap();
    refresh(&mut s);
    refresh(&mut s);
    assert_eq!(messages(), "");
    // An owner step has no Mark go button, so it is not in the Go count.
    s.hit("Decisions");
    s.hit("Work approvals");
    s.bounds("waiting on you test-1.1");
    assert_eq!(s.state().go_by_repo[&root], 0);
    repo().release(id).unwrap();
    refresh(&mut s);
    refresh(&mut s);
    let line =
        "send --json --if working t99 [docket] ready: test-1.1 This repo has no coordinator.\n";
    assert_eq!(messages(), line);
    s.bounds("reason test-1.1");
    s.bounds("warning alpha");
    let (store, q) = s.ask(None);
    refresh(&mut s);
    refresh(&mut s);
    assert!(s.state().coordinator_warnings.is_empty());
    assert_eq!(messages(), line);
    let file = root.join(".git/docket/questions").join(format!("{q}.md"));
    let saved = fs::read(&file).unwrap();
    fs::File::create(&file)
        .unwrap()
        .write_all(b"unreadable")
        .unwrap();
    refresh(&mut s);
    assert_eq!(messages(), line);
    fs::File::create(&file).unwrap().write_all(&saved).unwrap();
    refresh(&mut s);
    store
        .change(
            &q,
            docket_core::question::Action::Accept,
            Some(docket_core::Role::Owner),
        )
        .unwrap();
    refresh(&mut s);
    refresh(&mut s);
    assert_eq!(messages(), line.repeat(2));
    repo()
        .hold(id, "Split scope", "rescope", "t99", &[])
        .unwrap();
    refresh(&mut s);
    s.bounds("held test-1.1");
    assert!(s.state().coordinator_warnings.is_empty());
    fs::File::create_new(env::temp_dir().join("build")).unwrap();
    refresh(&mut s);
    s.bounds("building test-1.1");
    fs::File::create_new(root.join("tickets/test-2.md"))
        .unwrap()
        .write_all(
            include_str!("../../../docket-core/tests/fixtures/canonical.ticket")
                .replace("test-1", "test-2")
                .as_bytes(),
        )
        .unwrap();
    docket_core::Repository::write(&root, |repo| {
        let mut work = repo.get(id).unwrap().clone();
        work.blocked_by.push("test-2".into());
        Ok(work)
    })
    .unwrap();
    refresh(&mut s);
    s.bounds("building test-1.1");
}

#[test]
fn go_tab_wakes_once() {
    if !isolated("go_tab_wakes_once") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    reload(&mut s, Some("t99"));
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    assert_eq!(s.state().go_by_repo[&root], 1);
    let approve = s.bounds("Approve");
    if approve.bottom() >= s.bounds("Divider").bottom() {
        s.scroll_at(approve.center().x.into(), -250.);
    }
    s.hit("Approve");
    assert!(
        docket_core::Repository::load(&root)
            .unwrap()
            .go_source("test-1.1")
            .is_some(),
        "the addressed approval was not saved"
    );
    reload(&mut s, Some("t99"));
    reload(&mut s, Some("t99"));
    assert_eq!(s.state().go_by_repo[&root], 0);
    assert_eq!(
        messages(),
        "send --json --if working t99 [docket] ready: test-1.1 This repo has no coordinator.\n"
    );
    s.hit("Undo");
    assert_eq!(s.state().go_by_repo[&root], 0);
    assert_eq!(s.state().backlog[&root], ["test-1.1"]);
}

#[test]
fn stale_claim_go() {
    if !isolated("stale_claim_go") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    // Only pre-migration files can have an unapproved active claim.
    let path = root.join("tickets/test-1.1.md");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("status: open", "status: in_progress");
    fs::File::create(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        shell.live = Some(docket_core::herdr::live_tickets().expect("listing"));
    });
    reload(&mut s, Some("t99"));
    s.hit("test-1.1");
    s.draw();
    s.hit("Approval");
    s.hit("Approve");
    reload(&mut s, Some("t99"));
    reload(&mut s, Some("t99"));
    assert!(
        docket_core::Repository::load(&root)
            .expect("repo")
            .go_source("test-1.1")
            .is_some()
    );
    assert_eq!(
        messages(),
        "send --json --if working t99 [docket] ready: test-1.1 This repo has no coordinator.\n"
    );
}

#[test]
fn coordinator_self_build_clears_stale_claim_and_stalled() {
    if !isolated("coordinator_self_build_clears_stale_claim_and_stalled") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    let path = root.join("tickets/test-1.1.md");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("status: open", "status: in_progress");
    fs::File::create(&path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let mut repo = docket_core::Repository::load(&root).unwrap();
    repo.edit_go("test-1.1", true, Some(docket_core::Role::Owner))
        .unwrap();
    let loop_dir = root.join("builds/test-1.1");
    fs::create_dir_all(&loop_dir).unwrap();
    fs::File::create(loop_dir.join("loop.md"))
        .unwrap()
        .write_all(
            b"# Loop: test-1.1\n\n- Build name: self\n- Tickets: test-1.1\n- Worktree: /work/self\n- Branch: feat/self\n- Base SHA: 866e108aaea2865ea736562e48ab9b2b19b5f1df\n- Coordinator: t99\n- Author: coordinator\n",
        )
        .unwrap();

    // Coordinator t99 is live: self-build is building, not stale_claim, not stalled.
    reload(&mut s, Some("t99"));
    s.shell.update(&mut s.app, |shell, _| {
        let repo = shell.repo().unwrap();
        let ticket = repo.get("test-1.1").unwrap();
        assert!(!docket_core::graph::stale_claim(
            ticket,
            shell.live.as_ref()
        ));
        assert_eq!(
            shell.terminals.get("test-1.1"),
            Some(&docket_core::herdr::Build {
                terminal: "t99".into(),
                turn: docket_core::herdr::Turn::Building,
                gate: None,
                usage_limit: None,
            })
        );
    });
    assert!(
        !s.state().stalled[&root]
            .iter()
            .any(|row| row.id == "test-1.1")
    );

    // Coordinator t99 finishes ($TMPDIR/root makes t99 finished and t42 live): stalled again.
    writeln!(
        fs::File::create(env::temp_dir().join("root")).unwrap(),
        "{}",
        root.display()
    )
    .unwrap();
    reload(&mut s, Some("t99"));
    s.shell.update(&mut s.app, |shell, _| {
        let repo = shell.repo().unwrap();
        let ticket = repo.get("test-1.1").unwrap();
        assert!(docket_core::graph::stale_claim(ticket, shell.live.as_ref()));
        assert_eq!(shell.terminals.get("test-1.1"), None);
    });
    assert!(
        s.state().stalled[&root]
            .iter()
            .any(|row| row.id == "test-1.1")
    );
}

fn busy_queue() -> Session {
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    fs::File::create_new(env::temp_dir().join("busy")).expect("busy");
    reload(&mut s, Some("t99"));
    s.hit("test-1.1");
    s.hit("Approval");
    s.hit("Approve");
    reload(&mut s, Some("t99"));
    assert_eq!(messages(), "");
    reload(&mut s, Some("t99"));
    assert_eq!(messages(), "refused\n");
    assert!(s.state().coordinator_warnings.is_empty());
    s
}

fn reload_both(s: &mut Session) {
    let mut model = Model::default();
    model.routing.coordinator = Some("t99".into());
    for name in ["alpha", "beta"] {
        let root = s.dir.path().join(name);
        model.add_repo(docket_core::Repository::load(&root).expect("repo"));
        model.routing.repos.push(root);
    }
    install(s, model);
}

#[test]
fn go_tab_retries_single_and_batch_while_another_checkout_is_open() {
    if !isolated("go_tab_retries_single_and_batch_while_another_checkout_is_open") {
        return;
    }
    for batch in [false, true] {
        let mut s = Session::sized(1198., 854.);
        stub(s.dir.path(), "echo '[]'");
        let root = s.dir.path().join("alpha");
        if batch {
            let child = fs::read_to_string(root.join("tickets/test-1.1.md")).expect("child");
            fs::File::create_new(root.join("tickets/test-1.2.md"))
                .expect("second child")
                .write_all(child.replace("test-1.1", "test-1.2").as_bytes())
                .expect("write child");
        }
        let busy = env::temp_dir().join("busy");
        fs::File::create_new(&busy).expect("busy");
        reload_both(&mut s);
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        if batch {
            s.hit("Approve all ready");
            s.hit("Confirm");
        } else {
            s.hit("Approve");
        }
        s.hit("beta");
        reload_both(&mut s);
        assert_eq!(messages(), "");
        reload_both(&mut s);
        assert_eq!(messages(), "refused\n");
        assert!(s.state().coordinator_warnings.is_empty());
        fs::remove_file(busy).expect("free");
        s.wait(1100);
        assert_eq!(s.state().repo.as_deref(), Some("beta"));
        let ids = if batch {
            "test-1.1 test-1.2"
        } else {
            "test-1.1"
        };
        let expected = format!(
            "refused\nsend --json --if working t99 [docket] ready: {ids} This repo has no coordinator.\n"
        );
        assert_eq!(messages(), expected);
        s.hit("alpha");
        reload_both(&mut s);
        s.wait(8000);
        assert_eq!(messages(), expected);
        assert!(s.state().coordinator_warnings.is_empty());
        fs::remove_file(env::temp_dir().join("messages")).expect("clear log");
    }
}

#[test]
fn busy_then_free() {
    if !isolated("busy_then_free") {
        return;
    }
    let mut s = busy_queue();
    s.wait(900);
    assert_eq!(messages(), "refused\n");
    fs::remove_file(env::temp_dir().join("busy")).expect("free");
    s.wait(200);
    reload(&mut s, Some("t99"));
    s.wait(8000);
    assert_eq!(
        messages(),
        "refused\nsend --json --if working t99 [docket] ready: test-1.1 This repo has no coordinator.\n"
    );
    assert!(s.state().coordinator_warnings.is_empty());
}

#[test]
fn replaced_during_retry() {
    if !isolated("replaced_during_retry") {
        return;
    }
    let mut s = busy_queue();
    fs::remove_file(env::temp_dir().join("busy")).expect("free");
    coordinator_at(&s.dir.path().join("alpha"));
    s.wait(1100);
    reload_override(&mut s);
    assert_eq!(
        messages(),
        "refused\nsend --json t42 [docket] ready: test-1.1\n"
    );
}

#[test]
fn building_during_retry() {
    if !isolated("building_during_retry") {
        return;
    }
    let mut s = busy_queue();
    fs::File::create_new(env::temp_dir().join("build")).expect("build");
    s.wait(1100);
    assert_eq!(messages(), "refused\n");
    assert!(s.state().coordinator_warnings.is_empty());
}

#[test]
fn withdrawn_during_retry() {
    if !isolated("withdrawn_during_retry") {
        return;
    }
    let mut s = busy_queue();
    docket_core::Repository::load(&s.dir.path().join("alpha"))
        .expect("repo")
        .edit_go("test-1.1", false, Some(docket_core::Role::Owner))
        .expect("withdraw");
    reload(&mut s, Some("t99"));
    s.wait(1100);
    assert_eq!(messages(), "refused\n");
    assert!(s.state().coordinator_warnings.is_empty());
}

#[test]
fn ambiguous_until_claimed() {
    if !isolated("ambiguous_until_claimed") {
        return;
    }
    let mut s = busy_queue();
    fs::remove_file(env::temp_dir().join("busy")).expect("free");
    fs::File::create_new(env::temp_dir().join("fail")).expect("ambiguous");
    reload_both(&mut s);
    s.hit("beta");
    s.wait(1100);
    reload_both(&mut s);
    s.wait(8000);
    s.draw();
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    s.bounds("warning alpha");
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, _| {
        let link = &shell.model.as_ref().expect("model").routes[&root];
        assert_eq!(
            link.state(shell.delivery_trouble(&root)),
            docket_core::coordinator::link::State::Trouble
        );
        assert!(!link.state(shell.delivery_trouble(&root)).can_start());
        assert!(!link.state(shell.delivery_trouble(&root)).can_focus());
        let text = shell.connection_text(&root, false).expect("trouble status");
        assert_eq!(text.matches("may not have reached").count(), 1);
        assert!(!text.contains("Coordinator:"));
    });
    assert_eq!(s.state().coordinator_warnings.len(), 1);
    assert!(
        s.state()
            .coordinator_warnings
            .values()
            .any(|warning| warning.contains("may not have reached") && warning.contains("draft"))
    );
    s.hit("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        shell.slots = Some(crate::SlotReading::Loading);
        shell.refresh_ready(false, cx);
    });
    s.draw();
    if !s.visible("Switch queue") {
        s.hit("Decisions");
    }
    s.choose_desk_queue("All decisions");
    s.bounds("Go mark delivery not confirmed");
    s.assert_desk_count(1);
    assert_eq!(
        docket_core::owner_ops::notice_book::load(&root)
            .unwrap()
            .ready["test-1.1"]
            .outcome,
        docket_core::owner_ops::notice_book::Outcome::Uncertain,
    );
    assert!(!s.visible("Resend"));
    s.click_target("Open decision");
    s.bounds("Other decisions");
    s.bounds("Approved 1");
    assert!(
        s.shell
            .update(&mut s.app, |shell, _| shell.desk_go_reader("test-1.1"))
    );
    assert_eq!(messages().lines().count(), 2);
    docket_core::Repository::write(&s.dir.path().join("alpha"), |repo| {
        let mut ticket = repo.get("test-1.1").expect("ticket").clone();
        ticket.transition(docket_core::status::Event::Start, "");
        Ok(ticket)
    })
    .expect("claim");
    reload_both(&mut s);
    assert!(s.state().coordinator_warnings.is_empty());
    s.hit("alpha");
    assert!(s.state().coordinator_warnings.is_empty());
    assert_eq!(messages().lines().count(), 2);
}

#[test]
fn review_desk_resends_only_the_failed_ready_notice() {
    if !isolated("review_desk_resends_only_the_failed_ready_notice") {
        return;
    }
    let mut s = busy_queue();
    for delay in [1000, 2000, 4000] {
        s.wait(delay);
    }
    assert_eq!(messages(), "refused\n".repeat(4));
    s.hit("Close");
    s.choose_desk_queue("All decisions");
    s.bounds("Go mark not delivered");
    s.assert_desk_count(1);
    let root = s.dir.path().join("alpha");
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.window_warning(&root))
            .as_deref(),
        Some("A Go notice was not delivered.\nChoose Resend on the Review desk.")
    );
    fs::remove_file(env::temp_dir().join("busy")).expect("free");
    let build = env::temp_dir().join("build");
    fs::File::create_new(&build).expect("build started without a refresh");
    s.click_target("Resend");
    s.draw();
    assert_eq!(messages(), "refused\n".repeat(4));
    s.bounds("Go mark not delivered");
    fs::remove_file(build).expect("build ended");
    s.click_target("Resend");
    s.draw();
    assert!(!s.visible("Go mark not delivered"));
    assert!(messages().ends_with("ready: test-1.1 This repo has no coordinator.\n"));
    assert!(s.state().coordinator_warnings.is_empty());
}

#[test]
fn exhausted_then_success() {
    if !isolated("exhausted_then_success") {
        return;
    }
    let mut s = busy_queue();
    for delay in [1000, 2000, 4000] {
        assert!(s.state().coordinator_warnings.is_empty());
        s.wait(delay);
    }
    assert_eq!(messages(), "refused\n".repeat(4));
    assert_eq!(s.state().coordinator_warnings.len(), 1);
    fs::remove_file(env::temp_dir().join("busy")).expect("free");
    let root = s.dir.path().join("alpha");
    docket_core::Repository::write(&root, |repo| {
        let mut ticket = repo.get("test-1.1").expect("child").clone();
        ticket.id = "test-1.2".into();
        Ok(ticket)
    })
    .expect("new child");
    docket_core::Repository::load(&root)
        .expect("repo")
        .edit_go("test-1.2", true, Some(docket_core::Role::Owner))
        .expect("approve child");
    reload(&mut s, Some("t99"));
    reload(&mut s, Some("t99"));
    assert!(s.state().coordinator_warnings.is_empty());
    assert_eq!(messages().lines().count(), 5);
    assert!(messages().ends_with("ready: test-1.2 This repo has no coordinator.\n"));
}

fn marked() -> Session {
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    reload(&mut s, Some("t99"));
    s.hit("test-1.1");
    s.hit("Approval");
    s.hit("Approve");
    s
}

#[test]
fn lone_mark_refreshes_without_more_file_changes() {
    if !isolated("lone_mark_refreshes_without_more_file_changes") {
        return;
    }
    let mut s = marked();
    reload(&mut s, Some("t99"));
    let config = s.dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&config).unwrap(),
        "repos = ['{}/alpha']\ncoordinator='t99'\n[builds]\nglobal=8",
        s.dir.path().display()
    )
    .unwrap();
    s.shell.update(&mut s.app, |shell, cx| {
        // A partial update must not settle the mark on the same disk snapshot.
        shell.wake_ready(cx);
        cx.spawn(async move |this, cx| {
            let watch = docket_platform::Watch::new().unwrap();
            crate::Shell::wait_for_refresh(&this, &watch, cx)
                .await
                .unwrap();
            let mut model = Model::read(&config);
            let builds = model.refresh_routes();
            this.update(cx, |shell, cx| {
                shell.set_builds(builds);
                assert!(shell.install(model, Instant::now(), cx));
            })
            .unwrap();
        })
        .detach();
    });
    s.draw();
    s.wait(14_000);
    assert_eq!(messages(), "");
    s.wait(2_000);
    assert_eq!(messages().matches("ready: test-1.1").count(), 1);
    reload(&mut s, Some("t99"));
    assert_eq!(messages().matches("ready: test-1.1").count(), 1);
}

#[test]
fn claimed_before_settling() {
    if !isolated("claimed_before_settling") {
        return;
    }
    let mut s = marked();
    reload(&mut s, Some("t99"));
    fs::File::create_new(env::temp_dir().join("parallel")).unwrap();
    reload(&mut s, Some("t99"));
    reload(&mut s, Some("t99"));
    assert_eq!(messages(), "");
}

fn close(root: &Path, id: &str) {
    docket_core::Repository::write(root, |repo| {
        let mut ticket = repo.get(id).unwrap().clone();
        ticket.transition(docket_core::status::Event::Close, "2026-12-13");
        Ok(ticket)
    })
    .unwrap();
}

#[test]
fn sync_closed() {
    if !isolated("sync_closed") {
        return;
    }
    let mut s = marked();
    let root = s.dir.path().join("alpha");
    let path = root.join("tickets/test-1.1.md");
    // Git changes tracked files, not the common-dir Go mark.
    let open = fs::read_to_string(&path).unwrap();
    let closed = open
        .replace("status: open", "status: closed")
        .replace("closed: null", "closed: 2026-12-13");
    for version in [&closed, &open, &closed, &open, &closed, &closed] {
        fs::File::create(&path)
            .unwrap()
            .write_all(version.as_bytes())
            .unwrap();
        reload(&mut s, Some("t99"));
    }
    assert_eq!(messages(), "");
}

#[test]
fn dependency_closes() {
    if !isolated("dependency_closes") {
        return;
    }
    let mut s = marked();
    let root = s.dir.path().join("alpha");
    fs::File::create_new(root.join("tickets/test-2.md"))
        .unwrap()
        .write_all(
            include_str!("../../../docket-core/tests/fixtures/canonical.ticket")
                .replace("test-1", "test-2")
                .as_bytes(),
        )
        .unwrap();
    docket_core::Repository::write(&root, |repo| {
        let mut ticket = repo.get("test-1.1").unwrap().clone();
        ticket.blocked_by.push("test-2".into());
        Ok(ticket)
    })
    .unwrap();
    reload(&mut s, Some("t99"));
    close(&root, "test-2");
    reload(&mut s, Some("t99"));
    assert_eq!(messages(), "");
    reload(&mut s, Some("t99"));
    reload(&mut s, Some("t99"));
    assert_eq!(messages().matches("ready: test-1.1").count(), 1);
}

#[test]
fn queue() {
    if !isolated("queue") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .expect("git")
            .success()
    );
    reload(&mut s, Some("t99"));
    s.hit("test-1.1");
    s.draw();
    s.hit("Approval");
    s.hit("Approve");
    reload(&mut s, Some("t99"));
    reload(&mut s, Some("t99"));
    let line =
        "send --json --if working t99 [docket] ready: test-1.1 This repo has no coordinator.\n";
    assert_eq!(messages(), line);
    fs::File::create_new(root.join("tickets/test-2.md"))
        .expect("fixture")
        .write_all(
            include_str!("../../../docket-core/tests/fixtures/canonical.ticket")
                .replace("test-1", "test-2")
                .as_bytes(),
        )
        .expect("blocker");
    let block = |blocked: bool| {
        docket_core::Repository::write(&root, |repo| {
            let mut ticket = repo.get("test-1.1").expect("ticket").clone();
            ticket.blocked_by = if blocked {
                vec!["test-2".into()]
            } else {
                vec![]
            };
            Ok(ticket)
        })
        .expect("dependency");
    };
    for target in [Some("t99"), None, Some("t99")] {
        block(true);
        reload(&mut s, target);
        block(false);
        reload(&mut s, target);
        reload(&mut s, target);
        if target.is_none() {
            fs::File::create_new(env::temp_dir().join("fail")).expect("fail");
        }
    }
    assert_eq!(messages(), line.repeat(3));
    let failures: Vec<_> = s
        .records()
        .into_iter()
        .filter_map(|r| {
            if let docket_wire::Detail::WakeFailed { reason, .. } = r.detail {
                Some(reason)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(failures.len(), 2);
    assert_eq!(
        failures.first().expect("no address"),
        "no reachable coordinator"
    );
}

#[test]
fn window_unpark_sends_notice_once_and_skips_already_active() {
    if !isolated("window_unpark_sends_notice_once_and_skips_already_active") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha").canonicalize().expect("alpha");
    let beta = s.dir.path().join("beta").canonicalize().expect("beta");
    let path = s.dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&path).expect("config"),
        "repos=[{root:?},{beta:?}]"
    )
    .expect("write");
    coordinator_at(&root);
    install(&mut s, Model::read(&path));
    s.app.run_until_parked();
    assert_eq!(messages(), "");

    s.hit("Project picker");
    s.draw();
    s.hit("Park alpha");
    s.draw();
    s.app.run_until_parked();
    assert_eq!(messages(), "");
    s.hover_row("alpha");
    assert!(s.visible("Bring back alpha"));

    s.hit("Bring back alpha");
    s.draw();
    s.app.run_until_parked();
    let expected = "send --json t42 [docket] unparked: alpha\n";
    assert_eq!(messages(), expected);

    // Park again, then unpark on disk before clicking the stale Bring back button.
    s.hit("Park alpha");
    s.draw();
    s.app.run_until_parked();
    s.hover_row("alpha");
    assert!(s.visible("Bring back alpha"));
    let external = docket_core::coordinator::parking::change(
        &path,
        &root,
        docket_core::coordinator::parking::Event::BringBack,
    )
    .expect("external unpark");
    assert!(external.unparked);

    s.hit("Bring back alpha");
    s.draw();
    s.app.run_until_parked();
    assert!(!s.visible("Parked"));
    assert_eq!(messages(), expected);
}

#[test]
fn window_unpark_succeeds_and_sends_nothing_when_herdr_unavailable() {
    if !isolated("window_unpark_succeeds_and_sends_nothing_when_herdr_unavailable") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha").canonicalize().expect("alpha");
    let beta = s.dir.path().join("beta").canonicalize().expect("beta");
    let path = s.dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&path).expect("config"),
        "repos=[{root:?},{beta:?}]\nparked=[{root:?}]"
    )
    .expect("write");
    fs::File::create_new(env::temp_dir().join("offline")).expect("offline");
    install(&mut s, Model::read(&path));
    s.app.run_until_parked();

    s.hit("Project picker");
    s.draw();
    s.hover_row("alpha");
    assert!(s.visible("Bring back alpha"));
    s.hit("Bring back alpha");
    s.draw();
    s.app.run_until_parked();
    assert!(!s.visible("Parked"));
    let saved = fs::read_to_string(&path).expect("saved config");
    assert!(saved.contains("parked = []"), "{saved}");
    assert_eq!(messages(), "");
}
