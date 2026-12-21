use super::*;
mod published;

const ID: &str = "docket-av0";
const BASE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HEAD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const PICK: &str = "q1 fingerprint Keep colour";
fn fixture_image(repo: &str, ticket: &str, change: &str, file: &str) -> String {
    format!("https://github.com/{repo}/blob/{BASE}/{ticket}/{change}/{file}.png?raw=true")
}
fn image(file: &str) -> String {
    fixture_image("demo/alpha", ID, "badge", file)
}
fn body() -> String {
    format!(
        "## Summary\nTickets: {ID}\nDesign: {ID} {PICK}\nVisual change: {ID}/badge: Change the badge\n\n## Evidence\nCaptured: {BASE} {HEAD}\n\nChange | Before | After\n---|---|---\n{ID}/badge | ![base]({}) | ![head]({})",
        image("before"),
        image("after")
    )
}
fn fixture() -> Designs {
    Designs {
        known: BTreeSet::from([ID.into()]),
        marked: BTreeMap::from([(
            ID.into(),
            Some(Pick {
                identity: PICK.into(),
                answered: Some("now".into()),
                changes: vec!["badge".into()],
                proposal_images: vec![image("proposal")],
            }),
        )]),
        ..Designs::default()
    }
}

#[test]
fn specified_requires_the_same_named_pairs_for_publication_and_screen() {
    let source = body().replace(
        &format!("{ID} {PICK}"),
        "Specified: the owner described the look",
    );
    let designs = Designs {
        known: BTreeSet::from([ID.into()]),
        specified: BTreeMap::from([(ID.into(), "Change the badge".into())]),
        origin: forge::design_origin("https://github.com/demo/alpha"),
        ..Designs::default()
    };
    let check = |text: &str| {
        let result = designs.check_body(text, BASE, HEAD, &[ID]);
        let screen = designs.check(text, ID, "demo/alpha", BASE, HEAD);
        assert_eq!(result.gaps.is_empty(), screen.gaps.is_empty(), "{text}");
        assert_eq!(result.images, screen.images);
        result
    };
    let result = check(&source);
    assert_eq!(result.gaps, []);
    assert_eq!(result.images.len(), 2);
    for bad in [
        format!("{source}\n{ID}/extra | before | after"),
        source.replace("Visual change:", "Example:"),
        source.replace("/badge |", "/extra |"),
        source.replace("Design:", "Example:"),
        source.replace(
            "Design:",
            "Design: Specified: the owner described the look\nDesign:",
        ),
        source.replace("the owner described the look", "other"),
        source.replace("/badge:", "/badge: first\nVisual change: docket-av0/badge:"),
    ] {
        assert!(!check(&bad).gaps.is_empty(), "{bad}");
    }
    for invalid in [
        fixture(),
        Designs {
            known: designs.known.clone(),
            ..Designs::default()
        },
    ] {
        assert_ne!(invalid.check_body(&source, BASE, HEAD, &[ID]).gaps, []);
        let screen = invalid.check(&source, ID, "demo/alpha", BASE, HEAD);
        assert_ne!(screen.gaps, []);
        assert_eq!(screen.tickets, [ID]);
    }
}
fn review(text: &str) -> Review {
    fixture().check(text, "feat/docket-av0-index", "demo/alpha", BASE, HEAD)
}
#[test]
fn publication_requires_exact_build_membership_and_selected_changes() {
    let mut designs = fixture();
    let other = "docket-abc";
    designs.known.insert(other.into());
    let mixed = body().replace(&format!("Tickets: {ID}"), &format!("Tickets: {ID} {other}"));
    let both = &[ID, other][..];
    assert_eq!(designs.check_body(&mixed, BASE, HEAD, both).gaps, []);
    for (source, tickets, item) in [
        (body(), both, "Tickets"),
        (mixed.clone(), &[ID], "Tickets"),
        (body(), &[ID, ID], "Tickets"),
        (body(), &[other], "design ticket"),
        (body(), &[ID, "docket-xyz"], "Tickets"),
        (
            mixed.replace(
                "## Evidence",
                &format!("Design: {other} {PICK}\n\n## Evidence"),
            ),
            both,
            "Design",
        ),
        (
            format!("{}\n{ID}/extra | before | after", body()),
            &[ID],
            "Evidence",
        ),
    ] {
        let review = designs.check_body(&source, BASE, HEAD, tickets);
        assert!(review.gaps.iter().any(|gap| gap.item == item), "{review:?}");
    }
}

