use super::{COMPLETE, Model, Session, TextTargets};
use crate::pulls::tests::{SAMPLE, stub};
use std::io::Write as _;

mod responses;

const TITLE: &str = "Should we keep the last published timetable available while the station team tests the new platform assignments for May?";
const LONG: &str = "Should we keep the weekend timetable on station displays while the maintenance team reviews the temporary platform assignments for the Wednesday morning trains?";
const CHILD: &str = "docket-dnc.37.17";
const REC: &str = "Keep the last published timetable until the station team confirms the new platform assignments for the morning trains.";

fn measure(s: &mut Session, slot: &str, text: &str, compact: bool) {
    s.app.update(|cx| cx.set_global(TextTargets::default()));
    s.draw();
    let frame = s.bounds(slot);
    let layout = s.app.update(|cx| {
        cx.global::<TextTargets>()
            .0
            .iter()
            .filter(|(_, layout)| frame.contains(&layout.bounds().origin))
            .find(|(shown, _)| {
                shown.as_str() == text
                    || shown
                        .strip_suffix('…')
                        .is_some_and(|prefix| text.starts_with(prefix))
            })
            .unwrap_or_else(|| panic!("missing {slot}: {text}"))
            .1
            .clone()
    });
    let shown = layout.text();
    if !compact {
        assert_eq!(shown, text);
    }
    let mut lines = std::collections::BTreeSet::new();
    let bounds = layout.bounds();
    assert!(
        bounds.top() >= frame.top() && bounds.bottom() <= frame.bottom(),
        "{slot}: {bounds:?} outside {frame:?}"
    );
    for i in shown.char_indices().map(|(i, _)| i).chain([shown.len()]) {
        let p = layout.position_for_index(i).unwrap();
        lines.insert(p.y);
        assert!(
            p.x >= frame.left() && p.x <= frame.right(),
            "{slot}: {shown} at {p:?} outside {frame:?}"
        );
    }
    if compact {
        assert!(lines.len() <= 2, "{slot}: {shown}");
        if frame.size.width < gpui::px(250.) {
            assert_eq!(lines.len(), 2);
            assert!(shown.ends_with('…'), "{slot}: {shown}");
        }
    }
    if slot == "recommendation slot" {
        assert!(frame.left() > s.bounds("recommendation").right());
        assert!(frame.right() < s.bounds("measured question").right());
    }
    if let Some((card, below)) = match slot {
        "title slot" => Some(("measured question", "ask text")),
        "pull title slot" => Some(("measured pull", "pull metadata")),
        _ => None,
    } {
        let card = s.bounds(card);
        assert!(frame.left() > card.left() && frame.right() < card.right());
        assert!(frame.bottom() <= s.bounds(below).top());
    }
}

fn check_cards(width: f32, share: u8, title: &str) {
    let mut s = Session::sized(width, 1500.);
    let root = s.dir.path().join("alpha");
    let mut model = Model::default();
    let ticket = COMPLETE.replace("test-1", CHILD).replace("Read me", title);
    std::fs::File::create_new(root.join(format!("tickets/{CHILD}.md")))
        .unwrap()
        .write_all(ticket.as_bytes())
        .unwrap();
    std::fs::File::create(root.join("docket.toml"))
        .unwrap()
        .write_all(b"prefix='docket'\n")
        .unwrap();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    let mut step = docket_core::steps::Steps::open(&root)
        .unwrap()
        .create(Some(CHILD), TITLE, "Publish the timetable.", None, "t99")
        .unwrap();
    // Core caps new instructions at 120. Stress the rendered row at 160 too.
    step.instruction = title.into();
    let instruction = format!("Instruction {}", step.id);
    model.steps.insert(root, vec![step]);
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        shell.set_split(Some(share)).unwrap();
    });
    let (_, id) = s.ask_named(None, CHILD, title, CHILD, REC);
    stub(
        s.dir.path(),
        &format!("echo '{}'", SAMPLE.replace("Rebuild index", title)),
    );
    s.draw();
    if width < 860. {
        s.hit("Decisions");
    }
    s.hit("Questions");
    measure(&mut s, "title slot", title, true);
    measure(&mut s, "recommendation slot", REC, false);
    s.hit("ask text");
    measure(&mut s, "title slot", title, false);
    measure(&mut s, "recommendation slot", REC, false);
    s.hit("Accept");
    for (tab, slot, text) in [
        ("Your steps", instruction.as_str(), title),
        ("Pull requests", "pull title slot", &format!("#7   {title}")),
        ("Work approvals", &format!("read go {CHILD}"), title),
    ] {
        s.reveal(tab, "›");
        s.hit(tab);
        measure(&mut s, slot, text, tab == "Pull requests");
        if tab == "Pull requests" {
            s.hit("pull row");
            measure(&mut s, slot, text, false);
        }
    }
    s.reveal("Answered", "›");
    s.hit("Answered");
    s.hit(&format!("answer {id}"));
    measure(&mut s, "title slot", title, false);
}

#[test]
fn decision_card_titles() {
    assert_eq!(TITLE.len(), 120);
    assert_eq!(LONG.len(), 160);
    for (width, share) in [
        (520., 50),
        (1000., 99),
        (1198., 99),
        (1318., 50),
        (2398., 50),
        (658., 50),
        (1198., 65),
    ] {
        check_cards(width, share, TITLE);
        check_cards(width, share, LONG);
    }
}
