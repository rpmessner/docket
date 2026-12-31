use super::fixture::{Check, Id, Repo, body, ticket};
use crate::fixture_io::write;
use serde::{Deserialize, de::IgnoredAny};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize)]
struct Capacity {
    status: String,
    limit: Option<usize>,
    remaining: Option<usize>,
    repo_limit: Option<usize>,
    repo_running: Option<usize>,
    running: Option<usize>,
    ids: Option<Vec<String>>,
    excluded: Option<IgnoredAny>,
    next: Vec<String>,
    granted: Vec<Grant>,
    waiting: Vec<Wait>,
    free: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct Grant {
    ticket: String,
    job: String,
}

#[derive(Debug, Deserialize)]
struct Wait {
    ticket: String,
}

#[derive(Deserialize)]
struct Stalled {
    tickets: Vec<StalledRow>,
    #[serde(default)]
    slot_waits: Vec<Wait>,
}

#[derive(Deserialize)]
struct StalledRow {
    id: String,
    accounted: Accounted,
}

#[derive(Deserialize)]
struct Accounted {
    kind: String,
}

fn waiting(rows: &[Wait]) -> Vec<&str> {
    rows.iter().map(|row| row.ticket.as_str()).collect()
}

fn capacity_repo() -> Repo {
    let mut repo = Repo::new();
    repo.install_hc("echo \"$@\" >> calls\necho '{\"terminals\":[]}'\n");
    repo.terminal_id = Some("t8");
    repo.config("prefix = \"test\"\n");
    repo
}

fn fresh_capacity(repo: &Repo, cwd: &Path) -> Capacity {
    repo.reset_history();
    repo.read_at(cwd, &["capacity", "--json"])
}

fn design_body() -> String {
    body().replace("## Visual change\nNo", "## Visual change\nYes")
}

fn accounts(repo: &Repo) -> BTreeMap<String, String> {
    repo.read::<Stalled>(&["stalled", "--json"])
        .tickets
        .into_iter()
        .map(|row| (row.id, row.accounted.kind))
        .collect()
}

#[test]
fn check_rejects_an_invalid_repo_build_limit() {
    let repo = capacity_repo();
    repo.ok(&["build-limit", "1", "--owner"]);
    repo.ok(&["build-limit", "2", "--repo", "--owner"]);
    repo.put("test-1", &[]);
    let limit = repo.root.join(".git/docket/build-limit");
    write(&limit, "-1");
    let out = repo.run(&["check"]);
    assert_eq!(out.code, Some(2), "{out}");
    fs::remove_file(limit).unwrap();
    assert!(repo.read::<Check>(&["check"]).valid);
}

#[test]
fn linked_pulls_follow_code_and_board_moves_stay_with_tickets() {
    let repo = capacity_repo();
    repo.put("test-1", &[]);
    let saved = repo.card("test-1", "ready");
    repo.ok(&["build-limit", "1", "--owner"]);
    repo.config("prefix = \"test\"\ncode_repo = \"./darkroom\"\nwork_branch = \"develop\"\n");
    repo.git(&["add", "docket.toml", "tickets"]);
    repo.git(&["commit", "-qm", "link"]);
    repo.git(&["init", "-q", "darkroom"]);
    repo.git(&[
        "-C",
        "darkroom",
        "remote",
        "add",
        "origin",
        "https://github.com/silverleaf/darkroom.git",
    ]);
    repo.script("gh", "echo \"$@\" >> \"$HOME/requests\"\necho \"[]\"\n");
    repo.ok(&["ticket-state", "--json"]);
    let requests = repo.root.join("requests");
    assert!(
        fs::read_to_string(&requests)
            .unwrap()
            .contains("--repo github.com/silverleaf/darkroom")
    );
    assert!(saved.is_file());
    assert!(!repo.root.join("darkroom/.git/docket").exists());
    repo.git(&[
        "remote",
        "add",
        "origin",
        "https://github.com/demo/private.git",
    ]);
    fs::rename(repo.root.join("darkroom"), repo.root.join("offline")).unwrap();
    repo.ok(&["ticket-state", "--json"]);
    assert!(!fs::read_to_string(requests).unwrap().contains("private"));
}

#[test]
fn check_warns_only_until_global_limit_is_set() {
    let repo = capacity_repo();
    repo.ok(&["build-limit", "2", "--repo", "--owner"]);
    let warning = "Global build limit unset. The owner can set it in Builds.".to_owned();
    let check = || repo.read::<Check>(&["check", "--json"]);
    assert!(check().warnings.contains(&warning));
    for limit in ["1", "0"] {
        repo.ok(&["build-limit", limit, "--owner"]);
        let report = check();
        assert_eq!(report.warnings, Vec::<String>::new());
    }
}

#[test]
fn capacity_requires_global_limit() {
    let repo = capacity_repo();
    repo.put("test-1", &[]);
    repo.card("test-1", "ready");
    for repo_limit in [None, Some("2")] {
        if let Some(limit) = repo_limit {
            repo.ok(&["build-limit", limit, "--repo", "--owner"]);
        }
        let result = fresh_capacity(&repo, &repo.root);
        assert_eq!(result.status, "global limit unset");
        assert_eq!(result.limit, None);
        assert_eq!(result.remaining, None);
        assert_eq!(result.next, Vec::<String>::new());
    }
    for (limit, status, next) in [(1, "available", &["test-1"][..]), (0, "limit reached", &[])] {
        repo.ok(&["build-limit", &limit.to_string(), "--owner"]);
        let result = fresh_capacity(&repo, &repo.root);
        assert_eq!(result.status, status);
        assert_eq!(result.remaining, Some(limit));
        assert_eq!(result.next, next);
    }
}

#[test]
fn slot_waits_agree_across_commands() {
    let mut repo = capacity_repo();
    let tickets = ["test-2", "test-1"];
    for (priority, id) in tickets.iter().enumerate() {
        repo.put(id, &[("priority", &priority.to_string())]);
        repo.card(id, "ready");
    }
    let hc = repo.install_hc(
        r#"case "$1" in
ls) echo '{"terminals":[{"address":"t1","state":"live"}]}' ;;
get) echo '{"state":"live","labels":{"ticket":"test-9"}}' ;;
esac
"#,
    );
    for (limit, repo_limit, slots, ranked) in [
        ("--clear", "--clear", Some(0), false),
        ("1", "--clear", Some(0), true),
        ("3", "1", Some(0), true),
        ("3", "--clear", Some(2), true),
        ("2", "--clear", Some(1), true),
        ("3", "--clear", None, false),
    ] {
        repo.ok(&["build-limit", limit, "--owner"]);
        repo.ok(&["build-limit", repo_limit, "--repo", "--owner"]);
        if slots.is_none() {
            write(&hc, "#!/bin/sh\nexit 1\n");
        }
        let cap = fresh_capacity(&repo, &repo.root);
        let ready = repo.ids(&["ready", "--json"]);
        let stalled: Stalled = repo.read(&["stalled", "--json"]);
        let (next, queued) = tickets.split_at(slots.unwrap_or(0));
        assert_eq!(
            cap.next, next,
            "limit={limit} repo={repo_limit} slots={slots:?}"
        );
        assert_eq!(ready, tickets);
        let waits = if ranked { queued } else { &[] };
        let mut expected = waits.to_vec();
        expected.sort_unstable();
        let mut waits_by_slot = waiting(&stalled.slot_waits);
        waits_by_slot.sort_unstable();
        assert_eq!(waits_by_slot, expected);
        let mut accounted = stalled
            .tickets
            .iter()
            .filter(|row| row.accounted.kind == "waiting_for_slot")
            .map(|row| row.id.as_str())
            .collect::<Vec<_>>();
        accounted.sort_unstable();
        assert_eq!(accounted, expected);
        if ranked {
            assert_eq!(waiting(&cap.waiting), waits);
        }
    }
}

