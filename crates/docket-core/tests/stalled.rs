#[cfg(test)]
mod tests {
    use docket_core::{
        Repository,
        stalled::{Accounted, Evidence, account},
    };
    use std::{fs, io::Write};

    #[test]
    fn only_untargeted_holds_older_than_an_hour_stall() {
        use docket_core::pickup::Hold;
        use std::collections::BTreeMap;
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("tickets")).unwrap();
        let text = include_str!("fixtures/canonical.ticket").replace(
            "close_reason: null",
            "close_reason: null\ngo: {by: owner, at: '2026-12-13T01:02:03Z'}",
        );
        fs::File::create_new(dir.path().join("tickets/test-1.md"))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        let repo = Repository::load_with(dir.path(), Some(&[])).unwrap();
        let read = |target: &str, now: &str| {
            let holds = BTreeMap::from([(
                "test-1".into(),
                Hold {
                    reason: "Check layout".into(),
                    ask_text: None,
                    waits_on: target.into(),
                    by: "t1".into(),
                    at: "2026-12-13T02:00:00Z".into(),
                    approved_at: "2026-12-13T01:02:03Z".into(),
                },
            )]);
            let evidence = Evidence {
                holds: Some(&holds),
                ..Evidence::default()
            };
            docket_core::stalled::account_at(&repo, &evidence, now.parse().unwrap())
                .remove("test-1")
                .unwrap()
        };
        let later = "2026-12-13T03:00:01Z";
        assert!(matches!(
            read("rescope", "2026-12-13T03:00:00Z"),
            Accounted::Held { .. }
        ));
        for target in ["owner", "test-2"] {
            assert!(matches!(read(target, later), Accounted::Held { .. }));
        }
        assert!(
            matches!(read("rescope", later), Accounted::Stalled { root, why }
            if root == "test-1" && why.contains("Check layout"))
        );
    }

    #[test]
    fn foreign_backlog_counts_but_a_missing_checkout_does_not() {
        let local = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let base = include_str!("fixtures/canonical.ticket");
        for (dir, id, text) in [
            (
                local.path(),
                "test-1",
                base.replace("blocked_by: []", "blocked_by: [other-1]")
                    .replace(
                        "close_reason: null",
                        "close_reason: null\ngo: {by: owner, at: '2026-12-13T01:02:03Z'}",
                    ),
            ),
            (
                other.path(),
                "other-1",
                base.replace("test-1", "other-1")
                    .replace("status: open", "status: deferred"),
            ),
        ] {
            fs::create_dir(dir.join("tickets")).unwrap();
            fs::File::create_new(dir.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        let read = |roots: &[_]| {
            let repo = Repository::load_with(local.path(), Some(roots)).unwrap();
            account(&repo, &Evidence::default())
        };
        assert!(matches!(read(&[])["test-1"], Accounted::Stalled { .. }));
        assert!(matches!(
            read(&[other.path().to_owned()])["test-1"],
            Accounted::BlockedBy { .. }
        ));
    }

    #[test]
    fn inherited_go_waits_only_for_accounted_blockers() {
        let dir = tempfile::tempdir().unwrap();
        let tickets = dir.path().join("tickets");
        fs::create_dir(&tickets).unwrap();
        for (id, parent, blockers) in [
            (1, "null", ""),
            (2, "test-1", ""),
            (3, "test-1", "test-2"),
            (4, "null", ""),
            (5, "test-1", "test-2, test-4"),
            (6, "test-1", "test-7"),
            (7, "test-1", ""),
            (8, "test-1", "test-9"),
            (9, "test-1", ""),
        ] {
            let mut text = include_str!("fixtures/canonical.ticket")
                .replace("id: test-1", &format!("id: test-{id}"))
                .replace("parent: null", &format!("parent: {parent}"))
                .replace("blocked_by: []", &format!("blocked_by: [{blockers}]"));
            if id == 7 {
                text = text.replace("status: open", "status: deferred");
            }
            if id == 9 {
                text = text
                    .replace("status: open", "status: closed")
                    .replace("closed: null", "closed: 2026-12-13")
                    .replace("close_reason: null", "close_reason: done");
            }
            if id == 1 {
                text = text.replace("type: task", "type: epic").replace(
                    "close_reason: null",
                    "close_reason: null\ngo: {by: owner, at: '2026-12-13T01:02:03Z'}",
                );
            }
            fs::File::create_new(tickets.join(format!("test-{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        let repo = Repository::load(dir.path()).unwrap();
        let mut evidence = Evidence::default();
        let rows = account(&repo, &evidence);
        assert_eq!(rows.len(), 5);
        assert!(
            matches!(&rows["test-6"], Accounted::BlockedBy { ticket, reason } if ticket == "test-7" && reason == "in Backlog")
        );
        assert!(matches!(&rows["test-8"], Accounted::Stalled { root, .. } if root == "test-8"));
        assert!(matches!(&rows["test-3"], Accounted::Stalled { root, .. } if root == "test-2"));
        evidence.pulls.insert("test-2".into(), 8);
        let rows = account(&repo, &evidence);
        assert!(matches!(rows["test-3"], Accounted::BlockedBy { .. }));
        assert!(
            matches!(&rows["test-5"], Accounted::Stalled { why, .. } if why == "blocked by test-4, which has no Go")
        );
    }
}
