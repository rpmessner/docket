use super::{Args, Outcome, Request, act, read, remote, sample};
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

fn seed(path: impl AsRef<Path>, text: impl AsRef<str>) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = tempfile::NamedTempFile::new_in(path.as_ref().parent().unwrap())?;
    file.write_all(text.as_ref().as_bytes())?;
    file.persist(path)?;
    Ok(())
}

fn machine() -> tempfile::TempDir {
    let tmp = sample();
    let hc = tmp.path().join("hc");
    seed(&hc, "#!/bin/sh\necho '{\"terminals\":[]}'\n").unwrap();
    fs::set_permissions(hc, fs::Permissions::from_mode(0o755)).unwrap();
    tmp
}

fn request(root: &Path, op: &str, target: &str, args: Args) -> Request {
    let data = read(root, &[]);
    let project = data.projects.first().unwrap();
    let snapshot = project.sections.approvals.as_ref().unwrap();
    let (project, version) = match target {
        "global" => (
            String::new(),
            snapshot.global.as_ref().unwrap().version.clone(),
        ),
        "limit" => (project.key.clone(), snapshot.repo.version.clone()),
        _ => (project.key.clone(), snapshot.version.clone()),
    };
    Request {
        v: 1,
        store: data.store,
        project,
        id: remote::random_id().unwrap(),
        version,
        op: op.into(),
        target: if target == "global" { "limit" } else { target }.into(),
        args,
    }
}

fn replay(root: &Path, r: &Request) -> Outcome {
    let reply = act(root, r);
    assert_eq!(
        act(root, r).outcome,
        Outcome::Duplicate {
            original: Box::new(reply.clone())
        }
    );
    assert_eq!(
        read(root, std::slice::from_ref(&r.id)).receipts,
        vec![reply.clone()]
    );
    reply.outcome
}

fn save(root: &Path, op: &str, target: &str, args: Args) -> String {
    let mut r = request(root, op, target, args);
    let version = std::mem::take(&mut r.version);
    assert!(matches!(replay(root, &r), Outcome::Changed { .. }), "{op}");
    r.version = version;
    if op != "set_limit" {
        fs::rename(root.join("hc"), root.join("offline")).unwrap();
        r.id = remote::random_id().unwrap();
        assert!(matches!(replay(root, &r), Outcome::Refused { .. }), "{op}");
        fs::rename(root.join("offline"), root.join("hc")).unwrap();
    }
    r.id = remote::random_id().unwrap();
    let result = replay(root, &r);
    let Outcome::Confirmed { version, .. } = result else {
        panic!("{op}: {result:?}")
    };
    assert_eq!(version, request(root, op, target, Args::Empty {}).version);
    r.args = Args::Write {
        write: "different request".into(),
    };
    assert!(matches!(act(root, &r).outcome, Outcome::Refused { .. }));
    r.id
}

fn ticket(root: &Path) -> String {
    fs::read_to_string(root.join("sample project/tickets/app-1.md")).unwrap()
}

#[test]
fn mark_remove_and_park() {
    let tmp = machine();
    let root = tmp.path();
    let mark = root.join("sample project/.git/docket/go/app-1");
    save(root, "mark_go", "app-1", Args::Empty {});
    assert!(mark.is_file());
    save(root, "clear_go", "app-1", Args::Empty {});
    assert!(!mark.exists());
    assert!(ticket(root).contains("status: deferred"));
    save(root, "bring_back", "app-1", Args::Empty {});
    // No epic to inherit from: Bring back alone cannot grant Go.
    assert!(ticket(root).contains("status: deferred"));
    save(root, "mark_go", "app-1", Args::Empty {});
    assert!(ticket(root).contains("status: open"));
    save(
        root,
        "park_ticket",
        "app-1",
        Args::Reason {
            reason: "next week".into(),
        },
    );
    assert!(!mark.exists());
    assert!(ticket(root).contains("Backlog: next week"));
}

