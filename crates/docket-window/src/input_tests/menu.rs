mod editor;
use super::*;

impl Session {
    fn menu_evidence(&mut self, width: u16, change: &str, phase: &str) {
        let Some(dir) = std::env::var_os("DOCKET_MENU_SHOTS") else {
            return;
        };
        let folder = std::path::PathBuf::from(dir).join(change);
        fs::create_dir_all(&folder).expect("evidence directory");
        let path = folder.join(format!("{width}-{phase}.png"));
        let png = self
            .shell
            .update(&mut self.app, |s, _| s.shot())
            .expect("menu capture");
        docket_platform::save_capture(&path, &png).expect("write menu evidence");
    }

    fn pair(&mut self, width: u16, change: &str, target: &str, action: &str) {
        self.menu_evidence(width, change, "before");
        self.right(target);
        self.assert_menu_stays_open(&format!("menu {action}"));
        let row = self.bounds(&format!("menu {action}"));
        assert!(row.right() <= px(f32::from(width)));
        assert_eq!(row.size.height, px(32.));
        self.menu_evidence(width, change, "after");
        self.list_key("escape");
        assert!(!self.visible(&format!("menu {action}")));
    }

    pub(super) fn assert_menu_stays_open(&mut self, item: &str) {
        for frame in 1..=12 {
            self.wait(70);
            self.draw();
            assert!(self.visible(item), "{item} gone at frame {frame}");
        }
    }

    pub(super) fn right(&mut self, label: &str) {
        let position = self.bounds(label).center();
        self.right_at(position);
    }

    fn right_at(&mut self, position: gpui::Point<gpui::Pixels>) {
        self.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        self.dispatch(PlatformInput::MouseDown(MouseDownEvent {
            position,
            button: MouseButton::Right,
            click_count: 1,
            ..Default::default()
        }));
        self.dispatch(PlatformInput::MouseUp(MouseUpEvent {
            position,
            button: MouseButton::Right,
            click_count: 1,
            ..Default::default()
        }));
        self.draw();
    }
}

#[test]
fn menu_pairs_at_both_widths() {
    use crate::pulls::tests::{SAMPLE, stub};
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 580.);
        s.app
            .simulate_window_scale_factor_change(s.handle.into(), 1.);
        let name = "station-time-zone-comparison-before-and-after-daylight-saving.html";
        let _question = s.ask_with_evidence(None, name);
        let root = s.dir.path().join("alpha");
        s.shell.update(&mut s.app, |shell, cx| {
            let question = shell
                .model
                .as_mut()
                .expect("model")
                .questions
                .get_mut(&root)
                .expect("questions")
                .first_mut()
                .expect("question");
            question.evidence = vec![
                "forecast.md".into(),
                "station.csv".into(),
                "midnight.png".into(),
                name.into(),
            ];
            cx.notify();
        });
        s.draw();
        s.pair(width, "board", "test-1.1", "Open question");
        s.hit("List");
        s.pair(width, "list", "test-1.1", "Open ticket");
        s.hit("Board");
        s.menu_evidence(width, "chip", "before");
        let chip = s.bounds("repo frame beta");
        s.right_at(point(chip.center().x, chip.bottom() - px(2.)));
        s.assert_menu_stays_open("menu Pin project");
        s.menu_evidence(width, "chip", "after");
        s.list_key("escape");
        if width == 658 {
            s.hit("Decisions");
        }
        s.hit("Questions");
        let p = point(
            s.bounds("ask text").right(),
            s.bounds("evidence").center().y,
        );
        s.menu_evidence(width, "edges", "before");
        s.right_at(p);
        s.assert_menu_stays_open(&format!("menu Open {name}"));
        let row = s.bounds(&format!("menu Open {name}"));
        assert!(
            row.right() <= p.x && row.bottom() <= p.y,
            "{row:?} at {p:?}"
        );
        s.menu_evidence(width, "edges", "after");
        s.list_key("escape");
        let failing = SAMPLE.replace("SUCCESS", "FAILURE");
        stub(s.dir.path(), &format!("printf '%s' '{failing}'"));
        s.reveal("Pull requests", "›");
        s.hit("Pull requests");
        s.draw();
        s.pair(width, "disabled", "pull row", "Send back for a fix");
        s.right("pull row");
        assert!(!s.visible("menu View pictures"));
        assert!(!s.visible("menu Approve"));
    }
}

