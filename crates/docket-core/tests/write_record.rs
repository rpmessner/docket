#[cfg(test)]
mod tests {
    use docket_core::Repository;
    use std::{fs, io::Write as _, process::Command};

    #[test]
    fn no_op_update_preserves_the_hand_written_header() {
        docket_core::herdr::isolate_client(None).unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        Repository::init(root, "test").unwrap();
        let path = root.join("tickets/test-1.md");
        let original =
            include_str!("fixtures/complete.ticket").replace("priority: 2", "priority: 2 # keep");
        assert!(original.contains("# keep"));
        fs::File::create_new(&path)
            .unwrap()
            .write_all(original.as_bytes())
            .unwrap();
        Repository::write(root, |repo| {
            let mut ticket = repo.get("test-1").unwrap().clone();
            ticket.priority = 2;
            Ok(ticket)
        })
        .unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), original);

        Repository::write(root, |repo| {
            let mut ticket = repo.get("test-1").unwrap().clone();
            ticket.priority = 1;
            Ok(ticket)
        })
        .unwrap();
        assert_eq!(
            Repository::load(root)
                .unwrap()
                .get("test-1")
                .unwrap()
                .priority,
            1
        );
    }
}