#[test]
fn batch_membership_and_undo() {
    let tmp = machine();
    let root = tmp.path();
    let batch = |ids: Vec<String>| Args::Batch {
        scope: "ready".into(),
        ids,
    };
    let stale = request(root, "batch_go", "ready", batch(vec!["app-1".into()]));
    seed(
        root.join("sample project/tickets/app-2.md"),
        ticket(root).replace("app-1", "app-2"),
    )
    .unwrap();
    assert!(matches!(replay(root, &stale), Outcome::Changed { .. }));
    let mut partial = request(root, "batch_go", "ready", stale.args);
    assert!(matches!(replay(root, &partial), Outcome::Refused { .. }));
    let ids = vec!["app-1".into(), "app-2".into()];
    let receipt = save(root, "batch_go", "ready", batch(ids.clone()));
    let dir = root.join("sample project/.git/docket/go");
    assert!(ids.iter().all(|id| dir.join(id).is_file()));
    partial = request(
        root,
        "undo",
        "app-1",
        Args::Undo {
            receipt: receipt.clone(),
        },
    );
    assert!(matches!(replay(root, &partial), Outcome::Refused { .. }));
    save(root, "undo", "ready", Args::Undo { receipt });
    assert!(ids.iter().all(|id| !dir.join(id).exists()));
}

#[test]
fn selected_undo_cannot_remove_a_replacement_grant() {
    let tmp = machine();
    let root = tmp.path();
    let receipt = save(
        root,
        "batch_go",
        "selected",
        Args::Batch {
            scope: "selected".into(),
            ids: vec!["app-1".into()],
        },
    );
    let undo = request(root, "undo", "selected", Args::Undo { receipt });
    let path = root.join("sample project/.git/docket/go/app-1");
    let replacement = r#"{"by":"owner","at":"2026-12-01T00:00:00Z"}"#;
    seed(&path, replacement).unwrap();
    assert!(matches!(replay(root, &undo), Outcome::Changed { .. }));
    assert_eq!(fs::read_to_string(path).unwrap(), replacement);
}

#[test]
fn triage_and_stale_undo() {
    let tmp = machine();
    let root = tmp.path();
    save(root, "mark_go", "app-1", Args::Empty {});
    let before = ticket(root);
    let receipt = save(root, "still_wanted", "app-1", Args::Empty {});
    assert!(ticket(root).contains("still wanted"));
    save(root, "undo", "app-1", Args::Undo { receipt });
    assert_eq!(ticket(root), before);
    let receipt = save(root, "close_stale", "app-1", Args::Empty {});
    let after = ticket(root);
    assert!(after.contains("status: closed"));
    let undo = request(root, "undo", "app-1", Args::Undo { receipt });
    let edited = format!("{after}\nLater edit\n");
    seed(root.join("sample project/tickets/app-1.md"), &edited).unwrap();
    assert!(matches!(replay(root, &undo), Outcome::Changed { .. }));
    assert_eq!(ticket(root), edited);
}

#[test]
fn epic_reopens_reviewed_children_only() {
    let tmp = machine();
    let root = tmp.path();
    let dir = root.join("sample project/tickets");
    let text = ticket(root).replace("status: open", "status: deferred");
    let epic = text.replace("type: task", "type: epic");
    seed(dir.join("app-1.md"), &epic).unwrap();
    seed(
        dir.join("app-2.md"),
        text.replace("app-1", "app-2")
            .replace("parent: null", "parent: app-1"),
    )
    .unwrap();
    let receipt = save(
        root,
        "batch_go",
        "app-1",
        Args::Batch {
            scope: "epic".into(),
            ids: vec!["app-2".into()],
        },
    );
    assert!(ticket(root).contains("status: open"));
    assert!(
        fs::read_to_string(dir.join("app-2.md"))
            .unwrap()
            .contains("status: open")
    );
    for (op, id) in [("clear_go", "app-2"), ("close_stale", "app-1")] {
        let action = request(root, op, id, Args::Empty {});
        assert!(
            matches!(replay(root, &action), Outcome::Refused { .. }),
            "{op}"
        );
    }
    save(root, "undo", "app-1", Args::Undo { receipt });
    assert_eq!(ticket(root), epic);
}