#[test]
fn stopped_turn_outranks_slot_wait_and_wait_accounts_for_dependants() {
    let mut repo = capacity_repo();
    for (id, blockers) in [("test-1", "[]"), ("test-2", "[]"), ("test-3", "[test-2]")] {
        repo.put(id, &[("blocked_by", blockers)]);
        repo.card(
            id,
            if id == "test-1" {
                "in_progress"
            } else {
                "ready"
            },
        );
    }
    repo.ok(&[
        "column",
        "wait",
        "test-3",
        "--reason",
        "Await dependency",
        "--waits-on",
        "test-2",
    ]);
    repo.ok(&["build-limit", "0", "--owner"]);
    repo.install_hc(
        r#"case "$1" in
ls) echo '{"terminals":[{"address":"t1","state":"live"}]}' ;;
get) echo '{"state":"live","labels":{"ticket":"test-1"},"status":{"state":"done"}}' ;;
esac
"#,
    );
    assert!(fresh_capacity(&repo, &repo.root).granted.is_empty());
    assert_eq!(repo.ids(&["ready", "--json"]), ["test-2"]);
    let outcomes = accounts(&repo);
    assert_eq!(
        outcomes
            .iter()
            .map(|(id, kind)| (id.as_str(), kind.as_str()))
            .collect::<Vec<_>>(),
        [
            ("test-1", "turn_ended"),
            ("test-2", "waiting_for_slot"),
            ("test-3", "blocked_by")
        ]
    );
}

