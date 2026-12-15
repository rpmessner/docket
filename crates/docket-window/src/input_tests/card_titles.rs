use super::{COMPLETE, Model, Session, TextTargets};
use crate::pulls::tests::{SAMPLE, stub};
use std::io::Write as _;

const TITLE: &str = "Should we keep the last published timetable available while the station team tests the new platform assignments for May?";

fn measure(s: &mut Session, card: &str, text: &str) -> bool {
    s.app.update(|cx| cx.set_global(TextTargets::default()));
    s.draw();
    let frame = s.bounds(card);
    let layout = s
        .app
        .update(|cx| cx.global::<TextTargets>().0[text].clone());
    let bounds = layout.bounds();
    let end = layout.position_for_index(text.len());
    let right = (0..=text.len())
        .filter_map(|i| layout.position_for_index(i))
        .map(|p| p.x)
        .max()
        .unwrap();
    let fits = end.is_some()
        && right <= frame.right()
        && bounds.left() >= frame.left()
        && bounds.bottom() <= frame.bottom();
    let clear = card != "measured question" || bounds.bottom() <= s.bounds("ask text").top();
    writeln!(
        std::io::stdout().lock(),
        "{card} frame {frame:?}, layout {bounds:?}, right {right:?}, end {end:?}, fits {fits}"
    )
    .unwrap();
    fits && clear
}

#[test]
fn decision_card_titles() {
    assert_eq!(TITLE.len(), 120);
    let mut failures = Vec::new();
    for (width, share) in [
        (1000., 99),
        (1318., 50),
        (2398., 50),
        (658., 50),
        (1198., 65),
    ] {
        let mut s = Session::sized(width, 1150.);
        let root = s.dir.path().join("alpha");
        let mut model = Model::default();
        let ticket = COMPLETE
            .replace("test-1", "test-2")
            .replace("Read me", TITLE);
        std::fs::File::create_new(root.join("tickets/test-2.md"))
            .unwrap()
            .write_all(ticket.as_bytes())
            .unwrap();
        model.add_repo(docket_core::Repository::load(&root).unwrap());
        let step = docket_core::steps::Steps::open(&root)
            .unwrap()
            .create(
                Some("test-1.1"),
                TITLE,
                "Publish the timetable.",
                None,
                "t99",
            )
            .unwrap();
        let instruction = format!("Instruction {}", step.id);
        model.steps.insert(root, vec![step]);
        s.shell.update(&mut s.app, |shell, _| {
            shell.model = Some(model);
            shell.set_split(Some(share)).unwrap();
        });
        let (_, id) = s.ask_named(None, "test-1.1", TITLE);
        stub(
            s.dir.path(),
            &format!("echo '{}'", SAMPLE.replace("Rebuild index", TITLE)),
        );
        s.draw();
        if width < 860. {
            s.hit("Decisions");
        }
        s.hit("Questions");
        let mut check = |s: &mut Session, name, card: &str, text: &str| {
            writeln!(std::io::stdout().lock(), "window {width} {name}").unwrap();
            if !measure(s, card, text) {
                failures.push((width, name));
            }
        };
        check(&mut s, "question", "measured question", TITLE);

        s.hit("Accept");
        for (tab, card, text) in [
            ("Your steps", instruction.as_str(), TITLE),
            ("Pull requests", "measured pull", &format!("#7   {TITLE}")),
            ("Work approvals", "read go test-2", TITLE),
        ] {
            s.reveal(tab, "›");
            s.hit(tab);
            check(&mut s, tab, card, text);
            if tab == "Pull requests" {
                s.hit("pull row");
                check(&mut s, "expanded pull", card, text);
            }
        }
        s.reveal("Answered", "›");
        s.hit("Answered");
        s.hit(&format!("answer {id}"));
        check(&mut s, "answered", "measured question", TITLE);
    }
    assert!(failures.is_empty(), "{failures:?}");
}
