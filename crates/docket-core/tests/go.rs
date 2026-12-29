#[cfg(test)]
mod tests {
    use docket_core::{Repository, check, parse, print};
    use std::{fs, io::Write, path::Path};

    const BASE: &str = include_str!("fixtures/complete.ticket");
    const MARK: &str = r#"{"by":"owner","at":"2026-12-13T01:02:03Z"}"#;

    fn child(
        repo: &Repository,
        title: &str,
        parent: String,
    ) -> std::io::Result<docket_core::Ticket> {
        let mut ticket = repo.new_task(title.into(), Some(parent))?;
        ticket.body = parse(BASE).map_err(std::io::Error::other)?.body;
        Ok(ticket)
    }

    fn marked(value: &str) -> String {
        BASE.replace(
            "close_reason: null",
            &format!("close_reason: null\ngo: {value}"),
        )
    }

    #[test]
    fn strict_mark() {
        docket_core::herdr::isolate_client(None).expect("no live Herdr");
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
        docket_core::herdr::isolate_client(None).expect("no live Herdr");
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
    #[test]
    fn instruction_hold_keeps_work_and_dependants_out_of_stalled() {
        use docket_core::stalled::{Accounted, Evidence, account_at};
        let dir = batch_fixture();
        let mut repo = Repository::load(dir.path()).unwrap();
        for id in ["test-1", "test-4"] {
            repo.edit_go(id, true, Some(docket_core::Role::Owner))
                .unwrap();
        }
        let hold = repo
            .hold("test-1", "Pause", "instruction:f960114c3a07", "t1", &[])
            .unwrap();
        let repo = Repository::load(dir.path()).unwrap();
        let holds = repo.observed_holds(&[]);
        let evidence = Evidence {
            holds: Some(&holds),
            ..Evidence::default()
        };
        let later = hold
            .at
            .parse::<jiff::Timestamp>()
            .unwrap()
            .checked_add(jiff::SignedDuration::from_hours(2))
            .unwrap();
        let rows = account_at(&repo, &evidence, later);
        assert!(matches!(&rows["test-1"], Accounted::Held { reason, .. } if reason == "Pause"));
        assert!(
            matches!(&rows["test-4"], Accounted::BlockedBy { ticket, .. } if ticket == "test-1")
        );
        assert!(rows["test-4"].problem("test-4").is_none());
    }

    fn rewrite(path: &Path, text: &str) {
        fs::File::create(path)
            .expect("replace")
            .write_all(text.as_bytes())
            .expect("rewrite");
    }

    #[test]
    fn only_parked_non_epics_with_approved_ancestry_can_use_epic_approval() {
        let dir = batch_fixture();
        let tickets = dir.path().join("tickets");
        for (id, parent, kind) in [
            (12, 6, "task"),
            (13, 6, "epic"),
            (14, 9, "task"),
            (15, 7, "task"),
        ] {
            rewrite(
                &tickets.join(format!("test-{id}.md")),
                &BASE
                    .replace("id: test-1", &format!("id: test-{id}"))
                    .replace("parent: null", &format!("parent: test-{parent}"))
                    .replace("type: task", &format!("type: {kind}"))
                    .replace("status: open", "status: deferred"),
            );
        }
        let repo = Repository::load(dir.path()).expect("load");
        let available: Vec<_> = repo
            .backlog()
            .into_iter()
            .filter(|row| repo.can_use_epic_approval(row.ticket))
            .map(|row| row.ticket.id.as_str())
            .collect();
        assert_eq!(available, ["test-12", "test-15"]);
    }

    #[test]
    fn sweep_preserves_epics_with_active_children() {
        for status in ["open", "in_progress", "closed", "deferred"] {
            let dir = batch_fixture();
            let path = dir.path().join("tickets/test-11.md");
            let text = fs::read_to_string(&path).expect("child");
            rewrite(
                &path,
                &text.replace("status: open", &format!("status: {status}")),
            );
            let parked = Repository::park_unmarked(dir.path()).expect("sweep");
            assert_eq!(
                parked.iter().any(|id| id == "test-9"),
                matches!(status, "closed" | "deferred"),
                "{status}"
            );
        }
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
    fn trial_leaves_ready_but_stays_in_pickup_until_a_build_runs() {
        use docket_core::graph::{State, state};
        let dir = batch_fixture();
        let load = || Repository::load(dir.path()).unwrap();
        let id = "test-1";
        load()
            .edit_go(id, true, Some(docket_core::Role::Owner))
            .unwrap();
        load()
            .hold(id, "Open Filters. Expect Saved.", "owner", "t1", &[])
            .unwrap();
        let repo = load();
        let ticket = repo.get(id).unwrap();
        let empty = std::collections::BTreeSet::new();
        let running = std::collections::BTreeSet::from([id.to_owned()]);
        for live in [None, Some(&empty), Some(&running)] {
            let building = live == Some(&running);
            assert_eq!(
                state(&repo, ticket, live),
                if building {
                    State::Building
                } else {
                    State::Blocked
                }
            );
            assert!(
                !repo
                    .ready_with_live(None, None, live)
                    .iter()
                    .any(|t| t.id == id)
            );
            assert_eq!(
                repo.ready_go_with_live(None, None, live)
                    .iter()
                    .any(|t| t.id == id),
                !building
            );
        }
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
    fn new_backlog_decisions_survive_reload_and_undo() {
        use docket_core::Role::Owner;
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).unwrap();
        for (id, reason) in [
            (1, "Created without an approved epic"),
            (2, "Deferred by request"),
            (4, "Go removed from test-4"),
        ] {
            let path = root.join(format!("tickets/test-{id}.md"));
            let text = fs::read_to_string(&path)
                .unwrap()
                .replace("status: open", "status: deferred");
            writeln!(
                fs::File::create(path).unwrap(),
                "{text}\n## Notes\n- 2026-12-14 docket: Backlog: {reason}"
            )
            .unwrap();
        }
        let new = || {
            load()
                .new_tickets()
                .iter()
                .map(|t| t.id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(new(), ["test-1", "test-2"]);
        let mut repo = load();
        assert!(!repo.unmarked_ready(None).contains("test-1"));
        assert!(repo.keep_backlog("test-1", None).is_err());
        assert!(repo.approve_new("test-1", None).is_err());
        let mut stale = load();
        let saved = repo.keep_backlog("test-1", Some(Owner)).unwrap();
        assert!(stale.approve_new("test-1", Some(Owner)).is_err());
        assert!(stale.keep_backlog("test-1", Some(Owner)).is_err());
        assert!(stale.undo_keep(&saved, None).is_err());
        assert_eq!(new(), ["test-2"]);
        assert!(load().get("test-1").unwrap().is_backlogged());
        load().undo_keep(&saved, Some(Owner)).unwrap();
        assert_eq!(new(), ["test-1", "test-2"]);
        let undo = load().approve_new("test-1", Some(Owner)).unwrap();
        assert_eq!(new(), ["test-2"]);
        assert!(load().ready_go(None, None).iter().any(|t| t.id == "test-1"));
        undo.undo(root, Owner).unwrap();
        assert_eq!(new(), ["test-1", "test-2"]);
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
        assert!(load().get("test-1").expect("ticket").own_go().is_none());
        let (_, receipt) =
            Repository::triage(root, "test-1", Triage::MarkGo, Owner).expect("again");
        load()
            .edit_go("test-1", false, Some(Owner))
            .expect("revoked");
        assert!(receipt.undo(root, Owner).is_err());
        assert!(load().get("test-1").unwrap().is_backlogged());
    }
    #[test]
    fn blocked_siblings_and_conflicting_backlog() {
        let dir = batch_fixture();
        let tickets = dir.path().join("tickets");
        for id in ["test-fax.12", "test-irb.2", "test-irb.3", "test-djr.10"] {
            let text = if id == "test-djr.10" {
                marked(MARK).replace("status: open", "status: deferred")
            } else {
                BASE.replace("blocked_by: []", "blocked_by: [test-1]")
            };
            fs::File::create_new(tickets.join(format!("{id}.md")))
                .unwrap()
                .write_all(
                    text.replacen("id: test-1", &format!("id: {id}"), 1)
                        .as_bytes(),
                )
                .unwrap();
        }
        let repo = Repository::load(dir.path()).unwrap();
        let listed: Vec<_> = repo
            .waiting_go(None)
            .into_iter()
            .filter(|t| t.id.contains('.'))
            .map(|t| t.id.as_str())
            .collect();
        assert_eq!(
            (listed, repo.go_source("test-djr.10").is_some()),
            (vec!["test-fax.12", "test-irb.2", "test-irb.3"], false)
        );
    }

    #[test]
    fn open_routes_never_lose_the_decision() {
        use docket_core::{Role::Owner, Triage, status::Event};
        for route in [
            "new",
            "start",
            "reopen",
            "bring",
            "clear",
            "clear epic",
            "close epic",
            "move",
            "park epic",
            "undo epic",
        ] {
            let dir = batch_fixture();
            let root = dir.path();
            let load = || Repository::load(root).unwrap();
            let epic = "test-9";
            let id = "test-9.1";
            let triage = |id, action| Repository::triage(root, id, action, Owner).unwrap();
            let mark = |id, on| load().edit_go(id, on, Some(Owner)).unwrap();
            let change = |id: &str, event| {
                Repository::write(root, |repo| {
                    let mut t = repo.get(id).unwrap().clone();
                    t.transition(event, "2026-12-14");
                    Ok(t)
                })
                .unwrap()
            };
            triage(epic, Triage::Park);
            let receipt = (route != "new").then(|| triage(epic, Triage::MarkGo).1);
            let task = Repository::write(root, |r| child(r, "Child", epic.into())).unwrap();
            assert_eq!(task.id, id);
            if route != "new" {
                assert_eq!(load().go_source(id).unwrap().id, epic);
            }
            match route {
                "new" => (),
                "start" | "bring" | "reopen" | "clear" => {
                    mark(id, true);
                    mark(epic, false);
                    assert_eq!(load().go_source(id).unwrap().id, id);
                    if route == "reopen" {
                        change(id, Event::Close);
                        change(id, Event::Reopen);
                    } else {
                        mark(id, false);
                        if route == "start" {
                            change(id, Event::Start);
                        }
                        if route == "bring" {
                            triage(id, Triage::BringBack);
                        }
                    }
                }
                "clear epic" => mark(epic, false),
                "close epic" => {
                    change(epic, Event::Close);
                }
                "park epic" => {
                    triage(epic, Triage::Park);
                }
                "undo epic" => receipt.unwrap().undo(root, Owner).unwrap(),
                _ => {
                    Repository::write(root, |r| {
                        let mut t = r.get(id).unwrap().clone();
                        t.parent = None;
                        Ok(t)
                    })
                    .unwrap();
                }
            }
            let repo = load();
            let child = repo.get(id).unwrap();
            assert!(
                child.is_backlogged() && child.body.contains("Backlog:"),
                "{route}: {child:?}"
            );
        }
    }

    #[test]
    fn cascade_keeps_fallbacks_and_refuses_an_unwritable_child_before_revoking() {
        use docket_core::{Role::Owner, TicketType};
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).unwrap();
        let mark = |id, enabled| load().edit_go(id, enabled, Some(Owner));
        mark("test-9", true).unwrap();
        let nested = Repository::write(root, |repo| {
            let mut epic = child(repo, "Nested", "test-9".into())?;
            epic.ticket_type = TicketType::Epic;
            Ok(epic)
        })
        .unwrap();
        mark(&nested.id, true).unwrap();
        let leaf = Repository::write(root, |repo| child(repo, "Leaf", nested.id.clone())).unwrap();
        assert_eq!(load().go_source(&leaf.id).unwrap().id, nested.id);
        mark(&nested.id, false).unwrap();
        assert_eq!(load().go_source(&leaf.id).unwrap().id, "test-9");
        let path = root.join(format!("tickets/{}.md", leaf.id));
        let mode = fs::metadata(&path).unwrap().permissions();
        let mut locked = mode.clone();
        locked.set_readonly(true);
        fs::set_permissions(&path, locked).unwrap();
        assert!(mark("test-9", false).is_err());
        assert_eq!(load().go_source(&leaf.id).unwrap().id, "test-9");
        assert!(load().get("test-9").unwrap().own_go().is_some());
        fs::set_permissions(path, mode).unwrap();
        let store = root.join(".git/docket/go");
        let mode = fs::metadata(&store).unwrap().permissions();
        let mut locked = mode.clone();
        locked.set_readonly(true);
        fs::set_permissions(&store, locked).unwrap();
        assert!(mark("test-9", false).is_err());
        fs::set_permissions(store, mode).unwrap();
        assert_eq!(load().go_source(&leaf.id).unwrap().id, "test-9");
        mark("test-9", false).unwrap();
        for id in [&leaf.id, &nested.id] {
            assert!(load().get(id).unwrap().is_backlogged());
        }
    }

    #[test]
    fn approved_work_rejects_replaced_and_removed_mark_even_when_inheritance_matches() {
        use docket_core::Role::Owner;
        let dir = batch_fixture();
        let mut repo = Repository::load(dir.path()).unwrap();
        repo.edit_go("test-7", true, Some(Owner)).unwrap();
        let undo = repo
            .withdraw_approval("test-7", false, None, Owner)
            .unwrap();
        repo.edit_go("test-7", true, Some(Owner)).unwrap();
        repo.edit_go("test-7", false, Some(Owner)).unwrap();
        assert!(undo.restore_approval(&mut repo, None, Owner).is_err());
        assert_eq!(repo.go_source("test-7").unwrap().id, "test-6");
    }

    #[test]
    fn approved_work_checks_builds_inheritance_and_later_decisions() {
        use docket_core::Role::Owner;
        let dir = batch_fixture();
        let root = dir.path();
        let mut repo = Repository::load(root).unwrap();
        let running = std::collections::BTreeSet::from(["test-7".to_owned()]);
        assert!(
            repo.withdraw_approval("test-7", false, None, Owner)
                .is_err()
        );
        repo.edit_go("test-7", true, Some(Owner)).unwrap();
        for park in [true, false] {
            assert!(
                repo.withdraw_approval("test-7", park, Some(&running), Owner)
                    .is_err()
            );
            let undo = repo.withdraw_approval("test-7", park, None, Owner).unwrap();
            assert_eq!(
                repo.go_source("test-7").map(|t| t.id.as_str()),
                (!park).then_some("test-6")
            );
            assert!(
                undo.restore_approval(&mut repo, Some(&running), Owner)
                    .is_err()
            );
            repo.edit_go("test-7", true, Some(Owner)).unwrap();
            assert!(undo.restore_approval(&mut repo, None, Owner).is_err());
        }
        repo.edit_go("test-7", false, Some(Owner)).unwrap();
        let undo = repo.withdraw_approval("test-7", true, None, Owner).unwrap();
        repo.edit_go("test-6", false, Some(Owner)).unwrap();
        assert!(undo.restore_approval(&mut repo, None, Owner).is_err());
    }

    #[test]
    fn approved_work_checks_the_entire_epic_before_writing_or_undoing() {
        use docket_core::Role::Owner;
        let dir = batch_fixture();
        let mut repo = Repository::load(dir.path()).unwrap();
        let running = std::collections::BTreeSet::from(["test-7".to_owned()]);
        assert!(
            repo.withdraw_approval("test-6", true, Some(&running), Owner)
                .is_err()
        );
        assert_eq!(repo.go_source("test-7").unwrap().id, "test-6");
        let undo = repo.withdraw_approval("test-6", true, None, Owner).unwrap();
        assert!(repo.get("test-7").unwrap().is_backlogged());
        undo.restore_approval(&mut repo, None, Owner).unwrap();
        assert_eq!(repo.go_source("test-7").unwrap().id, "test-6");
        let undo = repo.withdraw_approval("test-6", true, None, Owner).unwrap();
        Repository::triage(
            dir.path(),
            "test-7",
            docket_core::Triage::StillWanted,
            Owner,
        )
        .unwrap();
        assert!(undo.restore_approval(&mut repo, None, Owner).is_err());
        let current = Repository::load(dir.path()).unwrap();
        assert!(current.get("test-6").unwrap().is_backlogged());
        assert!(current.get("test-7").unwrap().body.contains("still wanted"));
    }

    #[test]
    fn approved_work_restores_exact_ticket_and_mark() {
        use docket_core::Role::Owner;
        let dir = batch_fixture();
        let root = dir.path();
        let mut repo = Repository::load(root).unwrap();
        repo.edit_go("test-1", true, Some(Owner)).unwrap();
        let snapshot = || {
            (
                fs::read(root.join("tickets/test-1.md")).unwrap(),
                fs::read(root.join(".git/docket/go/test-1")).unwrap(),
            )
        };
        let original = snapshot();
        for park in [false, true] {
            let receipt = repo
                .withdraw_approval("test-1", park, None, Owner)
                .expect("withdraw approval");
            assert!(
                Repository::load(root)
                    .unwrap()
                    .get("test-1")
                    .unwrap()
                    .is_backlogged()
            );
            assert!(!root.join(".git/docket/go/test-1").exists());
            receipt.restore_approval(&mut repo, None, Owner).unwrap();
            assert_eq!(snapshot(), original);
        }
    }

    #[test]
    fn park_revokes_direct_go_and_bring_back_does_not_restore_it() {
        use docket_core::{Role::Owner, Triage};
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).expect("load");
        let owner = Some(Owner);
        load().edit_go("test-1", true, owner).unwrap();
        Repository::triage(root, "test-1", Triage::Park, Owner).unwrap();
        assert!(!root.join(".git/docket/go/test-1").exists());
        let (ticket, _) = Repository::triage(root, "test-1", Triage::BringBack, Owner).unwrap();
        assert!(ticket.is_backlogged() && ticket.body.contains("Still in Backlog"));
        load().edit_go("test-1", true, owner).unwrap();
        assert!(load().open_ticket("test-1").unwrap().own_go().is_some());
        let (_, receipt) = Repository::triage(root, "test-3", Triage::Park, Owner).unwrap();
        assert!(receipt.undo(root, Owner).is_err());
        assert!(load().get("test-3").unwrap().is_backlogged());
        Repository::triage(root, "test-7", Triage::Park, Owner).unwrap();
        assert!(load().go_source("test-7").is_none());
        Repository::triage(root, "test-7", Triage::BringBack, Owner).unwrap();
        assert_eq!(load().go_source("test-7").unwrap().id, "test-6");
    }

    #[test]
    fn stale_close_undo_cannot_restore_over_a_later_edit() {
        use docket_core::{Role::Owner, Triage};
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).unwrap();
        load().edit_go("test-1", true, Some(Owner)).unwrap();
        let original = load();
        let (_, receipt) = Repository::record_window_triage(
            root,
            original.get("test-1").unwrap(),
            Triage::CloseStale,
            "",
            Owner,
        )
        .unwrap();
        let path = root.join("tickets/test-1.md");
        let edited = fs::read_to_string(&path).unwrap() + "\nLater edit\n";
        rewrite(&path, &edited);
        assert!(receipt.unwrap().undo(root, Owner).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), edited);
        assert!(load().get("test-1").unwrap().own_go().is_none());
    }

