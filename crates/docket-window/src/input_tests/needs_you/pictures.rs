//! The same synthetic readers are rendered before and after the desk change.
use super::{Appearance, Session, desk, question, shot};
use crate::input_tests::design::{charts, propose};
use docket_core::{Repository, Role};
use std::fs;

pub(super) fn seed_questions(s: &mut Session) {
    let root = s.dir.path().join("alpha");
    let store = question::Questions::open(&root).unwrap();
    drop(propose(&store, None));
    let ask = |title: &str, body: &str| {
        store
            .create(question::Draft {
                ticket: Some("test-1.1".into()),
                pull: None,
                title: title.into(),
                kind: question::Kind::Text,
                options: vec![],
                recommendation: None,
                asked_by: None,
                ask: body.into(),
                evidence: vec![],
            })
            .unwrap()
    };
    let text = ask(
        "Which alerts should the overnight report include?",
        "The station crew needs one list to scan at the morning handover.",
    );
    let answered = store
        .respond(
            &text,
            question::Action::Write("Only late departures.".into()),
        )
        .unwrap()
        .question;
    store.respond(&answered, question::Action::Reopen).unwrap();
    let aside = ask(
        "Use one label for skipped stops?",
        "Choose wording for the kiosk.",
    );
    store.respond(&aside, question::Action::SetAside).unwrap();
    let dir = s.dir.path();
    charts(dir);
    let listing = crate::pulls::tests::ledger_listing().replace('\'', "'\\''");
    crate::pulls::tests::stub(
        dir,
        &format!(
            "case \"$4\" in\n *Trend/peaks-after*) chart=peak;;\n *Trend/bars-after*) chart=bars;;\n *Alert/*-after*) chart=notice;;\n *Alert/*) chart=plain;;\n *Trend/*) chart=base;;\n *) printf '%s\\n' '{listing}'; exit;;\nesac\nexec /bin/cat '{}'/\"$chart\".png",
            dir.display(),
        ),
    );
    s.shell.update(&mut s.app, |shell, cx| {
        shell
            .model
            .as_mut()
            .unwrap()
            .questions
            .insert(root, store.list().unwrap());
        cx.notify();
    });
    s.draw();
}

#[test]
fn native_review_desk_pictures() {
    let Ok(side) = std::env::var("DOCKET_REVIEW_DESK_SIDE") else {
        return;
    };
    let root = std::env::var_os("DOCKET_NEEDS_YOU_SHOTS").expect("capture folder");
    let root = std::path::Path::new(&root);
    assert!(matches!(side.as_str(), "before" | "after"));
    for (width, appearance, size) in [
        (1758., Appearance::Dark, "1198-dark"),
        (658., Appearance::Light, "658-light"),
    ] {
        let mut s = desk(width, 854., appearance);
        seed_questions(&mut s);
        if width > 1000. {
            s.shell.update(&mut s.app, |shell, cx| {
                shell.set_split(Some(1)).unwrap();
                cx.notify();
            });
            s.draw();
        } else {
            s.hit("Decisions");
        }
        shot(&mut s, &format!("{size}/all"), &side);
        let is_desk = s.visible("Review desk");
        if is_desk {
            s.click_target("Switch queue");
            shot(&mut s, &format!("{size}/switch"), &side);
        }
        for (title, name, kind) in [
            ("How should the forecast read?", "design", "Questions"),
            ("Keep offline drafts for 30 days?", "confirm", "Questions"),
            (
                "Which alerts should the overnight report include?",
                "text",
                "Questions",
            ),
            ("Check the invite on a phone", "step", "Your steps"),
            ("Keep exports in date order", "pull", "Pull requests"),
            ("Add a print layout for reports", "go", "Go approvals"),
            ("Offline sync notes are ready", "message", "To read"),
        ] {
            if is_desk {
                if s.visible("desk queue Questions") {
                    s.click_target(&format!("desk queue {kind}"));
                } else {
                    s.choose_desk_queue(kind);
                }
            }
            let hit = format!("decision {title}");
            s.hit(&hit);
            s.draw();
            shot(&mut s, &format!("{size}/{name}"), &side);
            if s.visible("Back to list") || s.visible("desk queue tab") {
                s.hit("Back to list");
            }
        }
        if is_desk {
            s.hit("History");
            shot(&mut s, &format!("{size}/history"), &side);
            s.hit("Set aside");
            s.hit("decision Use one label for skipped stops?");
            shot(&mut s, &format!("{size}/set-aside"), &side);
        } else {
            s.hit("Done");
            shot(&mut s, &format!("{size}/history"), &side);
        }
        assert!(fs::metadata(root.join(size).join("history").join(format!("{side}.png"))).is_ok());
        let mut empty = Session::sized(width, 854.);
        let repo_root = empty.dir.path().join("alpha");
        let mut repo = Repository::load(&repo_root).unwrap();
        repo.edit_go("test-1.1", true, Some(Role::Owner)).unwrap();
        crate::pulls::tests::stub(empty.dir.path(), "printf '[]\\n'");
        empty.shell.update(&mut empty.app, |shell, cx| {
            crate::pulls::tests::seed_empty_ledger_pulls(&mut shell.pulls, &repo_root);
            let model = shell.model.as_mut().unwrap();
            model.theme = crate::theme::Theme::default()
                .resolve(Some(appearance))
                .pinned();
            model.repos[0] = repo.into();
            if width > 1000. {
                shell.set_split(Some(1)).unwrap();
            }
            cx.notify();
        });
        empty.draw();
        if width < 1000. {
            empty.hit("Decisions");
        }
        shot(&mut empty, &format!("{size}/empty"), &side);
    }
}
