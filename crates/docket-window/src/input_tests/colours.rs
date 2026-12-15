use super::Session;
use crate::theme::Theme;

impl Session {
    /// Check the actual element, not another use of the same colour elsewhere on screen.
    pub(super) fn assert_ink(&mut self, name: &str, role: impl FnOnce(Theme) -> u32) {
        let bounds = self.bounds(name);
        let (png, width, theme) = self.shell.update(&mut self.app, |s, _| {
            (
                s.shot().unwrap(),
                u32::from(s.size.width),
                s.model.as_ref().unwrap().theme,
            )
        });
        let frame = image::load_from_memory(&png).unwrap().into_rgb8();
        let [_, r, g, b] = role(theme).to_be_bytes();
        let pixel = |p: gpui::Pixels| {
            u32::from(p)
                .saturating_mul(frame.width())
                .checked_div(width)
                .unwrap()
        };
        let xs = pixel(bounds.left())..pixel(bounds.right()).min(frame.width());
        let mut ys = pixel(bounds.top())..pixel(bounds.bottom()).min(frame.height());
        assert!(
            ys.any(|y| xs.clone().any(|x| frame.get_pixel(x, y).0 == [r, g, b])),
            "{name} missing {r:02x}{g:02x}{b:02x} at {bounds:?}"
        );
    }
}

#[test]
fn four_decision_queues_fit_the_default_wide_split() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::sized(1198., 720.);
    s.ask(None);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.shell.update(&mut s.app, super::Shell::start_pulls);
    s.draw();
    s.draw();
    let strip = s.bounds("Decision strip");
    s.bounds("Pull requests badge 1");
    for name in ["Questions", "Your steps", "Pull requests", "Work approvals"] {
        let tab = s.bounds(name);
        assert!(tab.left() >= strip.left() && tab.right() <= strip.right());
    }
}

#[test]
fn board_and_question_signals() {
    let mut s = Session::sized(658., 720.);
    s.ask(None);
    s.draw();
    s.assert_ink("test-1.1", |t| t.colors[1]);
    s.hit("question badge");
    s.draw();
    s.assert_ink("Questions badge 1", |t| t.wash(t.needs_you, 15));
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
    s.hit("test-1.1");
    s.hit("brief.md");
    s.draw();
    s.assert_ink("code block", |t| t.wash(t.colors[1], 9));
    s.assert_ink("code block", |t| t.wash(t.colors[2], 9));
}