    #[test]
    fn inherited_triage_undo_refuses_after_its_approval_is_removed() {
        use docket_core::{Role::Owner, Triage};
        for action in [Triage::Park, Triage::CloseStale] {
            let dir = batch_fixture();
            let root = dir.path();
            let mut before = Repository::load(root).unwrap();
            assert_eq!(before.go_approver("test-7"), Some("test-6"));
            let (edited, receipt) = Repository::record_window_triage(
                root,
                before.get("test-7").unwrap(),
                action,
                "",
                Owner,
            )
            .unwrap();
            before.edit_go("test-6", false, Some(Owner)).unwrap();
            assert!(receipt.unwrap().undo(root, Owner).is_err());
            let after = Repository::load(root).unwrap();
            assert_eq!(after.get("test-7").unwrap().status(), edited.status());
            assert_eq!(after.go_approver("test-7"), None);
        }
    }

    #[test]
    fn ordinary_stale_close_undo_cannot_replay_direct_approval() {
        use docket_core::{Role::Owner, Status, Triage};
        let dir = batch_fixture();
        let root = dir.path();
        Repository::load(root)
            .unwrap()
            .edit_go("test-1", true, Some(Owner))
            .unwrap();
        let (_, ordinary) = Repository::triage(root, "test-1", Triage::CloseStale, Owner).unwrap();
        assert!(ordinary.undo(root, Owner).is_err());
        let again = Repository::load(root).unwrap();
        assert_eq!(again.get("test-1").unwrap().status(), Status::Closed);
        assert!(again.get("test-1").unwrap().own_go().is_none());
    }

