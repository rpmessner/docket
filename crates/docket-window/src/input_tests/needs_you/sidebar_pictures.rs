//! Native sidebar captures, using the same fictional data as the design round.
use super::{Appearance, Session, desk, owner_step, question, shot, steps};
use std::{fs::File, io::Write, path::Path};

const QUESTION: &str = "Keep offline drafts for 30 days?";
const PULL: &str = "Keep exports in date order";
const RESEARCH: &str = "test-5";

pub(super) fn seed(s: &mut Session) -> String {
    let root = s.dir.path().join("alpha");
    let description = "## What changed\n\nCSV exports now list the oldest events first. Events with the same timestamp keep their original order.\n\n## Checks\n\n- [x] Export a week of records across midnight.\n- [x] Compare rows with missing timestamps.\n";
    let listing = crate::pulls::tests::ledger_listing().replacen(
        r#""body":"""#,
        &format!("\"body\":{}", serde_json::to_string(description).unwrap()),
        1,
    );
    let quoted = listing.replace('\'', "'\\''");
    crate::pulls::tests::stub(s.dir.path(), &format!("printf '%s\\n' '{quoted}'"));
    let questions = question::Questions::open(&root).unwrap();
    for (title, body) in [
        (
            "Who can edit a shared filter?",
            "The support team needs to correct filters without making everyone an administrator.",
        ),
        (
            "Label failed background syncs?",
            "Show one short status in the header until the next successful sync.",
        ),
    ] {
        questions
            .create(question::Draft {
                ticket: Some("test-1.1".into()),
                pull: None,
                kind: question::Kind::Text,
                title: title.into(),
                options: vec![],
                recommendation: None,
                asked_by: None,
                ask: body.into(),
                evidence: vec![],
            })
            .unwrap();
    }
    seed_result(&root, &questions);
    let mut seeded = questions.list().unwrap();
    let display = seeded
        .iter_mut()
        .find(|q| q.header.title == QUESTION)
        .unwrap();
    display.ask = "Field crews sometimes work offline for a week. Should unsent drafts stay on the device for 30 days before they expire?".into();
    let question_id = display.header.id.clone();
    s.shell.update(&mut s.app, |shell, cx| {
        let mut repo = docket_core::Repository::load(&root).unwrap();
        repo.edit_go(RESEARCH, true, Some(docket_core::Role::Owner))
            .unwrap();
        let model = shell.model.as_mut().unwrap();
        model.repos[0] = repo.into();
        let rows = model.questions.get_mut(&root).unwrap();
        rows.retain(|q| q.header.title == "Which search row should we use?");
        seeded.retain(|q| q.header.title != "Which search row should we use?");
        rows.extend(seeded);
        // Fix the group order across the two captures, independent of creation time/IDs.
        for (index, title) in [
            QUESTION,
            "Which search row should we use?",
            "Who should get the weekly digest?",
            "Who can edit a shared filter?",
            "Label failed background syncs?",
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(q) = rows.iter_mut().find(|q| q.header.title == title) {
                q.header.created = format!("2026-12-21T12:00:0{index}Z");
            }
        }
        model.steps.get_mut(&root).unwrap().extend([
            owner_step(
                "Check the station alerts on a small display",
                "test-s3",
                steps::State::Open,
            ),
            owner_step(
                "Compare the two example CSV exports",
                "test-s4",
                steps::State::Open,
            ),
        ]);
        shell.start_pulls(cx);
        cx.notify();
    });
    s.draw();
    s.draw();
    question_id
}

fn seed_result(root: &Path, questions: &question::Questions) {
    let ticket = crate::input_tests::COMPLETE
        .replace("test-1", RESEARCH)
        .replace("Read me", "Research offline draft recovery")
        .replace("status: open", "status: in_progress")
        .replace("labels: []", "labels: [wayfinder:research]");
    File::create_new(root.join(format!("tickets/{RESEARCH}.md")))
        .unwrap()
        .write_all(ticket.as_bytes())
        .unwrap();
    let note = "notes/research/offline-drafts.md";
    std::fs::create_dir_all(root.join("notes/research")).unwrap();
    File::create_new(root.join(note)).unwrap().write_all("# How field teams recover offline drafts\n\n## Keep the draft visible\n\nDispatchers first look where they last edited the report. When the network drops, keep the draft in that same list and label it ‘Waiting to sync’.\n\n## Keep conflicts reversible\n\nRetain both versions if a second device has already edited the report. Show the time and source before asking which version to keep.\n\n## What this did not cover\n\nWe checked reconnect and device handoff, not long-term retention or shared accounts.\n".as_bytes()).unwrap();
    questions
        .report(
            RESEARCH,
            "How field teams recover offline drafts".into(),
            "Three notes from a comparison of offline recovery flows.".into(),
            vec![note.into()],
            None,
        )
        .unwrap();
}

#[test]
fn native_sidebar_pictures() {
    let Ok(side) = std::env::var("DOCKET_SIDEBAR_CAPTURE") else {
        return;
    };
    assert!(matches!(side.as_str(), "before" | "after"));
    for (width, appearance, size) in [
        (1198., Appearance::Dark, "1198-dark"),
        (658., Appearance::Light, "658-light"),
    ] {
        let mut s = desk(width, 854., appearance);
        let question_id = seed(&mut s);
        if width < 860. {
            s.hit("Decisions");
        }
        let rendered = s.bounds("Decision strip").size.width;
        assert_eq!(u32::from(rendered), if width < 860. { 644 } else { 407 });
        let back = if side == "after" && width >= 860. {
            "desk queue tab"
        } else {
            "Back to list"
        };
        if side == "before" {
            shot(&mut s, &format!("{size}-queue"), &side);
        }
        s.hit(&format!("decision {QUESTION}"));
        assert!(s.shell.update(&mut s.app, |shell, _| {
            shell.desk_question_reader(&question_id)
        }));
        shot(&mut s, &format!("{size}-question"), &side);
        s.hit(back);
        if side == "after" {
            shot(&mut s, &format!("{size}-queue"), &side);
        }
        s.hit(&format!("decision {PULL}"));
        assert!(s.shell.update(&mut s.app, |shell, _| shell.desk.decision
            == crate::State::PullReading));
        shot(&mut s, &format!("{size}-pull"), &side);
        s.hit(back);
        s.hit(if side == "before" {
            "tab Results 1"
        } else {
            "Research results"
        });
        s.bounds("Results header");
        shot(&mut s, &format!("{size}-results"), &side);
    }
}
