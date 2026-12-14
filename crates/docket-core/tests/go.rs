#[cfg(test)]
mod tests {
    use docket_core::{Repository, check, parse, print};
    use std::{fs, io::Write, path::Path};

    const BASE: &str = include_str!("fixtures/canonical.ticket");
    const MARK: &str = r#"{"by":"owner","at":"2026-12-13T01:02:03Z"}"#;

    fn marked(value: &str) -> String {
        BASE.replace(
            "close_reason: null",
            &format!("close_reason: null\ngo: {value}"),
        )
    }

    #[test]
    fn strict_mark() {
        let text = marked(MARK);
        assert_eq!(print(&parse(&text).expect("mark")).expect("print"), BASE);
        let dir = tempfile::tempdir().expect("temp");
        let tickets = dir.path().join("tickets");
        fs::create_dir(&tickets).expect("mkdir");
        for value in [
            "null",
            "true",
            "{}",
            "{by: owner, at: today}",
            "{at: 2026-12-13T01:02:03Z}",
            "{by: agent, at: 2026-12-13T01:02:03Z}",
            "{by: owner, at: 2026-12-13T01:02:03Z, extra: true}",
        ] {
            fs::File::create(tickets.join("test-1.md"))
                .expect("fixture")
                .write_all(marked(value).as_bytes())
                .expect("write");
            assert!(
                check::check(dir.path())
                    .errors
                    .iter()
                    .any(|error| error.reason.contains("go")),
                "{value}"
            );
        }
        assert!(parse(&text.replace("status: open", "status: closed")).is_err());
    }

    #[test]
    fn queue_inherits_only_from_epics_and_sorts_by_priority_then_id() {
        let dir = tempfile::tempdir().expect("temp");
        let tickets = dir.path().join("tickets");
        fs::create_dir(&tickets).expect("mkdir");
        for (id, text) in [
            ("1", marked(MARK).replace("type: task", "type: epic")),
            ("2", BASE.replace("parent: null", "parent: test-1")),
            (
                "10",
                BASE.replace("parent: null", "parent: test-2")
                    .replace("2026", "2025"),
            ),
            ("3", marked(MARK).replace("priority: 2", "priority: 1")),
            ("4", BASE.replace("parent: null", "parent: test-3")),
            (
                "5",
                marked(MARK).replace("status: open", "status: in_progress"),
            ),
            (
                "6",
                marked(MARK).replace("blocked_by: []", "blocked_by: [test-3]"),
            ),
        ] {
            fs::File::create_new(tickets.join(format!("test-{id}.md")))
                .expect("fixture")
                .write_all(
                    text.replacen("id: test-1", &format!("id: test-{id}"), 1)
                        .as_bytes(),
                )
                .expect("write");
        }
        let repo = Repository::load(dir.path()).expect("load");
        assert_eq!(
            repo.ready_go(None, None)
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            ["test-3", "test-2", "test-10"]
        );
    }

