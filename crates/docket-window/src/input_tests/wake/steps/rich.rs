use super::super::{Model, install, step_tickets, stub};
use super::{Session, Steps, capture, isolated, type_reason};
use docket_core::steps::{Details, Extras, Instruction};
use std::{fs, io::Write, path::Path};

const CHART: &str = "https://github.com/demo/alpha/blob/0123456789abcdef0123456789abcdef01234567/test-1.1/demo/chart.png?raw=true";
const ACTIONS: [(&str, &str, &str); 5] = [
    (
        "Find the demo album",
        "album list --demo",
        "Coast · 12 photos",
    ),
    (
        "Check the originals",
        "album check coast",
        "12 ready, 0 missing",
    ),
    (
        "Build the thumbnails",
        "album preview coast --size 320",
        "12 thumbnails created",
    ),
    (
        "Check the cover",
        "album cover coast",
        "Pier.jpg · 320 × 320",
    ),
    (
        "Read the export total",
        "album stats coast",
        "12 originals, 12 previews",
    ),
];
fn fixture(width: f32, height: f32, pictures: Vec<String>) -> (Session, Steps) {
    let s = Session::sized(width, height);
    let dir = s.dir.path();
    let root = dir.join("alpha");
    step_tickets(&root);
    let steps = Steps::open(&root).unwrap();
    let add = |ticket: &str, title: &str, then: &str, details: Details| {
        let evidence = if details.actions.is_empty() {
            vec![]
        } else {
            vec!["docs/export.md".into()]
        };
        steps
            .create_with_details(
                Some(ticket),
                title,
                then,
                None,
                "t99",
                Extras {
                    details: Some(details),
                    evidence,
                },
            )
            .unwrap();
    };
    add(
        "test-2",
        "Choose a cover for the spring album.",
        "I’ll check the crop.",
        Details::default(),
    );
    let mut album = Details {
        actions: ACTIONS
            .iter()
            .map(|&(title, cmd, result)| Instruction {
                action: title.into(),
                run: Some(cmd.into()),
                expect: result.into(),
                ..Instruction::default()
            })
            .collect(),
        report: Some("Add the export total to your result.".into()),
        ..Details::default()
    };
    album.context.notes.push("Run in the demo folder.".into());
    album
        .context
        .warnings
        .push("Preview replaces the demo thumbnails.".into());
    add(
        "test-5",
        "Verify the Coast album export",
        "I’ll compare the totals before publishing.",
        album,
    );
    let mut chart = Details::default();
    let chart_missing = pictures.iter().any(|url| url.contains("retry.png"));
    chart.context.images = pictures;
    chart
        .context
        .notes
        .push("12 bars, tallest on the right.".into());
    add(
        "test-1.1",
        "Compare the import chart with this sample.",
        "I’ll verify the chart scale.",
        chart,
    );
    add(
        "test-6",
        "Open Coast in Photos.",
        "I’ll check the sync time.",
        Details {
            machine: Some("work_mac".into()),
            ..Details::default()
        },
    );
    chart_image(dir);
    if chart_missing {
        fs::rename(dir.join("chart.png"), dir.join("offline.png")).unwrap();
    }
    show_steps(s, steps)
}

fn show_steps(mut s: Session, steps: Steps) -> (Session, Steps) {
    let root = s.dir.path().join("alpha");
    let config = docket_platform::window_config().unwrap();
    assert!(config.starts_with(std::env::temp_dir()));
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::File::create(&config)
        .unwrap()
        .write_all(format!("repos = [{root:?}]\n").as_bytes())
        .unwrap();
    install(&mut s, Model::read(&config));
    s.hit("Backlog tab");
    s.hit("needs you alpha");
    s.hit("Your steps");
    s.draw();
    (s, steps)
}

