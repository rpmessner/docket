//! Slot waits come from slot history, not from a manually Blocked card.
#[cfg(test)]
mod tests {
    use docket_core::{
        Repository,
        column::{Actor, Change, Column, Event, Run},
    };
    use std::{fs, io::Write, path::Path, process::Command};

    fn put(path: &Path, text: &str) {
        fs::File::create(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }

    fn repo() -> tempfile::TempDir {
        docket_core::herdr::isolate_client(None).expect("no live Herdr");
        let dir = tempfile::tempdir().expect("temp");
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(dir.path())
                .status()
                .unwrap()
                .success()
        );
        let tickets = dir.path().join("tickets");
        fs::create_dir(&tickets).unwrap();
        let base = include_str!("fixtures/complete.ticket");
        put(&tickets.join("test-1.md"), base);
        put(
            &tickets.join("test-2.md"),
            &base.replace("id: test-1", "id: test-2"),
        );
        dir
    }

    fn change(actor: Actor, cause: Event, reason: Option<&str>) -> Change<'_> {
        Change {
            actor,
            cause,
            run: Run::Idle,
            public_reason: reason,
            at: jiff::Timestamp::now(),
        }
    }

    #[test]
    fn a_slot_wait_reason_does_not_replace_a_ready_card() {
        let dir = repo();
        let root = dir.path();
        Repository::load(root).unwrap();
        let ready = Repository::move_column(
            root,
            "test-1",
            None,
            change(Actor::Owner, Event::Schedule, None),
        )
        .unwrap();
        for reason in [
            "waiting for a build slot (8 of 8 in use)",
            "build limit reached",
            "at capacity",
        ] {
            let err = Repository::move_column(
                root,
                "test-1",
                Some(&ready),
                change(Actor::Coordinator, Event::Wait, Some(reason)),
            )
            .unwrap_err();
            assert!(err.to_string().contains("slot wait"), "{reason}: {err}");
            let err = Repository::move_wait_column(
                root,
                "test-1",
                &ready,
                change(Actor::Coordinator, Event::Wait, Some(reason)),
                "test-2",
            )
            .unwrap_err();
            assert!(err.to_string().contains("slot wait"), "{reason}: {err}");
            assert_eq!(
                Repository::load(root)
                    .unwrap()
                    .get("test-1")
                    .unwrap()
                    .column_move(),
                Some(&ready)
            );
        }
        let real = Repository::move_wait_column(
            root,
            "test-1",
            &ready,
            change(
                Actor::Coordinator,
                Event::Wait,
                Some("Await another ticket"),
            ),
            "test-2",
        )
        .unwrap();
        assert_eq!(real.column(), Column::Blocked);
        assert_eq!(real.wait_target(), Some("test-2"));
    }

    #[test]
    fn existing_slot_wait_and_unknown_legacy_codec_remain_untouched() {
        let dir = repo();
        let holds = dir.path().join(".git/docket/hold");
        fs::create_dir_all(&holds).unwrap();
        let before = r#"{"reason":"waiting for a build slot (8 of 8 in use)","waits_on":"test-2","by":"t1","at":"2026-12-13T02:00:00Z","approved_at":"2026-12-13T01:02:03Z"}"#;
        put(&holds.join("test-1"), before);
        let unknown = format!(
            r#"{},"future_field":true}}"#,
            before.strip_suffix('}').unwrap()
        );
        put(&holds.join("test-2"), &unknown.replace("test-2", "test-1"));
        let repo = Repository::load(dir.path()).unwrap();
        let card = repo.get("test-1").unwrap();
        assert_eq!(card.column(), Column::Backlog);
        assert_eq!(
            card.previous_wait().unwrap().reason,
            "waiting for a build slot (8 of 8 in use)"
        );
        let other = repo.get("test-2").unwrap();
        assert_eq!(other.column(), Column::Backlog);
        assert!(other.previous_wait().is_none());
        assert_eq!(fs::read_to_string(holds.join("test-1")).unwrap(), before);
        assert_eq!(
            fs::read_to_string(holds.join("test-2")).unwrap(),
            unknown.replace("test-2", "test-1")
        );
    }
}
