use super::*;

impl Session {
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
fn tabs_list_and_project_use_the_right_clicked_target() {
    let mut s = Session::open();
    s.right("List");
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
    s.draw();
    let mut p = s.bounds("ask text").center();
    p.x = s.bounds("ask text").right();
    s.right_at(p);
    let row = s.bounds(&format!("menu Open {name}"));
    assert!(row.right() <= px(650.));
    assert!(row.left() >= px(8.));
    assert_eq!(row.size.height, px(31.));
    s.list_key("enter");
    assert_eq!(s.state().recorded_open.as_deref(), root.join(name).to_str());
    assert!(store.show(&id).expect("question").header.answer.is_none());
}

#[test]
fn outside_press_and_scroll_dismiss_without_opening() {
    let mut s = Session::open();
    s.right("test-1.1");
    s.hit("List");
    assert!(!s.visible("menu Open ticket"));
    assert_eq!(s.state().screen, "Dashboard");
    s.right("test-1.1");
    s.wheel(5.);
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
    assert!(!s.visible("menu Open ticket"));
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
    s.right("Questions");
    s.hit("menu Show Questions");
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
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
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
