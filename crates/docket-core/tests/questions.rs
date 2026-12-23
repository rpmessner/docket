#[cfg(test)]
mod tests {
    use docket_core::{
        Repository, RepositoryError,
        question::{Action, Draft, Kind, Questions},
    };
    use std::{fs, io::Write, path::Path, process::Command};
    use tempfile::TempDir;

    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    fn put(path: &Path, text: &str) {
        fs::File::create(path)
            .expect("file")
            .write_all(text.as_bytes())
            .expect("write");
    }

    fn fixture() -> (TempDir, Questions) {
        let dir = tempfile::tempdir().expect("checkout");
        let store = init_checkout(dir.path());
        (dir, store)
    }

    fn init_checkout(root: &Path) -> Questions {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .expect("git")
                .success()
        );
        Repository::init(root, "test").expect("init");
        put(
            &root.join("tickets/test-1.md"),
            include_str!("fixtures/canonical.ticket"),
        );
        Questions::open(root).expect("questions")
    }

    fn draft() -> Draft {
        Draft {
            ticket: Some("test-1".into()),
            pull: None,
            title: "Release".into(),
            kind: Kind::Confirm,
            options: vec![],
            recommendation: None,
            asked_by: None,
            ask: "Ship today?".into(),
            evidence: vec!["test-1".into(), "https://example.org/pr/1".into()],
        }
    }

    #[test]
    fn question_list_uses_the_validated_ticket_snapshot() {
        let (dir, store) = fixture();
        let repo = Repository::load(dir.path()).unwrap();
        let question = store.create(draft()).unwrap();
        put(&dir.path().join("tickets/test-1.md"), "partial edit");
        assert!(Questions::open(dir.path()).is_err());
        assert_eq!(Questions::list_for(&repo).unwrap(), [question]);
    }

    #[cfg(unix)]
    #[test]
    fn question_list_uses_the_validated_ticket_snapshot_under_a_symlinked_parent() {
        let dir = tempfile::tempdir().unwrap();
        let real_parent = dir.path().join("real");
        let alias = dir.path().join("alias");
        fs::create_dir(&real_parent).unwrap();
        std::os::unix::fs::symlink(&real_parent, &alias).unwrap();
        let real_root = real_parent.join("checkout");
        fs::create_dir(&real_root).unwrap();
        let store = init_checkout(&real_root);
        let question = store.create(draft()).unwrap();
        let alias_root = alias.join("checkout");
        let repo = Repository::load(&alias_root).unwrap();

        put(&real_root.join("tickets/test-1.md"), "partial edit");
        assert!(matches!(
            Questions::open(&alias_root),
            Err(RepositoryError::Parse { .. })
        ));
        assert_eq!(Questions::list_for(&repo).unwrap(), [question]);
    }

    #[test]
    fn partial_question_display_does_not_authorize_or_replace_a_pull_approval() {
        let (dir, store) = fixture();
        let url = "https://github.com/demo/alpha/pull/7";
        let old_approval = store.approve_pull(url.into(), HEAD).unwrap();
        let visible = store.create(draft()).unwrap();
        let hidden = store.create(draft()).unwrap();
        let path = dir
            .path()
            .join(format!(".git/docket/questions/{}.md", hidden.header.id));
        let original = fs::read_to_string(&path).unwrap();
        let newer = original.replacen("\"id\":", "\"future_field\": true,\n  \"id\":", 1);
        put(&path, &newer);

        let display = store.read_for_display().unwrap();
        assert_eq!(display.questions, std::slice::from_ref(&visible));
        assert_eq!(display.unreadable.len(), 1);
        assert_eq!(display.unreadable[0].id, hidden.header.id);
        assert_eq!(display.unreadable[0].ticket.as_deref(), Some("test-1"));
        assert!(store.list().is_err());
        assert!(store.approve_pull(url.into(), HEAD).is_err());
        assert!(store.respond(&hidden, Action::Accept).is_err());
        store.respond(&visible, Action::Accept).unwrap();
        assert_eq!(store.show(&old_approval.header.id).unwrap(), old_approval);
        assert_eq!(fs::read_to_string(path).unwrap(), newer);
    }

    #[test]
    fn pull_approval_is_published_once_and_reopening_revokes_it() {
        let (_dir, store) = fixture();
        let url = "https://github.com/demo/alpha/pull/7";
        let approve = || store.approve_pull(url.into(), HEAD);
        let q = approve().expect("publish");
        assert!(
            store
                .show(&q.header.id)
                .expect("read")
                .approves(url, HEAD, false)
        );
        assert!(approve().is_err());
        store.respond(&q, Action::Reopen).expect("reopen");
        assert!(approve().is_err());
        let cards = store.list().expect("cards");
        assert_eq!(cards.len(), 1);
        assert!(cards.first().expect("existing").open_confirmation(url));
    }

    #[test]
    fn headless_acceptance_does_not_shadow_a_later_head_approval() {
        let (_dir, store) = fixture();
        let url = "https://github.com/demo/alpha/pull/7";
        let old = store
            .create(Draft {
                ticket: None,
                pull: Some(url.into()),
                evidence: vec![],
                ..draft()
            })
            .expect("legacy confirmation");
        store
            .respond(&old, Action::Accept)
            .expect("headless accept");
        let new = store.approve_pull(url.into(), HEAD).expect("approve head");
        let cards = store.list().expect("replay both approvals");
        let matching = |merged| {
            cards
                .iter()
                .filter(|q| q.approves(url, HEAD, merged))
                .map(|q| &q.header.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(matching(false), [&new.header.id]);
        let history = matching(true);
        assert_eq!(history.len(), 2);
        assert!(history.contains(&&old.header.id));
        assert!(history.contains(&&new.header.id));
        assert!(cards.iter().all(|q| q.accepted_pull(url)));
    }

    #[test]
    fn closing_a_ticket_does_not_block_its_legacy_confirmation() {
        let (dir, store) = fixture();
        let other = "https://github.com/demo/alpha/pull/8";
        let card = store
            .create(Draft {
                evidence: vec![other.into()],
                ..draft()
            })
            .expect("confirm");
        Repository::write(dir.path(), |repo| {
            let mut ticket = repo.get("test-1").expect("ticket").clone();
            ticket.transition(docket_core::status::Event::Close, "2026-12-13");
            Ok(ticket)
        })
        .expect("close");
        assert!(store.approve_pull(other.into(), HEAD).is_err());
        let accepted = store.accept_pull(&card, other, HEAD).expect("reuse");
        assert_eq!(accepted.header.id, card.header.id);
        assert!(accepted.approves(other, HEAD, false));
        assert_eq!(store.list().expect("questions"), [accepted]);
    }

    #[test]
    fn a_repo_named_pull_is_valid_but_one_confirmation_cannot_approve_two_urls() {
        let (_dir, store) = fixture();
        let url = "https://github.com/demo/pull/pull/7";
        let ask = |other: &str| {
            store.create(Draft {
                ticket: None,
                pull: Some(url.into()),
                evidence: vec![other.into()],
                ..draft()
            })
        };
        assert!(ask("https://github.com/demo/pull/pull/8").is_err());
        let q = ask(url).expect("valid pull");
        assert_eq!(q.evidence, [url]);
    }

    #[test]
    fn invalid_drafts_leave_no_question() {
        let (_dir, store) = fixture();
        for bad in [
            Draft {
                ticket: Some("test-404".into()),
                ..draft()
            },
            Draft {
                title: " ".into(),
                ..draft()
            },
            Draft {
                ask: "\t".into(),
                ..draft()
            },
            Draft {
                kind: Kind::Choice,
                options: vec!["a".into(), " ".into()],
                ..draft()
            },
            Draft {
                kind: Kind::Choice,
                options: vec!["a".into(), "a".into()],
                ..draft()
            },
        ] {
            assert!(store.create(bad).is_err());
        }
        for item in [
            " ",
            "a\nb",
            "https://",
            "http:///path",
            "https://a b",
            "ftp://host",
            "../secret",
            "/absolute",
        ] {
            assert!(
                store
                    .create(Draft {
                        evidence: vec![item.into()],
                        ..draft()
                    })
                    .is_err(),
                "{item:?}"
            );
        }
        assert_eq!(store.list().expect("list"), Vec::new());
    }

    #[test]
    fn evidence_request_stays_pending_until_valid_evidence_arrives() {
        let (_dir, store) = fixture();
        let id = store.create(draft()).expect("ask").header.id;
        let request = store
            .change(&id, Action::RequestEvidence, Some(docket_core::Role::Owner))
            .expect("request");
        assert_eq!(
            request.notification,
            Some(format!("[docket question {id}] needs evidence"))
        );
        for items in [vec![], vec!["docs/ok.md".into(), "../bad".into()]] {
            assert!(store.change(&id, Action::AddEvidence(items), None).is_err());
            assert_eq!(store.show(&id).expect("read"), request.question);
        }
        let path = "builds/test-1/report.md";
        store
            .change(&id, Action::AddEvidence(vec![path.into()]), None)
            .expect("supply");
        assert_eq!(
            store
                .show(&id)
                .expect("read")
                .evidence
                .last()
                .map(String::as_str),
            Some(path)
        );
    }

    #[test]
    fn active_questions_precede_answers_and_duplicate_picks_are_refused() {
        let (_dir, store) = fixture();
        let first = store.create(draft()).expect("ask").header.id;
        store
            .change(&first, Action::Accept, Some(docket_core::Role::Owner))
            .expect("answer");
        let second = store
            .create(Draft {
                kind: Kind::Multi,
                options: vec!["a".into(), "b".into()],
                ..draft()
            })
            .expect("ask")
            .header
            .id;
        assert!(
            store
                .change(
                    &second,
                    Action::Pick(vec!["a".into(), "a".into()]),
                    Some(docket_core::Role::Owner)
                )
                .is_err()
        );
        store
            .change(&second, Action::SetAside, Some(docket_core::Role::Owner))
            .expect("set aside");
        let ids: Vec<_> = store
            .list()
            .expect("list")
            .into_iter()
            .map(|q| q.header.id)
            .collect();
        assert_eq!(ids, [second, first]);
    }

    #[test]
    fn reads_require_valid_ids_and_consistent_record_fields() {
        let (dir, store) = fixture();
        for id in ["test-q-abc", "test-q-zzzzzzzzzzzzzzzz"] {
            assert!(matches!(
                store.show(id),
                Err(RepositoryError::Invalid { .. })
            ));
        }
        let id = store.create(draft()).expect("ask").header.id;
        store
            .change(&id, Action::RequestEvidence, Some(docket_core::Role::Owner))
            .expect("request");
        store
            .change(&id, Action::AddEvidence(vec!["proof.md".into()]), None)
            .expect("supply");
        let q = store
            .change(&id, Action::Accept, Some(docket_core::Role::Owner))
            .expect("accept")
            .question;
        let file = dir.path().join(format!(".git/docket/questions/{id}.md"));
        let text = fs::read_to_string(&file).expect("record");
        for (from, to) in [
            (id.as_str(), "test-q-1234567890abcdef"),
            ("test-1", "other-1"),
            ("test-1", "test-!"),
            (&q.header.created, "yesterday"),
            ("\"status\": \"answered\"", "\"status\": \"open\""),
            ("\"accept\"", "null"),
            (
                q.header.answered.as_deref().expect("timestamp"),
                "2001-01-01T00:00:00Z",
            ),
            ("proof.md", "other.md"),
        ] {
            let edited = text.replacen(from, to, 1);
            assert_ne!(edited, text, "{from}");
            put(&file, &edited);
            assert!(store.show(&id).is_err(), "{from} -> {to}");
        }
    }
}
