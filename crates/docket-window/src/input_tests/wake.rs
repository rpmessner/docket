use super::{Model, Session, fs};
use crate::{
    executable,
    pulls::tests::{SAMPLE, stub},
};
use std::io::Write;
use std::{env, path::Path, process::Command, time::Instant};

mod approval_retry;
mod marked_pull;
mod onboarding;
mod reflow;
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
    let bin = tempfile::tempdir().expect("bin");
    recording_herdr(bin.path());
    recording_desktop(bin.path());
    run_isolated(test, case, &bin)
}

fn recording_herdr(bin: &Path) {
    executable::install_hc(
        &bin.join("hc"),
        &[send_back::HC_ROSTER, r#"if test "$1 $2" = 'get t99' && test -f "$TMPDIR/unreachable"; then exit 1; fi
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
    let mut runner = Command::new(executable);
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
    let output = runner
        .args(["--exact", case])
        .env("DOCKET_WAKE_TEST", "1")
        .env(
            "STATUS",
            if matches!(
                test,
                "pulls" | "unscoped_approval_does_not_send_a_merge_notice" | "send_back::watched"
            ) {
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
    let stdout = std::str::from_utf8(&output.stdout).expect("test output");
    assert!(
        output.status.success(),
        "{case}: {stdout}\n{}",
        std::str::from_utf8(&output.stderr).unwrap_or("(non-UTF-8 stderr)"),
    );
    assert!(stdout.contains("1 passed"));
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
                .decision_transition(crate::Event::ShowSteps, None)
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
            assert_eq!(shell.connection_text(&root), None);
            assert_eq!(shell.connection_text(&root), None);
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
        fresh.hit("List");
        watch_shot(&mut fresh, &format!("strip-{width}"));
        fresh.hit("gamma");
        fresh.draw();
        assert_eq!(fresh.state().pulls_by_repo[&root], 1);
        assert_eq!(fresh.state().screen, "Pulls");
        assert_pull_only(&mut fresh);
        fresh.shell.update(&mut fresh.app, |shell, _| {
            assert_eq!(
                shell.connection_text(&root).as_deref(),
                Some("Coordinator: lead")
            );
            assert!(!shell.split_visible());
            assert!(!shell.tickets_visible());
            assert!(shell.set_split(Some(60)).is_err());
            assert!(shell.transition(crate::Event::ShowQuestions, None).is_err());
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
fn move_card(
    root: &Path,
    id: &str,
    actor: docket_core::column::Actor,
    cause: docket_core::column::Event,
) -> docket_core::column::Move {
    use docket_core::column::{Change, Run};
    let repo = docket_core::Repository::load(root).expect("repo");
    let ticket = repo.get(id).expect("card ticket");
    docket_core::Repository::move_column(
        root,
        id,
        ticket.column_move(),
        Change {
            actor,
            cause,
            run: Run::Idle,
            public_reason: (cause == docket_core::column::Event::CloseWithoutDelivery)
                .then_some("Fixture work no longer needed"),
            at: jiff::Timestamp::now(),
        },
    )
    .unwrap_or_else(|error| panic!("{id}: {cause:?}: {error}"))
}

fn schedule(root: &Path, id: &str) -> docket_core::column::Move {
    use docket_core::column::{Actor, Event};
    move_card(root, id, Actor::Owner, Event::Schedule)
}

fn start_card(root: &Path, id: &str) {
    use docket_core::column::{Actor, Event};
    schedule(root, id);
    move_card(root, id, Actor::Coordinator, Event::PickUp);
}

fn review_card(root: &Path, id: &str) {
    use docket_core::column::{Actor, Event};
    start_card(root, id);
    move_card(root, id, Actor::Worker, Event::HandOff);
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
fn unscoped_approval_does_not_send_a_merge_notice() {
    if !isolated("unscoped_approval_does_not_send_a_merge_notice") {
        return;
    }
    let mut s = Session::open();
    let _question = s.ask(None);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    reload_override(&mut s);
    s.draw();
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
        0,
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
        0,
        "{sent}"
    );
    assert_eq!(sent.lines().count(), 1);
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

            _ => task,
        };
        fs::File::create_new(tickets.join(format!("{id}.1.md")))
            .expect("new task")
            .write_all(task.as_bytes())
            .expect("task");
    }
    let root = s.dir.path().join("alpha");
    schedule(&root, "test-1.1");
    if count >= 4 {
        use docket_core::column::{Actor, Event};
        move_card(&root, "test-4.1", Actor::Owner, Event::CloseWithoutDelivery);
    }
    for i in 5..=count {
        schedule(&root, &format!("test-{i}.1"));
    }
    reload_override(&mut s);
    s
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
            for (view, target) in [("Board", "Board card test-1.1"), ("List", "test-1.1")] {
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

fn coordinator_at(root: &Path) {
    writeln!(
        fs::File::create_new(env::temp_dir().join("root")).expect("file"),
        "{}",
        root.display()
    )
    .expect("cwd");
}

#[test]
fn ended_coordinator() {
    if !isolated("ended_coordinator") {
        return;
    }
    let bin = env::temp_dir();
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
        assert!(rx.try_recv().is_err(), "clean exit is not a hangup");
        fs::remove_file(bin.join("normal")).unwrap();
        coordinator_at(&root);
        reload(&mut s, None);
        assert!(rx.try_recv().is_err(), "own coordinator is still live");
        fs::remove_file(bin.join("root")).unwrap();
        reload(&mut s, Some("t99"));
        assert_eq!(rx.try_recv().unwrap(), "alpha: coordinator ended");
        reload(&mut s, Some("t99"));
        assert!(rx.try_recv().is_err(), "same hangup alerts only once");
        for file in ["ended", "ended-ms"] {
            fs::remove_file(bin.join(file)).unwrap();
        }
    }
}

fn design_ticket(root: &Path) {
    use docket_core::Repository;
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
    schedule(root, "test-1.1");
}

#[test]
fn design_question_stays_separate_from_ready_cards() {
    if !isolated("design_question_stays_separate_from_ready_cards") {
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
            Ok(t)
        }).unwrap();
        schedule(&root, "test-2");
        let config = s.dir.path().join("config.toml");
        writeln!(fs::File::create_new(&config).unwrap(), "repos = [{root:?}]").unwrap();
        let mut model = Model::read(&config);
        model.questions.insert(root, store.list().unwrap());
        install(&mut s, model);
        s.bounds("Column Ready (2)");
        s.bounds("Board card test-1.1");
        s.bounds("Board card test-2");
        s.hit("Questions");
        if s.state().question.as_deref() != Some(question.as_str()) {
            s.open_fixture_question();
        }
        assert_eq!(s.state().question.as_deref(), Some(question.as_str()));
        assert!(store.show(&question).unwrap().header.answer.is_none());
    }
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
        s.hit(repo);
        s.hit("List");
    }
}

#[test]
fn legacy_parking_does_not_silence_question_answers() {
    if !isolated("legacy_parking_does_not_silence_question_answers") {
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
    s.shell.update(&mut s.app, |shell, _| {
        assert!(shell.connection_text(&root).is_some());
        assert!(shell.coordinator_warning(&root).is_none());
    });
    s.hit("Questions");
    s.hit("Accept");
    s.draw();
    assert!(store.show(&id).unwrap().header.answer.is_some());
    assert_eq!(
        messages()
            .matches(&format!("[docket question {id}] answered."))
            .count(),
        1
    );
    assert_eq!(alerts.load(std::sync::atomic::Ordering::Relaxed), 1);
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
            Wake::Merged("alpha".into(), 7),
            Wake::Closed("alpha".into(), 7),
        ] {
            crate::Shell::wake(&root, model.coordinator(&root), wake, cx);
        }
        assert!(shell.connection_text(&root).is_none());
    });
    s.app.run_until_parked();
    assert_eq!(messages(), "");
}

#[test]
fn failed_answer_is_a_priority_decision() {
    use docket_wire::{Action, Reply, Request, Response};
    let mut s = Session::sized(658., 689.);
    let root = s.dir.path().join("alpha");
    schedule(&root, "test-1.1");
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
    s.hit("List");
    assert!(s.state().coordinator_warnings.contains_key(&root));
    s.choose_desk_queue("All decisions");
    s.click_target("Resend");
    s.draw();
    assert!(s.state().undelivered_answers.is_empty());
    assert!(!s.visible("Answer not delivered"));
    assert!(!s.state().coordinator_warnings.contains_key(&root));
    assert_eq!(
        messages()
            .matches(&format!("[docket question {id}] answered."))
            .count(),
        1
    );
}

#[test]
fn closed_dependant_does_not_prove_its_open_blocker_is_in_review() {
    if !isolated("closed_dependant_does_not_prove_its_open_blocker_is_in_review") {
        return;
    }
    let mut s = Session::sized(1198., 689.);
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    schedule(&root, "test-1.1");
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
    s.bounds("Graph node test-1.1 Ready");
    watch_shot(&mut s, "review-graph");
    s.hit("Board");
    s.bounds("Column Ready (1)");
    watch_shot(&mut s, "review-home");
}

#[test]
fn design_wait_stops_an_ended_trial_from_counting_as_stalled() {
    use docket_core::column::{Actor, Event};
    if !isolated("design_wait_stops_an_ended_trial_from_counting_as_stalled") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    design_ticket(&root);
    move_card(&root, "test-1.1", Actor::Coordinator, Event::PickUp);
    fs::File::create_new(env::temp_dir().join("build")).unwrap();
    fs::File::create_new(env::temp_dir().join("turn-ended")).unwrap();
    let store = docket_core::question::Questions::open(&root).unwrap();
    let question = super::design::propose(&store, None);
    reload_override(&mut s);
    s.bounds("Column In progress (1)");
    s.hit("List");
    assert!(!s.visible("stalled chip"));
    s.hit("Questions");
    s.open_fixture_question();
    assert_eq!(s.state().question.as_deref(), Some(question.as_str()));
}

#[test]
fn approved_open_pull_leaves_its_card_in_review() {
    use docket_core::pull::receipt::{Store, Verdict};
    if !isolated("approved_open_pull_leaves_its_card_in_review") {
        return;
    }
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    stub(s.dir.path(), "echo '[]'");
    review_card(&root, "test-1.1");
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    reload_override(&mut s);
    s.hit("Pull requests");
    s.hit("Approve");
    let receipts = Store::local(super::ALPHA_PULL, &root, false).expect("receipt store");
    assert_eq!(receipts.check(super::HEAD), Verdict::OwnerApproved);
    if s.visible("Review desk overlay") {
        s.hit("Close");
    }
    s.hit("Board");
    s.bounds("Column Review (1)");
    s.bounds("Board card test-1.1");
    assert_eq!(s.state().stalled_by_repo[&root], 0);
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
    add_trial(&alpha, linked);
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
fn add_trial(root: &Path, linked: bool) {
    use docket_core::column::{Actor, Change, Event, Run};
    let ready = docket_core::Repository::move_column(
        root,
        "test-6",
        None,
        Change {
            actor: Actor::Owner,
            cause: Event::Schedule,
            run: Run::Idle,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    )
    .unwrap();
    let trial = "Connect the second monitor. You should see the desktop on both screens.";
    let step = docket_core::steps::Steps::open(root)
        .unwrap()
        .create(
            Some("test-6"),
            trial,
            if linked {
                "Check the layout."
            } else {
                "Continue the build."
            },
            None,
            "t99",
        )
        .unwrap();
    docket_core::Repository::move_wait_column(
        root,
        "test-6",
        &ready,
        Change {
            actor: Actor::Coordinator,
            cause: Event::Wait,
            run: Run::Idle,
            public_reason: Some("Waiting for the owner step"),
            at: jiff::Timestamp::now(),
        },
        &step.id,
    )
    .unwrap();
}

mod steps;

#[test]
fn two_tickets_one_build() {
    if !isolated("two_tickets_one_build") {
        return;
    }
    let mut s = Session::open();
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    docket_core::Repository::write(&root, |repo| {
        let mut ticket = repo.get("test-1.1").unwrap().clone();
        ticket.id = "test-2".into();
        Ok(ticket)
    })
    .unwrap();
    for id in ["test-1.1", "test-2"] {
        start_card(&root, id);
    }
    fs::File::create_new(env::temp_dir().join("build"))
        .unwrap()
        .write_all(b"test-1.1,test-2\n")
        .unwrap();
    reload(&mut s, Some("t99"));
    s.bounds("Column In progress (2)");
    assert_eq!(
        s.bounds("Board card test-1.1").origin.x,
        s.bounds("Board card test-2").origin.x
    );
    s.hit("List");
    s.bounds("1 building");
    assert_eq!(messages(), "");
}

fn pickup_shot(s: &mut Session, width: f32, view: &str) {
    if let Some(dir) = env::var_os("DOCKET_PICKUP_SHOTS") {
        s.save_offscreen_fixture(dir, &format!("{view}-{width}"));
    }
}

#[test]
fn saved_cards_keep_their_columns_when_capacity_changes() {
    use docket_core::column::{Actor, Change, Event, Run};
    if !isolated("saved_cards_keep_their_columns_when_capacity_changes") {
        return;
    }
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 800.);
        stub(s.dir.path(), "echo '[]'");
        let root = s.dir.path().join("alpha");
        let config = s.dir.path().join("config.toml");
        writeln!(
            fs::File::create_new(&config).unwrap(),
            "repos = [{root:?}]\ncoordinator='t99'"
        )
        .unwrap();
        for (id, title) in [
            ("test-2", "Add keyboard navigation"),
            ("test-3", "Group related notes"),
            ("test-1.42", "Export the weekly report"),
        ] {
            docket_core::Repository::write(&root, |repo| {
                let mut ticket = repo.get("test-1.1").unwrap().clone();
                id.clone_into(&mut ticket.id);
                title.clone_into(&mut ticket.title);
                Ok(ticket)
            })
            .unwrap();
        }
        start_card(&root, "test-1.1");
        schedule(&root, "test-1.42");
        for (id, reason) in [
            ("test-2", "Try Tab and Shift+Tab."),
            ("test-3", "Split the notes editor."),
        ] {
            let ready = schedule(&root, id);
            let step = docket_core::steps::Steps::open(&root)
                .unwrap()
                .create(Some(id), reason, "Continue the build", None, "t99")
                .unwrap();
            docket_core::Repository::move_wait_column(
                &root,
                id,
                &ready,
                Change {
                    actor: Actor::Coordinator,
                    cause: Event::Wait,
                    run: Run::Idle,
                    public_reason: Some(reason),
                    at: jiff::Timestamp::now(),
                },
                &step.id,
            )
            .unwrap();
        }
        for (limit, shot) in [(Some(1), "full"), (None, "unset")] {
            let mut model = Model::read(&config);
            model.limits.global = limit;
            install_with_limits(&mut s, model);
            s.bounds("Column Blocked (2)");
            s.bounds("Column Ready (1)");
            s.bounds("Column In progress (1)");
            pickup_shot(&mut s, width, shot);
        }
        assert_eq!(s.state().stalled_by_repo[&root], 0);
        let card = s.bounds("Board card test-3");
        s.click(card.center().x.into(), (card.top() + gpui::px(8.)).into());
        assert_eq!(s.state().ticket_selection.as_deref(), Some("test-3"));
        if width > 1000. {
            use gpui::NavigationDirection::{Back, Forward};
            let sent = messages();
            s.side_over(Back, "Board");
            s.bounds("Board card test-3");
            s.side_over(Forward, "Board");
            assert_eq!(s.state().ticket_selection.as_deref(), Some("test-3"));
            assert_eq!(messages(), sent);
        }
    }
}

#[test]
fn coordinator_self_build_clears_stale_claim_and_stalled() {
    if !isolated("coordinator_self_build_clears_stale_claim_and_stalled") {
        return;
    }
    let mut s = Session::open();
    assert!(!s.visible("Building count"));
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
    start_card(&root, "test-1.1");
    let loop_dir = root.join("builds/test-1.1");
    fs::create_dir_all(&loop_dir).unwrap();
    fs::File::create(loop_dir.join("loop.md"))
        .unwrap()
        .write_all(
            b"# Loop: test-1.1\n\n- Build name: self\n- Tickets: test-1.1\n- Worktree: /work/self\n- Branch: feat/self\n- Base SHA: 866e108aaea2865ea736562e48ab9b2b19b5f1df\n- Coordinator: t99\n- Author: coordinator\n\
- Stage log: {\"kind\":\"stage\",\"to\":\"select\",\"at\":\"2026-12-13T10:00:00Z\"}\n\
- Stage log: {\"kind\":\"stage\",\"from\":\"select\",\"to\":\"build\",\"at\":\"2026-12-13T10:01:00Z\"}\n",
        )
        .unwrap();

    // Coordinator t99 is live: self-build is building, not stale_claim, not stalled.
    reload_override(&mut s);
    s.bounds("1 building");
    if let Some(dir) = env::var_os("DOCKET_PROJECT_CHAT_SHOTS") {
        s.save_offscreen_fixture(dir, "self-build-sidebar");
    }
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

    let bin = env::temp_dir();
    fs::File::create_new(bin.join("parallel")).unwrap();
    for (labels, expected) in [
        ("test-2,test-3", "2 building"),
        ("test-1.1,test-2", "1 building"),
    ] {
        writeln!(fs::File::create(bin.join("build")).unwrap(), "{labels}").unwrap();
        reload_override(&mut s);
        s.bounds(expected);
    }
    fs::remove_file(bin.join("parallel")).unwrap();
    fs::remove_file(bin.join("build")).unwrap();

    // Coordinator t99 finishes ($TMPDIR/root makes t99 finished and t42 live): stalled again.
    writeln!(
        fs::File::create(env::temp_dir().join("root")).unwrap(),
        "{}",
        root.display()
    )
    .unwrap();
    reload_override(&mut s);
    assert!(!s.visible("Building count"));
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
