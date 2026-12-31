//! Ordinary and stop instructions over the `[instruction ID ...]` ticket notes that
//! `instruct.py` has always written: old notes read back, new ones match its states and refusals.
#[cfg(test)]
mod tests {
    use docket_core::{
        Repository,
        column::{Actor, Change, Column, Event, Run},
        instruction::{self, Decision, Entry, Kind, Status},
    };
    use std::{fs, io::Write, path::Path};

    const BASE: &str = include_str!("fixtures/complete.ticket");
    const TICKET: &str = "test-1";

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
        fs::File::create(folder.join("test-1.md"))
            .expect("ticket")
            .write_all(BASE.as_bytes())
            .expect("write");
        dir
    }

    fn entry() -> Entry<'static> {
        Entry {
            ticket: TICKET,
            actor: "dispatch",
        }
    }

    fn note(root: &Path, text: &str) {
        Repository::note(root, TICKET, "dispatch", text).expect("note");
    }

    fn items(root: &Path) -> Vec<instruction::Item> {
        let repo = Repository::load(root).expect("load");
        let ticket = repo.get(TICKET).expect("ticket");
        instruction::read(&ticket.id, &ticket.body).expect("read")
    }

    fn pending(root: &Path) -> Vec<(String, String)> {
        let repo = Repository::load(root).expect("load");
        instruction::pending(repo.list(None, None))
            .expect("pending")
            .into_iter()
            .map(|row| (row.ticket, row.id))
            .collect()
    }

    fn outcome(root: &Path, id: &str, status: Status, evidence: &str) -> Result<String, String> {
        instruction::outcome(root, &entry(), id, status, evidence, false)
            .map(|moved| moved.status.word().to_owned())
            .map_err(|error| error.to_string())
    }

    fn stop_move(root: &Path, id: &str, status: Status, evidence: &str) -> Result<String, String> {
        instruction::outcome(root, &entry(), id, status, evidence, true)
            .map(|moved| moved.status.word().to_owned())
            .map_err(|error| error.to_string())
    }

    fn record(root: &Path, text: &str) -> String {
        instruction::record(root, &entry(), text, None).expect("record")
    }

    fn record_stop(root: &Path) -> String {
        instruction::record(root, &entry(), "stop now", Some(("2", "t12"))).expect("stop")
    }

    #[test]
    fn every_note_format_instruct_py_writes_reads_back() {
        let dir = repo();
        let root = dir.path();
        note(root, "[instruction 71b28b12a74a] use the new flag");
        note(root, "[instruction 71b28b12a74a seen] read it");
        note(
            root,
            "[instruction 71b28b12a74a acting] editing\nsecond line",
        );
        note(
            root,
            "[instruction 237537029211 stop round 3 terminal t9a] halt please",
        );
        note(root, "[instruction 237537029211 acting] checking t9a");
        note(
            root,
            "[instruction 237537029211 paused] uncertain interrupt; lookup required",
        );
        note(root, "[instruction aabbccddeeff] resume test-1");
        note(root, "not an instruction line");
        let read = items(root);
        assert_eq!(read.len(), 3);
        let first = &read[0];
        assert_eq!(first.id, "71b28b12a74a");
        assert_eq!(first.kind(), Kind::Ordinary);
        assert_eq!(first.status, Status::Acting);
        assert_eq!(first.evidence, "editing");
        assert_eq!((first.created_order, first.order), (0, 2));
        let stop = &read[1];
        assert_eq!(stop.kind(), Kind::Stop);
        assert_eq!(stop.round.as_deref(), Some("3"));
        assert_eq!(stop.terminal.as_deref(), Some("t9a"));
        assert_eq!(stop.status, Status::Paused);
        assert_eq!((stop.created_order, stop.order), (3, 5));
        let resume = &read[2];
        assert_eq!(resume.kind(), Kind::Resume);
        assert_eq!(resume.status, Status::Recorded);
        assert_eq!(resume.created_order, 6);
    }

    #[test]
    fn unreadable_history_is_refused_by_name() {
        let dir = repo();
        let root = dir.path();
        note(root, "[instruction 71b28b12a74a seen] no creation note");
        let repo = Repository::load(root).expect("load");
        let ticket = repo.get(TICKET).expect("ticket");
        assert_eq!(
            instruction::read(&ticket.id, &ticket.body).unwrap_err(),
            "outcome for unknown instruction 71b28b12a74a"
        );
        assert!(instruction::pending(repo.list(None, None)).is_err());
    }

    #[test]
    fn a_duplicate_creation_note_is_refused() {
        let dir = repo();
        let root = dir.path();
        note(root, "[instruction 71b28b12a74a] created");
        note(root, "[instruction 71b28b12a74a] created twice");
        let repo = Repository::load(root).expect("load");
        let ticket = repo.get(TICKET).expect("ticket");
        assert_eq!(
            instruction::read(&ticket.id, &ticket.body).unwrap_err(),
            "duplicate instruction id"
        );
    }

    #[test]
    fn new_notes_are_the_form_instruct_py_reads() {
        let dir = repo();
        let root = dir.path();
        let id = record(root, "use the new flag");
        assert_eq!(id.len(), 12);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
        let stop = record_stop(root);
        let body = fs::read_to_string(root.join("tickets/test-1.md")).expect("ticket");
        assert!(body.contains(&format!("dispatch: [instruction {id}] use the new flag\n")));
        assert!(body.contains(&format!(
            "dispatch: [instruction {stop} stop round 2 terminal t12] stop now\n"
        )));
        assert!(
            instruction::record(root, &entry(), "x", Some(("two", "t1")))
                .unwrap_err()
                .to_string()
                .contains("--round")
        );
        assert!(instruction::record(root, &entry(), "  ", None).is_err());
    }

    #[test]
    fn outcomes_follow_instruct_py_states_and_refusals() {
        let dir = repo();
        let root = dir.path();
        let id = record(root, "do the thing");
        let illegal = |from: &str, to: &str| format!("illegal transition {from} -> {to}");
        let refused = |result: Result<String, String>, reason: &str| {
            let error = result.unwrap_err();
            assert!(error.ends_with(reason), "{error}");
        };
        refused(
            outcome(root, &id, Status::Done, "x"),
            &illegal("recorded", "done"),
        );
        refused(
            outcome(root, &id, Status::Paused, "x"),
            &illegal("recorded", "paused"),
        );
        assert_eq!(outcome(root, &id, Status::Seen, "read").unwrap(), "seen");
        refused(
            outcome(root, &id, Status::Seen, "again"),
            &illegal("seen", "seen"),
        );
        refused(
            outcome(root, &id, Status::Done, "x"),
            &illegal("seen", "done"),
        );
        assert_eq!(outcome(root, &id, Status::Acting, "go").unwrap(), "acting");
        assert_eq!(
            outcome(root, &id, Status::Paused, "tool died").unwrap(),
            "paused"
        );
        let reconcile = "reconcile with lookup evidence before retry or completion";
        refused(outcome(root, &id, Status::Acting, "retry"), reconcile);
        refused(outcome(root, &id, Status::Done, "done anyway"), reconcile);
        refused(
            outcome(root, &id, Status::Seen, "no lookup word"),
            reconcile,
        );
        refused(
            outcome(root, &id, Status::Paused, "lookup again"),
            reconcile,
        );
        assert_eq!(
            outcome(root, &id, Status::Seen, "LOOKUP found it").unwrap(),
            "seen"
        );
        assert_eq!(
            outcome(root, &id, Status::Acting, "retry").unwrap(),
            "acting"
        );
        assert_eq!(
            outcome(root, &id, Status::Done, "finished").unwrap(),
            "done"
        );
        refused(
            outcome(root, &id, Status::Acting, "x"),
            &illegal("done", "acting"),
        );
        let before = fs::read_to_string(root.join("tickets/test-1.md")).expect("ticket");
        let again =
            instruction::outcome(root, &entry(), &id, Status::Done, "twice", false).expect("noop");
        assert!(!again.written);
        assert_eq!(
            before,
            fs::read_to_string(root.join("tickets/test-1.md")).expect("ticket")
        );
        refused(
            outcome(root, "nope", Status::Seen, "x"),
            "no instruction nope on test-1",
        );
        refused(
            outcome(root, &id, Status::Seen, " \n "),
            "empty text or evidence",
        );
        assert_eq!(items(root)[0].status, Status::Done);
    }

    #[test]
    fn a_paused_instruction_reconciles_to_done_with_lookup_evidence() {
        let dir = repo();
        let root = dir.path();
        let id = record(root, "do the thing");
        outcome(root, &id, Status::Seen, "read").unwrap();
        outcome(root, &id, Status::Acting, "go").unwrap();
        outcome(root, &id, Status::Paused, "uncertain").unwrap();
        assert_eq!(
            outcome(root, &id, Status::Done, "lookup shows it finished").unwrap(),
            "done"
        );
    }

    #[test]
    fn a_stop_moves_only_through_the_stop_lifecycle() {
        let dir = repo();
        let root = dir.path();
        let stop = record_stop(root);
        let ordinary = record(root, "plain");
        let error = outcome(root, &stop, Status::Acting, "x").unwrap_err();
        assert!(
            error.ends_with("use stop for a stop instruction"),
            "{error}"
        );
        assert_eq!(
            outcome(root, &stop, Status::Seen, "saw it").unwrap(),
            "seen"
        );
        assert_eq!(
            stop_move(root, &stop, Status::Acting, "checking t12").unwrap(),
            "acting"
        );
        assert_eq!(
            stop_move(root, &stop, Status::Done, "interrupted").unwrap(),
            "done"
        );
        let error = stop_move(root, &ordinary, Status::Acting, "x").unwrap_err();
        assert!(error.ends_with("not a stop"), "{error}");
    }

    #[test]
    fn after_a_stop_only_an_explicit_resume_completes_work() {
        let dir = repo();
        let root = dir.path();
        let stop = record_stop(root);
        let blocked = |root: &Path| {
            let repo = Repository::load(root).expect("load");
            let ticket = repo.get(TICKET).expect("ticket");
            instruction::check_submission(&ticket.id, &ticket.body)
        };
        assert!(blocked(root).unwrap_err().contains(&format!(
            "stop {stop} blocks submission until done and resumed"
        )));
        stop_move(root, &stop, Status::Acting, "checking t12").unwrap();
        stop_move(root, &stop, Status::Done, "interrupted").unwrap();
        assert!(blocked(root).is_err(), "done stop alone still binds");
        let resume = record(root, &instruction::resume_text(TICKET));
        assert!(blocked(root).is_err(), "an unfinished resume still binds");
        outcome(root, &resume, Status::Seen, "read").unwrap();
        outcome(root, &resume, Status::Acting, "resuming").unwrap();
        outcome(root, &resume, Status::Done, "resumed").unwrap();
        assert!(blocked(root).is_ok());
        let rows = instruction::rows(&items(root));
        assert_eq!(rows[0].binding, Some(false));
        assert_eq!(rows[1].binding, None);
        assert_eq!(rows[1].kind, Kind::Resume);
    }

    #[test]
    fn a_completed_resume_clears_the_linked_board_stop_once() {
        let dir = repo();
        let root = dir.path();
        let stop = record_stop(root);
        stop_move(root, &stop, Status::Acting, "checking").unwrap();
        stop_move(root, &stop, Status::Done, "interrupted").unwrap();
        let repo = Repository::load(root).expect("load");
        let change = |cause, actor, public_reason| Change {
            cause,
            actor,
            run: Run::Idle,
            public_reason,
            at: jiff::Timestamp::now(),
        };
        let ready = Repository::move_column(
            root,
            TICKET,
            repo.get(TICKET).unwrap().column_move(),
            change(Event::Schedule, Actor::Owner, None),
        )
        .unwrap();
        let target = format!("instruction:{stop}");
        Repository::move_wait_column(
            root,
            TICKET,
            &ready,
            change(Event::Wait, Actor::Coordinator, Some("Owner stop")),
            &target,
        )
        .unwrap();
        let resume = record(root, &instruction::resume_text(TICKET));
        outcome(root, &resume, Status::Seen, "read").unwrap();
        outcome(root, &resume, Status::Acting, "resuming").unwrap();
        let done =
            instruction::outcome(root, &entry(), &resume, Status::Done, "resumed", false).unwrap();
        assert!(done.released && done.written);
        let repo = Repository::load(root).unwrap();
        let card = repo.get(TICKET).unwrap().column_move().unwrap();
        assert_eq!(card.column(), Column::Ready);
        assert_eq!(card.wait_target(), None);
        let again =
            instruction::outcome(root, &entry(), &resume, Status::Done, "resumed", false).unwrap();
        assert!(!again.released && !again.written);
    }

    #[test]
    fn pending_lists_what_is_not_done_on_open_tickets() {
        let dir = repo();
        let root = dir.path();
        let first = record(root, "one");
        let stop = record_stop(root);
        let third = record(root, "three");
        outcome(root, &first, Status::Seen, "x").unwrap();
        outcome(root, &first, Status::Acting, "x").unwrap();
        outcome(root, &first, Status::Done, "x").unwrap();
        assert_eq!(
            pending(root),
            vec![
                (TICKET.to_owned(), stop.clone()),
                (TICKET.to_owned(), third)
            ]
        );
        let repo = Repository::load(root).unwrap();
        let rows = instruction::pending(repo.list(None, None)).unwrap();
        assert_eq!(rows[0].kind, Kind::Stop);
        assert_eq!(rows[1].kind, Kind::Ordinary);
        let line = serde_json::to_string(&rows[0]).unwrap();
        assert_eq!(
            line,
            format!("{{\"id\":\"{stop}\",\"ticket\":\"{TICKET}\",\"kind\":\"stop\"}}")
        );
    }

    #[test]
    fn decide_reports_the_noop_for_a_finished_instruction() {
        let dir = repo();
        let root = dir.path();
        let id = record(root, "one");
        outcome(root, &id, Status::Seen, "x").unwrap();
        outcome(root, &id, Status::Acting, "x").unwrap();
        outcome(root, &id, Status::Done, "x").unwrap();
        let item = items(root).remove(0);
        assert_eq!(
            instruction::decide(&item, Status::Done, "x", false),
            Ok(Decision::Unchanged)
        );
    }
}
