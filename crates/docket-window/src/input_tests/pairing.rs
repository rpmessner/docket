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

    fn incoming(&self) -> Option<crate::pairing::Incoming> {
        None
    }
}

fn far_session(width: f32) -> Session {
    let mut s = Session::sized(width, 1040.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.restart_answers(s.dir.path());
        shell.machines.signed_pull_setup("desktop");
        shell.pairing.root = Some(s.dir.path().join("trust"));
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
        assert!(s.visible("PR approval is available on desktop."));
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

#[test]
fn compare_times_out_at_the_confirmation_window() {
    let mut s = far_session(1198.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.signed_gate_open_for_test();
        shell.pairing.peer = Arc::new(Fake {
            code: Some("7F3A-9C14-2B8E-4D01 A5E2-6C90-18FB-3D4A".into()),
        });
    });
    s.hit("Pair…");
    s.hit("Start pairing");
    s.draw();
    assert_eq!(state(&mut s), crate::pairing::State::Compare);
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .pairing
            .tick(std::time::Instant::now() + std::time::Duration::from_secs(121));
    });
    s.draw();
    assert_eq!(state(&mut s), crate::pairing::State::Expired);
    assert!(s.visible("Start again"));
}

#[test]
fn start_needs_at_least_one_checked_project() {
    let mut s = far_session(1198.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.signed_gate_open_for_test();
        shell.pairing.peer = Arc::new(Fake {
            code: Some("7F3A-9C14-2B8E-4D01 A5E2-6C90-18FB-3D4A".into()),
        });
    });
    s.hit("Pair…");
    s.draw();
    let projects = s
        .shell
        .update(&mut s.app, |shell, _| shell.pairing.projects.clone());
    assert!(!projects.is_empty(), "far fixture has tracked projects");
    for project in &projects {
        s.hit(&format!("Project {project}"));
    }
    s.draw();
    s.hit("Start pairing");
    s.draw();
    assert_eq!(state(&mut s), crate::pairing::State::Start);
    s.hit(&format!("Project {}", projects[0]));
    s.draw();
    s.hit("Start pairing");
    s.draw();
    assert_eq!(state(&mut s), crate::pairing::State::Compare);
}

fn themed_far_session(width: f32, appearance: docket_platform::Appearance) -> Session {
    let mut s = far_session(width);
    s.shell.update(&mut s.app, |shell, _| {
        if let Some(model) = shell.model.as_mut() {
            model.theme = crate::theme::Theme::default().resolve(Some(appearance));
        }
    });
    s.draw();
    s
}

/// Whole-window `Request::Shot` captures for the approved views (`docket-6wr`).
/// Set `DOCKET_6WR_SHOTS` to a folder; `DOCKET_6WR_SUFFIX` picks `before` or `after`.
#[test]
fn capture_pairing_evidence() {
    use docket_platform::Appearance::{Dark, Light};
    let Some(dir) = std::env::var_os("DOCKET_6WR_SHOTS") else {
        return;
    };
    let suffix = std::env::var("DOCKET_6WR_SUFFIX").unwrap_or_else(|_| "after".into());
    let dir = std::path::Path::new(&dir);
    std::fs::create_dir_all(dir).unwrap();
    let views: [(&str, f32, docket_platform::Appearance, &str); 6] = [
        ("start-1198-dark", 1198., Dark, "start"),
        ("compare-approving-1198-dark", 1198., Dark, "compare"),
        ("expired-658-light", 658., Light, "expired"),
        ("paired-1198-dark", 1198., Dark, "paired"),
        ("revocation-pending-658-dark", 658., Dark, "revocation"),
        ("unpair-confirm-1198-light", 1198., Light, "unpair"),
    ];
    for (view, width, appearance, step) in views {
        let mut s = themed_far_session(width, appearance);
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.signed_gate_open_for_test();
            shell.pairing.approving = "my_mac".into();
            shell.pairing.peer = Arc::new(Fake {
                code: Some("7F3A-9C14-2B8E-4D01 A5E2-6C90-18FB-3D4A".into()),
            });
        });
        s.draw();
        match step {
            "start" => {
                s.hit("Pair…");
            }
            "compare" => {
                s.hit("Pair…");
                s.hit("Start pairing");
            }
            "expired" => {
                s.hit("Pair…");
                s.hit("Start pairing");
                s.shell.update(&mut s.app, |shell, _| {
                    shell
                        .pairing
                        .tick(std::time::Instant::now() + std::time::Duration::from_secs(121));
                });
            }
            "paired" | "unpair" | "revocation" => {
                let state = match step {
                    "paired" => crate::pairing::State::Paired,
                    "unpair" => crate::pairing::State::UnpairConfirm,
                    _ => crate::pairing::State::RevocationPending,
                };
                s.shell.update(&mut s.app, |shell, _| {
                    shell.pairing.recording = "desktop".into();
                    shell.pairing.pair = Some(("transcript-6wr".into(), 1));
                    shell.pairing.state = state;
                });
            }
            _ => panic!("unknown capture step {step}"),
        }
        s.draw();
        let png = s.shell.update(&mut s.app, |shell, _| {
            let (reply, bytes) = shell.request(docket_wire::Request::Shot);
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        docket_platform::write_private_atomic(dir, &dir.join(format!("{suffix}-{view}.png")), &png)
            .unwrap();
    }
}

