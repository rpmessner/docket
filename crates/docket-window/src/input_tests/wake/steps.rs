mod rich;
use super::{Session, isolated, messages, step_fixture};
use docket_core::steps::{State, Steps};
use gpui::EntityInputHandler;
use std::{env, fs, io::Write};

fn capture(s: &mut Session, width: f32, name: &str) {
    if let Some(dir) = env::var_os("DOCKET_STEP_SHOTS") {
        s.save_offscreen_fixture(dir, &format!("steps-final-{name}-{width}"));
    }
}
fn open(width: f32) -> (Session, Steps) {
    let mut s = Session::sized(width, 1000.);
    step_fixture(&mut s);
    let store = Steps::open(&s.dir.path().join("alpha")).unwrap();
    s.hit("Backlog tab");
    s.hit("needs you alpha");
    s.hit("Your steps");
    assert_eq!(s.state().decisions, "Steps");
    (s, store)
}
fn type_reason(s: &mut Session, text: &str) {
    let field = s
        .shell
        .update(&mut s.app, |shell, _| shell.steps.editor.clone().unwrap());
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            field.update(cx, |input, cx| {
                assert!(input.focus.is_focused(w));
                input.replace_text_in_range(None, text, w, cx);
            });
        })
        .unwrap();
    s.draw();
}
#[test]
fn menu_copy_without_completion() {
    if !isolated("steps::menu_copy_without_completion") {
        return;
    }
    let (mut s, store) = open(1198.);
    let rows = store.list().unwrap();
    let first = rows.first().unwrap();
    s.right(&format!("Copy {}", first.id));
    s.assert_menu_stays_open("menu Copy command");
    assert!(!s.visible("menu Done"));
    s.hit("menu Copy command");
    assert_eq!(
        s.app
            .update(|cx| docket_platform::paste_item(cx).and_then(|i| i.text())),
        first.copy
    );
    assert_eq!(store.list().unwrap().first().unwrap().state, State::Open);
}

#[test]
fn linked_trial() {
    if !isolated("steps::linked_trial") {
        return;
    }
    for width in [1198., 658.] {
        let mut s = Session::sized(width, 1600.);
        super::trial_fixture(&mut s, true);
        s.hit("Backlog tab");
        s.hit("needs you alpha");
        s.hit("Your steps");
        capture(&mut s, width, "linked");
        let rows = Steps::open(&s.dir.path().join("alpha"))
            .unwrap()
            .list()
            .unwrap();
        let trials = rows
            .iter()
            .filter(|r| r.ticket.as_deref() == Some("test-6"))
            .collect::<Vec<_>>();
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        s.scroll_at(width - 100., -2000.);
        s.bounds("waiting on you test-6");
        capture(&mut s, width, "linked-go");
        let root = s.dir.path().join("alpha");
        s.shell.update(&mut s.app, |shell, _| {
            assert_eq!(
                shell.pickup_by_repo()[&root]["test-6"].reason.as_ref(),
                Some(&trials[0].instruction)
            );
        });
        s.text_at(&trials[0].instruction, 0);
        assert_eq!(trials.len(), 1);
        s.hit("View step test-6");
        s.hit(&format!("Done {}", trials[0].id));
        s.draw();
        s.shell.update(&mut s.app, |shell, _| {
            assert!(
                !shell
                    .model
                    .as_ref()
                    .unwrap()
                    .holds
                    .values()
                    .any(|rows| rows.contains_key("test-6"))
            );
        });
    }
}
#[test]
fn owner_trial() {
    if !isolated("steps::owner_trial") {
        return;
    }
    for width in [658., 1198.] {
        let (mut s, store) = open(width);
        let rows = store.list().unwrap();
        let trial = rows
            .iter()
            .find(|r| r.ticket.as_deref() == Some("test-6"))
            .unwrap();
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        s.scroll_at(width - 100., -2000.);
        s.bounds("waiting on you test-6");
        capture(&mut s, width, "trial-go");
        s.text_at(&trial.instruction, 0);
        s.bounds(&format!("Done {}", trial.id));
        s.bounds(&format!("Cannot do {}", trial.id));
        s.hit("waiting on you test-6");
        capture(&mut s, width, "trial-ticket");
        s.text_at(&trial.instruction, 0);
        s.app.update(|cx| {
            let text = &cx.global::<crate::input_tests::TextTargets>().0;
            assert!(!text.contains_key("Agent's next step: Resume test-6"));
        });
        let expected = if width > 860. {
            s.hit("Close");
            s.hit(&format!("Done {}", trial.id));
            State::Done
        } else {
            s.hit(&format!("Cannot do {}", trial.id));
            type_reason(&mut s, "No display available");
            s.hit("Send reason");
            State::CannotDo
        };
        s.draw();
        assert!(
            store
                .list()
                .unwrap()
                .iter()
                .any(|r| r.id == trial.id && r.state == expected)
        );
        s.shell.update(&mut s.app, |shell, _| {
            assert!(shell.repo().unwrap().owner_hold("test-6", None).is_none());
        });
    }
}