#[test]
fn a_saved_blocker_takes_a_design_round_out_of_admission() {
    let repo = capacity_repo();
    let row: Id = repo.read(&[
        "new",
        "Card",
        "--labels",
        "design",
        "--body",
        &design_body(),
    ]);
    let ticket = row.id.as_str();
    repo.card(ticket, "ready");
    repo.ok(&["build-limit", "1", "--owner"]);
    assert_eq!(repo.ids(&["ready"]), [ticket]);
    let cap = fresh_capacity(&repo, &repo.root);
    let [granted] = cap.granted.as_slice() else {
        panic!("{cap:?}");
    };
    assert_eq!(granted.ticket, ticket);
    assert_eq!(granted.job, "design_round");
    repo.ok(&["column", "wait", ticket, "--reason", "Rescope"]);
    assert_eq!(repo.ids(&["ready"]), Vec::<String>::new());
    let cap: Capacity = repo.read(&["capacity", "--json"]);
    assert!(cap.granted.is_empty());
    assert_eq!(cap.free, Some(1));
}

struct DesignRound {
    repo: Repo,
    marked: String,
    plain: String,
    linked: PathBuf,
}

impl DesignRound {
    fn new() -> Self {
        let repo = capacity_repo();
        repo.script("gh", "echo \"[]\"\n"); // Offline forge listing.
        repo.git(&[
            "remote",
            "add",
            "origin",
            "https://github.com/demo/alpha.git",
        ]);
        let design = design_body();
        let epic = repo
            .read::<Id>(&[
                "new", "Epic", "--type", "epic", "--labels", "design", "--body", &design,
            ])
            .id;
        let marked = repo
            .read::<Id>(&[
                "new",
                "Card",
                "--parent",
                &epic,
                "--priority",
                "0",
                "--labels",
                "design",
                "--body",
                &design,
            ])
            .id;
        let plain = repo
            .read::<Id>(&["new", "Sibling", "--parent", &epic, "--body", body()])
            .id;
        for id in [&marked, &plain] {
            repo.card(id, "ready");
        }
        repo.ok(&["build-limit", "1", "--owner"]);
        repo.git(&["add", "tickets", "docket.toml"]);
        repo.git(&["commit", "-qm", "fixture"]);
        let linked = repo.scratch_path("linked");
        repo.git(&[
            "worktree",
            "add",
            "-q",
            "--detach",
            linked.to_str().unwrap(),
        ]);
        Self {
            repo,
            marked,
            plain,
            linked,
        }
    }

    fn check(&self, reason: Option<&str>) {
        // A design round joins the slot line by itself unless the pick is pending.
        let joins = reason != Some("pending");
        let marked = self.marked.as_str();
        let plain = self.plain.as_str();
        for cwd in [&self.repo.root, &self.linked] {
            self.repo.reset_history();
            assert_eq!(self.repo.ids_at(cwd, &["ready", "--json"]), [marked, plain]);
            let cap = fresh_capacity(&self.repo, cwd);
            assert_eq!(
                cap.next,
                [if joins { marked } else { plain }],
                "{reason:?}: {cap:?}"
            );
            let [grant] = cap.granted.as_slice() else {
                panic!("{cap:?}");
            };
            assert_eq!(
                grant.job,
                if joins && reason.is_some() {
                    "design_round"
                } else {
                    "new"
                }
            );
            let expected = [plain];
            assert_eq!(
                waiting(&cap.waiting),
                if joins { &expected[..] } else { &[] }
            );
            assert_eq!(self.repo.ids_at(cwd, &["ready"]), [marked, plain]);
        }
    }
}

