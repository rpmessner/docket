use super::*;
use docket_core::question::{Draft, Kind, Questions};

struct Card {
    s: Session,
    width: u16,
    store: Questions,
    reader: Questions,
    id: String,
    proposal: String,
}

pub(super) fn propose(store: &Questions, previous: Option<String>) -> String {
    propose_for(store, previous, "test-1.1")
}

pub(super) fn propose_for(store: &Questions, previous: Option<String>, ticket: &str) -> String {
    let mut evidence = Vec::new();
    let rev = if previous.is_some() { "b" } else { "a" }.repeat(40);
    let mut changes = |option: &str| {
        let mut pair = |change: &str| {
            let urls = ["before","after"].map(|stage|format!("https://github.com/demo/alpha/blob/{rev}/{ticket}/{change}/{option}-{stage}.png?raw=true"));
            evidence.extend(urls.clone());
            urls
        };
        format!(
            r#"{{"Trend":{:?},"Alert":{:?}}}"#,
            pair("Trend"),
            pair("Alert")
        )
    };
    let mapping = format!(
        r#"{{"Peaks":{},"Bars":{},"Neither":{{}}}}"#,
        changes("peaks"),
        changes("bars")
    );
    store
        .create_design(
            Draft {
                ticket: Some(ticket.into()),
                pull: None,
                kind: Kind::Design,
                title: "How should the forecast read?".into(),
                ask: "Compare Trend and Alert on the station panel.".into(),
                recommendation: Some("Peaks".into()),
                options: vec!["Peaks".into(), "Bars".into(), "Neither".into()],
                evidence,
                asked_by: None,
            },
            serde_json::from_str(&mapping).expect("mapping"),
            previous,
        )
        .expect("proposal")
        .header
        .id
}

#[test]
fn dock_design_without_pairs() {
    for width in [658, 1198] {
        let mut card = Card::with_proposal(width, |store| {
            let mut evidence = Vec::new();
            let mut options = |name: &str| {
                let mut change = |width| {
                    let base = format!(
                        "https://github.com/demo/alpha/blob/{}/test-1.1",
                        "a".repeat(40)
                    );
                    let images = ["picture", "compare", "document"]
                        .map(|mode| format!("{base}/viewer-{width}/{name}-{mode}.png?raw=true"));
                    evidence.extend(images.clone());
                    images
                };
                format!(
                    r#"{{"viewer-658":{:?},"viewer-1198":{:?}}}"#,
                    change(658),
                    change(1198)
                )
            };
            let mapping = format!(
                r#"{{"Toolbar":{},"Dock":{}}}"#,
                options("toolbar"),
                options("dock")
            );
            store
                .create_design(
                    Draft {
                        ticket: Some("test-1.1".into()),
                        pull: None,
                        kind: Kind::Design,
                        title: "Where should the viewer tools go?".into(),
                        ask: "Compare viewer-658 and viewer-1198.".into(),
                        recommendation: Some("Dock".into()),
                        options: vec!["Toolbar".into(), "Dock".into()],
                        evidence,
                        asked_by: None,
                    },
                    serde_json::from_str(&mapping).unwrap(),
                    None,
                )
                .unwrap()
                .header
                .id
        });
        card.s
            .app
            .simulate_window_scale_factor_change(card.s.handle.into(), 1.);
        card.click("View 12 images");
        let reason = "No complete Before / After rows. Showing single pictures.";
        let dock = card.s.bounds("viewer dock");
        for item in ["Toolbar", "Dock", "1 of 6", "Paired", reason, "Close"] {
            let b = card.s.bounds(item);
            assert!(
                b.top() >= dock.top()
                    && b.bottom() <= dock.bottom()
                    && b.left() >= dock.left()
                    && b.right() <= dock.right()
            );
        }
        card.capture("dock-design");
        card.click("Paired");
        card.click("Dock");
        assert!(
            card.s
                .state()
                .viewer
                .unwrap()
                .contains("viewer-658/dock-picture")
        );
        card.s.list_key("right");
        assert!(
            card.s
                .state()
                .viewer
                .unwrap()
                .contains("viewer-658/dock-compare")
        );
    }
}

