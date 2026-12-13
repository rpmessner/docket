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
        assert_eq!(print(&parse(&text).expect("mark")).expect("print"), text);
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