    #[test]
    fn epic_park_undo_restores_just_its_inheriting_work() {
        use docket_core::{Role::Owner, Triage};
        let dir = batch_fixture();
        let root = dir.path();
        let tickets = root.join("tickets");
        rewrite(
            &tickets.join("test-5.md"),
            &BASE
                .replace("test-1", "test-5")
                .replace("status: open", "status: in_progress")
                .replace("parent: null", "parent: test-6"),
        );
        rewrite(
            &tickets.join("test-3.md"),
            &marked(MARK)
                .replace("test-1", "test-3")
                .replace("parent: null", "parent: test-6"),
        );
        let (_, undo) = Repository::triage(root, "test-6", Triage::Park, Owner).unwrap();
        let parked = Repository::load(root).unwrap();
        for id in ["test-5", "test-6", "test-7"] {
            assert!(parked.get(id).unwrap().is_backlogged());
        }
        assert_eq!(parked.go_source("test-3").unwrap().id, "test-3");
        undo.undo(root, Owner).unwrap();
        let restored = Repository::load(root).unwrap();
        assert_eq!(
            restored.get("test-5").unwrap().status(),
            docket_core::Status::InProgress
        );
        for id in ["test-5", "test-6", "test-7"] {
            assert_eq!(restored.go_source(id).unwrap().id, "test-6");
        }
        assert_eq!(restored.go_source("test-3").unwrap().id, "test-3");
    }

