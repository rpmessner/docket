mod fitted;
mod header_note;
mod linked;
mod order;
mod project_type;
mod recorded;
use super::{COMPLETE, Model, Session, Write, fs};
use crate::pulls::tests::{buttons, stub};

pub(super) fn fixture(width: u16, height: f32) -> Session {
    project(width, height, "docket-dnc", |_| {})
}

fn project(width: u16, height: f32, prefix: &str, setup: impl FnOnce(&std::path::Path)) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    let mut model = Model::default();
    fs::rename(root.join("tickets"), root.join("unused")).unwrap();
    fs::create_dir(root.join("tickets")).unwrap();
    for (i, subject) in [
        "Remember album selections across displays when a library is opened in another workspace",
        "Share photos with family members",
        "Search by place and date",
        "Print contact sheets",
        "Back up original photos",
        "Import from a camera",
    ]
    .iter()
    .enumerate()
    {
        let id = format!("{prefix}.{}", 37_usize.saturating_add(i));

        let text = COMPLETE
            .replace("test-1", &id)
            .replace("Read me", subject)
            .replace("type: task", "type: epic");
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        for (j, title) in [
            concat!(
                "Restore the last selection when a display is disconnected and the active library ",
                "returns to the main window after the user has switched to another workspace"
            ),
            "Keep the toolbar visible",
            "Show the source library",
            "Remember the last folder",
        ]
        .iter()
        .enumerate()
        {
            let key = format!("{id}.{}", 17_usize.saturating_add(j));
            let text = COMPLETE
                .replace("test-1", &key)
                .replace("Read me", title)
                .replace("parent: null", &format!("parent: {id}"));
            fs::File::create_new(root.join(format!("tickets/{key}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
    }
    setup(&root);
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    shell.model = Some(model);
    stub(dir.path(), "echo '[]'");
    let mut s = Session::with_shell(shell, dir, f32::from(width), height);
    if width == 658 {
        s.hit("Decisions");
    } else {
        s.shell.update(&mut s.app, |shell, _| {
            shell
                .set_split(Some(if width == 1198 { 48 } else { 90 }))
                .unwrap();
        });
        s.draw();
    }
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s.draw();
    s
}

#[test]
fn check_fill_continues_through_view_run() {
    use docket_platform::Appearance::{Dark, Light};
    for appearance in [Dark, Light] {
        let mut s = fixture(658, 820.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.model.as_mut().unwrap().theme = crate::theme::Theme::default()
                .resolve(Some(appearance))
                .pinned();
        });
        show(&mut s, &["failed"], false);
        let t = s.window_theme();
        let fill = match appearance {
            Dark => t.chrome,
            Light => t.background,
        };
        let png = s.shell.update(&mut s.app, |shell, _| shell.shot().unwrap());
        let frame = image::load_from_memory(&png).unwrap().into_rgba8();
        s.assert_frame_ink("Tests name", &frame, fill);
        // Cross both edges of the link above its text, but inside the row.
        let run = s.bounds("Tests run");
        let [_, red, green, blue] = fill.to_be_bytes();
        let scale = frame.width().checked_div(658).unwrap();
        let pixel = |p: gpui::Pixels| u32::from(p).saturating_mul(scale);
        let y = pixel(run.top()).saturating_add(3);
        for x in pixel(run.left()).saturating_sub(2)..pixel(run.right()).saturating_add(2) {
            assert_eq!(frame.get_pixel(x, y).0, [red, green, blue, 255], "x={x}");
        }
    }
}

pub(super) fn show(s: &mut Session, states: &[&str], long: bool) {
    s.shell.update(&mut s.app, |shell, cx| {
        buttons::seed(
            &mut shell.pulls,
            &s.dir.path().join("alpha"),
            states,
            long,
            cx.background_executor().now(),
        );
    });
    s.draw();
}
#[test]
fn carried_approval_is_receipted_at_the_new_head() {
    let mut s = fixture(658, 980.);
    s.shell.update(&mut s.app, |shell, cx| {
        buttons::carried(
            &mut shell.pulls,
            &s.dir.path().join("alpha"),
            cx.background_executor().now(),
        );
    });
    s.draw();
    assert!(
        s.visible("Approved"),
        "carry should show Approved in the status pill"
    );
    assert!(s.visible("Nothing waiting") && !s.visible("Approve"));
    assert!(!s.visible("Approved at an earlier version · changed since you approved"));
    assert!(
        s.bounds("Approval carried from 7b4c1e2").top() >= s.bounds("Approved on Local").bottom()
    );
}

#[test]
fn open_blocker_is_below_status_without_disabling_approve() {
    let mut s = fixture(658, 980.);
    s.shell.update(&mut s.app, |shell, cx| {
        buttons::blocked(
            &mut shell.pulls,
            &s.dir.path().join("alpha"),
            cx.background_executor().now(),
        );
    });
    s.draw();
    assert!(
        s.visible("Merge blocked by ticket harbor-21"),
        "open blocker should be named"
    );
    assert!(s.visible("Approve"));
    let blocker = s.bounds("Merge blocked by ticket harbor-21");
    assert!(s.bounds("pull metadata").bottom() <= blocker.top());
    assert!(blocker.bottom() <= s.bounds("Approve").top());
    assert!(!s.visible("Send back is available only for blockers"));
}

#[test]
fn release_pull_is_managed_on_github_under_other_targets() {
    let mut s = fixture(658, 980.);
    s.shell.update(&mut s.app, |shell, cx| {
        buttons::release(
            &mut shell.pulls,
            &s.dir.path().join("alpha"),
            cx.background_executor().now(),
        );
    });
    s.draw();
    assert!(
        s.visible("Other target branches (1)"),
        "declared release belongs under other targets"
    );
    assert!(s.bounds("Other target branches (1)").bottom() <= s.bounds("Managed on GitHub").top());
    assert!(s.visible("Release branch"));
    assert!(!s.visible("Approve") && !s.visible("send slot"));
    assert!(s.visible("Nothing waiting"));
}

#[test]
fn first_read_and_remote_have_no_local_actions() {
    let mut s = fixture(658, 800.);
    show(&mut s, &[], false);
    assert!(!s.visible("Refresh") && !s.visible("pull row") && !s.visible("Approve"));
    let mut s = Session::sized(658., 900.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.restart_answers(s.dir.path());
        shell.machines.fixture("list", vec![]);
    });
    s.draw();
    s.hit("work_mac");
    s.shell
        .update(&mut s.app, |shell, _| shell.machines.pull_fixture(true));
    s.draw();
    s.hit("Pull requests");
    s.draw();
    assert!(s.visible("Send back") && !s.visible("Approve") && !s.visible("approval slot"));
}

fn check_labels(s: &mut Session, state: &str) {
    let (approval, extra) = match state {
        "approved" | "quiet" => ("Approved on Local", 20.),
        "checking" => ("Checking…", 0.),
        "trying" => ("Loading…", 0.),
        "saving" => ("Saving…", 0.),
        _ => ("Approve on Local", 0.),
    };
    let (send, icon) = match state {
        "sending" | "telling" => ("Sending…", 0.),
        "retry" => ("Send again", 0.),
        "failed" | "conflict" | "missing" | "error" => ("Send back", 19.),
        _ => ("Send back", 0.),
    };
    for (slot, text, space) in [
        ("approval slot", approval, extra),
        ("send slot", send, icon),
    ] {
        let cell = s.bounds(slot);
        let width = s
            .app
            .update_window(s.handle.into(), |_, w, cx| {
                let style = gpui::TextStyle {
                    font_family: crate::theme::font(cx).into(),
                    font_weight: gpui::FontWeight::MEDIUM,
                    ..gpui::TextStyle::default()
                };
                w.text_system()
                    .shape_line(
                        text.into(),
                        gpui::px(13.),
                        &[style.to_run(text.len())],
                        None,
                    )
                    .width
            })
            .unwrap();
        assert!(
            u32::from(width.ceil()).saturating_add(u32::from(gpui::px(space)))
                <= u32::from(cell.size.width),
            "{state}: {text} {width:?} + {space} in {cell:?}"
        );
    }
}

fn check_ticket_before_send(
    s: &mut Session,
    card: gpui::Bounds<gpui::Pixels>,
    send: gpui::Bounds<gpui::Pixels>,
) {
    let ticket = s.bounds("pull ticket");
    assert!(
        ticket.left() >= card.left()
            && ticket.right() <= card.right()
            && (ticket.bottom() <= send.top() || ticket.right() <= send.left())
    );
}

fn check_reason_layout(s: &mut Session) {
    let card = s.bounds("measured pull");
    let field = s.bounds("editor field");
    let send = s.bounds("send slot");
    let note = s.bounds("pull reason");
    let approve = s.bounds("approval slot");
    assert!(note.bottom() <= field.top());
    assert_eq!(
        u32::from(field.bottom()),
        u32::from(send.bottom()).saturating_add(2)
    );
    assert!(field.left() >= card.left() && send.right() <= card.right());
    assert_eq!(
        u32::from(send.left()).saturating_sub(u32::from(field.right())),
        10
    );
    assert_eq!(send.right(), approve.right());
}

fn check_disabled_approval(s: &mut Session, root: &std::path::Path, state: &str) {
    let approvals = |s: &mut Session| {
        s.shell.update(&mut s.app, |shell, _| {
            buttons::approvals(&shell.pulls, root)
        })
    };
    let before = approvals(s);
    s.hit("approval slot");
    s.list_key("enter");
    s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    }));
    s.draw();
    assert!(s.visible("pull row"), "{state}");
    assert_eq!(approvals(s), before, "{state}");
}

