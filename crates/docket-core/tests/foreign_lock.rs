#![cfg(unix)]
#[cfg(test)]
mod tests {
    use docket_core::Repository;
    use std::{fs, io::Write as _, path::Path, process::Command};

    fn git(root: &Path, args: &[&str]) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }

    fn foreign_checkout(root: &Path) {
        git(root, &["init", "-q"]);
        fs::create_dir(root.join("tickets")).unwrap();
        fs::File::create_new(root.join("docket.toml"))
            .unwrap()
            .write_all(b"prefix = 'other'\n")
            .unwrap();
        let ticket = include_str!("fixtures/canonical.ticket").replace("test-1", "other-1");
        fs::File::create_new(root.join("tickets/other-1.md"))
            .unwrap()
            .write_all(ticket.as_bytes())
            .unwrap();
        git(root, &["add", "docket.toml", "tickets/other-1.md"]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "seed",
            ],
        );
    }

    fn local_blocked_by_foreign(root: &Path) {
        fs::create_dir(root.join("tickets")).unwrap();
        fs::File::create_new(root.join("tickets/test-1.md"))
            .unwrap()
            .write_all(
                include_str!("fixtures/canonical.ticket")
                    .replace("blocked_by: []", "blocked_by: [\"other-1\"]")
                    .as_bytes(),
            )
            .unwrap();
    }

    #[test]
    fn foreign_read_refuses_a_writer_holding_the_common_dir() {
        let tmp = tempfile::tempdir().expect("tmp");
        let local = tmp.path().join("local");
        let foreign = tmp.path().join("foreign");
        fs::create_dir_all(&local).unwrap();
        fs::create_dir_all(&foreign).unwrap();
        foreign_checkout(&foreign);
        local_blocked_by_foreign(&local);
        let writer = fs::File::open(foreign.join(".git")).unwrap();
        writer.lock().unwrap();

        let repo = Repository::load_with(&local, Some(std::slice::from_ref(&foreign)))
            .expect("local repo loads");
        let edge = &repo.get("test-1").expect("local ticket").foreign_blockers["other-1"];
        let error = edge.error.as_deref().expect("a held writer is refused");
        assert!(error.contains("unreadable repo"), "{error}");
        assert_eq!(edge.status, None);
    }

    #[test]
    fn foreign_read_takes_a_common_dir_released_before_the_read() {
        let tmp = tempfile::tempdir().expect("tmp");
        let local = tmp.path().join("local");
        let foreign = tmp.path().join("foreign");
        fs::create_dir_all(&local).unwrap();
        fs::create_dir_all(&foreign).unwrap();
        foreign_checkout(&foreign);
        local_blocked_by_foreign(&local);
        fs::File::open(foreign.join(".git"))
            .unwrap()
            .lock()
            .unwrap();

        let repo = Repository::load_with(&local, Some(std::slice::from_ref(&foreign)))
            .expect("local repo loads");
        let edge = &repo.get("test-1").expect("local ticket").foreign_blockers["other-1"];
        assert_eq!(edge.error, None);
        assert!(edge.status.is_some());
    }
}
