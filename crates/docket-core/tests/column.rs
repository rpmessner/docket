#[cfg(test)]
mod tests {
    use docket_core::{Repository, Status, column::Column};
    use std::{fs, io::Write, path::Path};

    fn write(path: &Path, contents: &str) {
        fs::File::create(path)
            .expect("file")
            .write_all(contents.as_bytes())
            .expect("write");
    }

    #[test]
    fn saved_column_is_independent_of_legacy_status() {
        let repo = tempfile::tempdir().expect("temp repo");
        let tickets = repo.path().join("tickets");
        fs::create_dir(&tickets).expect("tickets dir");
        write(
            &tickets.join("test-1.md"),
            include_str!("fixtures/canonical.ticket"),
        );
        let read = || {
            let repo = Repository::load(repo.path()).expect("load tickets");
            let ticket = repo.get("test-1").expect("one ticket");
            (ticket.column(), ticket.status())
        };
        assert_eq!(read(), (Column::Backlog, Status::Open));
        let record = tickets.join("test-1.column.json");
        let moved = r#"{"from":"backlog","column":"ready","cause":"schedule","actor":"coordinator","at":"2026-12-29T00:00:00Z"}"#;
        write(&record, moved);
        assert_eq!(read(), (Column::Ready, Status::Open));
        write(&record, &moved.replace("ready", "done"));
        assert!(
            Repository::load(repo.path())
                .expect_err("impossible receipt")
                .to_string()
                .contains("saved column does not match the move")
        );
    }
}
