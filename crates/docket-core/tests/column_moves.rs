#[cfg(test)]
mod tests {
    use docket_core::{
        Repository,
        column::{Actor, Change, Column, Event, Move, Refused, Run, step},
    };
    use std::{fs, io::Write, path::Path, process::Command};

    #[test]
    fn the_flow_accepts_only_listed_destinations() {
        use Column::{
            Backlog as B, Blocked as W, Done as D, InProgress as I, Ready as R, Review as V,
        };
        use Event::{
            ClearWait, CloseOutWait, CloseWithoutDelivery, Complete, FinishCloseOut, FixNow,
            HandOff, PickUp, PickUpReview, PullMerged, PullReady, PullWait, PutAside, QueueFix,
            Reopen, ResumeCloseOut, Schedule, ScheduleBlocked, Wait,
        };
        let states = [B, R, I, V, W, D];
        for (event, expected) in [
            (Schedule, [Some(R), None, None, None, None, None]),
            (ScheduleBlocked, [Some(W), None, None, None, None, None]),
            (PickUp, [None, Some(I), None, None, None, None]),
            (PickUpReview, [None, Some(V), None, None, None, None]),
            (HandOff, [None, None, Some(V), None, None, None]),
            (Complete, [None, None, Some(D), Some(D), None, None]),
            (FixNow, [None, None, None, Some(I), None, None]),
            (QueueFix, [None, None, None, Some(R), None, None]),
            (Wait, [None, Some(W), Some(W), Some(W), None, None]),
            (ClearWait, [None, None, None, None, Some(R), None]),
            (PutAside, [None, Some(B), Some(B), Some(B), Some(B), None]),
            (
                CloseWithoutDelivery,
                [Some(D), Some(D), Some(D), Some(D), Some(D), None],
            ),
            (Reopen, [None, None, None, None, None, Some(B)]),
            (PullWait, [None, Some(W), Some(W), Some(W), Some(W), None]),
            (PullReady, [None, None, None, None, Some(R), None]),
            (PullMerged, [None, Some(V), Some(V), Some(V), Some(V), None]),
            (CloseOutWait, [None, None, None, Some(W), None, None]),
            (ResumeCloseOut, [None, None, None, None, Some(V), None]),
            (FinishCloseOut, [None, None, None, Some(D), Some(D), None]),
        ] {
            for (from, to) in states.into_iter().zip(expected) {
                assert_eq!(
                    step(from, event).map(|next| next.to),
                    to.ok_or(Refused::WrongColumn),
                    "{from:?} + {event:?}"
                );
            }
        }
    }

    const LEGACY: &str = include_str!("fixtures/canonical.ticket");
    const FIRST: &str = "2026-12-29T00:00:00Z";
    const SECOND: &str = "2026-12-29T00:01:00Z";
    const THIRD: &str = "2026-12-29T00:02:00Z";

    fn checkout() -> tempfile::TempDir {
        let temp = tempfile::tempdir().expect("temp repo");
        let root = temp.path();
        let git = Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .expect("git");
        assert!(git.success());
        fs::create_dir(root.join("tickets")).expect("tickets dir");
        fs::File::create(root.join("tickets/test-1.md"))
            .expect("ticket file")
            .write_all(LEGACY.as_bytes())
            .expect("legacy ticket");
        temp
    }

    #[test]
    fn epic_completion_uses_cards_at_every_depth_and_respects_deferral() {
        docket_core::herdr::isolate_client(None).unwrap();
        let temp = checkout();
        let root = temp.path();
        for (id, parent, epic, deferred) in [
            ("test-1", None, true, false),
            ("test-1.1", Some("test-1"), true, false),
            ("test-1.1.1", Some("test-1.1"), false, false),
            ("test-1.2", Some("test-1"), false, false),
            ("test-2", None, true, true),
            ("test-2.1", Some("test-2"), false, false),
        ] {
            let task = LEGACY.replace("id: test-1", &format!("id: {id}"));
            let task = parent.map_or(task.clone(), |parent| {
                task.replace("parent: null", &format!("parent: {parent}"))
            });
            let task = if epic {
                task.replace("type: task", "type: epic")
            } else {
                task
            };
            let task = if deferred {
                task.replace("status: open", "status: deferred")
            } else {
                task
            };
            fs::File::create(root.join(format!("tickets/{id}.md")))
                .unwrap()
                .write_all(task.as_bytes())
                .unwrap();
        }
        Repository::load(root).unwrap();
        let close = |id| {
            Repository::move_column(
                root,
                id,
                None,
                Change {
                    public_reason: Some("No longer needed"),
                    ..change(Event::CloseWithoutDelivery, Actor::Owner, Run::Idle, FIRST)
                },
            )
            .unwrap();
        };
        close("test-1.2");
        assert!(!Repository::load(root).unwrap().epic_cards_done("test-1"));
        close("test-1.1.1");
        close("test-2.1");
        let repo = Repository::load(root).unwrap();
        assert!(repo.epic_cards_done("test-1"));
        assert!(repo.epic_cards_done("test-1.1"));
        assert!(!repo.epic_cards_done("test-2"));
        assert!(repo.get("test-1").unwrap().column_move().is_none());
    }

