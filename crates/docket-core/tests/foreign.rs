#[cfg(test)]
mod tests {
    use docket_core::Repository;
    use std::{fs, io::Write as _};
    #[test]
    fn unresolved_foreign_edge_is_not_a_parse_failure_or_ready() {
        let tmp = tempfile::tempdir().expect("tmp");
        let dir = tmp.path().join("tickets");
        fs::create_dir(&dir).expect("tickets");
        fs::File::create(dir.join("test-1.md"))
            .expect("seed")
            .write_all(
                include_str!("fixtures/canonical.ticket")
                    .replace("blocked_by: []", "blocked_by: [\"other-1\"]")
                    .as_bytes(),
            )
            .expect("write");
        let repo = Repository::load_with(tmp.path(), Some(&[])).expect("readable");
        assert_eq!(repo.ready(None, None).len(), 0);
    }
}