#[test]
fn complete_and_repeated_widths() {
    let text = body();
    let row = text.lines().last().unwrap().replace(".png", "-wide.png");
    let checked = review(&format!("{text}\n{row}"));
    assert!(checked.gaps.is_empty(), "{checked:?}");
    assert_eq!(checked.images.len(), 4);
}
#[test]
fn changing_the_repository_case_does_not_make_proposal_art_a_capture() {
    let text = body().replace(
        &image("before"),
        &image("proposal").replace("demo/alpha", "Demo/Alpha"),
    );
    let r = review(&text);
    assert_eq!(r.gaps[0].item, "Before");
}
#[test]
fn rejects_each_bad_declaration_and_pair() {
    let text = body();
    for (from, to, reason) in [
        ("Tickets:", "Other:", "Tickets"),
        ("Tickets:", "Tickets: docket-zzz\nTickets:", "Tickets"),
        ("Tickets:", "Tickets: docket-av0,", "Tickets"),
        ("Design:", "Other:", "Design"),
        ("Design:", "Design: docket-xx q2 x A\nDesign:", "Design"),
        (
            "Visual change:",
            "Visual change: docket-av0/other: new\nVisual change:",
            "Visual change",
        ),
        ("Visual change:", "> Visual change:", "Visual change"),
        ("Tickets:", "Tickets: docket-unknown,", "Tickets"),
        ("![base]", "![other](two.png) ![base]", "Before"),
        ("![head]", "~~![head](other.png)~~ [head]", "After"),
        (
            "Design:",
            "Design: docket-av0 q1 fingerprint Keep colour\nDesign:",
            "Design",
        ),
        ("q1", "q2", "Design"),
        ("fingerprint", "obsolete", "Design"),
        ("Keep colour", "Other", "Design"),
        (
            "Visual change:",
            "## Not verified\nVisual change:",
            "Visual change",
        ),
        (
            "Visual change:",
            "Visual change: docket-av0/badge: extra\nVisual change:",
            "Visual change",
        ),
        ("Change the badge", "", "Visual change"),
        ("Captured:", "Other:", "Captured"),
        ("Captured:", "Captured: x y\nCaptured:", "Captured"),
        ("Captured: a", "Captured: c", "Captured"),
        (HEAD, "abc1234", "Captured"),
        ("## Evidence", "## Test", "Before"),
        ("Change |", "Feature |", "Before"),
        ("badge |", "other |", "Before"),
        ("![base]", "[base]", "Before"),
        ("![head]", "[head]", "After"),
        ("after.png", "proposal.png", "After"),
        ("after.png", "before.png", "After"),
        ("demo/alpha", "demo/other", "Before"),
        ("/badge/before", "/badge/../before", "Before"),
        ("/badge/after", "/other/after", "After"),
        (".png?raw=true", ".png", "Before"),
        (
            "blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "blob/main",
            "Before",
        ),
    ] {
        let r = review(&text.replace(from, to));
        assert!(
            r.gaps.iter().any(|g| g.item == reason),
            "{from} -> {to}: {r:?}"
        );
    }
}
#[test]
fn examples_quotes_comments_and_prose_do_not_mark_a_pull() {
    let text = body();
    for example in [
        format!("```\n{text}\n```"),
        format!("<!--\n{text}\n-->"),
        format!("> {}", text.replace('\n', "\n> ")),
        format!("## Summary\nSee {ID} or `Tickets: {ID}`"),
    ] {
        assert_eq!(
            fixture().check(&example, "feat/docket-av00", "demo/alpha", BASE, HEAD),
            Review::default()
        );
        assert_eq!(review(&example).gaps.len(), 6);
    }
}
#[test]
fn rendered_ticket_line_alone_can_mark_work() {
    let text = body()
        .replace("Tickets: docket-av0", "**Tickets:** `docket-av0`")
        .replace("docket-av0/badge |", "`docket-av0/badge` |");
    let r = fixture().check(&text, "no-ticket", "demo/alpha", BASE, HEAD);
    assert_eq!(r.tickets, [ID]);
    assert_eq!(r.gaps, []);
}
#[test]
fn unmarked_rows_ignore_broken_proposals() {
    let mut designs = fixture();
    designs.unreadable = true;
    assert_eq!(
        designs.check(
            "## Summary\nSee docket-av0",
            "feat/docket-av0.1",
            "demo/alpha",
            BASE,
            HEAD
        ),
        Review::default()
    );
    let r = designs.check(&body(), "feat/other", "demo/alpha", BASE, HEAD);
    assert!(r.unreadable);
    assert_eq!(r.gaps.len(), 1);
}
#[test]
fn refuses_extra_images_instead_of_hiding_them() {
    let text = body();
    let row = text.lines().last().unwrap();
    let extra = (0..8)
        .map(|i| row.replace(".png", &format!("-{i}.png")))
        .collect::<Vec<_>>()
        .join("\n");
    let r = review(&format!("{text}\n{extra}"));
    assert_eq!(r.gaps[0].item, "screenshots");
}
#[test]
fn branch_cannot_hide_second_marked_ticket() {
    let mut designs = fixture();
    designs.marked.insert("docket-warn".into(), None);
    let r = designs.check(
        &body(),
        "fix/docket-av0-docket-warn",
        "demo/alpha",
        BASE,
        HEAD,
    );
    assert!(
        r.gaps
            .iter()
            .any(|g| g.subject == "docket-warn" && g.item == "Tickets")
    );
    assert!(r.gaps.iter().any(|g| g.reason.contains("approval")));
}
#[test]
fn replay_158_badge_pictures_do_not_cover_warnings() {
    let mut designs = fixture();
    designs
        .marked
        .get_mut(ID)
        .unwrap()
        .as_mut()
        .unwrap()
        .changes
        .push("warning-colours".into());
    let r=designs.check("## Summary\nA project button now shows one number meaning needs you.\n\n## Evidence\nBefore | After\n---|---\n![wide](https://github.com/demo/alpha/blob/d6c3582/docket-av0/before.png?raw=true) | ![wide](after.png)\n\n**Not verified:** warnings lose colour.","feat/docket-av0-badges","demo/alpha",BASE,HEAD);
    assert_eq!(r.gaps.len(), 9, "{r:?}");
    assert!(
        r.gaps
            .iter()
            .any(|gap| gap.to_string() == "docket-av0/warning-colours: missing After")
    );
}

