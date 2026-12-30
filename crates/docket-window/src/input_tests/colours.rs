use super::Session;
use crate::theme::Theme;

impl Session {
    pub(super) fn window_theme(&mut self) -> Theme {
        self.app
            .update_window(self.handle.into(), |_, window, cx| {
                self.shell
                    .read(cx)
                    .model
                    .as_ref()
                    .unwrap()
                    .theme
                    .for_window(window)
            })
            .unwrap()
    }

    /// Check the actual element, not another use of the same colour elsewhere on screen.
    pub(super) fn assert_ink(&mut self, name: &str, role: impl FnOnce(Theme) -> u32) {
        let theme = self.window_theme();
        let png = self.shell.update(&mut self.app, |s, _| s.shot().unwrap());
        let frame = image::load_from_memory(&png).unwrap().into_rgba8();
        self.assert_frame_ink(name, &frame, role(theme));
    }

    pub(super) fn assert_no_ink(&mut self, name: &str, role: impl FnOnce(Theme) -> u32) {
        let theme = self.window_theme();
        let png = self.shell.update(&mut self.app, |s, _| s.shot().unwrap());
        let frame = image::load_from_memory(&png).unwrap().into_rgba8();
        self.assert_frame_no_ink(name, &frame, role(theme));
    }

    fn frame_has_ink(&mut self, name: &str, frame: &image::RgbaImage, color: u32) -> bool {
        let bounds = self.bounds(name);
        let width = self
            .shell
            .update(&mut self.app, |s, _| u32::from(s.size.width));
        let [_, r, g, b] = color.to_be_bytes();
        let pixel = |p: gpui::Pixels| {
            u32::from(p)
                .saturating_mul(frame.width())
                .checked_div(width)
                .unwrap()
        };
        let xs = pixel(bounds.left())..pixel(bounds.right()).min(frame.width());
        let mut ys = pixel(bounds.top())..pixel(bounds.bottom()).min(frame.height());
        ys.any(|y| {
            xs.clone()
                .any(|x| frame.get_pixel(x, y).0[..3] == [r, g, b])
        })
    }

    pub(super) fn assert_frame_ink(&mut self, name: &str, frame: &image::RgbaImage, color: u32) {
        let [_, r, g, b] = color.to_be_bytes();
        let bounds = self.bounds(name);
        assert!(
            self.frame_has_ink(name, frame, color),
            "{name} missing {r:02x}{g:02x}{b:02x} at {bounds:?}"
        );
    }

    pub(super) fn assert_frame_no_ink(&mut self, name: &str, frame: &image::RgbaImage, color: u32) {
        let [_, r, g, b] = color.to_be_bytes();
        let bounds = self.bounds(name);
        assert!(
            !self.frame_has_ink(name, frame, color),
            "{name} unexpectedly contains {r:02x}{g:02x}{b:02x} at {bounds:?}"
        );
    }
}

#[test]
fn empty_board_column_has_a_neutral_body() {
    use docket_platform::Appearance::{Dark, Light};
    for appearance in [Light, Dark] {
        let mut s = Session::sized(1198., 720.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.model.as_mut().unwrap().theme =
                Theme::default().resolve(Some(appearance)).pinned();
        });
        s.draw();
        s.assert_ink("Column Blocked (0)", |t| t.background);
    }
}

#[test]
fn review_desk_title_is_a_heading_not_a_tab() {
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 720.);
        let font = |s: &mut Session, label: &str| {
            s.app.update(|cx| cx.global::<super::Targets>().1[label])
        };
        let size = font(&mut s, "Board");
        s.click_target("Open Review desk");
        let heading = s.bounds("Review desk");
        assert!(font(&mut s, "Review desk") > size);
        assert!(s.bounds("Decision strip").contains(&heading.center()));
        s.assert_ink("Review desk", |t| t.chrome);
        s.assert_no_ink("Review desk", |t| t.accent);
    }
}

#[test]
fn default_split_keeps_the_review_desk_controls_whole() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::sized(1198., 720.).on_list();
    s.ask(None);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.shell.update(&mut s.app, super::Shell::start_pulls);
    s.draw();
    s.draw();
    let strip = s.bounds("Decision strip");
    for label in ["Review desk", "Switch queue", "History"] {
        let element = s.bounds(label);
        assert!(element.left() >= strip.left() && element.right() <= strip.right());
    }
    s.assert_desk_count(2);
    assert!(!s.visible("›"));
}

#[test]
fn board_and_question_signals() {
    let mut s = Session::sized(658., 720.);
    let (_, id) = s.ask(None);
    let root = s.dir.path().join("alpha");
    super::block_card(&root, "test-1.1", "Wait for the answer", &id);
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().repos[0] =
            docket_core::Repository::load(&root).unwrap().into();
    });
    s.draw();
    s.assert_ink("Column Blocked (1)", |t| t.colors[2]);
    s.open_fixture_question();
    s.draw();
    s.assert_desk_count(1);
    s.assert_ink("recommendation", |t| t.wash(t.accent, 15));
}

#[test]
fn diff_has_both_added_and_removed_lines() {
    use std::io::Write as _;
    let mut s = Session::open();
    std::fs::File::create(s.dir.path().join("alpha/builds/test-1.1/brief.md"))
        .unwrap()
        .write_all(b"```diff\n-old value\n+new value\n```\n")
        .unwrap();
    s.open_fixture_ticket("test-1.1");
    s.hit("brief.md");
    s.draw();
    s.assert_ink("code block", |t| t.wash(t.colors[1], 9));
    s.assert_ink("code block", |t| t.wash(t.colors[2], 9));
}
