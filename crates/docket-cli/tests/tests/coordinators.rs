use super::{Args, Command, File, Outcome, Path, Request, Write, act, fs, read, remote};
use remote::Presence;

fn script(path: &Path, body: &str) {
    crate::executable::install(path, &format!("#!/bin/sh\nset -eu\n{body}\n"), 0o700);
}
fn project(root: &Path, client: &str) {
    let repo = root.join("sample project");
    assert!(
        Command::new("git")
            .arg("init")
            .arg(&repo)
            .status()
            .unwrap()
            .success()
    );
    fs::create_dir(root.join("docket")).unwrap();
    writeln!(
        File::create_new(root.join("docket/config.toml")).unwrap(),
        "repos = [{repo:?}]"
    )
    .unwrap();
    let hc = root.join("hc");
    script(&hc, client);
    // The first launch of a new executable can exceed the snapshot deadline.
    let listing = Command::new(hc)
        .current_dir(root)
        .args(["ls", "--json"])
        .output()
        .unwrap();
    assert!(listing.status.success());
}
#[cfg(target_os = "linux")]
#[test]
fn non_login_coordinator_reads_find_user_install_or_explain_its_absence() {
    #[derive(serde::Deserialize)]
    struct Route {
        source: String,
        address: Option<String>,
        reason: Option<String>,
    }
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fixture(root);
    File::create(root.join("live")).unwrap();
    let bin = root.join(".local/bin");
    fs::create_dir_all(&bin).unwrap();
    fs::rename(root.join("hc"), bin.join("hc")).unwrap();
    let report = || {
        let output = super::docket(root)
            .env("PATH", "/usr/bin:/bin")
            .args(["coordinator", "--json"])
            .output()
            .unwrap();
        assert!(output.status.success());
        serde_json::from_slice::<std::collections::BTreeMap<String, Route>>(&output.stdout).unwrap()
    };
    let key = root.join("sample project").display().to_string();
    assert_eq!(report().get(&key).unwrap().address.as_deref(), Some("t8"));
    assert!(matches!(
        &read(root, &[]).coordinator(&key).unwrap().presence,
        Presence::Live { address } if address == "t8"
    ));
    File::create(root.join("offline")).unwrap();
    assert_eq!(
        read(root, &[]).coordinator(&key).unwrap().presence,
        Presence::Offline
    );
    fs::remove_file(bin.join("hc")).unwrap();
    let missing = report();
    for name in ["global", &key] {
        let route = missing.get(name).unwrap();
        assert_eq!(route.source, "unreachable");
        assert!(
            route
                .reason
                .as_deref()
                .unwrap_or_default()
                .contains("hc not found at ~/.local/bin/hc")
        );
    }
    let data = read(root, &[]);
    for project in ["", &key] {
        let presence = &data.coordinator(project).unwrap().presence;
        assert!(presence.incomplete());
        assert!(matches!(
            presence,
            Presence::Trouble { reason, .. } if reason.contains("Herdr's hc not found at ~/.local/bin/hc")
        ));
    }
}

fn fixture(root: &Path) {
    project(
        root,
        r#"
case "$1 $2" in
 'ls --all') test ! -f offline; if test -f ended && test "$4" = role=coordinator; then echo '{"terminals":[{"address":"t7","state":"finished"}]}'; else echo '{"terminals":[]}'; fi ;;
 'get t7') printf '{"state":"finished","address":"t7","exit_code":129,"finished_ms":123,"cwd":"%s/sample project","labels":{"role":"coordinator"}}' "$HOME" ;;
 'get t9') printf '{"state":"live","address":"t9","cwd":"%s/sample project","labels":{"role":"coordinator"}}' "$HOME" ;;
 'get t10') printf '{"state":"live","address":"t10","cwd":"%s/sample project","labels":{"role":"coordinator"},"status":{"app":"pi","state":"idle"},"foreground":{"name":"pi"}}' "$HOME" ;;
 'get t6') printf '{"state":"live","address":"t6","cwd":"%s/sample project","labels":{"role":"owner-chat"}}' "$HOME" ;;
 'ls --json') if test -f swapped; then echo '{"terminals":[{"address":"t10","state":"live"},{"address":"t6","state":"live"}]}'; elif test -f paired; then echo '{"terminals":[{"address":"t8","state":"live"},{"address":"t6","state":"live"}]}'; elif test -f blocked; then echo '{"terminals":[{"address":"t8","state":"live"},{"address":"t9","state":"live"}]}'; elif test -f live; then echo '{"terminals":[{"address":"t8","state":"live"}]}'; else echo '{"terminals":[]}'; fi ;;
 'get t8'|'label t8')
    if test "$1" = label; then test "$3" = role=coordinator; echo label >> calls; touch chosen; fi
    role=coordinator; dir="$HOME/sample project"
    if test -f global; then role=global-coordinator; dir=$HOME; fi
    if test -f candidate && ! test -f chosen; then role=''; fi
    printf '{"state":"live","address":"t8","cwd":"%s","labels":{"role":"%s"},"status":{"app":"pi","state":"idle"},"foreground":{"name":"pi"}}' "$dir" "$role" ;;
 *) exit 9 ;;