#[test]
fn design_dispatch_across_worktrees() {
    let round = DesignRound::new();
    let repo = &round.repo;
    let marked = round.marked.as_str();
    let plain = round.plain.as_str();
    round.check(Some("missing"));
    let initial = accounts(repo);
    assert_eq!(initial[plain], "waiting_for_slot");
    assert!(!initial.contains_key(marked));
    let url = format!(
        "https://github.com/demo/alpha/blob/{}/{marked}/badge/a.png?raw=true",
        "a".repeat(40)
    );
    let options = format!(
        r#"{{"Blue":{{"badge":[{}]}},"Neither":{{}}}}"#,
        serde_json::to_string(&url).unwrap()
    );
    let proposal = [
        "question",
        "new",
        "--ticket",
        marked,
        "--kind",
        "design",
        "--title",
        "Badge",
        "--ask",
        "Which badge?",
        "--option",
        "Blue",
        "--option",
        "Neither",
        "--evidence",
        &url,
        "--design-options",
        &options,
    ];
    let question: Id = repo.read(&proposal);
    let q = question.id.as_str();
    round.check(Some("pending"));
    assert_eq!(accounts(repo)[marked], "asked");
    let answer = |args: &[&str]| {
        repo.ok_at(
            &round.linked,
            &[&["question", "answer", q, "--owner"][..], args].concat(),
        );
    };
    answer(&["--not-now"]);
    round.check(Some("pending"));
    answer(&["--needs-evidence"]);
    round.check(Some("incomplete"));
    repo.ok(&["question", "evidence", q, marked]);
    round.check(Some("pending"));
    for (response, reason) in [
        (&["--pick", "Neither"][..], Some("not_approved")),
        (&["yes"], Some("not_approved")),
        (&["--pick", "Blue"], None),
    ] {
        answer(response);
        round.check(reason);
        repo.ok(&["question", "reopen", q, "--owner"]);
        round.check(Some("pending"));
    }
    answer(&["--pick", "Blue"]);
    let successor: Id = repo.read(&[&proposal[..], &["--supersedes", q]].concat());
    round.check(Some("pending"));
    repo.ok(&["question", "withdraw", &successor.id]);
    round.check(Some("missing"));
    let record = repo.root.join(format!(".git/docket/questions/{q}.md"));
    let text = fs::read_to_string(&record)
        .unwrap()
        .replace("Which badge?", "Changed badge?");
    write(record, text);
    assert_eq!(repo.ids(&["ready"]), [marked, plain]);
    let out = repo.run(&["capacity", "--json"]);
    assert_eq!(out.code, Some(2), "{out}");
}

#[test]
fn capacity_filters_saved_waits_and_open_steps_before_filling_slots() {
    let repo = capacity_repo();
    for id in ["test-1", "test-2", "test-3", "test-4", "test-5", "test-6"] {
        repo.put(id, &[]);
        repo.card(
            id,
            if id == "test-4" {
                "in_progress"
            } else {
                "ready"
            },
        );
    }
    repo.ok(&["column", "wait", "test-1", "--reason", "Rescope"]);
    for (label, then, id) in [
        ("Connect display", "Verify", "test-2"),
        ("Verify", "Ship", "test-3"),
    ] {
        let step: Id = repo.read(&["step", "create", label, "--then", then, "--ticket", id]);
        repo.ok(&[
            "column",
            "wait",
            id,
            "--reason",
            "Check",
            "--waits-on",
            &step.id,
        ]);
    }
    let ready = ["test-5", "test-6"];
    assert_eq!(repo.ids(&["ready"]), ready);
    repo.ok(&["build-limit", "4", "--owner"]);
    for (slots, expected) in [(1, &["test-5"][..]), (0, &[])] {
        repo.ok(&["build-limit", &slots.to_string(), "--repo", "--owner"]);
        let result = fresh_capacity(&repo, &repo.root);
        assert_eq!(result.next, expected);
        assert_eq!(waiting(&result.waiting), ready.split_at(slots).1);
    }
}

