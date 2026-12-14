use super::*;
use gpui::{Pixels, Point};
impl Session {
    fn text_at(&mut self, text: &str, index: usize) -> Point<Pixels> {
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
    fn select_text(&mut self, start: Point<Pixels>, end: Point<Pixels>) {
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
    fn copied(&mut self) -> Option<String> {
        self.app
            .update(|cx| docket_platform::copy_text(cx, "unchanged"));
        self.list_key("ctrl-c");
        self.app
            .update(|cx| docket_platform::paste_item(cx).and_then(|i| i.text()))
    }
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
        Some("word here\nSecond")
    );
    assert_eq!(s.copied().as_deref(), Some("word here\nSecond"));
    s.side(gpui::NavigationDirection::Back);
    assert_eq!(s.state().screen, "Reading");
    assert_eq!(s.copied().as_deref(), Some("unchanged"));
    s.side(gpui::NavigationDirection::Forward);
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
