//! Holds whose reason is a slot wait are refused at creation (build-slots spec, decision 26).
#[cfg(test)]
mod tests {
    use docket_core::{Repository, Role, legacy_hold::Recheck};
    use std::{fs, io::Write, path::Path};

    const BASE: &str = include_str!("fixtures/complete.ticket");
    const REFUSAL: &str = "This hold is a slot wait. Docket shows slot waits itself: leave the ticket as waiting for a slot.";
    const MARK: &str = "{by: owner, at: 2026-12-13T01:02:03Z}";

    fn ticket(id: &str, title: &str) -> String {
        BASE.replace("id: test-1", &format!("id: {id}"))
            .replace("title: \"Read me\"", &format!("title: \"{title}\""))
            .replace(
                "close_reason: null",
                &format!("close_reason: null\ngo: {MARK}"),
            )
    }

    fn repo() -> tempfile::TempDir {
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
        let folder = dir.path().join("tickets");
        fs::create_dir(&folder).expect("mkdir");
        for (id, title) in [
            ("test-1", "Read me"),
            ("test-2", "Capacity planning"),
            ("test-3", "Other work"),
        ] {
            fs::File::create(folder.join(format!("{id}.md")))
                .expect("ticket")
                .write_all(ticket(id, title).as_bytes())
                .expect("write");
        }
        dir
    }

    fn approved(root: &Path) -> Repository {
        let mut repo = Repository::load(root).expect("load");
        repo.edit_go("test-1", true, Some(Role::Owner))
            .expect("approve");
        repo
    }

    fn hold_file(root: &Path, id: &str) -> std::path::PathBuf {
        root.join(".git/docket/hold").join(id)
    }

    #[test]
    fn newer_hold_does_not_prevent_loading_the_project() {
        let dir = repo();
        let root = dir.path();
        approved(root)
            .hold("test-1", "Await the next check", "rescope", "t1", &[])
            .expect("hold");
        let path = hold_file(root, "test-1");
        let record = fs::read_to_string(&path).expect("hold file");
        let text = format!(
            "{},\"future_field\":true}}",
            record.strip_suffix('}').expect("record")
        );
        fs::File::create(&path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();

        let project = Repository::load(root).expect("project stays readable");
        assert!(project.get("test-1").is_some());
        assert!(project.get("test-2").is_some());
        assert!(project.release("test-1").is_err());
        assert!(
            project
                .hold("test-1", "Replacement", "rescope", "t1", &[])
                .is_err()
        );
        assert!(project.active_holds(&[]).expect("read holds").is_empty());
        assert_eq!(fs::read_to_string(path).expect("preserved hold"), text);
    }

    #[test]
    fn slot_wait_reasons_are_refused_for_every_wait_kind_and_leave_no_hold() {
        let dir = repo();
        let root = dir.path();
        let repo = approved(root);
        let reasons = [
            "waiting for a build slot (8 of 8 in use)",
            "build limit reached",
            "at capacity",
        ];
        let targets = [
            ("test-2", "ticket"),
            ("rescope", "rescope"),
            ("instruction:f960114c3a07", "instruction"),
            ("condition:harness", "condition"),
            ("owner", "owner"),
            ("https://github.com/o/r/pull/1", "pull"),
        ];
        for reason in reasons {
            for (waits_on, kind) in targets {
                let recheck = (kind == "condition").then(|| Recheck {
                    command: Some("which agy".into()),
                    reset_at: None,
                });
                let error = repo
                    .hold_with_recheck("test-1", reason, waits_on, "t1", recheck, &[])
                    .expect_err(&format!("{reason} on {kind}"));
                assert!(
                    error.to_string().ends_with(REFUSAL),
                    "{reason} on {kind}: {error}"
                );
            }
        }
        assert!(!hold_file(root, "test-1").exists());
    }

    #[test]
    fn slot_wait_reasons_are_refused_for_an_ask_target_and_leave_no_hold() {
        let dir = repo();
        let root = dir.path();
        let repo = approved(root);
        let step = docket_core::steps::Steps::open(root)
            .expect("steps")
            .create(None, "Check the page", "Publish it", None, "t1")
            .expect("step");
        let error = repo
            .hold(
                "test-1",
                "waiting for a build slot (8 of 8 in use)",
                &step.id,
                "t1",
                &[],
            )
            .expect_err("slot wait on an ask");
        assert!(error.to_string().ends_with(REFUSAL), "{error}");
        assert!(!hold_file(root, "test-1").exists());
        // The same step is a valid target for an unrelated reason, so the refusal is the reason's.
        repo.hold(
            "test-1",
            "Await the page check",
            &step.id,
            "t1",
            &[root.to_path_buf()],
        )
        .expect("unrelated reason on the same step");
        assert!(hold_file(root, "test-1").exists());
    }

    #[test]
    fn real_dependencies_with_unrelated_reasons_still_hold() {
        let dir = repo();
        let root = dir.path();
        let repo = approved(root);
        let held = repo
            .hold("test-1", "Await merge of docket-abc", "test-2", "t1", &[])
            .expect("dependency hold");
        assert_eq!(held.waits_on, "test-2");
        // A ticket whose title has "capacity" in it is not a slot wait, and neither is a
        // reason that only names the `docket capacity` command.
        repo.hold(
            "test-3",
            "Waiting on the slot allocation decision; see docket capacity",
            "test-2",
            "t1",
            &[],
        )
        .expect("near miss hold");
        assert!(hold_file(root, "test-1").exists());
        assert!(hold_file(root, "test-3").exists());
    }

    #[test]
    fn existing_slot_wait_holds_still_load() {
        let dir = repo();
        let root = dir.path();
        let repo = approved(root);
        repo.hold("test-1", "Await merge", "test-2", "t1", &[])
            .expect("hold");
        let path = hold_file(root, "test-1");
        let stored = fs::read_to_string(&path).expect("stored");
        assert!(stored.contains("Await merge"), "{stored}");
        // A hold written before this rule, with a slot-wait reason, must still load.
        fs::File::create(&path)
            .expect("open")
            .write_all(
                stored
                    .replace("Await merge", "waiting for a build slot (8 of 8 in use)")
                    .as_bytes(),
            )
            .expect("rewrite");
        let loaded = Repository::load(root)
            .expect("load")
            .active_holds(&[])
            .expect("holds");
        assert_eq!(
            loaded.get("test-1").map(|h| h.reason.as_str()),
            Some("waiting for a build slot (8 of 8 in use)")
        );
    }
}
