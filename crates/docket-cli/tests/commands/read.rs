use super::fixture::{Id, Repo, body, descendants, ticket};
use crate::{child::TestChild, fixture_io::write, pty};
use serde::Deserialize;
use std::{
    ffi::OsStr,
    fs::{self, OpenOptions},
    io::{Write as _, pipe},
    os::unix::{ffi::OsStrExt as _, fs::symlink},
    path::Path,
    process::Stdio,
    time::Duration,
};

pub(super) const OLD_OWNER: &str = "--ryan";

#[test]
fn product_names_roles_not_people() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let name = ["ry", "an"].concat();
    let exceptions = [
        (
            "crates/docket-cli/src/args.rs",
            format!("const OWNER_ALIAS: &str = \"--{name}\";"),
        ),
        (
            "crates/docket-core/src/codec.rs",
            format!("Some(\"owner\" | \"{name}\")"),
        ),
        (
            "crates/docket-cli/tests/commands/read.rs",
            format!("pub(super) const OLD_OWNER: &str = \"--{name}\";"),
        ),
    ];
    for scope in ["crates", "docs", "AGENTS.md", "README.md"] {
        let base = root.join(scope);
        let paths = if base.is_dir() {
            descendants(&base)
        } else {
            vec![base]
        };
        for path in paths.into_iter().filter(|path| path.is_file()) {
            let mut bytes = fs::read(&path).unwrap();
            if let Some((_, fragment)) = exceptions
                .iter()
                .find(|(relative, _)| path == root.join(relative))
            {
                bytes = String::from_utf8(bytes)
                    .unwrap()
                    .replacen(fragment, "", 1)
                    .into_bytes();
            }
            assert!(
                !bytes
                    .windows(name.len())
                    .any(|part| part.eq_ignore_ascii_case(name.as_bytes())),
                "{}",
                path.display()
            );
        }
    }
}

