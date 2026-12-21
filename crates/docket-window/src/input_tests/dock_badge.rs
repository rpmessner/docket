use super::Session;
use crate::{Shell, model::QuestionSnapshot};
use docket_core::question::{Action, Draft, Kind, Questions};
use gpui::{AppContext, HeadlessAppContext};
use std::{fs::File, io::Write, sync::mpsc};

#[test]
fn dock_badge_follows_decisions_across_projects_without_rendering() {
    let (shell, dir) = Session::fixture_shell();
    let projects = ["alpha", "beta"].map(|name| {
        let root = dir.path().join(name);
        File::create_new(root.join("docket.toml"))
            .expect("repo config")
            .write_all(b"prefix='test'\n")
            .expect("write repo config");
        let store = Questions::open(&root).expect("question store");
        (root, store)
    });
    let mut app = HeadlessAppContext::new(docket_platform::headless_text_system());
    let (sink, counts) = mpsc::channel();
    let shell = app.new(|cx| {
        Shell::observe_dock_badge(cx, move |count| sink.send(count).expect("record count"));
        shell
    });
    let mut refresh = || {
        let mut snapshot = QuestionSnapshot::default();
        for (root, store) in &projects {
            snapshot
                .records
                .insert(root.clone(), store.list().expect("question snapshot"));
        }
        shell.update(&mut app, |shell, cx| {
            shell.model.as_mut().expect("model").set_questions(snapshot);
            cx.notify();
        });
    };
    refresh();
    let cards = projects.each_ref().map(|(_, store)| {
        let card = store
            .create(Draft {
                ticket: Some("test-1.1".into()),
                pull: None,
                kind: Kind::Confirm,
                title: "Ready?".into(),
                ask: "Publish?".into(),
                recommendation: Some("Yes".into()),
                options: Vec::new(),
                evidence: vec!["test-1.1".into()],
                asked_by: None,
            })
            .expect("create question");
        refresh();
        card
    });
    refresh(); // An unrelated notification must not rewrite the same count.
    for ((_, store), card) in projects.iter().zip(&cards) {
        store
            .respond(card, Action::Accept)
            .expect("answer question");
        refresh();
    }
    // Each fixture project already has one ticket waiting for Go.
    assert_eq!(counts.try_iter().collect::<Vec<_>>(), [2, 3, 4, 3, 2]);
}