#[test]
fn stationary_actions_and_guarded_approval() {
    for width in [1000, 658, 1198] {
        let mut s = fixture(width, 1100.);
        let root = s.dir.path().join("alpha");
        let mut reference = None;
        let mut ready_y = None;
        for state in [
            "checking",
            "ready",
            "saving",
            "approved",
            "quiet",
            "conflict",
            "failed",
            "sending",
            "telling",
            "retry",
            "error",
            "missing",
            "unsaved",
            "download",
            "outside",
            "trying",
            "unavailable",
            "draft",
            "pending",
            "loading",
        ] {
            show(&mut s, &[state], true);
            let title = s.bounds("pull title slot");
            assert!(title.bottom() <= s.bounds("pull metadata").top());
            let card = s.bounds("measured pull");
            let send = s.bounds("send slot");
            let approve = s.bounds("approval slot");
            let note = s.bounds("pull reason");
            check_labels(&mut s, state);
            if matches!(
                state,
                "checking" | "ready" | "saving" | "approved" | "quiet" | "unsaved"
            ) {
                let panel = s.bounds("evidence panel");
                assert!(panel.bottom() <= send.top());
                assert!(title.left() >= card.left() && title.right() <= card.right());
                assert_eq!(
                    *ready_y.get_or_insert(send.top()),
                    send.top(),
                    "{width} {state}"
                );
            }
            check_ticket_before_send(&mut s, card, send);
            // `hit!` measures inside the borders. All slots stay 32px tall, but raised
            // keys have a 3px bottom edge and unavailable keys and receipts have 1px.
            for interior in [send, approve] {
                assert!([gpui::px(28.), gpui::px(30.)].contains(&interior.size.height));
            }
            assert!(approve.bottom() <= note.top() && note.bottom() <= card.bottom());
            assert_eq!(note.size.height, gpui::px(18.));
            if matches!(
                state,
                "failed" | "conflict" | "missing" | "download" | "outside" | "error"
            ) {
                check_reason_layout(&mut s);
            } else {
                assert!(
                    send.left() >= card.left()
                        && send.right() < approve.left()
                        && approve.right() <= card.right(),
                    "{state} {send:?} {approve:?} {card:?}"
                );
                assert_eq!(send.top(), approve.top());
                let geometry = (
                    send.left(),
                    send.size.width,
                    approve.left(),
                    approve.size.width,
                    note.size,
                    note.top() - send.top(),
                    card.bottom() - note.bottom(),
                );
                assert_eq!(
                    *reference.get_or_insert(geometry),
                    geometry,
                    "{state} at {width}"
                );
            }
            let enabled = matches!(state, "ready" | "loading" | "unsaved" | "draft" | "pending");
            assert_eq!(s.visible("Approve"), enabled, "{state}");
            if !enabled {
                check_disabled_approval(&mut s, &root, state);
            }
        }
    }
}