#[test]
fn legacy_flag_is_hidden_and_warns_once() {
    #[derive(Deserialize)]
    struct Guard {
        owner_flags: Vec<String>,
    }
    #[derive(Deserialize)]
    struct Delivery {
        delivered: bool,
    }
    let repo = Repo::new();
    repo.put("test-1", &[]);
    repo.config("prefix = \"test\"\n");
    let facts: Guard = repo.read(&["guard", "paths", "--json"]);
    assert_eq!(facts.owner_flags, ["--owner", OLD_OWNER]);
    for verb in ["done", "cannot-do"] {
        let result = repo.run(&["step", verb, "test-s-0123456789abcdef", OLD_OWNER]);
        assert_ne!(result.code, Some(0), "{result}");
        assert!(result.stderr.contains("unknown option"), "{result}");
    }
    let q: Id = repo.read(&[
        "question", "new", "--ticket", "test-1", "--kind", "text", "--title", "Release", "--ask",
        "When?",
    ]);
    let id = q.id.as_str();
    for (cmd, args) in [
        (&["build-limit"][..], &["2", OLD_OWNER][..]),
        (
            &["question", "answer"],
            &[id, OLD_OWNER, "--text", OLD_OWNER],
        ),
        (&["question", "reopen"], &[id, OLD_OWNER]),
    ] {
        let result = repo.run(&[cmd, args].concat());
        assert_eq!(result.code, Some(0), "{result}");
        let mut warnings = format!("warning: {OLD_OWNER} is deprecated; use --owner\n");
        if cmd.contains(&"question") {
            warnings.push_str("this repo is not in the owner's docket config; the window will not show this; run docket repo request\n");
            assert!(!result.json::<Delivery>().delivered);
        }
        assert_eq!(result.stderr, warnings);
        if cmd.contains(&"answer") {
            assert!(result.stdout.contains(OLD_OWNER), "{result}");
        }
        let help = repo.run(&[cmd, &["--help"]].concat()).stdout;
        assert!(!help.contains(OLD_OWNER), "{help}");
        assert!(help.contains("--owner"), "{help}");
    }
    assert!(!repo.run(&["--skill"]).stdout.contains(OLD_OWNER));
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
struct TicketAge {
    id: String,
    age_days: i32,
    idle_days: Option<i32>,
    effective_idle_days: Option<i32>,
    idle_basis: Option<String>,
    commits: Option<usize>,
    status_since: Option<String>,
    last_commit: Option<String>,
    last_note: Option<String>,
    ready: bool,
    dirty: Option<bool>,
}

fn record_history(repo: &Repo) {
    let commit = |day| {
        repo.git(&["add", "tickets"]);
        let result = repo.run_command(
            repo.git_command(&repo.root)
                .args(["commit", "--quiet", "-m", "ticket edits"])
                .env("GIT_COMMITTER_DATE", format!("2026-12-{day}T12:00:00Z")),
        );
        assert_eq!(result.code, Some(0), "{result}");
    };
    let blockers = ("blocked_by", "[test-2]");
    let progress = ("status", "in_progress");
    repo.put("test-1", &[blockers]);
    repo.put("test-2", &[("created", "2025-01-01")]);
    assert_eq!(repo.read::<Vec<TicketAge>>(&["ages"])[0].idle_days, None);
    commit(12);
    let [first, second]: [TicketAge; 2] = repo.read(&["ages"]);
    assert_eq!([first.dirty, second.dirty], [Some(false), Some(false)]);
    assert_eq!(first.status_since.as_deref(), Some("2026-12-12"));
    repo.put("test-1", &[progress, blockers]);
    commit(13);
    repo.put("test-1", &[progress, ("title", "Changed")]);
    commit(14);
    repo.put("test-3", &[]);
}

fn append_age_note(repo: &Repo, path: &str, text: &str) {
    let mut file = OpenOptions::new()
        .append(true)
        .open(repo.root.join(path))
        .unwrap();
    writeln!(file, "## Notes\n- 2026-12-15 user: {text}").unwrap();
}

#[test]
fn ages_follow_commits_not_working_copy_or_import_dates() {
    let repo = Repo::new();
    record_history(&repo);
    append_age_note(&repo, "tickets/test-1.md", "working copy");
    let args = ["ages", "--today", "2026-12-16"];
    let [imported, active, new]: [TicketAge; 3] = repo.read(&args);
    assert_eq!(
        [imported.id.as_str(), active.id.as_str(), new.id.as_str()],
        ["test-2", "test-1", "test-3"]
    );
    assert_eq!(
        (
            imported.commits,
            imported.status_since,
            imported.ready,
            imported.dirty
        ),
        (Some(1), None, false, Some(false))
    );
    assert_eq!(
        (
            active.last_commit.as_deref(),
            active.last_note.as_deref(),
            active.status_since.as_deref()
        ),
        (Some("2026-12-14"), Some("2026-12-15"), Some("2026-12-13"))
    );
    assert_eq!(
        (
            active.age_days,
            active.idle_days,
            active.commits,
            active.ready,
            active.dirty
        ),
        (4, Some(2), Some(3), false, Some(true))
    );
    assert_eq!(new.commits, None);
    assert_eq!(
        [
            (imported.effective_idle_days, imported.idle_basis.as_deref()),
            (active.effective_idle_days, active.idle_basis.as_deref()),
            (new.effective_idle_days, new.idle_basis.as_deref())
        ],
        [
            (Some(imported.age_days), Some("created")),
            (Some(2), Some("commit")),
            (None, None)
        ]
    );
    assert_eq!(
        repo.ids(&[&args[..], &["--idle-over", "4"]].concat()),
        Vec::<String>::new()
    );
    append_age_note(&repo, "tickets/test-2.md", "after import");
    assert_eq!(
        repo.read::<Vec<TicketAge>>(&["ls", "--ages"])[1]
            .idle_basis
            .as_deref(),
        Some("note")
    );
    let ages: Vec<TicketAge> = repo.read(&args);
    let imported = &ages[0];
    assert_eq!(
        (
            imported.idle_days,
            imported.effective_idle_days,
            imported.idle_basis.as_deref()
        ),
        (Some(4), Some(1), Some("note"))
    );
    let [filtered]: [TicketAge; 1] =
        repo.read(&[&args[..], &["--status=open", "--idle-over", "3"]].concat());
    assert_eq!(&filtered, imported);
    repo.put("test-1", &[("status", "open")]);
    assert_eq!(
        repo.read::<Vec<TicketAge>>(&["ls", "--json", "--ages"])[0].status_since,
        None
    );
    let plain = repo.run(&["ls"]);
    assert_eq!(plain.code, Some(0), "{plain}");
    assert!(!plain.stdout.contains("\"idle_days\":"), "{plain}");
    for (flag, bad) in [("--today", "2026-02-29"), ("--idle-over", "-1")] {
        let out = repo.run(&["ages", flag, bad]);
        assert_eq!(out.code, Some(2), "{out}");
    }
    repo.git(&[
        "clone",
        "--quiet",
        "--no-local",
        "--depth=1",
        ".",
        "shallow",
    ]);
    assert_eq!(
        repo.read_at::<Vec<TicketAge>>(&repo.root.join("shallow"), &["ages"])[0].commits,
        None
    );
}

#[derive(Deserialize)]
struct Tree {
    id: String,
    children: Vec<Tree>,
}

fn tree_ids(nodes: &[Tree]) -> Vec<&str> {
    nodes.iter().map(|node| node.id.as_str()).collect()
}

#[test]
fn natural_order_replaces_bytewise_order_for_all_three_collections() {
    let repo = Repo::new();
    repo.put("test-a", &[("type", "epic")]);
    for suffix in ["10", "2", "1"] {
        let id = format!("test-a.{suffix}");
        repo.put(&id, &[("parent", "test-a")]);
        repo.card(&id, "ready");
    }
    let expected = ["test-a.1", "test-a.2", "test-a.10"];
    assert_eq!(repo.ids(&["ls"]), [&["test-a"][..], &expected].concat());
    assert_eq!(repo.ids(&["ready"]), expected);
    assert_eq!(
        tree_ids(&repo.read::<Tree>(&["tree", "test-a"]).children),
        expected
    );
}

#[test]
fn closed_parent_is_not_ready_unlike_foreman() {
    let repo = Repo::new();
    repo.put("test-parent", &[("type", "epic"), ("status", "closed")]);
    repo.put("test-child", &[("parent", "test-parent")]);
    assert_eq!(repo.ids(&["ready"]), Vec::<String>::new());
}

#[test]
fn hold_is_rejected_unlike_foreman() {
    let repo = Repo::new();
    repo.put(
        "test-hold",
        &[
            ("status", "parked"),
            ("parked", "2026-12-12"),
            ("parked_reason", "Waiting"),
        ],
    );
    let out = repo.run(&["show", "test-hold", "--json"]);
    assert_eq!(out.code, Some(2), "{out}");
    assert!(out.stderr.contains("test-hold.md"), "{out}");
    assert!(
        out.stderr.contains("status") || out.stderr.contains("parked"),
        "{out}"
    );
}

#[test]
fn ready_reads_saved_cards_in_priority_then_date_order() {
    let repo = Repo::new();
    for (id, changes) in [
        (
            "test-epic",
            &[("type", "epic"), ("blocked_by", "[test-blocker]")][..],
        ),
        ("test-blocker", &[("status", "deferred")]),
        ("test-blocked", &[("blocked_by", "[test-blocker]")]),
        ("test-active", &[("status", "in_progress")]),
        ("test-done", &[("status", "closed")]),
        (
            "test-later",
            &[
                ("blocked_by", "[test-done]"),
                ("parent", "test-epic"),
                ("priority", "1"),
            ],
        ),
        (
            "test-older",
            &[("created", "2025-01-01"), ("priority", "1")],
        ),
        ("test-first", &[("priority", "0"), ("type", "bug")]),
    ] {
        repo.put(id, changes);
    }
    for id in ["test-later", "test-older", "test-first"] {
        repo.card(id, "ready");
    }
    assert_eq!(
        repo.ids(&["ready"]),
        ["test-first", "test-older", "test-later"]
    );
    assert_eq!(
        repo.ids(&["ready", "--status", "closed"]),
        Vec::<String>::new()
    );
    assert_eq!(repo.ids(&["ready", "--type", "bug"]), ["test-first"]);
    assert_eq!(
        repo.ids(&["ls", "--status", "not-a-status"]),
        Vec::<String>::new()
    );
    assert_eq!(repo.ids(&["ls", "--status", "closed"]), ["test-done"]);
}

#[test]
fn filters_accept_equals_syntax() {
    let repo = Repo::new();
    repo.put("test-closed", &[("status", "closed")]);
    repo.put("test-bug", &[("type", "bug")]);
    repo.card("test-bug", "ready");
    assert_eq!(repo.ids(&["ls", "--status=closed"]), ["test-closed"]);
    assert_eq!(repo.ids(&["ready", "--type=bug"]), ["test-bug"]);
}

#[test]
fn tree_uses_parent_not_id_and_subdirectories_work() {
    let repo = Repo::new();
    repo.put("test-root", &[("type", "feature")]);
    repo.put("other-9", &[("parent", "test-root")]);
    repo.put("test-root.1", &[]);
    let nested = repo.root.join("nested");
    fs::create_dir(&nested).unwrap();
    let roots: Vec<Tree> = repo.read_at(&nested, &["tree"]);
    assert_eq!(tree_ids(&roots), ["test-root", "test-root.1"]);
    assert_eq!(tree_ids(&roots[0].children), ["other-9"]);
    assert!(repo.read::<Tree>(&["tree", "other-9"]).children.is_empty());
}

#[derive(Deserialize)]
struct Shown {
    title: String,
    labels: Vec<String>,
    related: Vec<String>,
    supersedes: Vec<String>,
    parent: Option<String>,
    kind: Option<String>,
    body: String,
}

#[test]
fn yaml_variants_and_sorted_lists_keep_body_opaque() {
    let text = ticket(
        "test-1",
        &[
            ("labels", "[\"z\",\"a\",\"a\"]"),
            ("related", "[other-9, other-1]"),
        ],
    )
    .replace("parent: null", "parent: # empty is null")
    .replace("title: \"Read me\"", "title: >-\n  Read\n  me")
    .replace(
        "labels: [\"z\",\"a\",\"a\"]",
        "labels:\n  - z\n  - a\n  - a",
    )
    .replace("closed: null", "closed: ~")
    .replace("supersedes: []\n", "");
    let repo = Repo::new();
    write(
        repo.root.join("tickets/test-1.md"),
        format!("{text}\n---\nBody delimiter stays.\n"),
    );
    let row: Shown = repo.read(&["show", "test-1"]);
    assert_eq!(row.title, "Read me");
    assert_eq!(row.labels, ["a", "a", "z"]);
    assert_eq!(row.related, ["other-1", "other-9"]);
    assert_eq!(row.supersedes, Vec::<String>::new());
    assert_eq!(row.parent, None);
    assert_eq!(
        row.body,
        format!("Hello.\n{}\n---\nBody delimiter stays.\n", body())
    );
}

#[test]
fn yaml_aliases_resolve_to_typed_lists() {
    let repo = Repo::new();
    repo.put(
        "test-1",
        &[("related", "&ids [test-1]"), ("supersedes", "*ids")],
    );
    let row: Shown = repo.read(&["show", "test-1"]);
    assert_eq!(row.related, ["test-1"]);
    assert_eq!(row.supersedes, ["test-1"]);
}

#[test]
fn crlf_and_optional_null_kind_are_preserved_in_json() {
    let repo = Repo::new();
    let text = ticket("test-1", &[("kind", "null")]).replace('\n', "\r\n");
    write(repo.root.join("tickets/test-1.md"), text);
    let row: Shown = repo.read(&["show", "test-1"]);
    assert_eq!(row.kind, None);
    assert_eq!(
        row.body,
        format!("\r\nHello.\r\n{}", body().replace('\n', "\r\n"))
    );
}

#[test]
fn one_bad_file_stops_every_read_and_reports_the_file() {
    let repo = Repo::new();
    repo.put("test-good", &[]);
    for broken in [
        ticket("test-bad", &[("priority", "\"2\"")]),
        ticket("test-bad", &[("created", "2025-02-29")]),
        ticket("test-bad", &[])
            .replace("title: \"Read me\"", "title: \"Read me\"\ntitle: \"Again\""),
        ticket("test-bad", &[("extra", "unknown")]),
        ticket("test-bad", &[("labels", "[3]")]),
        ticket("test-bad", &[("parent", "test-missing")]),
        ticket("test-bad", &[("blocked_by", "[test-bad]")]),
        ticket("test-bad", &[("parent", "test-bad")]),
        ticket("test-mismatch", &[]),
    ] {
        write(repo.root.join("tickets/test-bad.md"), &broken);
        for args in [&["show", "test-good"][..], &["ls"], &["ready"], &["tree"]] {
            let out = repo.run(args);
            assert_eq!(out.code, Some(2), "{out}\n{broken}");
            assert!(out.stderr.contains("test-bad.md"), "{out}\n{broken}");
            assert!(out.stdout.is_empty(), "{out}\n{broken}");
        }
    }
}

#[test]
fn descendant_of_parent_cycle_fails_without_hanging() {
    let repo = Repo::new();
    for (id, parent) in [
        ("test-a", "test-b"),
        ("test-b", "test-c"),
        ("test-c", "test-b"),
    ] {
        repo.put(id, &[("parent", parent)]);
    }
    let out = repo.run(&["ls"]);
    assert_eq!(out.code, Some(2), "{out}");
}

#[test]
fn epic_cannot_block_its_descendant() {
    let repo = Repo::new();
    repo.put("test-epic", &[("type", "epic")]);
    repo.put(
        "test-child",
        &[("parent", "test-epic"), ("blocked_by", "[test-epic]")],
    );
    let out = repo.run(&["ls"]);
    assert!(out.stderr.contains("cannot block"), "{out}");
}

#[test]
fn symlink_ticket_and_symlink_directory_are_rejected() {
    let repo = Repo::new();
    repo.put("test-1", &[]);
    let link = repo.root.join("tickets/test-2.md");
    symlink("test-1.md", &link).unwrap();
    let out = repo.run(&["ls"]);
    assert_eq!(out.code, Some(2), "{out}");
    fs::remove_file(link).unwrap();
    fs::rename(repo.root.join("tickets"), repo.root.join("real-tickets")).unwrap();
    symlink("real-tickets", repo.root.join("tickets")).unwrap();
    let out = repo.run(&["ls"]);
    assert_eq!(out.code, Some(2), "{out}");
}

#[test]
fn invalid_arguments_and_missing_ticket_fail() {
    let repo = Repo::new();
    for args in [
        &["show"][..],
        &["show", "test-absent"],
        &["tree", "test-absent"],
        &["ls", "--status"],
        &["ls", "--wat"],
        &["ready", "extra"],
    ] {
        let out = repo.run(args);
        assert_eq!(out.code, Some(2), "{out}");
    }
}

#[test]
fn invalid_command_stays_failed_when_stderr_is_closed() {
    let repo = Repo::new();
    let (reader, writer) = pipe().unwrap();
    drop(reader);
    let cmd = repo
        .cli(&repo.root)
        .arg("unknown")
        .stderr(writer)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let status = TestChild(cmd).wait(Duration::from_secs(10)).unwrap();
    assert_eq!(status.code(), Some(2));
}

#[test]
fn non_utf8_argument_is_a_usage_error_not_a_panic() {
    let repo = Repo::new();
    let out = repo.run_command(
        repo.cli(&repo.root)
            .arg("show")
            .arg(OsStr::from_bytes(b"test-\xff")),
    );
    assert_eq!(out.code, Some(2), "{out}");
    assert!(!out.stderr.contains("panicked"), "{out}");
}

#[test]
fn terminal_text_and_forced_json() {
    let repo = Repo::new();
    repo.put("test-1", &[]);
    for force_json in [false, true] {
        let (mut master, slave) = pty::open_pair(80, 24);
        let mut cmd = repo.cli(&repo.root);
        cmd.args(["show", "test-1"]);
        if force_json {
            cmd.arg("--json");
        }
        let mut child = TestChild(cmd.stdout(slave.try_clone().unwrap()).spawn().unwrap());
        assert!(child.wait(Duration::from_secs(10)).unwrap().success());
        // Keep a slave open until the output is drained; macOS can discard
        // unread output when the last slave closes.
        let mut bytes = pty::read(&mut master, Duration::from_secs(10)).expect("terminal output");
        while let Some(chunk) = pty::read(&mut master, Duration::ZERO) {
            bytes.extend(chunk);
        }
        drop(slave);
        let output = String::from_utf8(bytes).unwrap();
        if force_json {
            let row: Id = serde_json::from_str(&output).unwrap();
            assert_eq!(row.id, "test-1");
        } else {
            assert!(output.contains("test-1  [open P2] Read me"), "{output}");
            assert!(output.contains("Hello."), "{output}");
            assert!(!output.starts_with('{'));
        }
    }
}