fn assert_pixel(s: &mut Session, target: &str, up: u16, color: u32) {
    let center = s.bounds(target).center();
    let frame = docket_platform::headless_frame(&mut s.app, s.handle.into()).unwrap();
    let [_, r, g, b] = color.to_be_bytes();
    let scale = s
        .app
        .update_window(s.handle.into(), |_, w, _| w.scale_factor())
        .unwrap();
    let offset = u32::from(gpui::px(f32::from(up)).scale(scale));
    let sample = u32::from(center.y.scale(scale))
        .checked_sub(offset)
        .unwrap();
    let pixel = frame.get_pixel(center.x.scale(scale).into(), sample);
    assert_eq!(pixel.0, [r, g, b, 255], "{target} at {up}px above center");
}

fn checkbox_fixture(width: f32) -> (Session, Steps, [docket_core::steps::OwnerStep; 5]) {
    use docket_core::{Role, steps::Action};
    let app = gpui::HeadlessAppContext::with_platform(
        docket_platform::headless_text_system(),
        std::sync::Arc::new(()),
        docket_platform::current_headless_renderer,
    );
    let (shell, dir) = Session::fixture_shell();
    let s = Session::with_app(app, shell, dir, width, 1150.);
    let root = s.dir.path().join("alpha");
    step_tickets(&root);
    let store = Steps::open(&root).unwrap();
    let add = |text| {
        store
            .create(None, text, "I’ll check the result.", None, "t99")
            .unwrap()
    };
    let plain = add("Move the calendar redesign to Backlog.");
    let report = add("Open the weekly report and choose Export as PDF.");
    let rich = store
        .create_with_details(
            None,
            "Check the invitation on a second device.",
            "I’ll check the invitation log.",
            None,
            "t99",
            Extras {
                details: Some(Details {
                    actions: [
                        (
                            "Send a project invite to your test account.",
                            "Invitation sent.",
                        ),
                        ("Open the email on your phone.", "Accept is available."),
                        (
                            "Accept the invite and check that the project opens.",
                            "The calendar loads.",
                        ),
                    ]
                    .into_iter()
                    .map(|(action, expect)| Instruction {
                        action: action.into(),
                        expect: expect.into(),
                        ..Instruction::default()
                    })
                    .collect(),
                    ..Details::default()
                }),
                evidence: vec![],
            },
        )
        .unwrap();
    let done = add("Confirm the new billing address.");
    store
        .respond(&done, Action::Done(None), Role::Owner)
        .unwrap();
    let blocked = add("Open the staging site.");
    store
        .respond(&blocked, Action::CannotDo("No access."), Role::Owner)
        .unwrap();
    let (s, store) = show_steps(s, store);
    (s, store, [plain, report, rich, done, blocked])
}

#[test]
fn step_disclosure_keyboard() {
    if !isolated("steps::rich::step_disclosure_keyboard") {
        return;
    }
    let (mut s, store, [_, _, rich, _, _]) = checkbox_fixture(658.);
    let saved = store.list().unwrap();
    assert!(s.visible(&format!("Show actions {}", rich.id)));
    // Each of the two preceding cards has a checkbox and three actions.
    for _ in 0..10 {
        s.list_key("tab");
    }
    s.list_key("space");
    s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("space").unwrap(),
    }));
    s.draw();
    assert!(s.visible(&format!("Hide actions {}", rich.id)));
    assert_eq!(store.list().unwrap(), saved);
}

#[test]
fn step_checkbox_collapsed() {
    if !isolated("steps::rich::step_checkbox_collapsed") {
        return;
    }
    let (mut s, store, [plain, _, rich, _, _]) = checkbox_fixture(658.);
    s.hit(&format!("Add result {}", plain.id));
    assert!(!s.visible(&format!("Mark done: {}", plain.instruction)));
    s.hit("Cancel");
    s.hit(&format!("Mark done: {}", rich.instruction));
    s.draw();
    let saved = store.list().unwrap();
    assert_eq!(
        saved.iter().find(|row| row.id == rich.id).unwrap().state,
        docket_core::steps::State::Done
    );
    assert!(!s.visible(&format!("Show actions {}", rich.id)));
}