fn pictures(dir: &std::path::Path) {
    crate::pulls::tests::stub(
        dir,
        &format!(
            "case \"$4\" in\n *Alert/bars-after*) test ! -f '{0}/fail' || exit 1; pic=warning;;\n *Alert/peaks-after*) pic=notice;;\n *Alert/*) pic=plain;;\n *Wind/*|*Waves/*|*Visibility/*) pic=${{4##*/}}; pic=${{pic%%.png*}}; change=${{4%/*}}; pic=${{change##*/}}-$pic;;\n *Trend/bars-after*) pic=bars;;\n *Trend/peaks-after*) pic=peak;;\n *) pic=base;;\nesac\nexec /bin/cat '{0}/'\"$pic\".png",
            dir.display()
        ),
    );
    charts(dir);
}

pub(super) fn charts(dir: &std::path::Path) {
    for name in ["base", "peak", "bars", "plain", "notice", "warning"] {
        image::RgbImage::from_fn(360, 120, |x, y| {
            let height = (x.abs_diff(180) / 3).saturating_add(27);
            let alert = (20..340).contains(&x) && (30..90).contains(&y);
            let color = match name {
                "peak" if x.abs_diff(180) < 8 && y.abs_diff(27) < 8 => [249, 226, 175],
                "peak" if y.abs_diff(height) < 3 => [137, 180, 250],
                "base" if y.abs_diff(height) < 3 => [108, 112, 134],
                "bars" if y > height && y < 106 && x % 30 < 21 => [148, 226, 213],
                "plain" | "notice" | "warning"
                    if alert
                        && x > 50
                        && (y.abs_diff(48) < 4 || (x < 225 && y.abs_diff(70) < 4)) =>
                {
                    [205, 214, 244]
                }
                "notice" if alert => [113, 68, 66],
                "warning" if alert && x < 30 => [246, 182, 171],
                _ => [22, 22, 33],
            };
            image::Rgb(color)
        })
        .save(dir.join(format!("{name}.png")))
        .expect("png");
    }
}

impl Card {
    fn new(width: u16) -> Self {
        Self::with_proposal(width, |store| propose(store, None))
    }
    fn with_proposal(width: u16, file: impl FnOnce(&Questions) -> String) -> Self {
        let (shell, dir) = Session::fixture_shell();
        let app = HeadlessAppContext::with_platform(
            docket_platform::headless_text_system(),
            std::sync::Arc::new(()),
            docket_platform::current_headless_renderer,
        );
        let mut s = Session::with_app(app, shell, dir, f32::from(width), 900.);
        let dir = s.dir.path();
        let root = dir.join("alpha");
        assert!(
            std::process::Command::new("git")
                .args([
                    "worktree", "add", "-q", "--orphan", "-b", "reader", "linked"
                ])
                .current_dir(&root)
                .env("HOME", dir)
                .status()
                .expect("git")
                .success()
        );
        for repo in [root.clone(), root.join("linked")] {
            fs::File::create_new(repo.join("docket.toml"))
                .expect("config")
                .write_all(b"prefix='test'\n")
                .expect("prefix");
        }
        let store = Questions::open(&root).expect("store");
        let reader = Questions::open(&root.join("linked")).expect("reader");
        let id = file(&store);
        let proposal = reader.show_with_design(&id).unwrap().1.unwrap().proposal;
        pictures(dir);
        s.shell.update(&mut s.app, |shell, _| {
            let model = shell.model.as_mut().unwrap();
            model.roots.insert(root.clone(), root.clone());
            model.questions.insert(root, store.list().unwrap());
        });
        s.draw();
        if width == 658 {
            s.hit("Decisions");
            s.draw();
        }
        s.hit("Questions");
        s.draw();
        Self {
            s,
            width,
            store,
            reader,
            id,
            proposal,
        }
    }
    fn check(&self, pick: Option<&str>) {
        let (_, v) = self.reader.show_with_design(&self.id).unwrap();
        let v = v.unwrap();
        assert_eq!(v.proposal, self.proposal);
        assert_eq!(v.design_approved, pick.is_some());
        assert_eq!(v.approved_option.as_deref(), pick);
    }
    fn capture(&mut self, name: &str) {
        if let Some(dir) = std::env::var_os("DOCKET_DESIGN_SHOTS") {
            self.s
                .save_offscreen_fixture(dir, &format!("{}-{name}", self.width));
        }
    }
    fn choose_at_desk(&mut self, label: &str) {
        let option = self.s.bounds(label);
        if option.bottom() > self.s.bounds("review desk actions").top() {
            self.s.scroll_at(option.center().x.into(), -925.);
        }
        self.click(label);
        self.click("Confirm pick");
    }
    fn answered(&mut self) {
        self.s.reveal("Answered", "›");
        self.click("Answered");
        self.click(&format!("answer {}", self.id));
    }
    fn write(&mut self) {
        use gpui::EntityInputHandler as _;
        let editor = self.s.shell.update(&mut self.s.app, |shell, _| {
            shell.inbox.editors.get(&self.id).unwrap().clone()
        });
        self.s
            .app
            .update_window(self.s.handle.into(), |_, w, cx| {
                editor.update(cx, |input, cx| {
                    input.replace_text_in_range(None, "yes", w, cx);
                });
            })
            .unwrap();
        let button = self.s.bounds("Send written answer");
        if button.bottom() > self.s.bounds("review desk actions").top() {
            self.s.scroll_at(button.center().x.into(), -925.);
        }
        assert!(
            self.s.bounds("Send written answer").bottom()
                <= self.s.bounds("review desk actions").top()
        );
        self.click("Send written answer");
    }
    fn click(&mut self, label: &str) {
        if label == "Change answer" {
            self.s.shell.update(&mut self.s.app, |s, _| {
                s.scroll.answer.set_offset(point(px(0.), px(-400.)));
            });
            self.s.draw();
        }
        self.s.hit(label);
        self.s.draw();
        self.s.draw();
    }
}