#[test]
fn capacity_respects_foreign_blocker() {
    let repo = capacity_repo();
    repo.git(&["init", "-q", "other"]);
    let other = repo.root.join("other");
    fs::create_dir(other.join("tickets")).unwrap();
    write(other.join("docket.toml"), "prefix = \"other\"\n");
    write(other.join("tickets/other-1.md"), ticket("other-1", &[]));
    fs::create_dir_all(repo.root.join("docket")).unwrap();
    write(
        repo.root.join("docket/config.toml"),
        format!("repos = [{}]\n", serde_json::to_string(&other).unwrap()),
    );
    repo.put("test-1", &[("blocked_by", "[other-1]")]);
    repo.ok(&["build-limit", "1", "--owner"]);
    repo.card("test-1", "ready");
    assert_eq!(fresh_capacity(&repo, &repo.root).next, Vec::<String>::new());
    repo.ok_at(&other, &["close", "other-1", "--reason", "Done"]);
    assert_eq!(fresh_capacity(&repo, &repo.root).next, ["test-1"]);
}

#[test]
fn capacity_counts_distinct_builds_and_applies_both_limits() {
    let mut repo = Repo::new();
    for id in ["test-1", "test-2", "test-3"] {
        repo.put(id, &[("priority", if id == "test-3" { "1" } else { "2" })]);
        repo.card(
            id,
            if id == "test-1" {
                "in_progress"
            } else {
                "ready"
            },
        );
    }
    let hc = repo.install_hc(r#"case "$1:$2" in
ls:*) echo '{"terminals":[{"address":"t1","state":"live"},{"address":"t2","state":"live"},{"address":"t3","state":"live"}]}' ;;
get:t1|get:t2) echo '{"state":"live","labels":{"ticket":"test-1"}}' ;;
get:t3) echo '{"state":"live","labels":{"ticket":"other-1"}}' ;;
esac
"#);
    let capacity = || fresh_capacity(&repo, &repo.root);
    let result = capacity();
    assert_eq!(result.limit, None);
    assert_eq!(result.remaining, None);
    assert_eq!(result.running, Some(2));
    let mut running = result.ids.unwrap();
    running.sort_unstable();
    assert_eq!(running, ["other-1", "test-1"]);
    assert_eq!(result.next, Vec::<String>::new());
    assert_eq!(repo.ids(&["ready"]), ["test-3", "test-2"]);
    let config = repo.root.join("docket/config.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    let original = "# Keep this\nrepos = [\"~/demo\"]\ncoordinator = \"t1\"\nnotifications = false\n[coordinators]\n\"~/demo\" = \"t66\"\n";
    write(&config, original);
    let read_config = || fs::read_to_string(&config).unwrap();
    let refused = repo.run(&["build-limit", "4"]);
    assert!(refused.stderr.contains("owner"), "{refused}");
    assert_eq!(read_config(), original);
    repo.ok(&["build-limit", "3", "--owner"]);
    let result = capacity();
    assert_eq!(result.limit, Some(3));
    assert_eq!(result.remaining, Some(1));
    assert_eq!(result.next, ["test-3"]);
    repo.ok(&["build-limit", "1", "--repo", "--owner"]);
    let original_values = original.parse::<toml::Table>().unwrap();
    let mut expected = original_values.clone();
    expected.insert(
        "builds".into(),
        "global = 3".parse::<toml::Table>().unwrap().into(),
    );
    assert_eq!(read_config().parse::<toml::Table>().unwrap(), expected);
    let result = capacity();
    assert_eq!(result.repo_limit, Some(1));
    assert_eq!(result.repo_running, Some(1));
    assert_eq!(result.remaining, Some(0));
    assert_eq!(result.next, Vec::<String>::new());
    repo.ok(&["build-limit", "--clear", "--repo", "--owner"]);
    repo.ok(&["build-limit", "0", "--owner"]);
    assert_eq!(capacity().remaining, Some(0));
    assert!(read_config().contains(original));
    repo.ok(&["build-limit", "--clear", "--owner"]);
    let mut cleared = read_config().parse::<toml::Table>().unwrap();
    drop(cleared.remove("builds"));
    assert_eq!(cleared, original_values);
    fs::remove_file(hc).unwrap();
    symlink("/usr/bin/git", repo.root.join("git")).unwrap();
    repo.only_fixture_path();
    let result = fresh_capacity(&repo, &repo.root);
    assert_eq!(result.running, None);
    assert!(result.excluded.is_none());
    assert_eq!(repo.ids(&["ready"]), ["test-3", "test-2"]);
    assert_eq!(result.next, Vec::<String>::new());
}