/// Peer that has a pairing request waiting from an approving window.
struct Inbox;

impl Peer for Inbox {
    fn begin(&self, _projects: &[String]) -> io::Result<String> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "not used"))
    }

    fn confirm(&self) -> io::Result<()> {
        Ok(())
    }

    fn revoke(&self, _transcript_id: &str, _epoch: u64) -> io::Result<()> {
        Err(io::Error::new(io::ErrorKind::TimedOut, "offline"))
    }

    fn incoming(&self) -> Option<crate::pairing::Incoming> {
        Some(crate::pairing::Incoming {
            approving: "my_mac".into(),
            projects: vec!["docket".into(), "skills".into(), "dotfiles".into()],
            code: "7F3A-9C14-2B8E-4D01 A5E2-6C90-18FB-3D4A".into(),
        })
    }
}

#[test]
fn pairing_button_on_local_opens_the_recording_comparison_and_escape_cancels() {
    let mut s = Session::sized(658., 1040.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.use_legacy_ui(true);
        shell.pairing.root = Some(s.dir.path().join("trust"));
        shell.pairing.peer = Arc::new(Inbox);
    });
    s.draw();
    assert!(s.visible("Pairing"));
    s.hit("Pairing");
    s.draw();
    assert_eq!(state(&mut s), crate::pairing::State::Compare);
    assert!(s.visible("Confirm match"));
    let role = s.shell.update(&mut s.app, |shell, _| shell.pairing.role);
    assert_eq!(role, docket_core::pull::signed::Direction::Recording);
    s.list_key("escape");
    s.draw();
    assert_eq!(state(&mut s), crate::pairing::State::Closed);
}

/// Pairing is first in the top bar's tab order: Shift-Tab from Local reaches it and Enter
/// opens the waiting request.
#[test]
fn pairing_button_opens_by_keyboard() {
    let mut s = Session::sized(658., 1040.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.pairing.root = Some(s.dir.path().join("trust"));
        shell.pairing.peer = Arc::new(Inbox);
        shell.machines.strip_fixture(&["studio"]);
    });
    s.draw();
    s.hit("Local machine");
    s.draw();
    s.list_key("shift-tab");
    s.draw();
    s.list_key("enter");
    s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    }));
    s.draw();
    assert_eq!(state(&mut s), crate::pairing::State::Compare);
}

