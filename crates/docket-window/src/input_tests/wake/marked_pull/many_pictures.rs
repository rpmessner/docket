use super::*;
use std::fmt::Write as _;

fn large_proposal(store: &Questions) -> (String, String) {
    let images: std::collections::BTreeMap<_, _> = (1..=10)
        .map(|i| {
            let key = format!("run-{i:02}");
            let picture = asset(&key, "proposal");
            (key, vec![picture])
        })
        .collect();
    let json = serde_json::to_string(&images).unwrap();
    let design =
        serde_json::from_str(&format!(r#"{{"Relay list":{json},"Neither":{{}}}}"#)).unwrap();
    let question = store
        .create_design(
            Draft {
                ticket: Some("test-1.1".into()),
                pull: None,
                kind: Kind::Design,
                title: "How should Relay list its runs?".into(),
                ask: format!(
                    "Compare {}.",
                    images.keys().cloned().collect::<Vec<_>>().join(", ")
                ),
                options: vec!["Relay list".into(), "Neither".into()],
                recommendation: None,
                asked_by: None,
                evidence: images.into_values().flatten().collect(),
            },
            design,
            None,
        )
        .unwrap();
    store
        .respond(&question, Action::Pick(vec!["Relay list".into()]))
        .unwrap();
    let id = question.header.id;
    let pin = store.show_with_design(&id).unwrap().1.unwrap().proposal;
    (id, pin)
}

fn large_body(id: &str, pin: &str) -> String {
    let mut summary =
        format!("## Summary\nTickets: test-1.1\nDesign: test-1.1 {id} {pin} Relay list\n");
    let mut evidence =
        format!("\n## Evidence\nCaptured: {BASE} {HEAD}\n\nChange | Before | After\n---|---|---\n");
    for i in 1..=10 {
        let key = format!("run-{i:02}");
        writeln!(summary, "Visual change: test-1.1/{key}: Relay run {i}").unwrap();
        writeln!(
            evidence,
            "test-1.1/{key} | ![Before]({}) | ![After]({})",
            asset(&key, "before"),
            asset(&key, "after")
        )
        .unwrap();
    }
    format!("{summary}{evidence}")
}

fn open_pictures_for_range_label() -> Session {
    use gpui::{px, size};
    const START_HEIGHT: u16 = 920;
    let (mut s, _store, _, text) = fixture(
        658,
        false,
        f32::from(START_HEIGHT),
        large_proposal,
        large_body,
    );
    refresh(&mut s, &text);
    s.hit("View 10 changes");
    s.draw();
    let first = u32::from(s.bounds("Open comparison 1").top());
    let second = u32::from(s.bounds("Open comparison 2").top());
    let row = second.saturating_sub(first);
    // The card's action row is inset by 12px padding and its 1px border.
    let top = first.saturating_sub(13);
    let footer = u32::from(s.bounds("Showing 1–4 of 10").top());
    let outside = u32::from(START_HEIGHT).saturating_sub(footer.saturating_sub(top));
    let height = outside
        .saturating_add(row.saturating_mul(3))
        .saturating_add(8);
    let height = px(f32::from(u16::try_from(height).expect("fixture height")));
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            w.resize(size(px(658.), height));
            w.bounds_changed(cx);
        })
        .unwrap();
    s.draw();
    s
}

fn assert_range_label(s: &mut Session, expected: &str) {
    s.draw();
    let label = s.app.update(|cx| {
        let targets = &cx.global::<crate::input_tests::Targets>().0;
        targets
            .keys()
            .find(|name| name.starts_with("Showing "))
            .cloned()
    });
    let label = label.expect("the list displays its range");
    let panel = s.bounds("Pull request changes");
    let footer = s.bounds(&label);
    assert_eq!(label, expected, "panel {panel:?}, footer {footer:?}");
}

#[test]
fn picture_range_label_excludes_the_gutter_at_the_end() {
    if !isolated("marked_pull::many_pictures::picture_range_label_excludes_the_gutter_at_the_end") {
        return;
    }
    let mut s = open_pictures_for_range_label();
    let x = s.bounds("Open comparison 1").center().x.into();
    s.scroll_at(x, -2600.);
    assert_range_label(&mut s, "Showing 8–10 of 10");
}