esac"#,
    );
    let dir = root.join(".claude/skills/dispatch/scripts");
    fs::create_dir_all(&dir).unwrap();
    script(
        &dir.join("coordinator-start"),
        r#"
if test "$1" = --pair; then touch paired; shift; fi
test "$1" = --headless && test "$2" = --json || exit 2
shift 2
if test -f live; then
  test "$1" = --expect; test "$2" = t8; shift 2
fi
if test -f ended; then
  if test "$1" = --fresh; then shift; else test "$1" = --resume-from; test "$2" = t7; shift 2; fi
fi
test "$#" = 1
if test "$1" = --global; then touch global; else test "$1" = "$HOME/sample project"; fi
echo start >> calls
touch live
if test -f global; then test ! -f paired; echo '{"address":"t8"}'; exit 0; fi
test -f paired || exit 2
chat=t6
if test -f mismatch; then chat=t9; fi
coordinator=t8
if test -f swap; then touch swapped; coordinator=t10; fi
printf '{"coordinator":{"address":"%s","role":"coordinator"},"chat":{"address":"%s","role":"owner-chat"}}' "$coordinator" "$chat""#,
    );
}
fn request(root: &Path, op: &str, global: bool) -> Request {
    let data = read(root, &[]);
    let project = if global {
        String::new()
    } else {
        data.projects.first().unwrap().key.clone()
    };
    let c = data.coordinator(&project).unwrap();
    Request {
        v: 1,
        store: data.store.clone(),
        id: remote::random_id().unwrap(),
        project,
        target: "coordinator".into(),
        op: op.into(),
        args: Args::Empty {},
        version: c.version.clone(),
    }
}
#[test]
fn reviewed_issue_chat_has_its_own_address_and_receipt() {
    let tmp = super::sample();
    let root = tmp.path();
    script(
        &root.join("hc"),
        r#"
case "$1 $2" in
'ls --all') echo '{"terminals":[]}' ;;
'ls --json') if test -f issue; then echo '{"terminals":[{"address":"t7","state":"live"}]}'; else echo '{"terminals":[]}'; fi ;;
'get t7') printf '{"address":"t7","state":"live","cwd":"%s/sample project","labels":{"ticket":"app-1","role":"issue-chat","herdr.space":"sample"},"status":{"state":"idle","app":"pi"},"foreground":{"name":"pi"}}' "$HOME" ;;
*) exit 2 ;; esac"#,
    );
    let dir = root.join(".claude/skills/dispatch/scripts");
    fs::create_dir_all(&dir).unwrap();
    script(
        &dir.join("coordinator-start"),
        r#"
test "$1" = "$HOME/sample project"
test "$*" = "$1 --issue app-1 --headless --json"
echo start >> calls
touch issue
echo '{"chat":{"address":"t7","role":"issue-chat","ticket":"app-1"}}'"#,
    );
    let mut req = request(root, "issue_chat", false);
    req.target = "app-1".into();
    let mut stale = req.clone();
    stale.id = remote::random_id().unwrap();
    stale.version = "stale".into();
    assert!(matches!(act(root, &stale).outcome, Outcome::Changed { .. }));
    assert!(!root.join("calls").exists());
    for _ in 0..2 {
        let outcome = act(root, &req).outcome;
        assert!(
            matches!(&outcome,Outcome::Confirmed{address:Some(a),..} if a=="t7"),
            "{outcome:?}"
        );
        assert!(matches!(act(root, &req).outcome, Outcome::Duplicate { .. }));
        req.id = remote::random_id().unwrap();
    }
    assert_eq!(fs::read_to_string(root.join("calls")).unwrap(), "start\n");
    let data = read(root, &[]);
    let c = data.coordinator(&req.project).unwrap();
    assert!(c.chat.is_none() && c.candidates.is_empty());
}
fn verified(outcome: Outcome) {
    let Outcome::Confirmed { address, .. } = outcome else {
        panic!("{outcome:?}")
    };
    assert_eq!(address.as_deref(), Some("t8"));
}
#[test]
fn start_is_verified_and_never_replayed() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fixture(root);
    let mut req = request(root, "start", false);
    verified(act(root, &req).outcome);
    let data = read(root, &[]);
    let c = data.coordinator(&req.project).unwrap();
    assert_eq!(serde_json::to_value(c).unwrap()["chat"], "t6");
    assert_eq!(
        c.presence,
        Presence::Live {
            address: "t8".into()
        }
    );
    fs::remove_file(root.join("paired")).unwrap();
    let refreshed = read(root, &[]);
    let missing = refreshed.coordinator(&req.project).unwrap();
    assert_ne!(c.version, missing.version);
    assert!(
        missing
            .warning
            .as_deref()
            .unwrap()
            .contains("Chat is not running")
    );
    assert!(matches!(act(root, &req).outcome, Outcome::Duplicate { .. }));
    req.id = remote::random_id().unwrap();
    assert!(matches!(act(root, &req).outcome, Outcome::Changed { .. }));
    assert_eq!(fs::read_to_string(root.join("calls")).unwrap(), "start\n");
}
#[test]
fn start_chat_pins_the_reviewed_coordinator_and_receipts_the_chat_once() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fixture(root);
    File::create_new(root.join("live")).unwrap();
    let mut req = request(root, "start_chat", false);
    req.args = Args::Address {
        address: "t9".into(),
    };
    assert!(matches!(act(root, &req).outcome, Outcome::Refused { .. }));
    assert!(!root.join("paired").exists());
    req.id = remote::random_id().unwrap();
    req.args = Args::Address {
        address: "t8".into(),
    };
    let receipt = act(root, &req);
    let Outcome::Confirmed { address, .. } = &receipt.outcome else {
        panic!("{receipt:?}")
    };
    assert_eq!(address.as_deref(), Some("t6"));
    assert_eq!(
        act(root, &req).outcome,
        Outcome::Duplicate {
            original: Box::new(receipt)
        }
    );
    let mut paired = request(root, "start_chat", false);
    paired.args = req.args;
    assert!(matches!(
        act(root, &paired).outcome,
        Outcome::Refused { .. }
    ));
    assert_eq!(fs::read_to_string(root.join("calls")).unwrap(), "start\n");
}
#[test]
fn start_chat_cannot_create_or_replace_a_coordinator() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fixture(root);
    let mut req = request(root, "start_chat", false);
    req.args = Args::Address {
        address: "t8".into(),
    };
    assert!(matches!(act(root, &req).outcome, Outcome::Refused { .. }));
    assert!(!root.join("paired").exists());
    File::create_new(root.join("live")).unwrap();
    File::create_new(root.join("swap")).unwrap();
    let mut live = request(root, "start_chat", false);
    live.args = req.args;
    assert!(matches!(act(root, &live).outcome, Outcome::Refused { .. }));
    assert!(root.join("swapped").exists());
    let observed = read(root, &[]);
    let c = observed.coordinator(&live.project).unwrap();
    assert_eq!(
        c.presence,
        Presence::Live {
            address: "t10".into()
        }
    );
    assert_eq!(c.chat.as_deref(), Some("t6"));
}
#[test]
fn mismatched_launch_is_not_confirmed() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fixture(root);
    File::create_new(root.join("mismatch")).unwrap();
    assert!(matches!(
        act(root, &request(root, "start", false)).outcome,
        Outcome::Refused { .. }
    ));
}
#[test]
fn ended_allows_only_explicit_resume_or_fresh() {
    for op in ["resume", "fresh"] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fixture(root);
        File::create_new(root.join("ended")).unwrap();
        assert!(matches!(
            act(root, &request(root, "start", false)).outcome,
            Outcome::Refused { .. }
        ));
        verified(act(root, &request(root, op, false)).outcome);
    }
}
#[test]
fn only_offered_candidates_can_be_labelled() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fixture(root);
    for path in ["live", "candidate"] {
        File::create_new(root.join(path)).unwrap();
    }
    let mut req = request(root, "choose_coordinator", false);
    req.args = Args::Address {
        address: "t9".into(),
    };
    assert!(matches!(act(root, &req).outcome, Outcome::Refused { .. }));
    req.id = remote::random_id().unwrap();
    req.args = Args::Address {
        address: "t8".into(),
    };
    verified(act(root, &req).outcome);
    assert_eq!(fs::read_to_string(root.join("calls")).unwrap(), "label\n");
}
#[test]
fn remote_terminals_are_never_queried_or_counted_as_global_coverage() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    project(
        root,
        r#"
case "$*" in
 'ls --all --label role=coordinator --json') echo '{"terminals":[]}' ;;
 'ls --all --label role=global-coordinator --json') echo '{"terminals":[{"address":"peer/t1","state":"finished"}]}' ;;
 'ls --json') echo '{"terminals":[{"address":"peer/t2","state":"live"},{"address":"t2","state":"live"}]}' ;;
 'get peer/t1 --json')
    echo "$2" >> remote_calls
    echo '{"address":"peer/t1","state":"finished","labels":{"role":"global-coordinator"},"exit_code":129,"finished_ms":123}' ;;
 'get peer/t2 --json')
    echo "$2" >> remote_calls
    echo '{"address":"peer/t2","state":"live","cwd":"/","labels":{"role":"global-coordinator"},"status":{"app":"pi","state":"idle"},"foreground":{"name":"pi"}}' ;;
 'get t2 --json') echo "$2" >> local_calls; echo '{"address":"t2","state":"live","labels":{}}' ;;
 *) exit 1 ;;
