//! Read historical steering without starting work or rewriting the records.
#[cfg(test)]
mod tests {
    use docket_core::{
        Repository, check,
        column::{Actor, Change, Column, Event, Run},
        parse, print,
    };
    use std::{fs, io::Write, path::Path, process::Command};

    const BASE: &str = include_str!("fixtures/complete.ticket");
    const MARK: &str = r#"{"by":"owner","at":"2026-12-13T01:02:03Z"}"#;

    fn write(path: &Path, text: &str) {
        fs::File::create(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }

    fn fixture() -> tempfile::TempDir {
        docket_core::herdr::isolate_client(None).expect("no live Herdr");
        let dir = tempfile::tempdir().unwrap();
        let mut git = Command::new("git");
        for (key, _) in std::env::vars_os() {
            if key.as_encoded_bytes().starts_with(b"GIT_") {
                git.env_remove(key);
            }
        }
        assert!(
            git.args(["init", "-q"])
                .current_dir(dir.path())
                .status()
                .unwrap()
                .success()
        );
        fs::create_dir(dir.path().join("tickets")).unwrap();
        dir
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
            write(&tickets.join("test-1.md"), &marked(value));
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
    fn approval_history_stays_intact_while_only_the_chosen_card_enters_ready() {
        let dir = fixture();
        let root = dir.path();
        let store = root.join(".git/docket/go");
        fs::create_dir_all(&store).unwrap();
        write(&store.join("test-1"), MARK);
        write(&store.join("test-3"), MARK);
        let files = [
            ("test-1", BASE.replace("type: task", "type: epic")),
            (
                "test-1.1",
                BASE.replace("id: test-1", "id: test-1.1")
                    .replace("parent: null", "parent: test-1"),
            ),
            (
                "test-2",
                marked(MARK)
                    .replace("id: test-1", "id: test-2")
                    .replace("status: open", "status: deferred"),
            ),
            ("test-3", BASE.replace("id: test-1", "id: test-3")),
        ];
        let path = |id: &str| root.join(format!("tickets/{id}.md"));
        for (id, text) in &files {
            write(&path(id), text);
        }
        let repo = Repository::load(root).unwrap();
        assert_eq!(
            repo.ready_cards(None, None),
            Vec::<&docket_core::Ticket>::new()
        );
        assert!(!repo.get("test-1").unwrap().on_board());
        for id in ["test-1.1", "test-2", "test-3"] {
            assert_eq!(repo.get(id).unwrap().column(), Column::Backlog);
        }
        let change = Change {
            actor: Actor::Owner,
            cause: Event::Schedule,
            run: Run::Idle,
            public_reason: None,
            at: jiff::Timestamp::now(),
        };
        Repository::move_column(root, "test-1.1", None, change).unwrap();
        let repo = Repository::load(root).unwrap();
        assert_eq!(
            repo.ready_cards(None, None)
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            ["test-1.1"]
        );
        for (id, text) in files {
            assert_eq!(fs::read_to_string(path(id)).unwrap(), text);
        }
        for id in ["test-1", "test-3"] {
            assert_eq!(fs::read_to_string(store.join(id)).unwrap(), MARK);
        }
    }

    #[test]
    fn historical_message_approval_imports_the_exact_owner_step_once() {
        let dir = fixture();
        let root = dir.path();
        let store = root.join(".git/docket");
        fs::create_dir_all(store.join("go/history")).unwrap();
        fs::create_dir(store.join("hold")).unwrap();
        let approval = r#"{"by":"owner_request","at":"2026-12-13T01:02:03.1Z"}"#;
        let request = r#"{"id":"test-1","quote":"Inspect the menu","terminal":"t7","at":"2026-12-13T01:02:03.1Z"}"#;
        let hold = r#"{"at":"2026-12-14T00:00:00Z","approved_at":"2026-12-13T01:02:03.1Z","by":"t7","reason":"Check label contrast","waits_on":"owner"}"#;
        let historical = [
            (store.join("go/test-1"), approval),
            (store.join("go/history/test-1"), request),
            (store.join("hold/test-1"), hold),
            (root.join("tickets/test-1.md"), BASE),
        ];
        for (path, text) in &historical {
            write(path, text);
        }
        let stamp: jiff::Timestamp = "2026-12-14T00:00:00Z".parse().unwrap();
        let id = format!("test-s-hold-test-1-{}", stamp.as_nanosecond());
        for _ in 0..2 {
            let repo = Repository::load(root).unwrap();
            let ticket = repo.get("test-1").unwrap();
            assert_eq!(ticket.column(), Column::Blocked);
            assert_eq!(
                ticket.column_move().unwrap().wait_target(),
                Some(id.as_str())
            );
            assert_eq!(repo.ready(None, None), Vec::<&docket_core::Ticket>::new());
            let steps = docket_core::steps::Steps::open(root)
                .unwrap()
                .list()
                .unwrap();
            let [step] = steps.as_slice() else {
                panic!("exactly one imported step");
            };
            assert_eq!(step.id, id);
            assert_eq!(step.instruction, "Check label contrast");
            assert_eq!(step.created, stamp.to_string());
        }
        for (path, text) in historical {
            assert_eq!(fs::read_to_string(path).unwrap(), text);
        }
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
    fn read_only_migration_retains_valid_condition_and_date_waits() {
        let dir = fixture();
        let holds = dir.path().join(".git/docket/hold");
        fs::create_dir_all(&holds).unwrap();
        let at = "2026-12-18T01:00:00Z";
        let records = [
            ("test-1", "condition:harness", "2099-01-01T00:00:00Z", true),
            (
                "test-2",
                "until:2099-01-01T00:00:00Z",
                "2099-01-01T00:00:00Z",
                true,
            ),
            (
                "test-3",
                "until:2099-01-01T00:00:00Z",
                "2000-01-01T00:00:00Z",
                false,
            ),
            ("test-4", "condition:harness", "2099-01-01T00:00:00Z", false),
        ];
        let stored: Vec<_> = records.into_iter().map(|(id, target, reset_at, valid)| {
            write(&dir.path().join(format!("tickets/{id}.md")), &BASE.replace("id: test-1", &format!("id: {id}")));
            let extra = if id == "test-4" { r#", "clearable": true"# } else { "" };
            let text = format!(r#"{{"at":"{at}","approved_at":"{at}","reason":"Wait","waits_on":"{target}","by":"t1","recheck":{{"reset_at":"{reset_at}"}}{extra}}}"#);
            write(&holds.join(id), &text);
            (id, target, valid, text)
        }).collect();
        let repo = Repository::load(dir.path()).unwrap();
        for (id, target, valid, text) in stored {
            let ticket = repo.get(id).unwrap();
            assert_eq!(ticket.column(), Column::Backlog);
            let saved = ticket
                .previous_wait()
                .map(|w| (w.reason.as_str(), w.waits_on.as_str()));
            assert_eq!(saved, valid.then_some(("Wait", target)), "{id}");
            assert_eq!(fs::read_to_string(holds.join(id)).unwrap(), text);
        }
    }
}
