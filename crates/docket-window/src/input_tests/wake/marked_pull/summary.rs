use super::*;
const READER: &str = "The ticket reader shows its state with the green sign and an Approval menu in place of the Withdraw approval button, keeping the title visible even on a narrow screen.";
const MENU: &str = "The menu lists the approval date and who can withdraw it.";
const CHANGES: [(&str, &str); 6] = [
    ("reader-658", READER),
    ("reader-1198", READER),
    ("menu-658", MENU),
    ("menu-1198", MENU),
    ("history", "Show previous approvals."),
    (
        "badge",
        "The project badge counts tickets that still need approval.",
    ),
];
fn proposal(store: &Questions) -> (String, String) {
    let mut evidence = vec![];
    let mut map = vec![];
    for (key, _) in CHANGES {
        let url = asset(key, "proposal");
        map.push(format!(r#""{key}":["{url}"]"#));
        evidence.push(url);
    }
    let q = store
        .create_design(
            Draft {
                ticket: Some("test-1.1".into()),
                pull: None,
                kind: Kind::Design,
                title: "Where should approval appear?".into(),
                ask: "Compare reader-658, reader-1198, menu-658, menu-1198, history and badge."
                    .into(),
                recommendation: None,
                options: vec!["Reader".into(), "Neither".into()],
                evidence,
                asked_by: None,
            },
            serde_json::from_str(&format!(
                r#"{{"Reader":{{{}}},"Neither":{{}}}}"#,
                map.join(",")
            ))
            .unwrap(),
            None,
        )
        .unwrap();
    store
        .respond(&q, Action::Pick(vec!["Reader".into()]))
        .unwrap();
    let id = q.header.id;
    let hash = store.show_with_design(&id).unwrap().1.unwrap().proposal;
    (id, hash)
}
fn body(id: &str, hash: &str) -> String {
    use std::fmt::Write as _;
    let mut text = format!("## Summary\nTickets: test-1.1\nDesign: test-1.1 {id} {hash} Reader\n");
    for (key, d) in CHANGES {
        writeln!(text, "Visual change: test-1.1/{key}: {d}").unwrap();
    }
    writeln!(
        text,
        "\n## Evidence\nCaptured: {BASE} {HEAD}\n\nChange | Before | After\n---|---|---"
    )
    .unwrap();
    for (key, _) in CHANGES {
        writeln!(
            text,
            "test-1.1/{key} | ![Before]({}) | ![After]({})",
            asset(key, "before"),
            asset(key, "after")
        )
        .unwrap();
    }
    text
}

#[test]
fn per_pull() {
    if !isolated("marked_pull::summary::per_pull") {
        return;
    }
    let (mut s, _, _, text) = fixture(658, false, 1360., proposal, body);
    refresh(&mut s, &text);
    s.hit("Show changes");
    s.draw();
    assert!(s.visible("Hide changes"));
    list_number(&s, &text, HEAD, 159);
    s.hit("Refresh");
    s.draw();
    assert!(s.visible("Show changes"));
    refresh(&mut s, &text);
    assert!(s.visible("Hide changes"));
    s.hit("Hide changes");
    s.draw();
    refresh(&mut s, &text);
    assert!(s.visible("Show changes"));
}

#[test]
fn compact() {
    if !isolated("marked_pull::summary::compact") {
        return;
    }
    let (mut s, _, _, text) = fixture(1198, false, 1360., proposal, body);
    refresh(&mut s, &text);
    s.hit("Project picker");
    s.draw();
    s.hit("All projects");
    s.draw();
    if !s.visible("Pull alpha #158") {
        s.hit("Pull requests");
        s.draw();
    }
    assert!(s.visible("Pull alpha #158"));
    assert!(s.visible("Design evidence ready · 6 changes · 12 pictures"));
}

#[test]
fn retry() {
    if !isolated("marked_pull::summary::retry") {
        return;
    }
    for width in [658, 1198] {
        let (mut s, _, _, text) = fixture(width, false, 1360., proposal, body);
        let fail = s.dir.path().join("fail");
        fs::File::create_new(&fail).unwrap();
        refresh(&mut s, &text);
        assert!(s.visible("Not ready · 1 of 6 changes needs fixes"));
        assert!(s.bounds("Download failed.").bottom() <= s.bounds("Visual").top());
        assert!(s.visible("badge After: Download failed"));
        assert!(s.visible("Show 5 passed changes"));
        fs::remove_file(fail).unwrap();
        s.hit("Retry design");
        s.draw();
        assert!(s.visible("Design evidence ready · 6 changes · 12 pictures"));
    }
}

fn grid(s: &mut Session, problem: bool) {
    let mut bottom = s.bounds("Visual").bottom();
    let mut keys = CHANGES;
    if problem {
        keys[1..=3].rotate_right(1);
    }
    for (key, _) in keys {
        let row = s.bounds(&format!("{key} row"));
        assert!(row.top() >= bottom);
        bottom = row.bottom();
        for (item, title) in [
            ("Visual change", "Visual"),
            ("Before", "Before"),
            ("After", "After"),
        ] {
            let cell = s.bounds(&format!("{key} {item} cell"));
            assert_eq!(cell.center().x, s.bounds(title).center().x);
            assert!(cell.top() >= row.top() && cell.bottom() <= bottom);
            for part in ["name", "description"] {
                let text = s.bounds(&format!("{key} {part}"));
                assert!(text.bottom() <= bottom && text.right() <= row.right());
                assert!(!text.intersects(&cell));
            }
        }
    }
}

#[test]
fn cards() {
    if !isolated("marked_pull::summary::cards") {
        return;
    }
    for width in [658, 1198] {
        for state in ["passed", "problem"] {
            let (mut s, _, _, mut text) = fixture(width, false, 1360., proposal, body);
            let expected = if state == "problem" {
                image::GrayImage::new(2396, 3920)
                    .save(s.dir.path().join("large.png"))
                    .unwrap();
                text = text.replace(&format!("![After]({})", asset("reader-658", "after")), "");
                "Not ready · 2 of 6 changes need fixes"
            } else {
                "Design evidence ready · 6 changes · 12 pictures"
            };
            refresh(&mut s, &text);
            assert_eq!(s.visible("Approve"), state == "passed");
            let name = format!("{state}-{width}");
            if let Some(dir) = std::env::var_os("BMW_OUT") {
                s.save_offscreen_fixture(dir, &name);
            }
            let title = s.bounds(expected);
            assert!(title.size.height <= gpui::px(26.));
            let problem = state == "problem";
            let show = if problem {
                "Show 4 passed changes"
            } else {
                "Show changes"
            };
            assert_eq!(s.visible("reader-658 Visual change: Passed"), problem);
            assert_eq!(s.visible("reader-658 After: Missing"), problem);
            assert_eq!(s.visible("menu-1198 Before: Replace"), problem);
            assert!(!s.visible("badge After cell"));
            if problem {
                assert!(
                    s.bounds("test-1.1/reader-658: missing After").bottom()
                        <= s.bounds("menu-1198 Before").top()
                );
                assert!(s.bounds("menu-1198 Before").bottom() <= s.bounds("Visual").top());
            }
            s.hit(show);
            s.draw();
            grid(&mut s, problem);
            for key in ["enter", "space"] {
                s.list_key(key);
                s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                    keystroke: gpui::Keystroke::parse(key).unwrap(),
                }));
                s.draw();
                assert_eq!(s.visible(show), key == "enter");
                assert_eq!(s.visible("badge After cell"), key == "space");
            }
            refresh(&mut s, &text);
            grid(&mut s, problem);
        }
    }
}