#[test]
fn delivered_receipt_sits_above_pictures_and_explains_disabled_approval() {
    for width in [658, 1198] {
        let mut s = fixture(width, 900.);
        show(&mut s, &["sent"], false);
        assert!(s.bounds("pull metadata").bottom() <= s.bounds("send-back receipt").top());
        assert!(s.bounds("send-back receipt").bottom() <= s.bounds("evidence panel").top());
        let approve = s.bounds("approval slot");
        for label in ["Already sent back", "Needs new commit"] {
            let note = s.bounds(label);
            assert!(note.right() < approve.left());
            assert!(note.top() >= approve.top() && note.bottom() <= approve.bottom());
        }
        assert!(!s.visible("send slot") && !s.visible("Approve"));
    }
}

#[test]
fn owner_unfixable_picture_offers_send_back() {
    if !super::wake::isolated_case(
        "pull_buttons::owner_unfixable_picture_offers_send_back",
        "input_tests::pull_buttons::owner_unfixable_picture_offers_send_back",
    ) {
        return;
    }
    let mut s = fixture(1000, 900.);
    let root = s.dir.path().join("alpha");
    show(&mut s, &["outside"], false);
    assert!(!s.visible("Approve"));
    assert!(s.visible("Send back"));
    s.reveal_work_target("send slot");
    s.hit("Send back");
    s.draw();
    let (url, head) = s
        .shell
        .read_with(&s.app, |shell, _| buttons::first_key(&shell.pulls, &root));
    let saved = docket_core::pull::sent_back::read(&url, &head).unwrap();
    assert!(saved.is_some());
}

#[test]
fn picture_still_loading_has_no_send_back() {
    let mut s = fixture(1000, 900.);
    show(&mut s, &["trying"], false);
    assert!(s.visible("Loading…"));
    assert!(!s.visible("Send back"));
}