    fn batch_fixture() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("temp");
        let mut git = std::process::Command::new("git");
        for (key, _) in std::env::vars_os() {
            if key.as_encoded_bytes().starts_with(b"GIT_") {
                git.env_remove(key);
            }
        }
        assert!(
            git.args(["init", "-q"])
                .current_dir(dir.path())
                .status()
                .expect("git")
                .success()
        );
        let tickets = dir.path().join("tickets");
        fs::create_dir(&tickets).expect("mkdir");
        for (id, text) in [
            (1, BASE.to_owned()),
            (2, BASE.to_owned()),
            (3, marked(MARK)),
            (4, BASE.replace("blocked_by: []", "blocked_by: [test-1]")),
            (5, BASE.replace("status: open", "status: in_progress")),
            (6, marked(MARK).replace("type: task", "type: epic")),
            (7, BASE.replace("parent: null", "parent: test-6")),
            (8, BASE.to_owned()),
            (9, BASE.replace("type: task", "type: epic")),
            (
                10,
                BASE.replace("type: task", "type: epic")
                    .replace("2026", "2025"),
            ),
            (
                11,
                BASE.replace("parent: null", "parent: test-9")
                    .replace("blocked_by: []", "blocked_by: [test-1]"),
            ),
        ] {
            fs::File::create_new(tickets.join(format!("test-{id}.md")))
                .expect("fixture")
                .write_all(
                    text.replacen("id: test-1", &format!("id: test-{id}"), 1)
                        .as_bytes(),
                )
                .expect("write");
        }
        dir
    }
    fn rewrite(path: &Path, text: &str) {
        fs::File::create(path)
            .expect("replace")
            .write_all(text.as_bytes())
            .expect("rewrite");
    }

    #[test]
    fn hold_survives_sync() {
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).expect("snapshot");
        let path = root.join("tickets/test-1.md");
        let mut repo = load();
        repo.edit_go("test-1", true, Some(docket_core::Role::Owner))
            .expect("approve");
        let hold = repo
            .hold("test-1", "Wait", "test-5", "t1", &[])
            .expect("hold");
        let building = BASE.replace("status: open", "status: in_progress");
        for text in [
            Some(building.clone()),
            None,
            Some(building.replace("blocked_by: []", "blocked_by: [test-5]")),
        ] {
            if let Some(text) = text {
                rewrite(&path, &text);
                load().active_holds(&[]).expect("refresh");
            } else {
                fs::remove_file(&path).expect("missing");
                assert!(Repository::load(root).is_err()); // referenced by test-4
            }
            rewrite(&path, BASE);
            assert_eq!(
                load().active_holds(&[]).expect("refresh").get("test-1"),
                Some(&hold)
            );
        }
    }

    #[test]
    fn hold_cleanup_needs_the_same_end_on_both_reads() {
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).expect("snapshot");
        let mut repo = load();
        repo.edit_go("test-1", true, Some(docket_core::Role::Owner))
            .expect("approve");
        repo.hold("test-1", "Wait", "test-2", "t1", &[])
            .expect("hold");
        let record = root.join(".git/docket/hold/test-1");
        let closed = BASE
            .replace("status: open", "status: closed")
            .replace("closed: null", "closed: 2026-12-13");
        let path = root.join("tickets/test-2.md");
        rewrite(&path, &closed.replace("test-1", "test-2"));
        let first = load();
        rewrite(&path, &BASE.replace("test-1", "test-2"));
        assert!(
            first
                .active_holds(&[])
                .expect("refresh")
                .contains_key("test-1")
        );
        assert!(record.exists());
        rewrite(&root.join("tickets/test-1.md"), &closed);
        first.active_holds(&[]).expect("target then source");
        assert!(record.exists());
        assert!(load().active_holds(&[]).expect("refresh").is_empty());
        assert!(!record.exists());
    }

    #[test]
    fn hold_tracks_the_original_go_even_when_shadowed() {
        use docket_core::Role::Owner;
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).expect("snapshot");
        load()
            .edit_go("test-9", true, Some(Owner))
            .expect("epic go");
        // test-11 inherits Go once its blocker closes.
        rewrite(
            &root.join("tickets/test-1.md"),
            &BASE
                .replace("status: open", "status: closed")
                .replace("closed: null", "closed: 2026-12-13"),
        );
        let hold = load()
            .hold("test-11", "Wait", "owner", "t1", &[])
            .expect("hold");
        load()
            .edit_go("test-11", true, Some(Owner))
            .expect("direct go");
        assert_eq!(
            load().active_holds(&[]).expect("refresh").get("test-11"),
            Some(&hold)
        );
        load()
            .edit_go("test-9", false, Some(Owner))
            .expect("clear original");
        assert!(load().active_holds(&[]).expect("refresh").is_empty());
        assert!(!root.join(".git/docket/hold/test-11").exists());
    }

    #[test]
    fn backlog_orders_by_last_parking_note_and_ignores_other_sections() {
        let dir = batch_fixture();
        for (id, notes) in [
            (
                1,
                "- 2026-01-01 owner: Backlog: old\n- 2026-02-01 owner: Backlog: again\n## Example\n- 2026-03-01 owner: Backlog: ignore",
            ),
            (2, "- 2026-01-15 owner: deferred"),
            (4, "- 2026-01-10 Jo: Backlog: not an owner decision"),
        ] {
            let path = dir.path().join(format!("tickets/test-{id}.md"));
            let text = fs::read_to_string(&path)
                .expect("original")
                .replace("status: open", "status: deferred");
            writeln!(
                fs::File::create(path).expect("file"),
                "{text}\n## Notes\n{notes}"
            )
            .expect("notes");
        }
        let repo = Repository::load(dir.path()).expect("load");
        let rows = repo
            .backlog()
            .into_iter()
            .map(|r| (r.ticket.id.as_str(), r.parked, r.reason))
            .collect::<Vec<_>>();
        assert_eq!(
            rows,
            [
                ("test-2", Some("2026-01-15"), None),
                ("test-1", Some("2026-02-01"), Some("again")),
                ("test-4", None, None)
            ]
        );
    }

    #[test]
    fn parked_work_is_not_on_the_board() {
        let dir = batch_fixture();
        Repository::triage(
            dir.path(),
            "test-1",
            docket_core::Triage::Park,
            docket_core::Role::Owner,
        )
        .expect("park");
        let repo = Repository::load(dir.path()).expect("read");
        assert!(!repo.ready(None, None).iter().any(|t| t.id == "test-1"));
        let board = docket_core::graph::dashboard(&repo, None);
        assert!(
            !board
                .rows
                .iter()
                .flat_map(|r| &r.cells)
                .flat_map(|c| &c.cards)
                .any(|c| c.ticket.id == "test-1")
        );
    }
    #[test]
    fn backlog_approval_undo_restores_the_record_and_only_its_mark() {
        use docket_core::{Role::Owner, Triage};
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).expect("read");
        Repository::triage(root, "test-1", Triage::Park, Owner).expect("park");
        let path = root.join("tickets/test-1.md");
        let before = fs::read(&path).expect("parked");
        assert!(
            std::str::from_utf8(&before)
                .expect("ticket text")
                .contains("owner: Backlog")
        );
        let (_, receipt) =
            Repository::triage(root, "test-1", Triage::MarkGo, Owner).expect("approve");
        assert!(load().ready_go(None, None).iter().any(|t| t.id == "test-1"));
        receipt.undo(root, Owner).expect("undo");
        assert_eq!(fs::read(&path).expect("restored"), before);
        assert!(load().get("test-1").expect("ticket").go.is_none());
        let (_, receipt) =
            Repository::triage(root, "test-1", Triage::MarkGo, Owner).expect("again");
        load()
            .edit_go("test-1", false, Some(Owner))
            .expect("revoked");
        assert!(receipt.undo(root, Owner).is_err());
        assert!(load().open_ticket("test-1").is_some());
    }
    #[test]
    fn waiting_go() {
        let dir = batch_fixture();
        let load = || Repository::load(dir.path()).expect("load");
        let mut repo = load();
        let live = ["test-8".to_owned(), "test-5".to_owned()].into();
        let ids = repo.unmarked_ready(Some(&live));
        let owner = Some(docket_core::Role::Owner);
        let waiting = |repo: &Repository| {
            repo.waiting_go(Some(&["test-8".to_owned()].into()))
                .into_iter()
                .map(|t| t.id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(waiting(&repo), ["test-1", "test-2", "test-5", "test-10"]);
        Repository::triage(
            dir.path(),
            "test-1",
            docket_core::Triage::Park,
            docket_core::Role::Owner,
        )
        .expect("park");
        assert_eq!(waiting(&load()), ["test-2", "test-5", "test-10"]);
        assert!(repo.mark_waiting(&ids, Some(&live), owner).is_err());
        let mut repo = load();
        let empty = ["test-10".to_owned()].into();
        assert!(repo.mark_waiting(&empty, Some(&live), None).is_err());
        let receipt = repo
            .mark_waiting(&empty, Some(&live), owner)
            .expect("empty epic");
        repo.undo_go(&receipt, owner).expect("undo empty epic");
        let hidden = dir.path().join(".git/docket/not-now/test-20");
        fs::create_dir(dir.path().join(".git/docket/not-now")).expect("legacy");
        fs::File::create(&hidden)
            .expect("entry")
            .write_all(b"invalid")
            .expect("bad entry");
        assert!(Repository::load(dir.path()).is_ok());
        assert!(Repository::clean_go(dir.path(), None).is_err());
        assert!(hidden.exists());
        Repository::clean_go(dir.path(), owner).expect("clean");
        assert!(hidden.exists());
    }
    #[test]
    fn batch_go() {
        let dir = batch_fixture();
        let load = || Repository::load(dir.path()).expect("load");
        let mut repo = load();
        let live = ["test-8".to_owned(), "test-5".to_owned()].into();
        assert!(
            repo.unmarked_ready(Some(&std::collections::BTreeSet::new()))
                .contains("test-5")
        );
        let ids = repo.unmarked_ready(Some(&live));
        assert_eq!(ids, ["test-1".to_owned(), "test-2".to_owned()].into());
        let owner = Some(docket_core::Role::Owner);
        assert!(repo.mark_ready(&ids, Some(&live), None).is_err());
        for id in [3, 4, 5, 6, 7, 8] {
            let mut stale = ids.clone();
            stale.insert(format!("test-{id}"));
            assert!(repo.mark_ready(&stale, Some(&live), owner).is_err());
        }
        let last = dir.path().join(".git/docket/go");
        fs::create_dir_all(&last).expect("store");
        let mode = fs::metadata(&last).expect("file").permissions();
        let mut locked = mode.clone();
        locked.set_readonly(true);
        fs::set_permissions(&last, locked).expect("lock");
        assert!(repo.mark_ready(&ids, Some(&live), owner).is_err());
        assert_eq!(load().unmarked_ready(Some(&live)), ids);
        fs::set_permissions(last, mode).expect("unlock");
        let receipt = repo.mark_ready(&ids, Some(&live), owner).expect("mark");
        assert_eq!(load().ready_go(None, None).len(), 4);
        assert_eq!(
            fs::read_to_string(dir.path().join("tickets/test-1.md")).expect("ticket"),
            BASE
        );
        assert!(dir.path().join(".git/docket/go/test-1").is_file());
        assert!(repo.undo_go(&receipt, None).is_err());
        repo.undo_go(&receipt, owner).expect("undo");
        assert_eq!(load().unmarked_ready(Some(&live)), ids);
        assert_eq!(load().ready_go(None, None).len(), 2);
        let _new = repo
            .mark_ready(&ids, Some(&live), owner)
            .expect("mark again");
        assert!(repo.undo_go(&receipt, owner).is_err());
        assert_eq!(load().ready_go(None, None).len(), 4);
    }

    #[test]
    fn repository_tickets_round_trip() {
        let tickets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tickets");
        for entry in fs::read_dir(tickets).expect("tickets") {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|ext| ext == "md") {
                let text = fs::read_to_string(&path).expect("read");
                assert_eq!(
                    print(&parse(&text).expect("parse")).expect("print"),
                    text,
                    "{path:?}"
                );
            }
        }
    }
}