#[test]
fn inherited_work_can_be_approved_separately() {
    let tmp = machine();
    let root = tmp.path();
    let dir = root.join("sample project/tickets");
    let text = ticket(root);
    seed(
        dir.join("app-1.md"),
        text.replace("type: task", "type: epic"),
    )
    .unwrap();
    seed(
        dir.join("app-2.md"),
        text.replace("app-1", "app-2")
            .replace("parent: null", "parent: app-1"),
    )
    .unwrap();
    docket_core::Repository::load(&root.join("sample project"))
        .unwrap()
        .edit_go("app-1", true, Some(docket_core::Role::Owner))
        .unwrap();
    let data = read(root, &[]);
    let child = data
        .projects
        .first()
        .unwrap()
        .sections
        .go
        .rows
        .as_ref()
        .unwrap()
        .iter()
        .find(|r| r.id == "app-2")
        .unwrap();
    assert_eq!(child.approved_by.as_deref(), Some("app-1"));
    save(root, "mark_go", "app-2", Args::Empty {});
    save(root, "clear_go", "app-1", Args::Empty {});
    save(root, "clear_go", "app-2", Args::Empty {});
}

#[test]
fn builds_guard_withdrawals_and_undo() {
    let tmp = machine();
    let root = tmp.path();
    let receipt = save(root, "mark_go", "app-1", Args::Empty {});
    let undo = request(root, "undo", "app-1", Args::Undo { receipt });
    let hc = root.join("hc");
    seed(
        &hc,
        r#"#!/bin/sh
case "$1" in
 ls) echo '{"terminals":[{"address":"t8","state":"live"}]}' ;;
 get) echo '{"address":"t8","state":"live","labels":{"ticket":"app-1"}}' ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(hc, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(replay(root, &undo), Outcome::Changed { .. }));
    for op in ["clear_go", "park_ticket", "close_stale"] {
        let action = request(root, op, "app-1", Args::Empty {});
        assert!(matches!(replay(root, &action), Outcome::Refused { .. }));
    }
    assert!(root.join("sample project/.git/docket/go/app-1").is_file());
}

#[test]
fn incomplete_proposal_is_refused_not_pending() {
    let tmp = machine();
    let root = tmp.path();
    let text = ticket(root).replace(super::super::fixtures::proposal(), "");
    seed(root.join("sample project/tickets/app-1.md"), &text).unwrap();
    let action = request(root, "mark_go", "app-1", Args::Empty {});
    assert!(matches!(replay(root, &action), Outcome::Refused { .. }));
    assert_eq!(ticket(root), text);
}

fn notice_machine() -> tempfile::TempDir {
    let tmp = machine();
    let root = tmp.path();
    let checkout = root.join("sample project");
    assert!(
        std::process::Command::new("git")
            .args(["remote", "add", "origin", "git@github.com:demo/sample.git"])
            .current_dir(&checkout)
            .status()
            .unwrap()
            .success()
    );
    seed(
        root.join("docket/config.toml"),
        format!("repos = [{checkout:?}]\n[builds]\nglobal = 3\n"),
    )
    .unwrap();
    for (name, script) in [
        (
            "gh",
            r#"#!/bin/sh
case "$*" in
'pr view '*) cat "$HOME/result" ;;
*'--state closed'*) if test -f "$HOME/result"; then echo '['; cat "$HOME/result"; echo ']'; else echo '[]'; fi ;;
*) echo '[]' ;;
esac
"#,
        ),
        (
            "hc",
            r#"#!/bin/sh
case "$1 $2" in
'ls --all') echo '{"terminals":[]}' ;;
'ls --json') if test -f "$HOME/scoped"; then echo '{"terminals":[{"address":"t9","state":"live"},{"address":"t8","state":"live"}]}'; else echo '{"terminals":[{"address":"t9","state":"live"}]}'; fi ;;
'get t8') printf '{"address":"t8","name":"initiative","state":"live","cwd":"%s/sample project","labels":{"role":"coordinator","scope":"app-1"},"status":{"app":"pi","state":"idle"},"foreground":{"name":"pi"}}' "$HOME" ;;
'get t9') printf '{"address":"t9","name":"desk","state":"live","cwd":"%s/sample project","labels":{"role":"coordinator"},"status":{"app":"pi","state":"idle"},"foreground":{"name":"pi"}}' "$HOME" ;;
'send --json') echo "$*" >> "$HOME/pastes"; test ! -f "$HOME/uncertain" || exit 1; echo '{}' ;;
*) exit 1 ;;
esac
"#,
        ),
    ] {
        let path = root.join(name);
        seed(&path, script).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    tmp
}

