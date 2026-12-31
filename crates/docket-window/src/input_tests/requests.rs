use super::{Model, Session, saved_board};
use docket_core::column::Column;
use std::{fs, io::Write, path::Path};

fn put(path: &Path, text: &str) {
    fs::File::create_new(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

#[test]
fn migrated_owner_request_stays_in_backlog_with_a_free_slot() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    let id = "test-1.1";
    // Start from a pre-migration checkout that recorded a request as a Go mark.
    let cutover = root.join("tickets/.board-cutover.json");
    if cutover.exists() {
        fs::remove_file(cutover).unwrap();
    }
    let go = root.join(".git/docket/go");
    fs::create_dir_all(go.join("history")).unwrap();
    let at = jiff::Timestamp::now().to_string();
    let request = docket_core::owner_request::Request {
        id: id.into(),
        terminal: "t72".into(),
        quote: "Restore search".into(),
        at: at.clone(),
    };
    put(
        &go.join("history").join(id),
        &serde_json::to_string(&request).unwrap(),
    );
    let mark = format!(r#"{{"by":"owner_request","at":"{at}"}}"#);
    put(&go.join(id), &mark);
    let mut model = Model::default();
    model.limits.global = Some(1);
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    shell.model = Some(model);
    shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
    let mut s = Session::with_shell(shell, dir, 658., 960.);
    s.bounds("Column Ready (0)");
    s.bounds("Column Backlog (1)");
    assert!(s.state().stalled[&root].is_empty());
    assert_eq!(saved_board::saved(&root, id), Column::Backlog);
    assert_eq!(fs::read_to_string(go.join(id)).unwrap(), mark);
}