mod grid;

#[test]
fn far_design_review() {
    for width in [658, 1198] {
        let mut card = Card::new(width);
        card.click("Review options");
        card.capture("local-design");
        card.click("Trend/peaks-after.png");
        card.capture("local-viewer");
        card.click("Paired");
        card.capture("local-compare");
        card.click("Single");
        card.click("Close");
        let rows = card.store.list().unwrap();
        let s = &mut card.s;
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(s.dir.path());
            shell.machines.fixture("list", vec![]);
        });
        s.draw();
        s.hit("work_mac");
        let urls = rows.first().unwrap().evidence.clone();
        let last = urls.last().unwrap().clone();
        s.shell.update(&mut s.app, |shell, _| {
            for (url, name) in urls
                .iter()
                .zip(["base", "peak", "plain", "notice", "base", "bars", "plain"])
            {
                shell.machines.image_fixture.insert(
                    url.clone(),
                    fs::read(s.dir.path().join(format!("{name}.png"))).unwrap(),
                );
            }
            shell.machines.fixture("connected", rows);
        });
        s.draw();
        s.draw();
        assert!(s.visible("Retry"));
        assert!(!s.visible("Pick Peaks"));
        card.capture("far-failed");
        let s = &mut card.s;
        s.shell.update(&mut s.app, |shell, _| {
            shell
                .machines
                .image_fixture
                .insert(last, fs::read(s.dir.path().join("warning.png")).unwrap());
        });
        s.hit("Retry");
        s.draw();
        s.draw();
        card.capture("far-design");
        assert!(card.s.visible("Trend/peaks-after.png"));
        card.click("Trend/peaks-after.png");
        assert!(
            !card
                .s
                .shell
                .update(&mut card.s.app, |shell, _| shell.showing_pairs())
        );
        let single = card.s.bounds("Image viewer");
        let strip = card.s.bounds("Actions apply to work_mac only.");
        assert!(single.top() >= strip.bottom());
        if width == 1198 {
            assert!(single.left() >= card.s.bounds("Divider").left());
        }
        card.capture("far-viewer");
        card.click("Paired");
        assert!(
            card.s
                .shell
                .update(&mut card.s.app, |shell, _| shell.showing_pairs())
        );
        let paired = card.s.bounds("Image viewer");
        assert!(paired.top() >= strip.bottom());
        if width == 1198 {
            assert!(paired.left() < card.s.bounds("Divider").left());
        } else {
            assert_eq!(paired, single);
        }
        card.capture("far-compare");
        card.click("Close");
        card.click("Pick Peaks");
        assert!(card.s.visible("Sent"));
        let request: docket_core::remote::Request = card.s.shell.update(&mut card.s.app, |s, _| {
            serde_json::from_str(&s.machines.intent()).unwrap()
        });
        assert_eq!(request.target, card.id);
        assert_eq!(request.op, "answer");
        assert!(matches!(request.args,docket_core::remote::Args::Pick{pick} if pick == ["Peaks"]));
        card.check(None);
    }
}