#[test]
fn links_and_results() {
    if !isolated("steps::links_and_results") {
        return;
    }
    for width in [658., 1198.] {
        let (mut s, store) = open(width);
        let root = s.dir.path().join("alpha");
        for name in ["backup.md", "checks.md", "summary.md"] {
            writeln!(fs::File::create_new(root.join(name)).unwrap(), "# First backup\n\nConnect the drive. Run the backup and copy the final summary line.").unwrap();
        }
        let step = store.create_with_evidence(
            Some("test-2"),
            "Run the first backup yourself. Follow backup.md, check summary.md, then send the coordinator the summary line.",
            "I'll verify the archive.", None, "t99",
            vec!["backup.md".into(), "checks.md".into()],
        ).unwrap();
        super::install(
            &mut s,
            crate::Model::read(&docket_platform::window_config().unwrap()),
        );
        s.shell.update(&mut s.app, |shell, _| {
            shell.steps.focus(Some(step.id.clone()));
        });
        s.draw();
        capture(&mut s, width, "links");
        for target in ["backup.md", "summary.md", "test-2"] {
            s.hit(&format!("{} link {target}", step.id));
            if target == "test-2" {
                s.bounds("Approval");
                assert_eq!(s.state().selection.as_deref(), Some(target));
                s.hit("Close");
                continue;
            }
            s.bounds("preview text");
            s.bounds(&format!("Step document {target}"));
            if target == "backup.md" {
                capture(&mut s, width, "document");
            }
            s.hit("Back to steps");
        }
        s.hit(&format!("Add result {}", step.id));
        type_reason(&mut s, "Backup complete\n42 files copied");
        capture(&mut s, width, "result");
        s.hit("Done & send");
        s.draw();
        let rows = store.list().unwrap();
        assert_eq!(
            rows.iter()
                .find(|r| r.id == step.id)
                .unwrap()
                .result
                .as_deref(),
            Some("Backup complete\n42 files copied")
        );
        assert!(messages().contains("42 files copied"));
        for row in rows.iter().filter(|r| r.state == State::Open) {
            if let Some(ticket) = &row.ticket
                && ticket == "test-6"
            {
                s.hit(&format!("{} link test-6", row.id));
                s.bounds("Approval");
                assert_eq!(s.state().selection.as_deref(), Some("test-6"));
                s.hit("Close");
            }
            s.hit(&format!("Done {}", row.id));
            s.draw();
        }
        s.hit("Show done (7)");
        s.bounds(&format!("Result {}", step.id));
        capture(&mut s, width, "history");
        s.copy_number("test-2");
    }
}
#[test]
fn outcome_precedes_settled_ready_notice() {
    if !isolated("steps::outcome_precedes_settled_ready_notice") {
        return;
    }
    let (mut s, store) = open(1198.);
    let id = store.list().unwrap()[0].id.clone();
    let root = s.dir.path().join("alpha");
    docket_core::Repository::load(&root)
        .unwrap()
        .edit_go("test-2", true, Some(docket_core::Role::Owner))
        .unwrap();
    let config = docket_platform::window_config().unwrap();
    let refresh = |s: &mut Session| super::install(s, super::Model::read(&config));
    refresh(&mut s);
    refresh(&mut s);
    assert_eq!(messages(), "");
    s.hit(&format!("Done {id}"));
    s.draw();
    let outcome = messages();
    assert_eq!(outcome.lines().count(), 1);
    assert!(outcome.contains(&id));
    refresh(&mut s);
    assert_eq!(messages(), outcome);
    refresh(&mut s);
    refresh(&mut s);
    assert_eq!(
        messages(),
        format!(
            "{outcome}send --json --if working t99 [docket] ready: test-2 This repo has no coordinator.\n"
        )
    );
}

fn queue_badges(s: &mut Session) {
    for name in [
        "tab Your steps 6",
        "repo 0 needs you 11",
        "needs you beta",
        "tab Questions 1",
        "tab Pull requests 1",
    ] {
        s.bounds(name);
    }
    s.reveal("Work approvals", "›");
    s.bounds("tab Work approvals 3");
    s.reveal("Questions", "‹");
    s.assert_ink("repo frame beta", |t| t.chrome);
}

