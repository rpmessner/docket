use super::*;
use crate::revision::RelaunchSession;
use std::path::PathBuf;

fn write_text(path: &std::path::Path, text: &str) {
    fs::File::create(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn seed_beta_repo(dir: &std::path::Path) -> (PathBuf, docket_core::Repository, String) {
    let beta_root = dir.join("beta");
    fs::create_dir_all(beta_root.join("tickets")).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&beta_root)
            .status()
            .unwrap()
            .success()
    );
    write_text(&beta_root.join("docket.toml"), "prefix='beta'\n");
    write_text(
        &beta_root.join("tickets/beta-1.md"),
        &COMPLETE
            .replace("test-1", "beta-1")
            .replace("Read me", "Beta task"),
    );
    let beta_repo = docket_core::Repository::load(&beta_root).unwrap();
    let beta_qs = docket_core::question::Questions::open(&beta_root).unwrap();
    let q_beta = beta_qs
        .create(docket_core::question::Draft {
            ticket: Some("beta-1".into()),
            pull: None,
            kind: docket_core::question::Kind::Confirm,
            title: "Beta question?".into(),
            ask: "Need your decision.".into(),
            recommendation: Some("Yes".into()),
            options: Vec::new(),
            evidence: Vec::new(),
            asked_by: None,
        })
        .unwrap()
        .header
        .id;
    (beta_root, beta_repo, q_beta)
}

#[test]
fn relaunch_saves_and_restores_window_selection_and_drafts() {
    let journal_dir = tempfile::tempdir().unwrap();
    let mut s1 = Session::sized(1198., 810.);
    let (_, q_alpha) = s1.ask(None);
    let alpha_root = s1.dir.path().join("alpha");
    let (beta_root, beta_repo, q_beta) = seed_beta_repo(s1.dir.path());
    let beta_list = docket_core::question::Questions::open(&beta_root)
        .unwrap()
        .list()
        .unwrap();

    // Seed drafts in alpha and beta, then save the session from beta.
    s1.shell.update(&mut s1.app, |shell, cx| {
        shell.journal = Some(Journal(journal_dir.path().to_owned()));
        let t = shell
            .model
            .as_ref()
            .map_or_else(crate::theme::Theme::default, |m| m.theme);
        shell.inbox.editors.insert(
            q_alpha.clone(),
            cx.new(|cx| crate::editor::Editor::draft(t, "alpha unsent answer".into(), cx)),
        );
        let model = shell.model.as_mut().unwrap();
        model.add_repo(beta_repo);
        model.questions.insert(beta_root.clone(), beta_list.clone());
        shell.change_repo(1);
        shell.inbox.editors.insert(
            q_beta.clone(),
            cx.new(|cx| crate::editor::Editor::draft(t, "beta unsent answer".into(), cx)),
        );
        shell.selected = Some("beta-1".into());
        shell.desk.question = Some(q_beta.clone());
        shell.save_relaunch_session(cx).unwrap();
    });

    // A fresh Shell launched with the same journal consumes and restores the session and both drafts.
    let taken = RelaunchSession::take(Some(&Journal(journal_dir.path().to_owned()))).unwrap();
    assert!(!journal_dir.path().join("relaunch-session.json").exists());
    assert_eq!(taken.repo.as_ref(), Some(&beta_root));

    let mut s2 = Session::sized(1198., 810.);
    let alpha_repo = docket_core::Repository::load(&alpha_root).unwrap();
    let beta_repo = docket_core::Repository::load(&beta_root).unwrap();
    let alpha_list = docket_core::question::Questions::open(&alpha_root)
        .unwrap()
        .list()
        .unwrap();
    s2.shell.update(&mut s2.app, |shell, cx| {
        let mut model = Model::default();
        model.add_repo(alpha_repo);
        model.add_repo(beta_repo);
        model.questions.insert(alpha_root.clone(), alpha_list);
        model.questions.insert(beta_root.clone(), beta_list);
        shell.model = Some(model);
        shell.pending_session = Some(taken);
        shell.restore_relaunch_session(cx);
    });
    s2.draw();
    s2.shell.read_with(&s2.app, |shell, cx| {
        assert_eq!(shell.repo, 1);
        assert_eq!(shell.selected.as_deref(), Some("beta-1"));
        assert_eq!(shell.desk.question.as_deref(), Some(q_beta.as_str()));
        assert_eq!(
            shell
                .inbox
                .editors
                .get(&q_beta)
                .map(|e| e.read(cx).text.as_str()),
            Some("beta unsent answer")
        );
        assert_eq!(
            shell
                .inboxes
                .get(&alpha_root)
                .and_then(|i| i.editors.get(&q_alpha))
                .map(|e| e.read(cx).text.as_str()),
            Some("alpha unsent answer")
        );
    });
}