#[test]
fn kit_busy_buttons_override_labels_and_stop_motion() {
    let mut s = fixture(1000, 900.);
    for (state, slot, label) in [
        ("saving", "approval slot", "Saving…"),
        ("sending", "send slot", "Sending…"),
        ("checking", "approval slot", "Checking…"),
        ("trying", "approval slot", "Loading…"),
    ] {
        for reduced in [false, true] {
            s.app.update(|cx| cx.set_reduce_motion(reduced));
            show(&mut s, &[state], false);
            let button = s.bounds(slot);
            let edge = s.bounds(if reduced {
                "static edge"
            } else {
                "moving edge"
            });
            assert!(button.contains(&edge.center()) && edge.bottom() <= button.bottom());
            assert!(s.visible(label));
            s.app.advance_clock(std::time::Duration::from_millis(400));
            s.draw();
            let next = s.bounds(if reduced {
                "static edge"
            } else {
                "moving edge"
            });
            assert_eq!(edge.left() == next.left(), reduced);
            s.hit(slot);
            s.draw();
            assert!(s.visible("pull row"));
            assert!(!s.visible("Approve") && !s.visible("Send back for a fix"));
        }
    }
}

#[test]
fn grouped_command() {
    let command = "album preview --library coast --album summer --display external --restore-selection --compare-originals --show-captions --sort capture-time --limit 1200 --demos";
    assert_eq!(command.len(), 160);
    for width in [1000, 658, 1198] {
        let mut s = fixture(width, 1400.);
        let root = s.dir.path().join("alpha");
        s.shell.update(&mut s.app, |shell, _| {
            use docket_core::steps::{Details, Instruction, OwnerStep, State};
            let step = OwnerStep {
                id: "album".into(),
                repo: "alpha".into(),
                ticket: Some("docket-dnc.37.17".into()),
                instruction: buttons::title(),
                then: "Compare the selections.".into(),
                copy: None,
                evidence: vec![],
                result: None,
                asked_by: "t17".into(),
                created: "2026-12-15T15:00:00Z".into(),
                state: State::Open,
                reason: None,
                resolved: None,
                remote_id: None,
                details: Some(Details {
                    actions: vec![Instruction {
                        action: "Preview the album".into(),
                        run: Some(command.into()),
                        expect: "Summer".into(),
                        ..Instruction::default()
                    }],
                    ..Details::default()
                }),
            };
            shell.model.as_mut().unwrap().steps.insert(root, vec![step]);
            shell.desk.decision = crate::State::Steps;
        });
        s.draw();
        s.hit("Show actions album");
        let ticket = s.bounds("album link docket-dnc.37.17");
        let title = buttons::title();
        assert_eq!(title.len(), 160);
        for (i, _) in title.char_indices() {
            let point = s.text_at(&title, i);
            assert!(point.x < ticket.left());
        }
        let copy = s.bounds("Copy album-1");
        assert!(copy.right() <= gpui::px(f32::from(width)));
        let area = s.bounds("command album-1");
        assert!(copy.right() <= area.right() && copy.bottom() <= area.bottom());
        for argument in command.split_inclusive(' ') {
            let left = s.text_at(argument, 0);
            let right = s.text_at(argument, argument.trim_end().len());
            assert!(left.x >= area.left() && right.y < area.bottom());
            assert_eq!(left.y, right.y, "{width} {argument}");
            assert!(
                right.x < copy.left(),
                "{width} {argument} {right:?} {copy:?}"
            );
        }
        if width == 658 {
            // From the expanded heading, Tab passes the ticket link, then Copy.
            s.list_key("tab");
            s.list_key("tab");
            s.list_key("space");
            s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse("space").unwrap(),
            }));
            s.draw();
        } else {
            s.hit("Copy album-1");
        }
        assert_eq!(s.bounds("Copied"), copy);
        assert_eq!(s.clipboard().as_deref(), Some(command));
        let start = s.text_at("album ", 0);
        let end = s.text_at("--demos", "--demos".len());
        s.select_text(start, end);
        assert_eq!(s.copied().as_deref(), Some(command));
    }
}
#[test]
fn capture_pull_buttons() {
    let Some(out) = std::env::var_os("DOCKET_PULL_SHOTS") else {
        return;
    };
    for width in [658, 1198] {
        let mut s = fixture(width, 1540.);
        show(
            &mut s,
            &["checking", "ready", "saving", "approved", "conflict"],
            false,
        );
        // Match the UI shot command: don't reuse Board focus handles in the snapshot window.
        s.shell.update(&mut s.app, |shell, cx| {
            shell.graph.capture_motion = Some(cx.reduce_motion());
        });
        s.save_offscreen_fixture(&out, &width.to_string());
    }
}