/// Words while the bar has room to spare; the icon once a project waits behind "+N more".
#[test]
fn pairing_button_collapses_only_when_projects_overflow() {
    let mut s = Session::sized(1198., 826.);
    s.ask(None);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.machines.use_legacy_ui(true);
        cx.notify();
    });
    s.draw();
    assert!(s.visible("Pairing") && !s.visible("⇆"));
    assert_eq!(s.bounds("Pairing").size.width, gpui::px(68.));
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        let q = model.questions.remove(&s.dir.path().join("alpha")).unwrap();
        model.repos.clear();
        for i in 0..6 {
            let root = s.dir.path().join(format!("{i:0>40}"));
            std::fs::create_dir_all(root.join("tickets")).unwrap();
            model.add_repo(docket_core::Repository::load(&root).unwrap());
            model.questions.insert(root, q.clone());
        }
        shell.repo = 5;
        cx.notify();
    });
    s.draw();
    assert!(s.visible("⇆") && s.visible("+3 more need you"));
    // Geist lacks ⇆, so native fallback determines its advance. The inset hit
    // target includes the 14 px padding on each side, but not the borders.
    let glyph_width = s
        .app
        .update_window(s.handle.into(), |_, window, cx| {
            let glyph = "⇆";
            let style = gpui::TextStyle {
                font_family: crate::theme::font(cx).into(),
                font_weight: gpui::FontWeight::MEDIUM,
                ..gpui::TextStyle::default()
            };
            window
                .text_system()
                .shape_line(
                    glyph.into(),
                    gpui::px(12.5),
                    &[style.to_run(glyph.len())],
                    None,
                )
                .width
                .ceil()
        })
        .unwrap();
    assert_eq!(s.bounds("Pairing").size.width, glyph_width + gpui::px(28.));
}

#[test]
fn pairing_button_without_a_request_or_pairing_opens_nothing() {
    let mut s = Session::sized(658., 1040.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.use_legacy_ui(true);
        shell.pairing.root = Some(s.dir.path().join("trust"));
    });
    s.draw();
    s.hit("Pairing");
    s.draw();
    assert_eq!(state(&mut s), crate::pairing::State::Closed);
}

#[test]
fn compare_recording_capture_fixture_uses_the_recording_direction_copy() {
    // The approved recording picture: "Recording · this machine" and "confirm on this machine".
    let mut s = Session::sized(658., 1040.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.use_legacy_ui(true);
        shell.pairing.root = Some(s.dir.path().join("trust"));
        shell.pairing.peer = Arc::new(Inbox);
    });
    s.draw();
    s.hit("Pairing");
    s.draw();
    let text = s.shell.update(&mut s.app, |shell, _| {
        shell.pairing.approving.clone() + " / " + &shell.pairing.recording
    });
    assert_eq!(text, "my_mac / this machine");
}

/// Whole-window capture for the recording side (`compare-recording-658-light`).
/// Set `DOCKET_6WR_SHOTS` to a folder; `DOCKET_6WR_SUFFIX` picks `before` or `after`.
#[test]
fn capture_pairing_recording_evidence() {
    let Some(dir) = std::env::var_os("DOCKET_6WR_SHOTS") else {
        return;
    };
    let suffix = std::env::var("DOCKET_6WR_SUFFIX").unwrap_or_else(|_| "after".into());
    let dir = std::path::Path::new(&dir);
    std::fs::create_dir_all(dir).unwrap();
    let mut s = Session::sized(658., 1040.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.use_legacy_ui(true);
        if let Some(model) = shell.model.as_mut() {
            model.theme =
                crate::theme::Theme::default().resolve(Some(docket_platform::Appearance::Light));
        }
        shell.pairing.root = Some(s.dir.path().join("trust"));
        shell.pairing.peer = Arc::new(Inbox);
    });
    s.draw();
    s.hit("Pairing");
    s.shell.update(&mut s.app, |shell, _| {
        shell.pairing.fire(crate::pairing::Event::PeerConfirmed);
    });
    s.draw();
    let png = s.shell.update(&mut s.app, |shell, _| {
        let (reply, bytes) = shell.request(docket_wire::Request::Shot);
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    docket_platform::write_private_atomic(
        dir,
        &dir.join(format!("{suffix}-compare-recording-658-light.png")),
        &png,
    )
    .unwrap();
}
