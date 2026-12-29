use docket_core::Repository;
use std::fs;

#[test]
fn saved_column_is_independent_of_legacy_status() {
    let repo = tempfile::tempdir().expect("temp repo");
    let tickets = repo.path().join("tickets");
    fs::create_dir(&tickets).expect("tickets dir");
    fs::write(
        tickets.join("test-1.md"),
        include_str!("fixtures/canonical.ticket"),
    )
    .expect("legacy ticket");
    let read = || {
        let repo = Repository::load(repo.path()).expect("load tickets");
        serde_json::to_value(repo.list(None, None).first().expect("one ticket"))
            .expect("ticket JSON")
    };
    assert_eq!(read()["column"], "backlog");
    fs::write(
        tickets.join("test-1.column.json"),
        r#"{"from":"backlog","column":"ready","cause":"schedule","actor":"coordinator","at":"2026-12-29T00:00:00Z"}"#,
    )
    .expect("column receipt");
    assert_eq!(read()["column"], "ready");
    assert_eq!(read()["status"], "open");
}