const URL: &str = "https://github.com/demo/sample/pull/42";

fn outcome_request(root: &Path, op: &str) -> Request {
    seed(root.join("result"), format!(r#"{{
        "url":"{URL}","number":42,"headRefName":"feat/app-1","headRefOid":"abc","baseRefName":"main",
        "title":"Fix","body":"","isDraft":false,"files":[],"state":"{}","closedAt":"2026-12-18T12:00:00Z"
    }}"#, op.to_uppercase())).unwrap();
    let data = read(root, &[]);
    let project = data.projects.first().unwrap();
    let rows = project
        .sections
        .outcomes
        .as_ref()
        .unwrap()
        .rows
        .as_ref()
        .unwrap();
    let row = rows.first().unwrap();
    assert_eq!(row.url, URL);
    assert_eq!(row.op, op);
    Request {
        v: 1,
        store: data.store,
        project: project.key.clone(),
        id: remote::random_id().unwrap(),
        version: row.version.clone().unwrap(),
        target: URL.into(),
        op: op.into(),
        args: Args::OutcomeUrl { url: URL.into() },
    }
}

fn notify(root: &Path, req: &Request) -> Outcome {
    let send = || -> remote::Receipt {
        serde_json::from_slice(&super::run(
            root,
            "notify",
            &serde_json::to_vec(req).unwrap(),
        ))
        .unwrap()
    };
    let reply = send();
    assert_eq!(
        send().outcome,
        Outcome::Duplicate {
            original: Box::new(reply.clone())
        }
    );
    reply.outcome
}

#[test]
fn merged_wakes_once_with_url() {
    let tmp = notice_machine();
    let root = tmp.path();
    let req = outcome_request(root, "merged");
    assert!(matches!(
        notify(root, &req),
        Outcome::Confirmed {
            notice: remote::Notice::Delivered,
            ..
        }
    ));
    assert_eq!(
        fs::read_to_string(root.join("pastes")).unwrap(),
        format!("send --json --if idle t9 [docket] merged: {URL}\n")
    );
}

#[test]
fn closed_rechecks_github_and_sends_closed() {
    let tmp = notice_machine();
    let root = tmp.path();
    let stale = outcome_request(root, "merged");
    let closed = outcome_request(root, "closed");
    assert!(matches!(notify(root, &stale), Outcome::Changed { .. }));
    assert!(matches!(
        notify(root, &closed),
        Outcome::Confirmed {
            notice: remote::Notice::Delivered,
            ..
        }
    ));
    assert_eq!(
        fs::read_to_string(root.join("pastes")).unwrap(),
        format!("send --json --if idle t9 [docket] closed: {URL}\n")
    );
}

#[test]
fn uncertain_outcome_is_not_retried() {
    let tmp = notice_machine();
    let root = tmp.path();
    let req = outcome_request(root, "merged");
    seed(root.join("uncertain"), "").unwrap();
    let result = notify(root, &req);
    assert!(
        matches!(
            result,
            Outcome::Confirmed {
                notice: remote::Notice::Unknown,
                ..
            }
        ),
        "{result:?}"
    );
    assert_eq!(
        fs::read_to_string(root.join("pastes"))
            .unwrap()
            .lines()
            .count(),
        1
    );
}

#[test]
fn merged_rechecks_initiative_route_without_pasting_to_merger() {
    let tmp = notice_machine();
    let root = tmp.path();
    let path = root.join("sample project/tickets/app-1.md");
    seed(
        &path,
        fs::read_to_string(&path)
            .unwrap()
            .replace("type: task", "type: epic"),
    )
    .unwrap();
    let stale = outcome_request(root, "merged");
    seed(root.join("scoped"), "").unwrap();
    assert!(matches!(notify(root, &stale), Outcome::Changed { .. }));
    let fresh = outcome_request(root, "merged");
    assert!(matches!(
        notify(root, &fresh),
        Outcome::Confirmed {
            notice: remote::Notice::Delivered,
            ..
        }
    ));
    assert_eq!(
        fs::read_to_string(root.join("pastes")).unwrap(),
        format!("send --json --if idle t8 [docket] merged: {URL}\n")
    );
}