    #[test]
    fn stale_epic_undo_writes_nothing() {
        use docket_core::{Role::Owner, Triage};
        let dir = batch_fixture();
        let root = dir.path();
        let (_, undo) = Repository::triage(root, "test-6", Triage::Park, Owner).unwrap();
        Repository::note(root, "test-7", "owner", "Wait for a new decision").unwrap();
        let state = || {
            ["test-6", "test-7"].map(|id| fs::read(root.join(format!("tickets/{id}.md"))).unwrap())
        };
        let before = state();
        assert!(
            undo.undo(root, Owner)
                .unwrap_err()
                .to_string()
                .contains("Undo would overwrite")
        );
        assert_eq!(state(), before);
        assert!(!root.join(".git/docket/go/test-6").exists());
    }

    #[test]
    fn old_epic_undo_cannot_restore_a_later_park() {
        use docket_core::{Role::Owner, Triage};
        let dir = batch_fixture();
        let root = dir.path();
        let (_, old) = Repository::triage(root, "test-6", Triage::Park, Owner).unwrap();
        old.undo(root, Owner).unwrap();
        let (_, current) = Repository::triage(root, "test-6", Triage::Park, Owner).unwrap();
        assert!(old.undo(root, Owner).is_err());
        assert!(
            Repository::load(root)
                .unwrap()
                .get("test-7")
                .unwrap()
                .is_backlogged()
        );
        current.undo(root, Owner).unwrap();
        assert_eq!(
            Repository::load(root)
                .unwrap()
                .go_source("test-7")
                .unwrap()
                .id,
            "test-6"
        );
    }

