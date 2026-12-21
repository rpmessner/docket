use super::*;

const LINE: &str = "Continuous line with hourly markers";
const BARS: &str = "Vertical bars with hourly intervals";

fn forecast(store: &Questions, named: bool, count: usize) -> String {
    let mut evidence = Vec::new();
    let mut options = Vec::new();
    let mut mapping = Vec::new();
    for option in ["Line", "Bars", "Area", "Dots"].into_iter().take(count) {
        let name = match (named, option) {
            (true, "Line") => LINE,
            (true, "Bars") => BARS,
            _ => option,
        };
        options.push(name.to_owned());
        let mut changes = Vec::new();
        for change in ["Wind", "Waves", "Visibility"] {
            let url = |side| {
                format!(
                    "https://github.com/demo/alpha/blob/{}/test-1.1/{change}/{option}-{side}.png?raw=true",
                    "a".repeat(40)
                )
            };
            let before = url("before");
            let after = url("after");
            let pair = change != "Visibility" && (!named || option == "Line");
            if pair {
                evidence.push(before.clone());
            }
            evidence.push(after.clone());
            let pictures = match (named, pair) {
                (true, true) => format!(r#"{{"before":"{before}","after":"{after}"}}"#),
                (true, false) => format!(r#"{{"after":"{after}"}}"#),
                (false, true) => format!(r#"["{before}","{after}"]"#),
                (false, false) => format!(r#"["{after}"]"#),
            };
            changes.push(format!(r#""{change}":{pictures}"#));
        }
        mapping.push(format!(r#""{name}":{{{}}}"#, changes.join(",")));
    }
    options.push("Neither".into());
    let json = format!(r#"{{{},"Neither":{{}}}}"#, mapping.join(","));
    store.create_design(Draft {
        ticket: Some("test-1.1".into()), pull: None, kind: Kind::Design,
        title: "Which chart makes the afternoon crossing easiest to plan?".into(),
        ask: "Compare Wind speed, Waves and Visibility for the 12 hours after sunrise at North Pier. Which style makes it easiest to spot a short stretch of rough weather without losing sight of the rest of the day?".into(),
        recommendation: Some(if named { BARS } else { "Bars" }.into()), options, evidence, asked_by: None,
    }, serde_json::from_str(&json).unwrap(), None).unwrap().header.id
}

mod charts;
fn station(width: u16, named: bool, count: usize) -> Card {
    let card = Card::with_proposal(width, |store| forecast(store, named, count));
    charts::draw(card.s.dir.path());
    card
}

#[test]
fn far_named_grid() {
    for width in [658, 1198] {
        let mut card = station(width, true, 2);
        card.click("Review options");
        card.capture("local-grid");
        let rows = card.store.list().unwrap();
        let s = &mut card.s;
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(s.dir.path());
            shell.machines.fixture("list", vec![]);
            for url in &rows.first().unwrap().evidence {
                let mut parts = url.trim_end_matches("?raw=true").rsplit('/');
                let file = parts.next().unwrap();
                let change = parts.next().unwrap();
                let bytes = fs::read(s.dir.path().join(format!("{change}-{file}"))).unwrap();
                shell.machines.image_fixture.insert(url.clone(), bytes);
            }
        });
        s.draw();
        s.hit("work_mac");
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.fixture("connected", rows);
        });
        s.draw();
        s.draw();
        card.capture("far-grid");
        let line = card.s.bounds("Wind/Line-after.png");
        let bars = card.s.bounds("Wind/Bars-after.png");
        assert_eq!(line.top(), bars.top());
        assert!(line.right() <= bars.left());
        card.click("Wind/Bars-after.png");
        assert!(card.s.visible("Image viewer"));
        card.click("Paired");
        assert!(card.s.visible("Shared Before"));
        assert!(card.s.visible(&format!("After · {BARS}")));
        card.click("Close");
        card.click("Pick B");
        assert!(card.s.visible("Sent"));
        card.check(None);
    }
}

#[test]
fn grid_columns() {
    for count in [3, 4] {
        for (width, maximum) in [(658, false), (1198, false), (1198, true)] {
            let mut card = station(width, true, count);
            if maximum {
                card.s
                    .shell
                    .update(&mut card.s.app, |s, _| s.set_split(Some(1)).unwrap());
                card.s.draw();
            }
            card.click("Review options");
            card.capture(&format!(
                "{count}-{}",
                if maximum { "maximum" } else { "default" }
            ));
            if width == 1198 && !maximum {
                assert!(!card.s.visible("Pick C"));
                assert!(card.s.visible("Next option"));
            } else {
                assert!(card.s.visible("Pick C"));
            }
            for (letter, name, option) in [("A", LINE, "Line"), ("B", BARS, "Bars")] {
                assert!(card.s.visible(&format!("{letter} · {name}")));
                let pick = card.s.bounds(&format!("Pick {letter}"));
                assert!(pick.size.height <= px(32.));
                let picture = card.s.bounds(&format!("Wind/{option}-after.png"));
                // The kit hit marker is inside the button's one-pixel border.
                assert_eq!(pick.left(), picture.left() + px(1.));
                assert_eq!(pick.right(), picture.right() - px(1.));
                assert!(pick.top() >= picture.bottom());
            }
            let (last, answer) = if count == 4 {
                ("Pick D", "Dots")
            } else {
                ("Pick C", "Area")
            };
            for _ in 1..count {
                if card.s.visible(last) {
                    break;
                }
                card.click("Next option");
            }
            assert!(card.s.bounds(last).right() <= px(f32::from(width)));
            card.click(last);
            card.check(Some(answer));
        }
    }
}

#[test]
fn narrow_grid_keeps_before_beside_each_option() {
    let mut card = station(1198, true, 3);
    card.s
        .shell
        .update(&mut card.s.app, |s, _| s.set_split(Some(99)).unwrap());
    card.s.draw();
    card.click("Review options");
    for (letter, option) in [("A", "Line"), ("B", "Bars"), ("C", "Area")] {
        if option != "Line" {
            card.click("Next option");
        }
        let before = card.s.bounds("Wind/Line-before.png");
        let after = card.s.bounds(&format!("Wind/{option}-after.png"));
        let pick = card.s.bounds(&format!("Pick {letter}"));
        assert_eq!(before.top(), after.top());
        assert!(
            before.right() < after.left()
                && after.right() < card.s.bounds("measured question").right()
        );
        assert_eq!(pick.center().x, after.center().x);
    }
    card.click("Previous option");
    card.s.scroll_at(1100., -200.);
    card.s.draw();
    assert!(card.s.bounds("Pick B").bottom() < card.s.bounds("build indicator").top());
    card.click("Pick B");
    card.check(Some(BARS));
}

#[test]
fn two_long_names_keep_one_line_picks_inside_the_card() {
    for width in [658, 1198] {
        let mut card = station(width, true, 2);
        card.click("Review options");
        let s = &mut card.s;
        assert!(s.visible(&format!("A · {LINE}")));
        assert!(s.visible(&format!("B · {BARS}")));
        let panel = s.bounds("measured question");
        let a = s.bounds("Pick A");
        let b = s.bounds("Pick B");
        assert!(panel.left() < a.left() && a.right() < b.left() && b.right() < panel.right());
        assert_eq!(a.top(), b.top());
        assert!(a.size.height <= px(32.) && b.size.height <= px(32.));
        card.click("Pick B");
        card.check(Some(BARS));
    }
}

#[test]
fn preview_keeps_dark_surround_and_crops_panorama() {
    for width in [658, 1198] {
        let mut card = station(width, true, 2);
        card.s
            .app
            .simulate_window_scale_factor_change(card.s.handle.into(), 1.);
        image::RgbImage::from_pixel(1600, 100, image::Rgb([0, 255, 0]))
            .save(card.s.dir.path().join("Wind-Line-after.png"))
            .unwrap();
        card.click("Review options");
        let s = &mut card.s;
        let tile = "Wind/Line-after.png";
        let bounds = s.bounds(tile);
        let position = bounds.center();
        let check = |s: &mut Session, color| {
            s.draw();
            let frame = docket_platform::headless_frame(&mut s.app, s.handle.into()).unwrap();
            s.assert_frame_ink(tile, &frame, 0x0010_101b);
            s.assert_frame_ink(tile, &frame, color);
            let pixel = |x, y| frame.get_pixel(u32::from(x), u32::from(y)).0;
            // The corner stays outside the rounded tile even while highlighted.
            assert_eq!(
                pixel(bounds.left(), bounds.top()),
                pixel(bounds.left() - px(2.), bounds.top())
            );
            // A contained 16:1 strip would not reach ten pixels above center.
            assert_eq!(pixel(position.x, position.y - px(10.)), [0, 255, 0, 255]);
        };
        check(s, 0x0000_ff00);
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        let accent = s.window_theme().accent;
        check(s, accent);
        s.press(position.x.into(), position.y.into());
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent::default()));
        check(s, 0x0094_e2d5);
    }
}

#[test]
fn forecast_grid() {
    for width in [658, 1198] {
        let mut card = station(width, true, 3);
        card.click("Review options");
        card.capture("card");
        assert!(card.s.visible("No Before"));
        assert!(card.s.visible("Pick A"));
        card.click("View 11 images");
        assert!(card.s.state().viewer.unwrap().contains("Wind/Line-after"));
        card.click(BARS);
        card.capture("single");
        assert!(card.s.state().viewer.unwrap().contains("Wind/Bars-after"));
        card.click("Paired");
        card.capture("paired");
        assert!(card.s.visible("Shared Before"));
        card.click("Next");
        card.click("Area");
        assert!(card.s.state().viewer.unwrap().contains("Waves/Area-after"));
        card.click(BARS);
        card.click("Next");
        card.capture("missing");
        assert!(card.s.visible("After only"));
        card.click("Paired");
        assert!(
            !card
                .s
                .shell
                .update(&mut card.s.app, |s, _| s.showing_pairs())
        );
        card.click("Previous");
        assert!(
            card.s
                .shell
                .update(&mut card.s.app, |s, _| s.showing_pairs())
        );
        card.click("Single");
        card.click("Shared Before");
        assert!(card.s.state().viewer.unwrap().contains("Waves/Line-before"));
        card.click("Paired");
        assert!(card.s.visible(&format!("After · {BARS}")));
        card.check(None);
    }
}

#[test]
fn forecast_legacy() {
    for width in [658, 1198] {
        let mut card = station(width, false, 3);
        card.click("Review options");
        card.capture("legacy-card");
        card.click("Wind/Bars-after.png");
        card.capture("legacy-single");
        card.click("Paired");
        card.capture("legacy-paired");
        card.click("Next");
        card.click("Next");
        card.capture("legacy-missing");
        assert!(
            card.s
                .state()
                .viewer
                .unwrap()
                .contains("Visibility/Bars-after")
        );
    }
}
