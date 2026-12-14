use super::*;
use gpui::{Pixels, Point};
impl Session {
    pub(super) fn text_at(&mut self, text: &str, index: usize) -> Point<Pixels> {
        self.app.update(|cx| {
            let targets = &cx.global::<TextTargets>().0;
            let layout = targets
                .get(text)
                .unwrap_or_else(|| panic!("missing {text}: {:?}", targets.keys()));
            let mut p = layout.position_for_index(index).expect("text position");
            p.x = Pixels::from(f64::from(u32::from(p.x).saturating_add(1)));
            p.y = Pixels::from(f64::from(u32::from(p.y).saturating_add(4)));
            p
        })
    }
    pub(super) fn select_text(&mut self, start: Point<Pixels>, end: Point<Pixels>) {
        self.press(start.x.into(), start.y.into());
        self.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: end,
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }));
        self.release(end.x.into(), end.y.into());
    }
    fn multi(&mut self, position: Point<Pixels>, click_count: usize, shift: bool) {
        self.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        self.dispatch(PlatformInput::MouseDown(MouseDownEvent {
            position,
            click_count,
            modifiers: gpui::Modifiers {
                shift,
                ..Default::default()
            },
            ..Default::default()
        }));
        self.release(position.x.into(), position.y.into());
    }
    pub(super) fn check_selectable(&mut self, text: &str, prefix: &str) {
        let start = self.text_at(text, 0);
        let end = self.text_at(text, prefix.len());
        self.select_text(start, end);
        assert_eq!(self.copied().as_deref(), Some(prefix));
    }
    pub(super) fn copied(&mut self) -> Option<String> {
        self.app
            .update(|cx| docket_platform::copy_text(cx, "unchanged"));
        self.list_key("ctrl-c");
        self.clipboard()
    }
    pub(super) fn clipboard(&mut self) -> Option<String> {
        self.app
            .update(|cx| docket_platform::paste_item(cx).and_then(|i| i.text()))
    }
}
#[test]
fn command_copy_is_explicit_and_has_no_primary_selection() {
    let mut s = Session::open();
    s.app.update(|cx| {
        cx.set_global(docket_platform::KeyMap::Command);
        docket_platform::copy_text(cx, "before");
    });
    let start = s.text_at("Read me", 0);
    let end = s.text_at("Read me", 6);
    s.select_text(start, end);
    assert_eq!(s.clipboard().as_deref(), Some("before"));
    assert_eq!(s.app.update(|cx| docket_platform::primary_text(cx)), None);
    s.list_key("ctrl-c");
    assert_eq!(s.clipboard().as_deref(), Some("before"));
    s.list_key("cmd-c");
    assert_eq!(s.clipboard().as_deref(), Some("Read m"));
}

