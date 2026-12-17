use super::*;

fn forecast(store: &Questions, named: bool, count: usize) -> String {
    let mut evidence = Vec::new();
    let mut options = Vec::new();
    let mut mapping = Vec::new();
    for option in ["Line", "Bars", "Area", "Dots"].into_iter().take(count) {
        options.push(option.to_owned());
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
        mapping.push(format!(r#""{option}":{{{}}}"#, changes.join(",")));
    }
    options.push("Neither".into());
    let json = format!(r#"{{{},"Neither":{{}}}}"#, mapping.join(","));
    store.create_design(Draft {
        ticket: Some("test-1.1".into()), pull: None, kind: Kind::Design,
        title: "Which chart makes the afternoon crossing easiest to plan?".into(),
        ask: "Compare Wind speed, Waves and Visibility for the 12 hours after sunrise at North Pier. Which style makes it easiest to spot a short stretch of rough weather without losing sight of the rest of the day?".into(),
        recommendation: Some("Bars".into()), options, evidence, asked_by: None,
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
        card.click("Paired");
        assert!(card.s.visible("Shared Before"));
        card.click("Close");
        card.click("Pick Bars");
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
                assert!(!card.s.visible("Pick Area"));
                assert!(card.s.visible("Next option"));
            } else {
                assert!(card.s.visible("Pick Area"));
            }
            for option in ["Line", "Bars"] {
                let pick = card.s.bounds(&format!("Pick {option}"));
                let picture = card.s.bounds(&format!("Wind/{option}-after.png"));
                // The kit hit marker is inside the button's one-pixel border.
                assert_eq!(pick.left(), picture.left() + px(1.));
                assert_eq!(pick.right(), picture.right() - px(1.));
                assert!(pick.top() >= picture.bottom());
            }
            let last = if count == 4 { "Pick Dots" } else { "Pick Area" };
            for _ in 1..count {
                if card.s.visible(last) {
                    break;
                }
                card.click("Next option");
            }
            assert!(card.s.bounds(last).right() <= px(f32::from(width)));
            card.click(last);
            card.check(last.strip_prefix("Pick "));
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
    for option in ["Line", "Bars", "Area"] {
        if option != "Line" {
            card.click("Next option");
        }
        let before = card.s.bounds("Wind/Line-before.png");
        let after = card.s.bounds(&format!("Wind/{option}-after.png"));
        let pick = card.s.bounds(&format!("Pick {option}"));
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
    assert!(card.s.bounds("Pick Bars").bottom() < card.s.bounds("build indicator").top());
    card.click("Pick Bars");
    card.check(Some("Bars"));
}

#[test]
fn forecast_grid() {
    for width in [658, 1198] {
        let mut card = station(width, true, 3);
        card.click("Review options");
        card.capture("card");
        assert!(card.s.visible("No Before"));
        assert!(card.s.visible("Pick Line"));
        card.click("View 11 images");
        assert!(card.s.state().viewer.unwrap().contains("Wind/Line-after"));
        card.click("Bars");
        card.capture("single");
        assert!(card.s.state().viewer.unwrap().contains("Wind/Bars-after"));
        card.click("Paired");
        card.capture("paired");
        assert!(card.s.visible("Shared Before"));
        card.click("Next");
        card.click("Area");
        assert!(card.s.state().viewer.unwrap().contains("Waves/Area-after"));
        card.click("Bars");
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
        assert!(card.s.visible("After · Bars"));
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
