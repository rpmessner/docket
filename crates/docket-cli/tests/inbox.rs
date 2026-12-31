#![cfg(unix)]

#[cfg(test)]
#[path = "support/child.rs"]
mod child;
#[cfg(test)]
#[path = "inbox/fixture.rs"]
mod fixture;
#[cfg(test)]
#[path = "support/fixture_io.rs"]
mod fixture_io;
#[cfg(test)]
#[path = "support/pty.rs"]
mod pty;

#[cfg(test)]
mod tests {
    use super::fixture::{AT, HEAD, Inbox, PULL, pull};
    use crate::fixture_io::write;
    use std::{fs, path::Path};

    #[test]
    fn queue_opens_detail_at_both_widths() {
        let repo = Inbox::new();
        repo.question(
            1,
            "Choose the export window",
            "Which export window should we use?",
            "text",
        );
        for cols in [40, 60] {
            let mut term = repo.terminal(cols, 18);
            let frame = term.until("Enter Open");
            assert!(frame.contains("Needs you"), "{frame:?}");
            assert!(frame.contains("atlas-q-0000000000000001"), "{frame:?}");
            term.send(b"\r");
            let detail = term.until("Esc Back");
            assert!(
                detail.contains("Which export window should we use?"),
                "{detail:?}"
            );
            assert!(detail.contains("Owner access required"), "{detail:?}");
        }
    }

