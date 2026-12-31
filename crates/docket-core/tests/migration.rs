//! Retired steering is never imported again; saved board records still work.
use docket_core::{Repository, column::Column, parse, print};
use std::{fs, io::Write as _, path::Path};

const BASE: &str = include_str!("fixtures/complete.ticket");
const MARK: &str = r#"{"by":"owner","at":"2026-12-13T01:02:03Z"}"#;
const HOLD: &str = r#"{"at":"2026-12-14T00:00:00Z","approved_at":"2026-12-13T01:02:03Z","by":"t7","reason":"Check label contrast","waits_on":"owner"}"#;

#[test]
fn first_load_does_not_import_retired_steering() {
    docket_core::herdr::isolate_client(None).expect("no live Herdr");
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut git = std::process::Command::new("git");
    for (key, _) in std::env::vars_os() {
        if key.as_encoded_bytes().starts_with(b"GIT_") {
            git.env_remove(key);
        }
    }
    assert!(
        git.current_dir(root)
            .args(["init", "-q"])
            .status()
            .unwrap()
            .success()
    );
    fs::create_dir(root.join("tickets")).unwrap();
    fs::File::create_new(root.join("tickets/test-1.md"))
        .unwrap()
        .write_all(BASE.as_bytes())
        .unwrap();
    let store = root.join(".git/docket");
    let records = [
        ("go", MARK),
        ("hold", HOLD),
        ("migrated", "not a timestamp"),
    ];
    for (kind, text) in records {
        fs::create_dir_all(store.join(kind)).unwrap();
        fs::File::create_new(store.join(kind).join("test-1"))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }

    let repo = Repository::load(root).unwrap();
    let ticket = repo.get("test-1").unwrap();
    assert_eq!(ticket.column(), Column::Backlog);
    assert_eq!(ticket.previous_wait(), None);
    assert!(
        docket_core::steps::Steps::open(root)
            .unwrap()
            .list()
            .unwrap()
            .is_empty()
    );
    for (kind, text) in records {
        assert_eq!(
            fs::read_to_string(store.join(kind).join("test-1")).unwrap(),
            text
        );
    }
}

#[test]
fn retired_go_frontmatter_is_not_a_ticket_field() {
    let text = BASE.replace(
        "close_reason: null",
        &format!("close_reason: null\ngo: {MARK}"),
    );
    let error = parse(&text).unwrap_err();
    assert_eq!(error.field, "go");
    assert_eq!(error.reason, "unknown field");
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