fn assert_after(card: &mut Card, option: &str) {
    let png = card
        .s
        .shell
        .update(&mut card.s.app, |s, _| s.shot())
        .unwrap();
    let frame = image::load_from_memory(&png).unwrap().into_rgb8();
    let visible = |color| frame.pixels().filter(|p| p.0 == color).count() > 500;
    assert_eq!(visible([22, 245, 78]), option == "peaks", "Peaks After");
    assert_eq!(visible([235, 44, 207]), option == "bars", "Bars After");
    let path = card.s.state().viewer.unwrap();
    assert!(path.contains(&format!("Trend/{option}-after")), "{path}");
}

#[test]
fn switching_options_keeps_after_despite_identical_before_images() {
    for paired in [false, true] {
        let mut card = Card::new(658);
        // Both Before URLs serve base.png. Give each After an unmistakable color.
        for (name, color) in [("peak", [22u8, 245, 78]), ("bars", [235, 44, 207])] {
            image::RgbImage::from_pixel(360, 120, image::Rgb(color))
                .save(card.s.dir.path().join(format!("{name}.png")))
                .unwrap();
        }
        if paired {
            card.click("View 8 images");
            card.click("Next");
            card.click("Paired");
        } else {
            card.click("Review options");
            card.click("Trend/peaks-after.png");
        }
        assert_after(&mut card, "peaks");
        for _ in 0..5 {
            for (button, option) in [("Bars", "bars"), ("Peaks", "peaks")] {
                if paired {
                    let mut snapshot = crate::model::QuestionSnapshot::default();
                    snapshot
                        .records
                        .insert(card.s.dir.path().join("alpha"), card.store.list().unwrap());
                    card.s.shell.update(&mut card.s.app, |s, cx| {
                        s.model.as_mut().unwrap().set_questions(snapshot);
                        cx.notify();
                    });
                    card.s.draw();
                }
                card.click(button);
                let showing_pairs = card
                    .s
                    .shell
                    .update(&mut card.s.app, |s, _| s.showing_pairs());
                assert_eq!(showing_pairs, paired);
                assert_after(&mut card, option);
            }
        }
        card.check(None);
    }
}

#[test]
fn switching_options_keeps_the_change_or_falls_back_if_the_side_is_unavailable() {
    let mut card = Card::new(1198);
    fs::File::create_new(card.s.dir.path().join("fail")).unwrap();
    card.click("View 8 images");
    card.click("Next");
    card.click("Next");
    assert!(
        card.s
            .state()
            .viewer
            .unwrap()
            .contains("Alert/peaks-before")
    );
    card.click("Bars");
    assert!(card.s.state().viewer.unwrap().contains("Alert/bars-before"));
    card.click("Peaks");
    card.click("Next");
    assert!(card.s.state().viewer.unwrap().contains("Alert/peaks-after"));
    // Alert/bars-after failed to load, so use the first available Bars image.
    card.click("Bars");
    assert!(card.s.state().viewer.unwrap().contains("Trend/bars-before"));
}

#[test]
fn paired_design_changes_follow_the_selected_option() {
    for width in [658, 1198] {
        let mut card = Card::new(width);
        card.click("View 8 images");
        card.capture("design-single");
        card.click("Paired");
        card.capture("design-paired");
        card.click("Bars");
        assert!(card.s.state().viewer.unwrap().contains("Trend/bars-before"));
        card.s.list_key("right");
        assert!(card.s.state().viewer.unwrap().contains("Alert/bars-before"));
        card.click("Close");
        card.check(None);
    }
}