esac"#,
    );
    let data = read(root, &[]);
    let repo = data.projects.first().unwrap().coordinator.as_ref().unwrap();
    assert_eq!(repo.covered, None);
    assert_eq!(data.coordinator("").unwrap().presence, Presence::Missing);
    assert!(root.join("local_calls").exists());
    assert!(!root.join("remote_calls").exists());
}
#[test]
fn global_coverage_does_not_grant_project_focus() {
    // The parked key and configured checkout must use the same physical path.
    let tmp = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
    let root = tmp.path();
    fixture(root);
    verified(act(root, &request(root, "start", true)).outcome);
    let data = read(root, &[]);
    let c = data.projects.first().unwrap().coordinator.as_ref().unwrap();
    assert_eq!(c.presence, Presence::Missing);
    assert_eq!(c.covered.as_deref(), Some("t8"));
    File::create_new(root.join("blocked")).unwrap();
    let blocked = read(root, &[]);
    let project = blocked.projects.first().unwrap();
    let c = project.coordinator.as_ref().unwrap();
    assert_eq!(c.covered.as_deref(), Some("t8"));
    assert!(c.warning.as_ref().unwrap().contains("t9"));
    writeln!(
        File::options()
            .append(true)
            .open(root.join("docket/config.toml"))
            .unwrap(),
        "parked = [{:?}]",
        project.key
    )
    .unwrap();
    assert!(
        read(root, &[])
            .projects
            .first()
            .unwrap()
            .coordinator
            .is_none()
    );
}
#[test]
fn incomplete_history_is_not_absence() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fixture(root);
    let req = request(root, "start", false);
    File::create_new(root.join("offline")).unwrap();
    assert_eq!(
        read(root, &[]).coordinator(&req.project).unwrap().presence,
        Presence::Offline
    );
    assert!(matches!(act(root, &req).outcome, Outcome::Changed { .. }));
    assert!(!root.join("calls").exists());
}