    #[test]
    fn epic_park_review_refuses_an_unseen_child_approval() {
        use docket_core::Role::Owner;
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).unwrap();
        let review = load().preview_epic_park("test-6", None).unwrap();
        assert_eq!(review.counts(), (1, 0, 0));
        load().edit_go("test-7", true, Some(Owner)).unwrap();
        assert!(Repository::park_reviewed_epic(root, &review, None, Owner).is_err());
        assert_eq!(load().go_source("test-6").unwrap().id, "test-6");
        assert_eq!(load().go_source("test-7").unwrap().id, "test-7");
    }

    #[test]
    fn bring_back_epic_undo_parks_the_same_group_and_refuses_a_stale_receipt() {
        use docket_core::{Role::Owner, Triage};
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).unwrap();
        Repository::triage(root, "test-6", Triage::Park, Owner).unwrap();
        let parked =
            ["test-6", "test-7"].map(|id| fs::read(root.join(format!("tickets/{id}.md"))).unwrap());
        let group = load().parked_epics()[0].clone();
        let restore = Repository::bring_back_epic(root, "test-6", Some(&group), Owner).unwrap();
        assert!(load().backlog().is_empty());
        let receipt = restore.receipt.expect("receipt");
        receipt.undo(root, Owner).unwrap();
        assert_eq!(
            ["test-6", "test-7"].map(|id| fs::read(root.join(format!("tickets/{id}.md"))).unwrap()),
            parked
        );
        assert_eq!(load().parked_epics()[0].members, group.members);
        assert!(!root.join(".git/docket/go/test-6").exists());
        // The same receipt cannot park a group that is already parked.
        assert!(receipt.undo(root, Owner).is_err());
        let group = load().parked_epics()[0].clone();
        let restore = Repository::bring_back_epic(root, "test-6", Some(&group), Owner).unwrap();
        Repository::note(root, "test-7", "owner", "Decided after the restore").unwrap();
        let after = fs::read(root.join("tickets/test-7.md")).unwrap();
        assert!(
            restore
                .receipt
                .unwrap()
                .undo(root, Owner)
                .unwrap_err()
                .to_string()
                .contains("Undo would overwrite")
        );
        assert_eq!(fs::read(root.join("tickets/test-7.md")).unwrap(), after);
        assert!(load().backlog().is_empty());
    }

    #[test]
    fn undo_cannot_park_over_a_later_approval() {
        use docket_core::{Role::Owner, Triage};
        let dir = batch_fixture();
        let root = dir.path();
        Repository::triage(root, "test-1", Triage::Park, Owner).unwrap();
        let (_, undo) = Repository::triage(root, "test-1", Triage::BringBack, Owner).unwrap();
        Repository::load(root)
            .unwrap()
            .edit_go("test-1", true, Some(Owner))
            .unwrap();
        assert!(undo.undo(root, Owner).is_err());
        assert!(
            Repository::load(root)
                .unwrap()
                .go_source("test-1")
                .is_some()
        );
    }

    #[test]
    fn check_names_a_working_repair_for_conflicting_store_marks() {
        use docket_core::Role::Owner;
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).expect("load");
        load().edit_go("test-1", true, Some(Owner)).unwrap();
        rewrite(
            &root.join("tickets/test-1.md"),
            &BASE.replace("status: open", "status: deferred"),
        );
        let warning = || {
            check::check(root)
                .warnings
                .iter()
                .any(|w| w.contains("docket go test-1 --clear --owner"))
        };
        assert!(warning());
        assert!(load().go_source("test-1").is_none());
        assert!(!load().ready_go(None, None).iter().any(|t| t.id == "test-1"));
        load().edit_go("test-1", false, Some(Owner)).unwrap();
        assert!(!warning());
        assert!(load().get("test-1").unwrap().is_backlogged());
    }

    proptest::proptest! {
        #[test]
        fn open_leaves_have_one_place(
            epic_go in proptest::bool::ANY,
            cases in proptest::collection::vec((0u8..4, proptest::bool::ANY, proptest::bool::ANY, proptest::bool::ANY), 1..18)
        ) {
            let dir = tempfile::tempdir().unwrap();
            let tickets = dir.path().join("tickets");
            fs::create_dir(&tickets).unwrap();
            fs::File::create_new(tickets.join("test-2.md")).unwrap()
                .write_all(BASE.replace("test-1", "test-2").as_bytes()).unwrap();
            let epic = if epic_go { marked(MARK) } else { BASE.to_owned() };
            fs::File::create_new(tickets.join("test-1.md")).unwrap().write_all(epic.replace("type: task", "type: epic").as_bytes()).unwrap();
            let mut live = std::collections::BTreeSet::new();
            for (i, &(status, own, blocked, building)) in cases.iter().enumerate() {
                let id = format!("test-1.{}", i.saturating_add(1));
                let mut text = if own && status != 3 { marked(MARK) } else { BASE.to_owned() };
                text = text.replace("id: test-1", &format!("id: {id}")).replace("parent: null", "parent: test-1");
                text = match status {
                    1 => text.replace("status: open", "status: in_progress"),
                    2 => text.replace("status: open", "status: deferred"),
                    3 => text.replace("status: open", "status: closed").replace("closed: null", "closed: 2026-12-13").replace("close_reason: null", "close_reason: done"),
                    _ => text,
                };
                if blocked { text = text.replace("blocked_by: []", "blocked_by: [test-2]"); }
                fs::File::create_new(tickets.join(format!("{id}.md"))).unwrap().write_all(text.as_bytes()).unwrap();
                if building { live.insert(id); }
            }
            let repo = Repository::load(dir.path()).unwrap();
            let waiting = repo.waiting_go(Some(&live));
            let backlog = repo.backlog();
            for (i, &(status, own, _, _)) in cases.iter().enumerate() {
                let id = format!("test-1.{}", i.saturating_add(1));
                let listed = waiting.iter().filter(|t| t.id == id).count();
                let parked = backlog.iter().filter(|t| t.ticket.id == id).count();
                let approved = repo.go_source(&id).map(|t| t.id.as_str());
                proptest::prop_assert_eq!(listed.saturating_add(parked).saturating_add(usize::from(approved.is_some())), usize::from(status != 3));
                proptest::prop_assert_eq!(parked, usize::from(status == 2));
                let source = if status >= 2 { None } else if own { Some(id.as_str()) } else { epic_go.then_some("test-1") };
                proptest::prop_assert_eq!(approved, source);
            }
        }
    }

    #[test]
    fn all_grants_recheck_reviewed_work_and_refuse_mixed_batches_atomically() {
        use docket_core::{Role::Owner, Triage};
        for route in [
            "direct",
            "ready",
            "waiting",
            "new",
            "backlog",
            "mark-go",
            "bring-back",
        ] {
            let dir = batch_fixture();
            let root = dir.path();
            let load = || Repository::load(root).unwrap();
            let id = "test-2";
            let path = root.join("tickets/test-2.md");
            let mut text = BASE.replace("test-1", id);
            if matches!(route, "new" | "backlog" | "mark-go" | "bring-back") {
                text = text.replace("status: open", "status: deferred");
            }
            rewrite(&path, &text);
            let mut reviewed = load();
            let ids = ["test-1".to_owned(), id.to_owned()].into();
            let attempt = |repo: &mut Repository| match route {
                "direct" | "backlog" => repo.edit_go(id, true, Some(Owner)),
                "ready" => repo.mark_ready(&ids, None, Some(Owner)).map(drop),
                "waiting" => repo.mark_waiting(&ids, None, Some(Owner)).map(drop),
                "new" => repo.approve_new(id, Some(Owner)).map(drop),
                _ => Repository::record_triage(
                    root,
                    id,
                    if route == "mark-go" {
                        Triage::MarkGo
                    } else {
                        Triage::BringBack
                    },
                    "",
                    repo.get(id),
                    Owner,
                )
                .map(drop),
            };
            let broken = text.replace("## Leaves alone", "## Other");
            rewrite(&path, &broken);
            assert!(attempt(&mut reviewed).is_err(), "stale {route}");
            let error = attempt(&mut load()).unwrap_err().to_string();
            assert!(
                error.contains("Missing: ## Leaves alone."),
                "{route}: {error}"
            );
            assert_eq!(fs::read_to_string(&path).unwrap(), broken);
            assert!(!root.join(".git/docket/go").exists(), "{route}");
            for row in &ids {
                assert!(load().go_source(row).is_none(), "{route} {row}");
            }
            rewrite(&path, &text);
            attempt(&mut load()).unwrap();
            assert_eq!(load().go_source(id).is_some(), route != "bring-back");
        }
    }

    #[test]
    fn legacy_own_and_inherited_go_survive_gaps_but_no_new_mark_is_granted() {
        use docket_core::Role::Owner;
        let dir = batch_fixture();
        let root = dir.path();
        for id in ["test-3", "test-7"] {
            let path = root.join(format!("tickets/{id}.md"));
            rewrite(
                &path,
                &fs::read_to_string(&path)
                    .unwrap()
                    .replace("## Touches", "## Other"),
            );
        }
        let mut repo = Repository::load(root).unwrap();
        for id in ["test-3", "test-7"] {
            let before = repo.get(id).unwrap().clone();
            let ids = [id.to_owned()].into();
            assert!(repo.mark_ready(&ids, None, Some(Owner)).is_err());
            assert!(repo.mark_waiting(&ids, None, Some(Owner)).is_err());
            assert!(repo.approve_new(id, Some(Owner)).is_err());
            for action in [docket_core::Triage::MarkGo, docket_core::Triage::BringBack] {
                assert!(Repository::triage(root, id, action, Owner).is_err());
            }
            assert_eq!(Repository::load(root).unwrap().get(id), Some(&before));
        }
        let original = repo.get("test-3").unwrap().own_go().cloned();
        repo.edit_go("test-3", true, Some(Owner)).unwrap();
        assert_eq!(repo.get("test-3").unwrap().own_go(), original.as_ref());
        assert!(repo.edit_go("test-7", true, Some(Owner)).is_err());
        assert_eq!(repo.go_source("test-7").unwrap().id, "test-6");
        repo.edit_go("test-3", false, Some(Owner)).unwrap();
        assert!(repo.go_source("test-3").is_none());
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
        assert_eq!(
            waiting(&repo),
            [
                "test-1", "test-2", "test-5", "test-10", "test-4", "test-8", "test-11"
            ]
        );
        Repository::triage(
            dir.path(),
            "test-1",
            docket_core::Triage::Park,
            docket_core::Role::Owner,
        )
        .expect("park");
        assert_eq!(
            waiting(&load()),
            ["test-2", "test-5", "test-10", "test-4", "test-8", "test-11"]
        );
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
        assert!(load().unmarked_ready(Some(&live)).is_empty());
        assert_eq!(load().ready_go(None, None).len(), 2);
        for id in &ids {
            assert!(repo.get(id).unwrap().is_backlogged());
            repo.edit_go(id, true, owner).unwrap();
        }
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

    #[test]
    fn condition_holds_validate_recheck_do_not_persist_derived_fields_and_do_not_expire_like_rescope()
     {
        use docket_core::{
            Role::Owner,
            pickup::{ConditionKind, HoldOwner, Recheck},
            stalled::{Accounted, Evidence, board_account_at},
        };
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).expect("load");
        load().edit_go("test-1", true, Some(Owner)).expect("go");

        // Invalid recheck inputs are refused.
        for bad in [
            None,
            Some(Recheck {
                command: None,
                reset_at: None,
            }),
            Some(Recheck {
                command: Some("   ".into()),
                reset_at: None,
            }),
            Some(Recheck {
                command: Some("echo hi\nrm -rf /".into()),
                reset_at: None,
            }),
            Some(Recheck {
                command: None,
                reset_at: Some("2026-12-18T12:00:00+00:00".into()),
            }),
        ] {
            assert!(
                load()
                    .hold_with_recheck(
                        "test-1",
                        "Harness choice",
                        "condition:harness",
                        "t1",
                        bad,
                        &[]
                    )
                    .is_err()
            );
        }

        // Valid harness condition hold persists recheck, omits derived fields on disk.
        let recheck = Recheck {
            command: Some("which agy".into()),
            reset_at: Some("2026-12-18T20:00:00Z".into()),
        };
        let created = load()
            .hold_with_recheck(
                "test-1",
                "Harness choice pending",
                "condition:harness",
                "t1",
                Some(recheck.clone()),
                &[],
            )
            .expect("condition hold");
        assert_eq!(created.owner, Some(HoldOwner::Coordinator));
        assert_eq!(created.condition(), Some(ConditionKind::Harness));
        assert_eq!(created.recheck, Some(recheck));

        let stored_path = root.join(".git/docket/hold/test-1");
        let stored = fs::read_to_string(&stored_path).expect("stored");
        assert!(!stored.contains("\"owner\""), "{stored}");
        assert!(!stored.contains("\"clearable\""), "{stored}");
        assert!(stored.contains("\"recheck\""), "{stored}");

        // Does not expire after 1 hour unlike rescope; becomes clearable once reset_at passes.
        let repo = load();
        let holds = repo.observed_holds(&[]);
        assert!(repo.owner_hold("test-1", None).is_none());
        let evidence = Evidence {
            holds: Some(&holds),
            ..Evidence::default()
        };
        let before: jiff::Timestamp = "2026-12-18T19:59:59Z".parse().unwrap();
        let (states_before, stale_before) = board_account_at(&repo, &evidence, before);
        assert!(matches!(
            states_before.get("test-1"),
            Some(Accounted::Held {
                clearable: None,
                ..
            })
        ));
        assert!(stale_before.is_empty());

        let after: jiff::Timestamp = "2026-12-18T20:00:00Z".parse().unwrap();
        let (states_after, stale_after) = board_account_at(&repo, &evidence, after);
        assert!(matches!(
            states_after.get("test-1"),
            Some(Accounted::Held {
                clearable: Some(true),
                ..
            })
        ));
        assert_eq!(stale_after.len(), 1);
        assert_eq!(stale_after[0].clearable, Some(true));
    }

    #[test]
    fn date_hold_is_clearable_at_its_deadline_without_releasing() {
        use docket_core::{
            Role::Owner,
            stalled::{Accounted, Evidence, board_account_at},
        };
        #[derive(serde::Deserialize)]
        struct DateDiagnostic {
            id: String,
            clearable: bool,
            waits_on: String,
            reset_at: String,
            condition: Option<String>,
        }
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).expect("load");
        load().edit_go("test-1", true, Some(Owner)).expect("go");
        let deadline = "2099-01-01T00:00:00Z";
        let target = "until:2099-01-01T00:00:00Z";
        load()
            .hold("test-1", "Wait for measurement", target, "t1", &[])
            .expect("date hold");

        let repo = load();
        let holds = repo.observed_holds(&[]);
        let evidence = Evidence {
            holds: Some(&holds),
            ..Evidence::default()
        };
        let before = "2098-12-31T23:59:59.999999999Z".parse().unwrap();
        let (states, stale) = board_account_at(&repo, &evidence, before);
        assert!(stale.is_empty());
        assert!(states["test-1"].problem("test-1").is_none());

        let (states, stale) = board_account_at(&repo, &evidence, deadline.parse().unwrap());
        assert_eq!(stale.len(), 1);
        let row: DateDiagnostic =
            serde_json::from_str(&serde_json::to_string(&stale[0]).unwrap()).unwrap();
        assert_eq!(row.id, "test-1");
        assert!(row.clearable);
        assert_eq!(row.waits_on, target);
        assert_eq!(row.reset_at, deadline);
        assert_eq!(row.condition, None);
        assert!(matches!(
            states["test-1"],
            Accounted::Held {
                clearable: Some(true),
                ..
            }
        ));
    }

    #[test]
    fn a_date_hold_with_conflicting_deadlines_is_unreadable() {
        use docket_core::{Role::Owner, pickup::Hold};
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).expect("load");
        load().edit_go("test-1", true, Some(Owner)).expect("go");
        load()
            .hold("test-1", "Wait", "until:2099-01-01T00:00:00Z", "t1", &[])
            .expect("date hold");
        let path = root.join(".git/docket/hold/test-1");
        let mut record: Hold = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        record.recheck.as_mut().unwrap().reset_at = Some("2000-01-01T00:00:00Z".into());
        serde_json::to_writer(fs::File::create(&path).unwrap(), &record).unwrap();
        let repo = load();
        assert!(repo.unreadable_hold("test-1"));
        assert!(repo.observed_holds(&[]).is_empty());
    }

    #[test]
    fn a_condition_hold_cannot_assert_its_own_clearability_on_disk() {
        use docket_core::{
            Role::Owner,
            pickup::Recheck,
            stalled::{Accounted, Evidence, board_account_at},
        };
        let dir = batch_fixture();
        let root = dir.path();
        let load = || Repository::load(root).expect("load");
        load().edit_go("test-1", true, Some(Owner)).expect("go");
        let reset_at = "2026-12-18T20:00:00Z";
        load()
            .hold_with_recheck(
                "test-1",
                "Harness choice pending",
                "condition:harness",
                "t1",
                Some(Recheck {
                    command: None,
                    reset_at: Some(reset_at.into()),
                }),
                &[],
            )
            .expect("condition hold");
        let stored_path = root.join(".git/docket/hold/test-1");
        let stored = fs::read_to_string(&stored_path).expect("stored");
        let tampered = format!(
            r#"{},"clearable":true}}"#,
            stored.strip_suffix('}').unwrap()
        );
        fs::File::create(&stored_path)
            .expect("tamper")
            .write_all(tampered.as_bytes())
            .expect("write");
        let repo = load();
        assert!(repo.unreadable_hold("test-1"));
        assert!(repo.observed_holds(&[]).is_empty());
        let (states, stale) =
            board_account_at(&repo, &Evidence::default(), reset_at.parse().unwrap());
        assert!(matches!(
            states.get("test-1"),
            Some(Accounted::Held {
                clearable: None,
                ..
            })
        ));
        assert!(stale.is_empty());
    }
}