#[test]
fn design_card_at_both_widths() {
    for width in [658, 1198] {
        let mut card = Card::new(width);
        assert!(card.s.visible("question needs you"));
        card.capture("resting");
        card.check(None);
        assert_eq!(card.store.list().unwrap().len(), 1);
        assert!(card.s.visible("View 8 images"));
        card.click("View 8 images");
        assert!(
            card.s
                .state()
                .viewer
                .unwrap()
                .contains("Trend/peaks-before")
        );
        card.click("Bars");
        assert!(card.s.state().viewer.unwrap().contains("Trend/bars-before"));
        card.click("Next");
        assert!(card.s.state().viewer.unwrap().contains("Trend/bars-after"));
        assert_eq!(card.s.bounds("Close").top(), card.s.bounds("Next").top());
        card.capture("slideshow");
        card.click("Close");
        card.check(None);
        assert!(!card.s.visible("Pick Peaks"));
        card.click("Review options");
        // Read both colours from the same pinned-font window as the hit targets.
        let s = &mut card.s;
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: point(px(1.), px(1.)),
            ..Default::default()
        }));
        s.draw();
        let frame = docket_platform::headless_frame(&mut s.app, s.handle.into()).unwrap();
        let t = s.window_theme();
        for (label, color) in [
            ("recommendation", t.wash(t.accent, 15)),
            ("Pick Peaks", t.accent),
        ] {
            s.assert_frame_ink(label, &frame, color);
        }
        card.capture("open");
        card.click("Trend/peaks-after.png");
        assert!(card.s.state().viewer.unwrap().contains("Trend/peaks-after"));
        card.click("Close");
        card.check(None);
        card.click("Pick Peaks");
        card.check(Some("Peaks"));
        card.answered();
        assert!(!card.s.visible("question needs you"));
        card.capture("answered");
        assert!(card.s.visible("Trend/peaks-after.png"));
        card.click("Change answer");
        card.check(None);
        card.choose_at_desk("Neither");
        card.check(None);
        assert_eq!(
            card.reader.show(&card.id).unwrap().header.answer,
            Some(docket_core::question::Action::Pick(vec!["Neither".into()]))
        );
        card.answered();
        card.click("Change answer");
        card.check(None);
        card.write();
        card.check(None);
        assert_eq!(
            card.reader.show(&card.id).unwrap().header.answer,
            Some(docket_core::question::Action::Write("yes".into()))
        );
        card.answered();
        card.click("Change answer");
        card.check(None);
        card.choose_at_desk("Peaks");
        card.check(Some("Peaks"));
        let next = propose(&card.store, Some(card.id.clone()));
        let root = card.s.dir.path().join("alpha");
        card.s.shell.update(&mut card.s.app, |s, _| {
            s.model
                .as_mut()
                .unwrap()
                .questions
                .insert(root, card.store.list().unwrap());
        });
        card.s.draw();
        card.answered();
        assert!(!card.s.visible("question needs you"));
        card.capture("superseded");
        assert!(card.s.visible("Superseded"));
        assert!(!card.s.visible("Change answer"));
        assert!(!card.s.visible("Pick Peaks"));
        card.check(None);
        let verdict = card.reader.show_with_design(&next).unwrap().1.unwrap();
        assert_ne!(verdict.proposal, card.proposal);
        assert!(!verdict.design_approved);
        assert!(verdict.approved_option.is_none());
    }
}

#[test]
fn failed_option_has_no_pick_until_retry() {
    for width in [658, 1198] {
        let mut card = Card::new(width);
        let file = card.s.dir.path().join("fail");
        fs::File::create_new(&file).unwrap();
        let s = &mut card.s;
        let position = s.bounds("Review options").center();
        // Draw the press frame before the test executor drains the image jobs.
        s.app
            .update_window(s.handle.into(), |_, w, cx| {
                w.dispatch_event(
                    PlatformInput::MouseMove(MouseMoveEvent {
                        position,
                        ..Default::default()
                    }),
                    cx,
                );
                w.dispatch_event(
                    PlatformInput::MouseDown(MouseDownEvent {
                        position,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
                cx.set_global(Targets::default());
                w.draw(cx).clear(cx);
                assert!(cx.global::<Targets>().0.contains_key("Loading proposal"));
                assert!(!cx.global::<Targets>().0.contains_key("Pick Peaks"));
            })
            .unwrap();
        if let Some(dir) = std::env::var_os("DOCKET_DESIGN_SHOTS") {
            s.save_offscreen_fixture(dir, &format!("{width}-loading"));
        }
        s.release(position.x.into(), position.y.into());
        s.draw();
        let menu = card.s.bounds(&format!("More actions for {}", card.id));
        assert!(menu.bottom() <= card.s.bounds("build indicator").top());
        card.s
            .assert_ink("Image unavailable", |t| t.wash(t.colors[2], 9));
        card.capture("failed");
        assert!(!card.s.visible("Pick Bars"));
        assert!(!card.s.visible("Pick Peaks"));
        card.check(None);
        fs::remove_file(file).unwrap();
        card.click("Retry");
        card.click("Pick Bars");
        card.check(Some("Bars"));
    }
}