#[test]
fn tabs_list_and_project_use_the_right_clicked_target() {
    let mut s = Session::open();
    s.right("List");
    s.assert_menu_stays_open("menu Show List");
    s.hit("menu Show List");
    s.right("test-1.1");
    s.hit("menu Open ticket");
    assert_eq!(s.state().ticket_selection.as_deref(), Some("test-1.1"));
    s.right("beta");
    assert!(s.visible("menu Switch to beta"));
    s.hit("menu Pin project");
    s.right("beta");
    assert!(s.visible("menu Unpin project"));
    s.hit("menu Switch to beta");
    s.right("beta");
    assert!(!s.visible("menu Switch to beta"));
    assert!(s.visible("menu Unpin project"));
}

#[test]
fn menu_highlight_follows_pointer_and_arrows_without_taking_focus() {
    let mut s = Session::sized(658., 540.);
    let focus = |s: &mut Session| {
        s.app
            .update_window(s.handle.into(), |_, w, cx| w.focused(cx))
            .unwrap()
    };
    let original = focus(&mut s).expect("initial focus");
    let position = s.bounds("repo frame beta").center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.list_key("shift-f10");
    let switch = s.bounds("menu Switch to beta");
    let pin = s.bounds("menu Pin project");
    assert!(switch.contains(&s.bounds("menu hint Enter").center()));
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: pin.center(),
        ..Default::default()
    }));
    assert!(pin.contains(&s.bounds("menu hint Enter").center()));
    s.list_key("up");
    assert!(switch.contains(&s.bounds("menu hint Enter").center()));
    s.list_key("down");
    assert!(pin.contains(&s.bounds("menu hint Enter").center()));
    s.list_key("escape");
    assert!(!s.visible("menu Pin project"));
    assert_eq!(focus(&mut s), Some(original));
}

#[test]
fn menu_cells_keep_the_ellipsis_before_the_shortcut() {
    for width in [300., 548., 658., 1198.] {
        for length in [60_usize, 160] {
            let mut s = Session::sized(width, 700.);
            s.app
                .simulate_window_scale_factor_change(s.handle.into(), 1.);
            let prefix = "docket-dnc.37.17-";
            let name = format!(
                "{prefix}{}.md",
                "W".repeat(length.saturating_sub(prefix.len() + 3))
            );
            let _question = s.ask_with_evidence(None, &name);
            if s.visible("Decisions") {
                s.hit("Decisions");
            }
            s.hit("Questions");
            s.right("ask text");
            let row = s.bounds(&format!("menu Open {name}"));
            let cell = s.bounds(&format!("menu label Open {name}"));
            let hint = s.bounds("menu hint Enter");
            assert!(row.left() >= px(8.) && row.right() <= px(width) - px(8.));
            assert!(cell.left() >= row.left() + px(33.) && cell.right() + px(9.) <= hint.left());
            assert!(hint.right() <= row.right() - px(8.));
            for b in [cell, hint] {
                assert!(b.top() >= row.top() && b.bottom() <= row.bottom());
            }
            let t = s.window_theme();
            pane_pulls::timeline::check_dots(&mut s, cell, t.accent, t.wash(t.accent, 15));
        }
    }
}

#[test]
fn keyboard_opens_over_hovered_tab_and_blur_dismisses() {
    let mut s = Session::sized(658., 500.);
    let position = s.bounds("List").center();
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    }));
    s.list_key("shift-f10");
    assert!(s.visible("menu Show List"));
    s.app
        .update_window(s.handle.into(), |_, w, cx| w.blur(cx))
        .expect("blur");
    s.draw();
    assert!(!s.visible("menu Show List"));
}

#[test]
fn narrow_menu_fits_and_keyboard_inspects_without_answering() {
    let mut s = Session::sized(658., 540.);
    let root = s.dir.path().join("alpha");
    let name = "station-time-zone-comparison-before-and-after-daylight-saving.html";
    fs::File::create_new(root.join(name)).expect("html");
    let (store, id) = s.ask_with_evidence(None, name);
    s.hit("Decisions");
    s.hit("Questions");
    let mut p = s.bounds("ask text").center();
    p.x = s.bounds("ask text").right();
    s.right_at(p);
    let row = s.bounds(&format!("menu Open {name}"));
    assert!(row.right() <= px(650.));
    assert!(row.left() >= px(8.));
    assert_eq!(row.size.height, px(32.));
    s.list_key("enter");
    assert_eq!(s.state().recorded_open.as_deref(), root.join(name).to_str());
    assert!(store.show(&id).expect("question").header.answer.is_none());
}

