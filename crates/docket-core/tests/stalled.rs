#[cfg(test)]
mod tests {
    use docket_core::{
        Repository,
        question::{Draft, Kind, Question, Questions},
        stalled::{Accounted, Evidence, ForeignAsk, account},
        steps::{OwnerStep, Steps},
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
                    recheck: None,
                    ask_text: None,
                    owner: None,
                    clearable: None,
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
    fn foreign_wait_distinguishes_failed_reads_from_backlog_and_cycles() {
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
        assert!(matches!(
            &read(&[])["test-1"],
            Accounted::BlockedBy { ticket, error: Some(error), .. }
            if ticket == "other-1" && error.contains("not configured")
        ));
        let roots = [other.path().to_owned()];
        assert!(
            matches!(&read(&roots)["test-1"], Accounted::Stalled { root, why }
            if root == "other-1" && why.contains("Backlog"))
        );
        let approved = base.replace("test-1", "other-1").replace(
            "close_reason: null",
            "close_reason: null\ngo: {by: owner, at: '2026-12-13T01:02:03Z'}",
        );
        fs::File::create(other.path().join("tickets/other-1.md"))
            .unwrap()
            .write_all(approved.as_bytes())
            .unwrap();
        assert!(
            matches!(&read(&roots)["test-1"], Accounted::BlockedBy { ticket, .. }
            if ticket == "other-1")
        );
        let cycle = approved.replace("blocked_by: []", "blocked_by: [test-1]");
        fs::File::create(other.path().join("tickets/other-1.md"))
            .unwrap()
            .write_all(cycle.as_bytes())
            .unwrap();
        assert!(
            matches!(&read(&roots)["test-1"], Accounted::Stalled { why, .. }
            if why.contains("cycle"))
        );
    }

    /// `test-1` has Go and waits on Backlog `other-1`, a child of epic `other-2`.
    fn backlog_root() -> (tempfile::TempDir, tempfile::TempDir, Repository) {
        let local = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let base = include_str!("fixtures/canonical.ticket");
        let child = base
            .replace("test-1", "other-1")
            .replace("parent: null", "parent: other-2")
            .replace("status: open", "status: deferred");
        let epic = base
            .replace("test-1", "other-2")
            .replace("type: task", "type: epic");
        let waiting = base
            .replace("blocked_by: []", "blocked_by: [other-1]")
            .replace(
                "close_reason: null",
                "close_reason: null\ngo: {by: owner, at: '2026-12-13T01:02:03Z'}",
            );
        for (dir, id, text) in [
            (local.path(), "test-1", waiting),
            (other.path(), "other-1", child),
            (other.path(), "other-2", epic),
        ] {
            fs::create_dir_all(dir.join("tickets")).unwrap();
            fs::File::create_new(dir.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        let roots = [other.path().to_owned()];
        let repo = Repository::load_with(local.path(), Some(&roots)).unwrap();
        (local, other, repo)
    }

    fn ask(repo: &Repository, id: &str, ticket: Option<&str>, evidence: &[&str]) -> ForeignAsk {
        ForeignAsk {
            repo: repo.get("test-1").unwrap().foreign_blockers["other-1"]
                .repo
                .clone()
                .unwrap(),
            id: id.into(),
            ticket: ticket.map(Into::into),
            evidence: evidence.iter().map(|&e| e.into()).collect(),
        }
    }

    fn accounted(repo: &Repository, asks: &[ForeignAsk]) -> Accounted {
        let evidence = Evidence {
            foreign_asks: asks.into(),
            ..Evidence::default()
        };
        account(repo, &evidence).remove("test-1").unwrap()
    }

    #[test]
    fn an_open_ask_naming_a_backlog_root_or_its_epic_is_a_wait_not_a_stall() {
        let (_local, _other, repo) = backlog_root();
        assert!(matches!(accounted(&repo, &[]), Accounted::Stalled { .. }));
        for named in [
            ask(&repo, "other-s-1", Some("other-1"), &[]),
            ask(&repo, "other-s-1", None, &["other-1"]),
            ask(&repo, "other-s-1", Some("other-2"), &[]),
            ask(&repo, "other-q-1", None, &["x", "other-2"]),
        ] {
            let got = accounted(&repo, &[named]);
            assert!(
                matches!(&got, Accounted::BlockedBy { ticket, reason, .. }
                    if ticket == "other-1" && reason.contains("other-")),
                "{got:?}"
            );
            assert!(got.problem("test-1").is_none());
        }
    }

    #[test]
    fn an_ask_that_names_something_else_or_lives_elsewhere_stays_stalled() {
        let (_local, _other, repo) = backlog_root();
        let unrelated = ask(&repo, "other-s-1", Some("other-9"), &["other-8"]);
        let mut elsewhere = ask(&repo, "other-s-2", Some("other-1"), &[]);
        elsewhere.repo = std::path::PathBuf::from("/nonexistent/repo");
        for asks in [vec![unrelated], vec![elsewhere]] {
            assert!(matches!(
                accounted(&repo, &asks),
                Accounted::Stalled { root, .. } if root == "other-1"
            ));
        }
    }

    /// `test-1` has Go and waits on Backlog `test-2`, a child of epic `test-3`; all in one repo.
    fn same_repo() -> (tempfile::TempDir, Repository) {
        let dir = tempfile::tempdir().unwrap();
        let git = std::process::Command::new("git")
            .args(["init", "-q", "-b", "main"])
            .current_dir(dir.path())
            .output()
            .unwrap();
        assert!(git.status.success());
        fs::create_dir(dir.path().join("tickets")).unwrap();
        fs::File::create_new(dir.path().join("docket.toml"))
            .unwrap()
            .write_all(b"prefix = 'test'\n")
            .unwrap();
        let base = include_str!("fixtures/canonical.ticket");
        let go = "close_reason: null\ngo: {by: owner, at: '2026-12-13T01:02:03Z'}";
        for (id, text) in [
            (
                "test-1",
                base.replace("blocked_by: []", "blocked_by: [test-2]")
                    .replace("close_reason: null", go),
            ),
            (
                "test-2",
                base.replace("test-1", "test-2")
                    .replace("parent: null", "parent: test-3")
                    .replace("status: open", "status: deferred"),
            ),
            (
                "test-3",
                base.replace("test-1", "test-3")
                    .replace("type: task", "type: epic"),
            ),
            ("test-4", base.replace("test-1", "test-4")),
        ] {
            fs::File::create_new(dir.path().join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        let repo = Repository::load_with(dir.path(), Some(&[])).unwrap();
        (dir, repo)
    }

    fn local_question(dir: &std::path::Path, ticket: Option<&str>, evidence: &[&str]) -> Question {
        Questions::open(dir)
            .unwrap()
            .create(Draft {
                ticket: ticket.map(Into::into),
                pull: None,
                title: "Pick".into(),
                kind: Kind::Confirm,
                options: vec![],
                recommendation: None,
                asked_by: None,
                ask: "Which?".into(),
                evidence: evidence.iter().map(|&e| e.into()).collect(),
            })
            .unwrap()
    }

    fn local_step(dir: &std::path::Path, ticket: &str, evidence: &[&str]) -> OwnerStep {
        Steps::open(dir)
            .unwrap()
            .create_with_evidence(
                Some(ticket),
                "Check it",
                "Tell the coordinator",
                None,
                "t1",
                evidence.iter().map(|&e| e.into()).collect(),
            )
            .unwrap()
    }

    fn local(repo: &Repository, questions: &[Question], steps: &[OwnerStep]) -> Accounted {
        let evidence = Evidence {
            questions,
            steps,
            ..Evidence::default()
        };
        account(repo, &evidence).remove("test-1").unwrap()
    }

    #[test]
    fn a_same_repo_backlog_blocker_with_an_open_ask_naming_it_or_its_epic_is_a_wait() {
        let (dir, repo) = same_repo();
        assert!(matches!(local(&repo, &[], &[]), Accounted::Stalled { .. }));
        let by_ticket = [
            (Some("test-2"), vec![]),
            (Some("test-4"), vec!["test-2"]),
            (Some("test-3"), vec![]),
            (Some("test-4"), vec!["x", "test-3"]),
        ];
        for (ticket, evidence) in &by_ticket {
            let q = local_question(dir.path(), *ticket, evidence);
            let got = local(&repo, std::slice::from_ref(&q), &[]);
            assert!(
                matches!(&got, Accounted::BlockedBy { ticket, reason, .. }
                    if ticket == "test-2" && reason == &format!("waiting for {}", q.header.id)),
                "{got:?}"
            );
            assert!(got.problem("test-1").is_none());
        }
        // A step names its blocker the same way; a step needs an existing ticket to attach to.
        let s = local_step(dir.path(), "test-3", &[]);
        let got = local(&repo, &[], &[s]);
        assert!(matches!(got, Accounted::BlockedBy { ticket, .. } if ticket == "test-2"));
        let s = local_step(dir.path(), "test-4", &["test-2"]);
        let got = local(&repo, &[], &[s]);
        assert!(matches!(got, Accounted::BlockedBy { ticket, .. } if ticket == "test-2"));
    }

    #[test]
    fn a_same_repo_ask_that_is_closed_or_names_something_else_stays_stalled() {
        let (dir, repo) = same_repo();
        let mut closed_q = local_question(dir.path(), Some("test-2"), &[]);
        closed_q.header.status = docket_core::question::State::Answered;
        let mut closed_s = local_step(dir.path(), "test-2", &[]);
        closed_s.state = docket_core::steps::State::Done;
        let unrelated_q = local_question(dir.path(), Some("test-4"), &["other-9"]);
        let unrelated_s = local_step(dir.path(), "test-4", &[]);
        let got = local(&repo, &[closed_q, unrelated_q], &[closed_s, unrelated_s]);
        assert!(
            matches!(&got, Accounted::Stalled { root, .. } if root == "test-2"),
            "{got:?}"
        );
    }

    #[test]
    fn a_dependency_cycle_is_reported_before_accounting() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("tickets")).unwrap();
        for (id, other) in [("test-1", "test-2"), ("test-2", "test-1")] {
            let text = include_str!("fixtures/canonical.ticket")
                .replace("id: test-1", &format!("id: {id}"))
                .replace("blocked_by: []", &format!("blocked_by: [{other}]"));
            fs::File::create_new(dir.path().join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        let error = Repository::load(dir.path()).unwrap_err();
        assert!(error.to_string().contains("blocked_by cycle"));
    }

    #[test]
    fn inherited_go_waits_for_approved_blockers_even_when_the_root_stalls() {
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
            (10, "test-1", "test-3"),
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
        assert_eq!(rows.len(), 6);
        assert!(matches!(&rows["test-2"], Accounted::Stalled { root, .. } if root == "test-2"));
        for (id, blocker) in [("test-3", "test-2"), ("test-10", "test-3")] {
            assert!(matches!(&rows[id], Accounted::BlockedBy { ticket, .. } if ticket == blocker));
        }
        assert!(matches!(&rows["test-5"], Accounted::Stalled { root, .. } if root == "test-4"));
        assert!(matches!(&rows["test-6"], Accounted::Stalled { root, why }
            if root == "test-7" && why.contains("test-7") && why.contains("Backlog")));
        assert!(matches!(&rows["test-8"], Accounted::Stalled { root, .. } if root == "test-8"));
        assert!(repo.ready_go(None, None).iter().any(|t| t.id == "test-8"));
        evidence.pulls.insert("test-2".into(), 8);
        let rows = account(&repo, &evidence);
        assert!(matches!(rows["test-3"], Accounted::BlockedBy { .. }));
        assert!(
            matches!(&rows["test-5"], Accounted::Stalled { why, .. } if why == "blocked by test-4, which has no Go")
        );
    }

    fn gate_repo(entries: &[(&str, String)]) -> (tempfile::TempDir, Repository) {
        let dir = tempfile::tempdir().unwrap();
        let tickets = dir.path().join("tickets");
        fs::create_dir(&tickets).unwrap();
        for (id, text) in entries {
            fs::File::create_new(tickets.join(format!("{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        let repo = Repository::load_with(dir.path(), Some(&[])).unwrap();
        (dir, repo)
    }

    #[test]
    fn gate_blocked_build_stalls_only_after_limit_and_surfaces_holder() {
        use docket_core::{
            herdr::{Build, Turn},
            stalled::{
                GATE_STALL_LIMIT_SECS, GateActivity, GateHolder, GateStallKind, account_at,
                ledger::Row,
            },
        };
        use std::collections::{BTreeMap, BTreeSet};

        let base = include_str!("fixtures/canonical.ticket").replace(
            "close_reason: null",
            "close_reason: null\ngo: {by: owner, at: '2026-12-18T01:00:00Z'}",
        );
        let (_dir, repo) = gate_repo(&[
            (
                "test-1",
                base.replace("status: open", "status: in_progress"),
            ),
            (
                "test-2",
                base.replace("id: test-1", "id: test-2")
                    .replace("blocked_by: []", "blocked_by: [test-1]"),
            ),
        ]);
        let started: jiff::Timestamp = "2026-12-18T10:00:00Z".parse().unwrap();
        let evidence = Evidence {
            terminals: Some(BTreeMap::from([(
                "test-1".into(),
                Build {
                    terminal: "t8".into(),
                    turn: Turn::Building,
                    gate: Some(GateActivity {
                        kind: GateStallKind::BlockedOnLock,
                        started_at_secs: started.as_second(),
                        holder: GateHolder {
                            pid: 98765,
                            command: "docket_window-deadbeef --nocapture".into(),
                            worktree: Some("/home/u/dev/docket-a56".into()),
                        },
                    }),
                    usage_limit: None,
                },
            )])),
            ..Evidence::default()
        };
        let live = BTreeSet::from(["test-1".into()]);

        let at_limit = started
            .checked_add(jiff::SignedDuration::from_secs(GATE_STALL_LIMIT_SECS))
            .unwrap();
        let rows = account_at(&repo, &evidence, at_limit);
        assert!(matches!(rows["test-1"], Accounted::Building { .. }));
        assert!(
            rows["test-1"]
                .problem_with_live("test-1", Some(&live))
                .is_none()
        );

        let past_limit = at_limit
            .checked_add(jiff::SignedDuration::from_secs(60))
            .unwrap();
        let rows = account_at(&repo, &evidence, past_limit);
        assert!(matches!(
            &rows["test-1"],
            Accounted::GateStalled {
                terminal,
                stall: GateStallKind::BlockedOnLock,
                elapsed_minutes: 46,
                holder,
            } if terminal == "t8"
                && holder.pid == 98765
                && holder.command.contains("docket_window-deadbeef")
                && holder.worktree.as_deref() == Some("/home/u/dev/docket-a56")
        ));
        let (root, why) = rows["test-1"]
            .problem_with_live("test-1", Some(&live))
            .unwrap();
        assert_eq!(root, "test-1");
        for needle in [
            "t8",
            "46m",
            "98765",
            "docket_window-deadbeef",
            "/home/u/dev/docket-a56",
        ] {
            assert!(why.contains(needle), "missing {needle} in {why}");
        }
        assert!(matches!(
            &rows["test-2"],
            Accounted::BlockedBy { ticket, reason, .. } if ticket == "test-1" && reason.contains("stalled")
        ));
        assert_eq!(
            evidence.ledger_row(
                repo.get("test-1").unwrap(),
                rows.get("test-1"),
                Some(&live),
                false
            ),
            Row::Stuck(why)
        );
    }

    #[test]
    fn running_gate_over_limit_stalls_design_build_without_mockup_prefix() {
        use docket_core::{
            herdr::{Build, Turn},
            stalled::{
                GATE_STALL_LIMIT_SECS, GateActivity, GateHolder, GateStallKind, account_at,
                ledger::Row,
            },
        };
        use std::collections::{BTreeMap, BTreeSet};

        let dir = tempfile::tempdir().unwrap();
        let tickets = dir.path().join("tickets");
        fs::create_dir(&tickets).unwrap();
        let text = include_str!("fixtures/canonical.ticket")
            .replace("status: open", "status: in_progress")
            .replace("labels: []", "labels: [design]")
            .replace(
                "close_reason: null",
                "close_reason: null\ngo: {by: owner, at: '2026-12-18T01:00:00Z'}",
            );
        fs::File::create_new(tickets.join("test-1.md"))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        let repo = Repository::load_with(dir.path(), Some(&[])).unwrap();
        let started: jiff::Timestamp = "2026-12-18T10:00:00Z".parse().unwrap();
        let evidence = Evidence {
            terminals: Some(BTreeMap::from([(
                "test-1".into(),
                Build {
                    terminal: "t9".into(),
                    turn: Turn::Building,
                    gate: Some(GateActivity {
                        kind: GateStallKind::RunningGate,
                        started_at_secs: started.as_second(),
                        holder: GateHolder {
                            pid: 4242,
                            command: "docket_window-abc".into(),
                            worktree: Some("/home/u/dev/docket-a56".into()),
                        },
                    }),
                    usage_limit: None,
                },
            )])),
            ..Evidence::default()
        };
        let live = BTreeSet::from(["test-1".into()]);
        let later = started
            .checked_add(jiff::SignedDuration::from_secs(GATE_STALL_LIMIT_SECS))
            .unwrap()
            .checked_add(jiff::SignedDuration::from_hours(10))
            .unwrap();
        let rows = account_at(&repo, &evidence, later);
        let Row::Stuck(why) = evidence.ledger_row(
            repo.get("test-1").unwrap(),
            rows.get("test-1"),
            Some(&live),
            false,
        ) else {
            panic!("expected Stuck row for gate-stalled design build");
        };
        assert!(!why.contains("No mockup round"), "{why}");
        assert!(why.contains("t9"), "{why}");
        assert!(why.contains("10h 45m"), "{why}");
        assert!(why.contains("4242"), "{why}");
    }
}