#[test]
fn step_checkbox() {
    use docket_core::steps::State;
    if !isolated("steps::rich::step_checkbox") {
        return;
    }
    for width in [658., 1198.] {
        let (mut s, store, [plain, report, rich, done, blocked]) = checkbox_fixture(width);
        s.hit(&format!("Show actions {}", rich.id));
        s.hit("Show done (2)");
        // History now takes keyboard focus. Start the traversal from the pane.
        s.hit(&format!("Instruction {}", plain.id));
        for step in [&plain, &report] {
            assert_eq!(
                s.bounds(&format!("Follow-up {}", step.id)).left(),
                s.bounds(&format!("Instruction {}", step.id)).left()
            );
        }
        assert_eq!(
            s.bounds(&format!("Action count {}", rich.id)).left(),
            s.bounds(&format!("Hide actions {}", rich.id)).left()
        );
        capture(&mut s, width, "checkbox");
        s.assert_ink(&format!("history {}", blocked.id), |t| t.colors[2]);
        assert!(!s.visible(&format!("Mark done: {}", done.instruction)));
        let t = s.window_theme();
        let first = format!("Mark done: {}", plain.instruction);
        assert_pixel(&mut s, &first, 9, t.needs_you);
        assert_pixel(&mut s, &first, 0, t.well);
        let position = s.bounds(&first).center();
        s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position,
            ..Default::default()
        }));
        s.draw();
        assert_pixel(&mut s, &first, 0, t.wash(t.needs_you, 20));
        for step in [&rich, &report, &plain] {
            let target = format!("Mark done: {}", step.instruction);
            if step.id == plain.id {
                s.hit(&target);
            } else {
                // In split mode the divider and ticket pane also have tab stops.
                if s.visible("Divider") {
                    for _ in 0..5 {
                        s.list_key("tab");
                    }
                }
                // A failed result adds a disclosure before the open steps.
                if s.visible(&format!("Expand result {}", rich.id)) {
                    s.list_key("tab");
                }
                s.list_key("tab");
                for row in [&plain, &report] {
                    if row.id == step.id {
                        break;
                    }
                    assert_pixel(
                        &mut s,
                        &format!("Mark done: {}", row.instruction),
                        14,
                        t.accent,
                    );
                    for button in ["Done", "Add result", "Cannot do"] {
                        s.list_key("tab");
                        let label = format!("{button} {}", row.id);
                        // The 3px bottom border puts the measured center 1px above the slot center.
                        assert_pixel(&mut s, &label, 15, t.foreground);
                        assert_pixel(&mut s, &label, 16, t.accent);
                    }
                    s.list_key("tab");
                }
                assert_pixel(&mut s, &target, 14, t.accent);
                let key = if step.id == rich.id { "space" } else { "enter" };
                s.list_key(key);
                s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                    keystroke: gpui::Keystroke::parse(key).unwrap(),
                }));
            }
            s.draw();
            let saved = store
                .list()
                .unwrap()
                .into_iter()
                .find(|row| row.id == step.id)
                .unwrap();
            assert_eq!(saved.state, State::Done, "{width} {}", step.instruction);
            assert_eq!(saved.result, None);
            assert!(!s.visible(&target));
        }
    }
}

const LONG_INTRO: &str = "Use the sample archive from the training folder for this check. Keep the originals untouched, put the exported files in a new folder, and confirm that both pages open before you share the result.";
const SHORT_INTRO: &str = "Use the sample archive.";

fn intro_details(note: &str) -> Details {
    let mut details = Details {
        actions: vec![Instruction {
            action: "Open the exported report".into(),
            expect: "Both pages open.".into(),
            ..Instruction::default()
        }],
        ..Details::default()
    };
    details.context.notes.push(note.into());
    details
}

fn assert_intro(s: &mut Session, id: &str, note: &str) {
    use crate::input_tests::TextTargets;
    let card = s.bounds(&format!("Rich step {id}"));
    let count = s.bounds(&format!("Action count {id}"));
    s.app.update(|cx| {
        let layout = cx.global::<TextTargets>().0.get(note).unwrap();
        let start = layout.position_for_index(0).unwrap();
        let end = layout.position_for_index(note.len()).unwrap();
        for i in note.char_indices().map(|(i, _)| i).chain([note.len()]) {
            let point = layout.position_for_index(i).unwrap();
            assert!(
                card.contains(&point),
                "Intro note at {point:?} extends outside the card {card:?} (byte {i})"
            );
        }
        assert!(layout.bounds().bottom() < card.bottom());
        if note == LONG_INTRO {
            assert!(end.y > start.y, "The long intro note should wrap");
        } else {
            assert_eq!(start.y, end.y);
            assert!(start.x > count.left() && start.y < count.bottom());
            assert!(layout.bounds().bottom() <= count.bottom());
        }
    });
}