#[test]
fn list_menu_survives_subpixel_scroll_at_the_right_click_position() {
    let mut s = Session::sized(658., 540.);
    s.hit("List");
    let row = s.bounds("test-1.1");
    let position = point(row.right() - px(2.), row.center().y);
    s.right_at(position);
    assert!(s.bounds("menu Open ticket").right() < position.x);

    s.dispatch(PlatformInput::Scroll(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.25), px(-0.5))),
        touch_phase: gpui::TouchPhase::Started,
        ..Default::default()
    }));
    s.draw();
    assert!(
        s.visible("menu Open ticket"),
        "subpixel scroll dismissed the List row menu"
    );
}

#[test]
fn list_menu_dismisses_on_immediate_scroll_outside() {
    let mut s = Session::sized(658., 540.);
    s.hit("List");
    for delta in [
        ScrollDelta::Pixels(point(px(0.), px(-12.))),
        ScrollDelta::Pixels(point(px(-1.), px(0.))),
        ScrollDelta::Lines(point(0., 1.)),
    ] {
        s.right("test-1.1");
        assert!(s.bounds("menu Open ticket").left() > px(5.));
        s.scroll_delta_at(5., delta);
        s.draw();
        assert!(!s.visible("menu Open ticket"), "not dismissed by {delta:?}");
    }
}

#[test]
fn outside_press_and_scroll_dismiss_without_opening() {
    let mut s = Session::open();
    s.right("test-1.1");
    s.hit("List");
    assert!(!s.visible("menu Open ticket"));
    assert_eq!(s.state().screen, "Dashboard");
    s.right("test-1.1");
    s.scroll_at(5., 12.);
    s.draw();
    assert!(!s.visible("menu Open ticket"));
}

#[test]
fn selection_overrides_its_board_card() {
    let mut s = Session::sized(1198., 720.);
    let start = s.text_at("Read me", 0);
    let end = s.text_at("Read me", 4);
    s.select_text(start, end);
    let inside = s.text_at("Read me", 2);
    s.right_at(inside);
    s.assert_menu_stays_open("menu Copy");
    assert!(!s.visible("menu Open ticket"));
    assert!(s.visible("menu hint Ctrl+C"));
    s.hit("menu Copy");
    assert_eq!(
        s.app
            .update(|cx| docket_platform::paste_item(cx).and_then(|i| i.text()))
            .as_deref(),
        Some("Read")
    );
}

#[test]
fn evidence_only_and_recheck_before_opening() {
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    fs::File::create_new(root.join("index.html")).expect("html");
    let (store, id) = s.ask_with_evidence(None, "index.html");
    s.hit("Your steps");
    s.hit("Questions");
    s.right("ask text");
    assert!(s.visible("menu Open index.html"));
    assert!(!s.visible("menu Accept"));
    s.shell.update(&mut s.app, |shell, _| {
        shell
            .model
            .as_mut()
            .expect("model")
            .questions
            .get_mut(&root)
            .expect("questions")
            .first_mut()
            .expect("question")
            .evidence = vec!["other.html".into()];
    });
    s.list_key("enter");
    assert_eq!(s.state().recorded_open, None);
    assert!(!s.visible("menu Open index.html"));
    assert!(store.show(&id).expect("question").header.answer.is_none());
}

#[test]
fn pull_menu_opens_without_approving() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let (store, _) = s.ask(None);
    stub(s.dir.path(), &format!("printf '%s' '{SAMPLE}'"));
    s.hit("Pull requests");
    s.draw();
    s.right("pull row");
    assert!(s.visible("menu Open on GitHub"));
    assert!(!s.visible("menu Approve"));
    assert!(!s.visible("menu Send back for a fix"));
    s.hit("menu Open on GitHub");
    assert_eq!(
        s.state().recorded_open.as_deref(),
        Some("https://github.com/demo/alpha/pull/7")
    );
    s.right("pull row");
    s.hit("menu Open pull request");
    assert_eq!(s.state().screen, "PullReading");
    assert_eq!(store.list().expect("no approval").len(), 1);
}

#[test]
fn board_menu_uses_the_badge_without_opening_the_ticket() {
    let mut s = Session::open();
    let (_, id) = s.ask(None);
    s.right("test-1.1");
    assert!(s.visible("menu Open ticket"));
    assert!(s.visible("menu Open question"));
    assert_eq!(s.state().ticket_selection, None);
    s.list_key("escape");
    assert!(!s.visible("menu Open ticket"));
    s.list_key("shift-f10");
    assert!(s.visible("menu Open ticket"));
    s.list_key("down");
    s.list_key("enter");
    assert_eq!(s.state().selection, Some(id));
    assert!(!s.visible("menu Open ticket"));
}