#[test]
fn board_drag_does_not_open_but_small_motion_does() {
    let mut s = Session::sized(1198., 720.);
    let start = s.text_at("Read me", 0);
    let last = s.text_at("Read me", 6);
    s.select_text(start, last);
    assert_eq!(s.state().screen, "Dashboard");
    assert_eq!(s.copied().as_deref(), Some("Read m"));
    let mut end = start;
    end.x = Pixels::from(f64::from(u32::from(start.x).saturating_add(2)));
    s.select_text(start, end);
    assert_eq!(s.state().screen, "Reading");
    assert_eq!(s.state().selection.as_deref(), Some("test-1.1"));
}
#[test]
fn card_padding_drag_selects_and_a_document_link_drag_does_not_follow_it() {
    let mut s = Session::sized(1198., 720.);
    let mut start = s.text_at("Read me", 0);
    start.x = Pixels::from(f64::from(
        u32::from(s.bounds("test-1.1").left()).saturating_add(5),
    ));
    let end = s.text_at("Read me", 4);
    s.select_text(start, end);
    assert_eq!(s.state().screen, "Dashboard");
    assert_eq!(s.copied().as_deref(), Some("Read"));
    s.hit("test-1.1");
    let a = s.text_at("brief.md", 0);
    let b = s.text_at("brief.md", 5);
    s.select_text(a, b);
    assert_eq!(s.state().screen, "Reading");
    assert_eq!(s.copied().as_deref(), Some("brief"));
    s.hit("brief.md");
    assert_eq!(s.state().screen, "Document");
}
#[test]
fn board_id_and_go_selection_yield_to_the_divider() {
    let mut s = Session::open();
    let id = s.text_at("test-1.1", 3);
    s.multi(id, 2, false);
    assert_eq!(s.copied().as_deref(), Some("test-1.1"));
    s.hit("waiting go alpha");
    let title = s.bounds("read go test-1.1");
    let mut start = title.center();
    start.x = Pixels::from(f64::from(u32::from(title.left()).saturating_add(1)));
    s.multi(start, 3, false);
    assert_eq!(s.copied().as_deref(), Some("Read me"));
    assert_eq!(s.state().decisions, "Go");
    s.select_text(point(px(650.), px(350.)), point(px(600.), px(350.)));
    assert_eq!(s.bounds("Divider").center().x, px(600.));
    assert_eq!(s.copied().as_deref(), Some("unchanged"));
}
#[test]
fn releasing_over_the_divider_finishes_the_drag() {
    let mut s = Session::open();
    let start = s.text_at("Read me", 0);
    let end = point(px(650.), start.y);
    s.select_text(start, end);
    assert_eq!(
        s.app
            .update(|cx| docket_platform::primary_text(cx))
            .as_deref(),
        docket_platform::HAS_PRIMARY.then_some("Read me")
    );
    assert_eq!(s.state().screen, "Dashboard");
}
#[test]
fn list_id_selects_without_opening() {
    let mut s = Session::sized(1198., 720.);
    s.hit("List");
    let pos = s.text_at("test-1.1  ·  Read me", 3);
    s.multi(pos, 2, false);
    assert_eq!(s.state().screen, "List");
    assert_eq!(s.copied().as_deref(), Some("test-1.1"));
    s.click(pos.x.into(), pos.y.into());
    assert_eq!(s.state().screen, "ListReading");
}
#[test]
fn answered_row_drag_copies_without_opening_and_click_opens_selectable_card() {
    let mut s = Session::sized(1198., 720.);
    let (_, id) = s.ask(None);
    s.hit("Accept");
    s.reveal("Answered", "›");
    s.hit("Answered");
    let visits = s.state().history_length;
    let start = s.text_at("Yes", 0);
    let end = s.text_at("Yes", 3);
    s.select_text(start, end);
    assert_eq!(s.copied().as_deref(), Some("Yes"));
    assert_eq!(s.state().question, None);
    assert_eq!(s.state().history_length, visits);
    s.click(start.x.into(), start.y.into());
    assert_eq!(s.state().question, Some(id));
    let before = s.state().history_length;
    let start = s.text_at("Publish?", 0);
    let end = s.text_at("Publish?", 7);
    s.select_text(start, end);
    assert_eq!(s.copied().as_deref(), Some("Publish"));
    assert_eq!(s.state().history_length, before);
    s.bounds("Change answer");
}
#[test]
fn copy_question_and_pull_without_visiting() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    s.ask(None);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.draw();
    let before = s.shell.update(&mut s.app, |s, _| s.history.len());
    let start = s.text_at("Publish?", 0);
    let end = s.text_at("Publish?", 7);
    s.select_text(start, end);
    assert_eq!(s.copied().as_deref(), Some("Publish"));
    assert_eq!(s.shell.update(&mut s.app, |s, _| s.history.len()), before);
    s.hit("Pull requests");
    s.draw();
    let start = s.text_at("#7   Rebuild index", 5);
    let end = s.text_at("#7   Rebuild index", 12);
    s.select_text(start, end);
    assert_eq!(s.copied().as_deref(), Some("Rebuild"));
    s.hit("pull row");
    assert_eq!(s.state().decisions, "PullReading");
}
#[test]
fn copy_across_document_paragraphs() {
    let mut s = Session::open();
    fs::File::create(s.dir.path().join("alpha/builds/test-1.1/brief.md"))
        .expect("file")
        .write_all(b"First **word** here\n\nSecond line")
        .expect("brief");
    s.hit("test-1.1");
    s.hit("brief.md");
    let start = s.text_at("First word here", 6);
    let end = s.text_at("Second line", 6);
    s.select_text(start, end);
    assert_eq!(
        s.app
            .update(|cx| docket_platform::primary_text(cx))
            .as_deref(),
        docket_platform::HAS_PRIMARY.then_some("word here\nSecond")
    );
    assert_eq!(s.copied().as_deref(), Some("word here\nSecond"));
    s.side(gpui::NavigationDirection::Back);
    assert_eq!(s.state().screen, "Reading");
    assert_eq!(s.copied().as_deref(), Some("unchanged"));
    s.side(gpui::NavigationDirection::Forward);
    assert_eq!(s.state().screen, "Document");
}
#[test]
fn dragging_outside_scrolls_only_the_originating_document() {
    let mut s = Session::sized(1198., 480.);
    let body = (0..36)
        .map(|n| format!("Paragraph {n}"))
        .collect::<Vec<_>>()
        .join("\n\n");
    fs::File::create(s.dir.path().join("alpha/builds/test-1.1/brief.md"))
        .expect("brief")
        .write_all(body.as_bytes())
        .expect("body");
    s.hit("test-1.1");
    s.hit("brief.md");
    let start = s.text_at("Paragraph 0", 0);
    s.press(start.x.into(), start.y.into());
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: point(px(120.), px(475.)),
        pressed_button: Some(MouseButton::Left),
        ..Default::default()
    }));
    for _ in 0..8 {
        s.draw();
        s.app
            .update_window(s.handle.into(), |_, w, cx| w.simulate_next_frame(cx))
            .expect("animation frame");
    }
    assert!(s.state().scroll.drawer[1] < 0.);
    s.release(120., 475.);
    let copied = s.copied().expect("copy");
    assert!(copied.starts_with("Paragraph 0\nParagraph 1"), "{copied}");
    assert!(!copied.contains("Read me"));
    assert_eq!(s.state().screen, "Document");
}
#[test]
fn select_word_extend_paragraph_and_escape() {
    let mut s = Session::open();
    let line = "First café here";
    fs::File::create(s.dir.path().join("alpha/builds/test-1.1/brief.md"))
        .expect("file")
        .write_all(line.as_bytes())
        .expect("brief");
    s.hit("test-1.1");
    s.hit("brief.md");
    let start = s.text_at(line, 6);
    let mid = s.text_at(line, 8);
    let end = s.text_at(line, 11);
    s.select_text(end, start);
    assert_eq!(s.copied().as_deref(), Some("café"));
    s.multi(mid, 2, false);
    assert_eq!(s.copied().as_deref(), Some("café"));
    let last = s.text_at(line, 15);
    s.multi(last, 1, true);
    assert_eq!(s.copied().as_deref(), Some("café her"));
    s.multi(mid, 3, false);
    assert_eq!(s.copied().as_deref(), Some(line));
    s.list_key("escape");
    assert_eq!(s.state().screen, "Document");
    assert_eq!(s.copied().as_deref(), Some("unchanged"));
}