#[test]
fn local_step_intro_wraps_inside_card() {
    if !isolated("steps::rich::local_step_intro_wraps_inside_card") {
        return;
    }
    for width in [658., 1198.] {
        for note in [LONG_INTRO, SHORT_INTRO] {
            let s = Session::sized(width, 800.);
            let root = s.dir.path().join("alpha");
            step_tickets(&root);
            let store = Steps::open(&root).unwrap();
            let step = store
                .create_with_details(
                    Some("test-1"),
                    "Verify the sample export",
                    "I’ll publish the report.",
                    None,
                    "t99",
                    Extras {
                        details: Some(intro_details(note)),
                        evidence: vec![],
                    },
                )
                .unwrap();
            let (mut s, _) = show_steps(s, store);
            s.hit(&format!("Show actions {}", step.id));
            assert_intro(&mut s, &step.id, note);
        }
    }
}

#[test]
fn remote_step_intro_wraps_inside_card() {
    if !isolated("steps::rich::remote_step_intro_wraps_inside_card") {
        return;
    }
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 800.);
        let mut step = crate::input_tests::machines::example_step();
        step.details = Some(intro_details(LONG_INTRO));
        // Remote steps use the rich card when evidence supplies a gallery.
        step.evidence.push(CHART.into());
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(s.dir.path());
            shell.machines.fixture("list", vec![]);
        });
        s.draw();
        s.hit("work_mac");
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.step_fixture(Some(&step), None);
        });
        s.draw();
        s.hit("Your steps");
        s.hit("Project picker");
        s.hit("Choose alpha");
        assert_intro(&mut s, &step.id, LONG_INTRO);
    }
}

fn chart_image(dir: &Path) {
    let mut pixels = image::RgbImage::from_pixel(144, 68, image::Rgb([30, 30, 46]));
    for (x, h) in (8_u32..)
        .step_by(11)
        .zip([8, 14, 21, 17, 26, 22, 35, 29, 42, 36, 48, 52])
    {
        for i in (x..).take(7) {
            for y in 60_u32.saturating_sub(h)..60 {
                pixels.put_pixel(i, y, image::Rgb([137, 180, 250]));
            }
        }
    }
    pixels.save(dir.join("chart.png")).unwrap();
    stub(
        dir,
        &format!(
            "if [ \"$1\" = api ]; then exec /bin/cat '{}/chart.png'; fi\necho '[]'",
            dir.display()
        ),
    );
}
#[test]
fn picture_retry() {
    if !isolated("steps::rich::picture_retry") {
        return;
    }
    let url = CHART.replace("chart.png", "retry.png");
    let (mut s, _) = fixture(658., 1100., vec![url.clone()]);
    s.draw();
    assert!(!s.visible("View image"));
    fs::rename(
        s.dir.path().join("offline.png"),
        s.dir.path().join("chart.png"),
    )
    .unwrap();
    s.hit("Retry");
    s.draw();
    s.hit("View image");
    assert_eq!(s.state().viewer.as_deref(), Some(url.as_str()));
}
#[test]
fn far_step_pictures() {
    if !isolated("steps::rich::far_step_pictures") {
        return;
    }
    for width in [658_u16, 1198] {
        let (mut s, store) = fixture(f32::from(width), 1000., vec![CHART.into()]);
        let rows = store.list().unwrap();
        let step = rows
            .iter()
            .find(|step| {
                step.details
                    .as_ref()
                    .is_some_and(|d| d.images().any(|url| url == CHART))
            })
            .unwrap();
        s.draw();
        if let Some(dir) = std::env::var_os("DOCKET_STEP_SHOTS") {
            s.save_offscreen_fixture(dir, &format!("{width}-local-step"));
        }
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.fixture("list", vec![]);
        });
        s.draw();
        s.hit("work_mac");
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.image_fixture.insert(
                CHART.into(),
                fs::read(s.dir.path().join("chart.png")).unwrap(),
            );
            shell.machines.step_fixture(Some(step), None);
        });
        s.draw();
        s.hit("Your steps");
        s.hit("Project picker");
        s.hit("Choose alpha");
        s.draw();
        if let Some(dir) = std::env::var_os("DOCKET_STEP_SHOTS") {
            s.save_offscreen_fixture(dir, &format!("{width}-far-step"));
        }
        assert!(s.visible("View image 1"));
        s.check_selectable(&step.instruction, "Compare the import");
        s.hit("View image 1");
        s.list_key("escape");
        assert!(s.visible("Done"));
        assert_eq!(store.list().unwrap(), rows);
    }
}