fn picture_fixture() -> Designs {
    let mut designs = fixture();
    let pick = designs.marked.get_mut(ID).unwrap().as_mut().unwrap();
    pick.changes = (1..=7).map(|i| format!("step{i}")).collect();
    designs
}
// Seven changes give fourteen required captures. `extras` pictures precede the Evidence table
// when `extras_first`, and follow it otherwise.
fn picture_body(extras: usize, extras_first: bool) -> String {
    let mut summary = vec![
        "## Summary".to_owned(),
        format!("Tickets: {ID}"),
        format!("Design: {ID} {PICK}"),
    ];
    summary.extend((1..=7).map(|i| format!("Visual change: {ID}/step{i}: Change step {i}")));
    let extra: Vec<String> = (1..=extras)
        .map(|i| {
            let url = fixture_image("demo/alpha", ID, "extra", &format!("shot{i}"));
            format!("![extra]({url})")
        })
        .collect();
    let rows: Vec<String> = (1..=7)
        .map(|i| {
            let before = fixture_image("demo/alpha", ID, &format!("step{i}"), "before");
            let after = fixture_image("demo/alpha", ID, &format!("step{i}"), "after");
            format!("{ID}/step{i} | ![base]({before}) | ![head]({after})")
        })
        .collect();
    let evidence = [
        "## Evidence".to_owned(),
        format!("Captured: {BASE} {HEAD}"),
        String::new(),
        "Change | Before | After".to_owned(),
        "---|---|---".to_owned(),
    ]
    .into_iter()
    .chain(rows)
    .collect::<Vec<_>>()
    .join("\n");
    let context = format!("## Context\n{}", extra.join(" "));
    let head = summary.join("\n");
    if extras_first {
        format!("{head}\n\n{context}\n\n{evidence}\n")
    } else {
        format!("{head}\n\n{evidence}\n\n{context}\n")
    }
}

#[test]
fn pictures_past_the_window_limit_are_named() {
    let designs = picture_fixture();
    let late = designs.check_body(&picture_body(6, true), BASE, HEAD, &[ID]);
    let gap = |step: usize, item: &'static str, picture: usize| Gap {
        subject: format!("{ID}/step{step}"),
        item,
        reason: format!("beyond the window's first 16, picture {picture}"),
    };
    assert_eq!(
        late.gaps,
        [
            gap(6, "Before", 17),
            gap(6, "After", 18),
            gap(7, "Before", 19),
            gap(7, "After", 20),
        ]
    );
    let screen = designs.check(&picture_body(6, true), ID, "demo/alpha", BASE, HEAD);
    assert_eq!(screen.gaps, late.gaps);
}

#[test]
fn pictures_after_the_evidence_table_pass_within_the_window_limit() {
    let designs = picture_fixture();
    let ok = designs.check_body(&picture_body(6, false), BASE, HEAD, &[ID]);
    assert_eq!(ok.gaps, []);
    assert_eq!(ok.images.len(), 14);
}