    fn change(cause: Event, actor: Actor, run: Run, at: &str) -> Change<'static> {
        Change {
            cause,
            actor,
            run,
            public_reason: None,
            at: at.parse().expect("timestamp"),
        }
    }

    fn move_it(
        root: &Path,
        expected: Option<&Move>,
        change: Change<'_>,
    ) -> Result<Move, docket_core::RepositoryError> {
        Repository::move_column(root, "test-1", expected, change)
    }

    #[test]
    fn scheduling_requires_owner_and_a_current_read() {
        let temp = checkout();
        let root = temp.path();
        for actor in [
            Actor::Coordinator,
            Actor::Worker,
            Actor::Docket,
            Actor::Foreman,
        ] {
            assert!(move_it(root, None, change(Event::Schedule, actor, Run::Idle, FIRST)).is_err());
        }
        assert!(
            move_it(
                root,
                None,
                change(Event::ScheduleBlocked, Actor::Owner, Run::Idle, FIRST)
            )
            .is_err()
        );
        let schedule = || change(Event::Schedule, Actor::Owner, Run::Idle, FIRST);
        let ready = move_it(root, None, schedule()).expect("ready");
        assert!(move_it(root, None, schedule()).is_err());
        assert!(
            move_it(
                root,
                Some(&ready),
                change(Event::PickUp, Actor::Owner, Run::Idle, SECOND)
            )
            .is_err()
        );
    }

    #[test]
    fn saves_actor_and_cause_after_a_worker_acknowledges_stop() {
        let temp = checkout();
        let root = temp.path();
        let ready = move_it(
            root,
            None,
            change(Event::Schedule, Actor::Owner, Run::Idle, FIRST),
        )
        .expect("ready");
        let started = move_it(
            root,
            Some(&ready),
            change(Event::PickUp, Actor::Foreman, Run::Running, SECOND),
        )
        .expect("in progress");
        assert!(
            move_it(
                root,
                Some(&started),
                change(Event::Complete, Actor::Coordinator, Run::Running, THIRD)
            )
            .is_err()
        );
        assert!(
            move_it(
                root,
                Some(&started),
                change(Event::PutAside, Actor::Owner, Run::Running, THIRD)
            )
            .is_err()
        );
        let mut close = change(
            Event::CloseWithoutDelivery,
            Actor::Owner,
            Run::Running,
            THIRD,
        );
        close.public_reason = Some("No longer needed");
        assert!(move_it(root, Some(&started), close).is_err());
        let saved = move_it(
            root,
            Some(&started),
            change(Event::PutAside, Actor::Owner, Run::StopAcknowledged, THIRD),
        )
        .expect("put aside");
        let record =
            fs::read_to_string(root.join("tickets/test-1.column.json")).expect("saved move");
        assert_eq!(
            record,
            concat!(
                r#"{"from":"in_progress","column":"backlog","cause":"put_aside","actor":"owner","at":"2026-12-29T00:02:00Z"}"#,
                "\n"
            )
        );
        assert_eq!(
            fs::read_to_string(root.join("tickets/test-1.md")).expect("legacy ticket"),
            LEGACY
        );
        Repository::note(root, "test-1", "tester", "Legacy edit").expect("edit");
        let repo = Repository::load(root).expect("load after edit");
        let ticket = repo.get("test-1").expect("ticket");
        assert_eq!(ticket.column(), Column::Backlog);
        assert_eq!(ticket.column_move(), Some(&saved));
    }
}