#[test]
fn picture_order() {
    if !isolated("steps::rich::picture_order") {
        return;
    }
    let second = CHART.replace("chart.png", "cover.png");
    let (mut s, store) = fixture(658., 1000., vec![CHART.into(), second.clone()]);
    let rows = store.list().unwrap();
    s.draw();
    let left = s.bounds("View image 1");
    let right = s.bounds("View image 2");
    assert_eq!(left.top(), right.top());
    assert!(left.right() <= right.left());
    s.hit("View image 1");
    assert_eq!(s.state().viewer.as_deref(), Some(CHART));
    s.list_key("right");
    assert_eq!(s.state().viewer.as_deref(), Some(second.as_str()));
    s.list_key("escape");
    s.hit("View image 2");
    assert_eq!(s.state().viewer.as_deref(), Some(second.as_str()));
    assert_eq!(store.list().unwrap(), rows);
}
#[test]
fn inline_actions() {
    if !isolated("steps::rich::inline_actions") {
        return;
    }
    for width in [658., 1198.] {
        let (mut s, store) = fixture(width, 810., vec![CHART.into()]);
        let rows = store.list().unwrap();
        let id = &rows[1].id;
        capture(&mut s, width, "rich-rest");
        let ticket = rows[1].ticket.as_deref().unwrap();
        s.hit(&format!("{id} link {ticket}"));
        s.bounds("reader footer");
        assert_eq!(s.state().selection.as_deref(), Some(ticket));
        s.hit("Close");
        s.assert_desk_count(8);
        assert!(!s.visible(&format!("Done {id}")));
        s.hit(&format!("Show actions {id}"));
        s.hit(&format!("Hide actions {id}"));
        s.hit("View image");
        assert_eq!(s.state().viewer.as_deref(), Some(CHART));
        s.list_key("escape");
        assert_eq!(s.state().decisions, "Steps");
        assert_eq!(store.list().unwrap(), rows);
        let (mut s, store) = fixture(width, 1420., vec![CHART.into()]);
        let rows = store.list().unwrap();
        let id = &rows[1].id;
        s.hit(&format!("Show actions {id}"));
        capture(&mut s, width, "rich-open");
        for (n, (_, cmd, result)) in (1..).zip(ACTIONS) {
            s.text_at(result, 0);
            s.hit(&format!("Copy {id}-{n}"));
            assert_eq!(
                s.app
                    .update(|cx| docket_platform::paste_item(cx).and_then(|i| i.text()))
                    .as_deref(),
                Some(cmd)
            );
            assert_eq!(store.list().unwrap(), rows);
        }
        s.hit(&format!("Cannot do {id}"));
        type_reason(&mut s, "No export");
        s.hit("Cancel");
        s.hit(&format!("Add result {id}"));
        type_reason(&mut s, "12 previews");
        s.hit("Done & send");
        s.draw();
        assert_eq!(
            store.list().unwrap()[1].result.as_deref(),
            Some("12 previews")
        );
        s.hit(&format!("Done {}", rows[0].id));
        s.draw();
        s.assert_desk_count(6);
    }
}