#[test]
fn ready_delivery_rechecks_route_and_membership_and_pastes_once() {
    let tmp = notice_machine();
    let root = tmp.path();
    save(root, "mark_go", "app-1", Args::Empty {});
    let data = read(root, &[]);
    let p = data.projects.first().unwrap();
    let a = p.sections.approvals.as_ref().unwrap();
    assert!(a.pickup.as_ref().unwrap().contains("app-1"));
    let row = p.sections.go.rows.as_ref().unwrap().first().unwrap();
    assert!(
        matches!(row.ledger, Some(remote::Ledger::Stuck(_))),
        "{:?}",
        row.ledger
    );
    let mut req = request(
        root,
        "ready",
        "ready",
        Args::Ready {
            ids: vec!["app-1".into()],
        },
    );
    req.version = p.coordinator.as_ref().unwrap().ready_version(a).unwrap();
    let send = |r: &Request| -> remote::Receipt {
        serde_json::from_slice(&super::run(root, "notify", &serde_json::to_vec(r).unwrap()))
            .unwrap()
    };
    let result = send(&req);
    assert!(
        matches!(
            result.outcome,
            Outcome::Confirmed {
                notice: remote::Notice::Delivered,
                ..
            }
        ),
        "{result:?}"
    );
    assert!(matches!(send(&req).outcome, Outcome::Duplicate { .. }));
    save(root, "clear_go", "app-1", Args::Empty {});
    req.id = remote::random_id().unwrap();
    assert!(matches!(send(&req).outcome, Outcome::Changed { .. }));
    assert_eq!(
        fs::read_to_string(root.join("pastes")).unwrap(),
        "send --json --if idle t9 [docket] ready: app-1\n"
    );
}

#[test]
fn notify_never_executes_owner_actions_and_shares_the_id_book() {
    let tmp = machine();
    let root = tmp.path();
    let r = request(root, "mark_go", "app-1", Args::Empty {});
    let notify = |r: &Request| -> remote::Receipt {
        serde_json::from_slice(&super::run(root, "notify", &serde_json::to_vec(r).unwrap()))
            .unwrap()
    };
    assert!(matches!(notify(&r).outcome, Outcome::Refused { .. }));
    assert!(matches!(act(root, &r).outcome, Outcome::Refused { .. }));
    assert!(!root.join("sample project/.git/docket/go/app-1").exists());
    let mut r = request(root, "ready", "ready", Args::Empty {});
    r.args = serde_json::from_str(r#"{"ids":["app-1"]}"#).unwrap();
    let reply = notify(&r);
    assert!(matches!(
        reply.outcome,
        Outcome::Changed { .. } | Outcome::Refused { .. }
    ));
    assert!(matches!(notify(&r).outcome, Outcome::Duplicate { .. }));
    assert_eq!(read(root, &[r.id]).receipts.first(), Some(&reply));
}

#[test]
fn limits_allow_pause_and_clear_even_without_build_counts() {
    let tmp = machine();
    let root = tmp.path();
    fs::remove_file(root.join("hc")).unwrap();
    for target in ["global", "limit"] {
        let stale = request(root, "set_limit", target, Args::Limit { limit: Some(8) });
        save(root, "set_limit", target, Args::Limit { limit: Some(0) });
        assert!(matches!(replay(root, &stale), Outcome::Changed { .. }));
        let data = read(root, &[]);
        let snapshot = data
            .projects
            .first()
            .unwrap()
            .sections
            .approvals
            .as_ref()
            .unwrap();
        assert!(snapshot.live.is_none());
        let global = snapshot.global.as_ref().unwrap();
        assert_eq!(global.value, (target == "global").then_some(0));
        assert_eq!(snapshot.repo.value, (target == "limit").then_some(0));
        save(root, "set_limit", target, Args::Limit { limit: None });
        assert_eq!(
            request(root, "set_limit", target, Args::Empty {}).version,
            stale.version
        );
    }
}
