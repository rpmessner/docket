use super::Session;
use crate::pairing::Peer;
use std::{io, sync::Arc};

/// Test peer: `code` is the transcript code to reveal, or unreachable when `None`.
struct Fake {
    code: Option<String>,
}

impl Peer for Fake {
    fn begin(&self, _projects: &[String]) -> io::Result<String> {
        self.code
            .clone()
            .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "no reply"))
    }

    fn confirm(&self) -> io::Result<()> {
        Ok(())
    }

    fn revoke(&self, _transcript_id: &str, _epoch: u64) -> io::Result<()> {
        Err(io::Error::new(io::ErrorKind::TimedOut, "offline"))
    }
}

fn far_session(width: f32) -> Session {
    let mut s = Session::sized(width, 1040.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.restart_answers(s.dir.path());
        shell.machines.signed_pull_setup("desktop");
    });
    s.draw();
    s
}

#[test]
fn pair_button_starts_nothing_while_the_gate_is_closed() {
    for width in [658_f32, 1198.] {
        let mut s = far_session(width);
        assert!(s.visible("Pair…"));
        s.hit("Pair…");
        s.draw();
        assert!(!s.visible("Start pairing"));
        s.hit("Pull requests");
        assert!(s.visible("Pair both windows to approve here. You can still approve on desktop."));
    }
}

#[test]
fn ceremony_sheet_opens_compares_and_escape_cancels() {
    let mut s = far_session(1198.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.signed_gate_open_for_test();
        shell.pairing.peer = Arc::new(Fake {
            code: Some("7F3A-9C14-2B8E-4D01 A5E2-6C90-18FB-3D4A".into()),
        });
    });
    s.hit("Pair…");
    s.draw();
    assert!(s.visible("Start pairing"));
    s.hit("Start pairing");
    s.draw();
    assert!(s.visible("Confirm match"));
    s.list_key("escape");
    s.draw();
    assert_eq!(state(&mut s), crate::pairing::State::Closed);
}

#[test]
fn unreachable_peer_reports_offline_and_retries_from_start() {
    let mut s = far_session(1198.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.signed_gate_open_for_test();
        shell.pairing.peer = Arc::new(Fake { code: None });
    });
    s.hit("Pair…");
    s.draw();
    s.hit("Start pairing");
    s.draw();
    assert_eq!(state(&mut s), crate::pairing::State::Failed);
    s.hit("Try again");
    s.draw();
    assert!(s.visible("Start pairing"));
}

fn state(s: &mut Session) -> crate::pairing::State {
    s.shell.update(&mut s.app, |shell, _| shell.pairing.state)
}