#[test]
fn picture_range_label_counts_both_partly_visible_cards_in_the_middle() {
    if !isolated(
        "marked_pull::many_pictures::picture_range_label_counts_both_partly_visible_cards_in_the_middle",
    ) {
        return;
    }
    let mut s = open_pictures_for_range_label();
    let x = s.bounds("Open comparison 1").center().x.into();
    s.scroll_at(x, -784.);
    assert_range_label(&mut s, "Showing 4–7 of 10");
    // Cross into row 4's gutter without changing the virtual row range.
    s.scroll_at(x, -110.);
    assert_range_label(&mut s, "Showing 5–7 of 10");
    s.scroll_at(x, 110.);
    assert_range_label(&mut s, "Showing 4–7 of 10");
}

#[test]
fn picture_range_label_drops_a_card_exactly_when_only_its_padding_shows() {
    if !isolated(
        "marked_pull::many_pictures::picture_range_label_drops_a_card_exactly_when_only_its_padding_shows",
    ) {
        return;
    }
    let mut s = open_pictures_for_range_label();
    let x = s.bounds("Open comparison 1").center().x.into();
    s.scroll_at(x, -887.);
    assert_range_label(&mut s, "Showing 4–7 of 10");
    s.scroll_at(x, -1.);
    assert_range_label(&mut s, "Showing 5–7 of 10");
}

#[test]
fn last_change_opens_in_place_and_locked_approval_rechecks_all_twenty_pictures() {
    if !isolated(
        "marked_pull::many_pictures::last_change_opens_in_place_and_locked_approval_rechecks_all_twenty_pictures",
    ) {
        return;
    }
    let (mut s, store, _, text) = fixture(658, false, 900., large_proposal, large_body);
    refresh(&mut s, &text);
    assert!(s.visible("Design evidence ready · 10 changes · 20 pictures"));
    assert!(s.visible("Approve"));
    s.hit("View 10 changes");
    s.draw();
    assert!(s.visible("01  Relay run 1"));
    let box_ = s.bounds("Open comparison 1");
    s.scroll_at(box_.center().x.into(), -2600.);
    s.draw();
    assert!(s.visible("10  Relay run 10"));
    s.hit("Open comparison 10");
    s.draw();
    assert!(s.visible("10 of 10"));
    assert!(s.visible("Pane Before") && s.visible("Pane After"));
    s.list_key("escape");
    s.draw();
    assert!(s.visible("10  Relay run 10"));
    let focus = s
        .app
        .update_window(s.handle.into(), |_, w, cx| {
            w.focused(cx)
                .map(|h| format!("{h:?}: rendered {}", h.is_rendered(w)))
        })
        .unwrap();
    s.dispatch(gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
        is_held: false,
        prefer_character_input: false,
    }));
    s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    }));
    s.draw();
    assert!(
        s.visible("10 of 10"),
        "Enter should reopen the focused row after return: {focus:?}"
    );
    s.list_key("escape");
    s.list_key("escape");
    s.draw();
    assert!(s.visible("Approve"));

    // Invalidate only this fixture's disk cache. Change one late picture at the
    // I/O seam while keeping metadata/body unchanged since the displayed review.
    let dir = s.dir.path().to_owned();
    fs::remove_dir_all(dir.join("pull-images")).unwrap();
    let sample = SAMPLE
        .replace("\"number\":7", "\"number\":158")
        .replace("pull/7", "pull/158")
        .replace(
            "\"body\":\"\"",
            &format!(
                "\"baseRefOid\":\"{BASE}\",\"body\":{}",
                serde_json::to_string(&text).unwrap()
            ),
        );
    stub(
        &dir,
        &format!(
            "if [ \"$1\" = api ]; then echo \"$4\" >> '{0}/recheck.log'; case \"$4\" in *run-10/after.png*) printf corrupt; exit 0;; esac; exec /bin/cat '{0}/fixture.png'; fi\nprintf '%s' '{sample}'",
            dir.display()
        ),
    );
    s.hit("Approve");
    let checks = fs::read_to_string(dir.join("recheck.log")).unwrap();
    let locked: Vec<_> = checks.lines().take(20).collect();
    assert_eq!(locked.len(), 20, "{checks}");
    for i in 1..=10 {
        for side in ["before", "after"] {
            assert!(
                locked
                    .iter()
                    .any(|call| call.contains(&format!("run-{i:02}/{side}.png"))),
                "{checks}"
            );
        }
    }
    let receipts = Store::local(URL, store.root(), false).unwrap();
    assert_eq!(receipts.check(HEAD), Verdict::Missing);
}