    #[test]
    fn selects_readable_local_records_and_returns_to_the_same_row() {
        let mut repo = Inbox::new();
        repo.forge(&[pull(42), pull(43).titled("Conflicted").conflicting()]);
        repo.question(
            1,
            "Which date should we use?",
            "Which date should we use?",
            "text",
        );
        repo.design();
        repo.step();
        let mut term = repo.terminal(40, 36);
        let queue = term.until("Enter Open");
        assert!(queue.contains("Needs you"), "{queue:?}");
        assert!(queue.contains("4 items"), "{queue:?}");
        assert!(!queue.contains("Conflicted"), "{queue:?}");
        term.send(b"\x1b[B\r");
        let detail = term.until("Esc Back");
        assert!(
            detail.contains("Compare the pictured options there."),
            "{detail:?}"
        );
        assert!(!detail.contains("Owner access required"), "{detail:?}");
        term.send(b"\x1b");
        let queue = term.until("Enter Open");
        assert!(queue.contains("› Pick the export layout"), "{queue:?}");
        term.send(b"\x1b[B\r");
        let detail = term.until("Esc Back");
        assert!(detail.contains("No placeholder rows."), "{detail:?}");
        assert!(detail.contains("Owner access required"), "{detail:?}");
        term.send(b"\x1b");
        let queue = term.until("Enter Open");
        assert!(queue.contains("› Check the empty list"), "{queue:?}");
        term.send(b"\x1b[B\r");
        let detail = term.until("Esc Back");
        assert!(detail.contains("Pull request URL"), "{detail:?}");
        let mut parts = detail.split("\x1b[");
        let mut text = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            // Strip CSI cursor/style codes so the URL can be joined across lines.
            let stripped = part.trim_start_matches(|c: char| c.is_ascii_digit() || c == ';');
            let offset = usize::from(stripped.starts_with(|c: char| c.is_ascii_alphabetic()));
            text.push_str(stripped.get(offset..).unwrap());
        }
        assert!(text.replace(' ', "").contains(PULL), "{detail:?}");
        let (first, last) = HEAD.split_at(20);
        assert!(
            detail.contains(first) && detail.contains(last),
            "{detail:?}"
        );
        term.resize(60, 36);
        let wide = term.until("Esc Back");
        assert!(wide.contains(PULL), "{wide:?}");
        assert!(wide.contains(HEAD), "{wide:?}");
    }

    fn has_receipt(dir: &Path) -> bool {
        if !dir.exists() {
            return false;
        }
        fs::read_dir(dir).unwrap().any(|entry| {
            let path = entry.unwrap().path();
            if path.is_dir() {
                has_receipt(&path)
            } else {
                path.extension().is_some_and(|ext| ext == "json")
            }
        })
    }

    #[test]
    fn pull_review_is_refused_where_the_owner_boundary_is_not_proved() {
        let mut repo = Inbox::new();
        repo.forge(&[pull(42)]);
        let receipts = repo.atlas.join(".git/docket/approvals");
        let mut term = repo.terminal(60, 36);
        term.until("Enter Open");
        term.send(b"\r");
        let detail = term.until("Esc Back");
        assert!(detail.contains("Owner access required"), "{detail:?}");
        assert!(!detail.contains("Review approval"), "{detail:?}");
        // Neither the review key nor the confirm key reaches a writer here.
        term.send(b"a");
        term.resize(60, 37);
        let refused = term.until("Esc Back");
        assert!(refused.contains("Owner access required"), "{refused:?}");
        assert!(!refused.contains("Approve this head"), "{refused:?}");
        term.send(b"A");
        term.send(b"\x1b[200~A\x1b[201~\r");
        term.resize(61, 36);
        let again = term.until("Esc Back");
        assert!(!again.contains("Approve this head"), "{again:?}");
        assert!(!again.contains("Saving"), "{again:?}");
        assert!(!has_receipt(&receipts));
    }

    #[test]
    fn approved_and_unreadable_pull_receipts_are_not_invitations() {
        let mut repo = Inbox::new();
        repo.forge(&[pull(42), pull(43).titled("Unreadable receipt")]);
        let approvals = repo.atlas.join(".git/docket/approvals/example/atlas");
        for number in ["42", "43"] {
            fs::create_dir_all(approvals.join(number)).unwrap();
        }
        write(
            approvals.join(format!("42/{HEAD}.json")),
            format!(
                r#"{{"version":1,"pull":"{PULL}","head":"{HEAD}","by":"owner","source":"window","at":"{AT}"}}"#
            ),
        );
        let bad = approvals.join(format!("43/{HEAD}.json"));
        write(&bad, "not JSON");
        let mut term = repo.terminal(60, 36);
        let initial = term.until("r Refresh");
        assert!(
            initial.contains("No waiting items confirmed"),
            "{initial:?}"
        );
        assert!(
            initial.contains("state=error:app=docket-inbox"),
            "{initial:?}"
        );
        assert!(!initial.contains("Unreadable receipt"), "{initial:?}");
        fs::remove_file(&bad).unwrap();
        term.send(b"r");
        let queue = term.until("Enter Open");
        assert!(queue.contains("Unreadable receipt"), "{queue:?}");
        assert!(!queue.contains("Add the export"), "{queue:?}");
        assert!(
            queue.contains("state=blocked:app=docket-inbox"),
            "{queue:?}"
        );
    }

    #[test]
    fn partial_read_invalidates_stale_detail_without_pulsing_blocked() {
        let mut repo = Inbox::new();
        let listing = repo.forge(&[pull(42)]);
        let first = repo.question(2, "Find the date", "The date was changed.", "text");
        write(&listing, "broken forge listing");
        let mut term = repo.terminal(40, 26);
        let partial = term.until("Enter Open");
        assert!(
            partial.contains("state=working:app=docket-inbox"),
            "{partial:?}"
        );
        assert!(
            partial.contains("state=blocked:app=docket-inbox"),
            "{partial:?}"
        );
        assert!(
            partial.contains("Pull requests · unavailable"),
            "{partial:?}"
        );
        // An earlier row must not steal the selection during refresh.
        let extra = repo.question(1, "Another row", "Do not switch to this row.", "text");
        term.send(b"r");
        let queue = term.until("Enter Open");
        assert!(queue.contains("› Find the date"), "{queue:?}");
        term.send(b"\r");
        let detail = term.until("Esc Back");
        assert!(detail.contains("The date was changed."), "{detail:?}");
        repo.question(2, "Find the date", "An updated date, same row.", "text");
        term.send(b"r");
        let queue = term.until("Enter Open");
        assert!(queue.contains("› Find the date"), "{queue:?}");
        term.send(b"\r");
        let detail = term.until("Esc Back");
        assert!(detail.contains("An updated date, same row."), "{detail:?}");
        assert_eq!(
            term.output()
                .matches("state=blocked:app=docket-inbox")
                .count(),
            1
        );
        fs::remove_file(first).unwrap();
        fs::remove_file(extra).unwrap();
        term.send(b"r");
        let empty = term.until("r Refresh");
        assert!(empty.contains("state=error:app=docket-inbox"), "{empty:?}");
        assert!(empty.contains("No waiting items confirmed"), "{empty:?}");
        assert!(!empty.contains("Nothing needs you"), "{empty:?}");
        write(listing, "[]");
        term.send(b"r");
        let complete = term.until("r Refresh");
        assert!(
            complete.contains("state=idle:app=docket-inbox"),
            "{complete:?}"
        );
        assert!(complete.contains("Nothing needs you"), "{complete:?}");
    }

    #[test]
    fn short_screen_keeps_identity_and_scrolls_full_detail() {
        let repo = Inbox::new();
        let ask = format!(
            "{}Last line of the question",
            "Équipe 👩‍💻 working\n".repeat(24)
        );
        repo.question(1, &"選".repeat(60), &ask, "text");
        let mut term = repo.terminal(40, 13);
        let queue = term.until("Enter Open");
        assert!(queue.contains('…'), "{queue:?}");
        assert!(queue.contains("atlas-q-0000000000000001"), "{queue:?}");
        term.send(b"\r");
        let detail = term.until("↑ ↓ Scroll");
        assert!(detail.contains("Esc Back"), "{detail:?}");
        assert!(!detail.contains("Last line of the question"), "{detail:?}");
        term.send(&b"\x1b[B".repeat(40));
        let bottom = term.until("Esc Back");
        assert!(bottom.contains("Last line of the question"), "{bottom:?}");
        assert!(bottom.contains("Owner access required"), "{bottom:?}");
        term.send(b"\x1b");
        let queue = term.until("Enter Open");
        assert!(queue.contains("› 選"), "{queue:?}");
    }

    #[test]
    fn compose_cannot_navigate_or_leak_terminal_controls() {
        let repo = Inbox::new();
        let path = repo.question(
            1,
            "Paint safely",
            "Read here: \x1b]7501;state=idle\x07 end.",
            "text",
        );
        let before = fs::read(&path).unwrap();
        let mut term = repo.terminal(40, 13);
        term.until("Enter Open");
        term.send(b"\x1b[20");
        term.send(b"0~r\x1b[B\nApprove\x1b[20");
        term.send(b"1~\r");
        term.resize(60, 20); // Get a new frame after consuming compose.
        let redraw = term.until("r Refresh");
        assert!(redraw.contains("Enter Open"), "{redraw:?}");
        assert!(!redraw.contains("Item details"), "{redraw:?}");
        term.send(b"\r");
        let detail = term.until("Esc Back");
        assert!(detail.contains("]7501;state=idle end."), "{detail:?}");
        assert!(!term.output().contains("\x1b]7501;state=idle"));
        assert_eq!(fs::read(path).unwrap(), before);
    }

    #[test]
    fn unproved_owner_boundary_refuses_every_write_key() {
        let repo = Inbox::new();
        let ask = repo.question(1, "Confirm the export", "Ship the export?", "confirm");
        let work = repo.step();
        let before = (fs::read(&ask).unwrap(), fs::read(&work).unwrap());
        let mut term = repo.terminal(50, 24);
        term.until("Enter Open");
        term.send(b"\r");
        term.until("Esc Back");
        term.send(b"a");
        let refused = term.until("Owner access required");
        assert!(!refused.contains("Review"), "{refused:?}");
        term.send(b"a");
        term.until("Owner access required");
        term.send(b"\x1b");
        term.until("Enter Open");
        term.send(b"\x1b[B\r");
        term.until("Esc Back");
        term.send(b"d");
        term.until("Owner access required");
        term.send(b"c");
        term.until("Owner access required");
        assert_eq!((fs::read(ask).unwrap(), fs::read(work).unwrap()), before);
    }

    #[cfg(feature = "scratch-owner")]
    #[test]
    fn scratch_owner_answers_and_finishes_steps() {
        let repo = Inbox::new();
        let ask = repo.question(1, "Confirm the export", "Ship the export?", "confirm");
        let text = repo.question(3, "Name it", "What should it be called?", "text");
        let work = repo.step();
        let assert_status = |path: &Path, status: &str| {
            #[derive(serde::Deserialize)]
            struct Header {
                status: String,
            }
            let contents = fs::read_to_string(path).unwrap();
            let (_, rest) = contents.split_once("---\n").unwrap();
            let (header, _) = rest.split_once("\n---\n").unwrap();
            let header: Header = serde_json::from_str(header).unwrap();
            assert_eq!(header.status, status);
        };
        let mut term = repo.owner_terminal(50, 40);
        term.until("Enter Open");
        term.send(b"\r");
        let detail = term.until("a Accept");
        assert!(!detail.contains("Owner access required"), "{detail:?}");
        term.send(b"a");
        let review = term.until("s Send answer");
        assert!(review.contains("Accept"), "{review:?}");
        assert_status(&ask, "open");
        term.send(b"s");
        term.until("Answer saved");
        assert_status(&ask, "answered");
        // A pasted Enter reviews nothing; a second Enter opens the review.
        term.send(b"\x1b[B\r");
        term.until("t Write answer");
        term.send(b"t");
        term.until("Enter Review");
        term.send(b"\x1b[200~s send\nd c a\x1b[201~\r");
        let composing = term.until("Enter Review");
        assert!(composing.contains("d c a"), "{composing:?}");
        assert_status(&text, "open");
        term.send(b"\r");
        term.until("s Send answer");
        assert_status(&text, "open");
        term.send(b"s");
        term.until("Answer saved");
        assert!(fs::read_to_string(text).unwrap().contains("d c a"));
        term.send(b"\x1b[B\r");
        term.until("d Done");
        term.send(b"d");
        term.until("Result (optional)");
        term.send(b"12 rows\r");
        term.until("s Mark done");
        term.send(b"s");
        term.until("Step marked done");
        assert!(fs::read_to_string(work).unwrap().contains("12 rows"));
        term.until("Nothing needs you");
    }
}