#[test]
fn clicks() {
    if !isolated("steps::clicks") {
        return;
    }
    for width in [658., 1198.] {
        let (mut s, store) = open(width);
        let rows = store.list().unwrap();
        let first = &rows[0].id;
        let second = &rows[1].id;
        assert_eq!(rows.len(), 6);
        queue_badges(&mut s);
        capture(&mut s, width, "list");
        s.app.update(|cx| {
            let text = &cx.global::<crate::input_tests::TextTargets>().0;
            assert!(text.contains_key("Agent's next step: I'll publish the palette."));
            assert!(
                !text
                    .keys()
                    .any(|line| line.starts_with("Agent's next step: Resume test-"))
            );
        });
        let top = s.bounds("Questions").origin.y;
        for label in ["Your steps", "Pull requests", "Work approvals", "Answered"] {
            s.reveal(label, "›");
            let bounds = s.bounds(label);
            assert_eq!(bounds.origin.y, top, "{width}: {label}");
            assert!(bounds.right() <= gpui::px(width));
        }
        s.hit("Answered");
        assert_eq!(s.state().decisions, "Answered");
        s.reveal("Your steps", "‹");
        s.hit("Your steps");
        assert_eq!(s.state().decisions, "Steps");
        s.hit(&format!("Copy {first}"));
        s.bounds("Copied");
        assert_eq!(
            s.app
                .update(|cx| docket_platform::paste_item(cx).and_then(|i| i.text())),
            rows[0].copy
        );
        s.wait(1600);
        s.draw();
        s.bounds(&format!("Copy {first}"));
        s.hit(&format!("Cannot do {second}"));
        type_reason(&mut s, "Not yet");
        s.hit("Cancel");
        assert_eq!(store.list().unwrap(), rows);
        s.hit(&format!("Cannot do {second}"));
        type_reason(&mut s, "The display is in storage.");
        capture(&mut s, width, "reason");
        s.hit("Send reason");
        s.draw();
        s.bounds("Delivered");
        let saved = store.list().unwrap();
        assert_eq!(saved[1].state, State::CannotDo);
        assert_eq!(
            saved[1].reason.as_deref(),
            Some("The display is in storage.")
        );
        s.bounds("tab Your steps 5");
        s.bounds("repo 0 needs you 10");
        s.hit(&format!("Done {first}"));
        s.draw();
        s.bounds("Delivered");
        assert_eq!(store.list().unwrap()[0].state, State::Done);
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        s.scroll_at(width - 100., -2000.);
        s.bounds("waiting on you test-6");
        s.hit("View step test-6");
        let hold = &rows[5].id;
        assert!(
            s.bounds(&format!("Done {hold}")).origin.y
                < s.bounds(&format!("Done {}", rows[2].id)).origin.y
        );
        for i in [5, 2, 3, 4] {
            s.hit(&format!("Done {}", rows[i].id));
            s.draw();
        }
        s.bounds("tab Your steps 0");
        s.bounds("Nothing needs you here.");
        s.reveal("Questions", "‹");
        s.hit("Questions");
        s.hit("Your steps");
        capture(&mut s, width, "empty");
        s.hit("Show done (6)");
        s.bounds(&format!("history {second}"));
        capture(&mut s, width, "done");
        s.hit("Hide done (6)");
        assert!(store.list().unwrap().iter().all(|s| s.state != State::Open));
        assert_eq!(
            messages()
                .lines()
                .filter(|line| line.contains(first))
                .count(),
            1
        );
    }
}
#[test]
fn selection() {
    if !isolated("steps::selection") {
        return;
    }
    let (mut s, store) = open(658.);
    let rows = store.list().unwrap();
    let first = &rows[0];
    let start = s.text_at(&first.instruction, 0);
    let end = s.text_at("just backup --first", 11);
    s.select_text(start, end);
    assert_eq!(
        s.copied(),
        Some(format!(
            "{}\nAgent's next step: {}\njust backup",
            first.instruction, first.then
        ))
    );
    let done = s.bounds(&format!("Done {}", first.id));
    s.select_text(start, done.center());
    assert_eq!(store.list().unwrap(), rows);
    let mut near = done.center();
    near.x = done.left() + gpui::px(4.);
    s.select_text(near, done.center());
    assert_eq!(store.list().unwrap(), rows);
    let p = done.center();
    s.press(p.x.into(), p.y.into());
    s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
        position: start,
        pressed_button: Some(gpui::MouseButton::Left),
        ..Default::default()
    }));
    s.release(p.x.into(), p.y.into());
    assert_eq!(store.list().unwrap(), rows);
    assert_eq!(messages(), "");
    s.hit(&format!("Cannot do {}", first.id));
    type_reason(&mut s, "Drive missing.");
    let send = s.bounds("Send reason");
    let mut inside = send.center();
    inside.x = send.left() + gpui::px(5.);
    s.select_text(inside, send.center());
    assert_eq!(store.list().unwrap(), rows);
    s.hit("Send reason");
    s.draw();
    let saved = store.list().unwrap();
    let date = saved[0]
        .resolved
        .as_ref()
        .unwrap()
        .parse::<jiff::Timestamp>()
        .unwrap()
        .to_zoned(jiff::tz::TimeZone::system())
        .date();
    s.hit("Show done (1)");
    let title = format!("{date} · Cannot do · {}", first.instruction);
    let start = s.text_at(&title, 0);
    let end = s.text_at("Reason: Drive missing.", 13);
    s.select_text(start, end);
    assert_eq!(s.copied(), Some(format!("{title}\nReason: Drive")));
}
#[test]
fn decision_strip() {
    if !isolated("steps::decision_strip") {
        return;
    }
    let (mut s, _) = open(1880.);
    s.hit("Questions");
    assert!(!s.visible("›"));
    capture(&mut s, 658., "strip");
    let divider = s.bounds("Divider").center().x;
    s.press(divider.into(), 350.);
    s.drag_to(1390.);
    assert_eq!(s.bounds("Divider").center().x, gpui::px(1390.));
    capture(&mut s, 490., "strip");
    s.drag_to(1580.);
    s.release(1580., 350.);
    assert_eq!(s.bounds("Divider").center().x, gpui::px(1580.));
    capture(&mut s, 300., "strip");
    s.bounds("› pending 10");
    assert!(!s.visible("Answered"));
    s.bounds("Inbox");
    s.hit("›");
    assert!(!s.visible("Inbox"));
    s.bounds("› pending 4");
    s.bounds("Questions");
    s.hit("›");
    assert_eq!(s.state().decisions, "Questions");
    assert!(!s.visible("Questions"));
    s.bounds("Your steps");
    s.bounds("‹ active true");
    s.bounds("‹ pending 1");
    capture(&mut s, 300., "strip-scrolled");
    s.reveal("Answered", "›");
    s.hit("Answered");
    assert_eq!(s.state().decisions, "Answered");
    s.bounds("‹ pending 8");
    capture(&mut s, 300., "strip-last");
    s.list_key("alt-left");
    assert_eq!(s.state().decisions, "Questions");
    s.bounds("Questions");
    assert!(!s.visible("Answered"));
    s.list_key("alt-right");
    s.bounds("Answered");
}
#[test]
fn offline_receipt_leaves_connection_detail_to_footer() {
    if !isolated("steps::offline_receipt_leaves_connection_detail_to_footer") {
        return;
    }
    fs::File::create_new(env::temp_dir().join("offline")).unwrap();
    let (mut s, store) = open(658.);
    let first = &store.list().unwrap()[0];
    s.hit(&format!("Done {}", first.id));
    s.draw();
    s.assert_ink("1 result not delivered", |t| t.colors[2]);
    s.shell.update(&mut s.app, |shell, _| {
        let root = shell.checkout_root().unwrap();
        assert!(shell.connection_text(root, false).is_some());
    });
    assert_eq!(store.list().unwrap()[0].state, State::Done);
    assert_eq!(messages(), "");
}
#[test]
fn receipts() {
    if !isolated("steps::receipts") {
        return;
    }
    let (mut s, store) = open(658.);
    let rows = store.list().unwrap();
    let busy = env::temp_dir().join("busy");
    fs::File::create_new(&busy).unwrap();
    s.hit(&format!("Done {}", rows[0].id));
    s.draw();
    s.bounds("Retrying");
    assert!(!s.visible("Resend"));
    assert!(!s.visible("Clear"));
    fs::remove_file(&busy).unwrap();
    s.wait(1100);
    s.draw();
    s.bounds("Delivered");
    fs::File::create_new(&busy).unwrap();
    s.hit(&format!("Done {}", rows[1].id));
    s.draw();
    s.bounds("Retrying");
    for delay in [1100, 2100, 4100] {
        s.wait(delay);
        s.draw();
    }
    s.bounds("1 result not delivered");
    s.hit(&format!("Expand result {}", rows[1].id));
    s.bounds("Resend");
    s.hit("Clear");
    s.draw();
    assert!(!s.visible("1 result not delivered"));
    assert_eq!(store.list().unwrap()[1].state, State::Done);
    fs::remove_file(busy).unwrap();
    fs::File::create_new(env::temp_dir().join("fail")).unwrap();
    s.hit(&format!("Done {}", rows[2].id));
    s.draw();
    s.bounds("Delivery uncertain");
    assert!(!s.visible("Resend"));
    assert!(!s.visible("Clear"));
    s.wait(10000);
    assert_eq!(
        messages()
            .lines()
            .filter(|line| line.contains(&rows[2].id))
            .count(),
        1
    );
}
