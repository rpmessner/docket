use super::*;

fn mixed_proposal(store: &Questions) -> (String, String) {
    let new = asset("warning-colours", "mock-after");
    let before = asset("badge", "mock-before");
    let after = asset("badge", "mock-after");
    let mapping = serde_json::from_str(&format!(r#"{{"One count":{{"warning-colours":{{"after":"{new}"}},"badge":{{"before":"{before}","after":"{after}"}}}},"Neither":{{}}}}"#)).unwrap();
    let question = store
        .create_design(
            Draft {
                ticket: Some("test-1.1".into()),
                pull: None,
                kind: Kind::Design,
                title: "Which project counter?".into(),
                ask: "Compare warning-colours and badge.".into(),
                options: vec!["One count".into(), "Neither".into()],
                recommendation: None,
                evidence: vec![new, before, after],
                asked_by: None,
            },
            mapping,
            None,
        )
        .unwrap();
    store
        .respond(&question, Action::Pick(vec!["One count".into()]))
        .unwrap();
    let id = question.header.id;
    let hash = store.show_with_design(&id).unwrap().1.unwrap().proposal;
    (id, hash)
}

fn mixed_body(id: &str, hash: &str) -> String {
    body(id, hash).replace(
        &format!("![Before]({})", asset("warning-colours", "before")),
        "new",
    )
}

#[test]
fn unmatched_table_keys_keep_the_ordinary_picture_viewer() {
    if !isolated("marked_pull::new_screen::unmatched_table_keys_keep_the_ordinary_picture_viewer") {
        return;
    }
    let (mut s, _, _, text) = setup(658, false);
    let text = text
        .replace("test-1.1/warning-colours |", "test-1.1/old-colours |")
        .replace("test-1.1/badge |", "test-1.1/old-counter |");
    refresh(&mut s, &text);
    assert!(s.visible("Not ready · 2 of 2 changes need fixes"));
    assert!(s.visible("Approve"));
    s.hit("View 4 pictures");
    s.draw();
    assert_eq!(s.state().viewer, Some(asset("warning-colours", "before")));
    assert!(!s.visible("Pull request changes"));
}

#[test]
fn opens_the_new_picture_and_existing_pair() {
    if !isolated("marked_pull::new_screen::opens_the_new_picture_and_existing_pair") {
        return;
    }
    let (mut s, store, _, text) = fixture(658, false, 900., mixed_proposal, mixed_body);
    refresh(&mut s, &text);
    s.hit("View 2 changes");
    s.draw();
    s.hit("Open picture 1");
    s.draw();
    assert!(s.visible("1 of 2") && s.visible("Pane After") && !s.visible("Pane Before"));
    s.list_key("escape");
    s.draw();
    s.hit("Open comparison 2");
    s.draw();
    assert!(s.visible("2 of 2") && s.visible("Pane After") && s.visible("Pane Before"));
    s.list_key("escape");
    s.list_key("escape");
    s.draw();
    assert!(s.visible("Approve"));

    s.hit("Approve");
    assert_eq!(
        Store::local(URL, store.root(), false).unwrap().check(HEAD),
        Verdict::OwnerApproved
    );
}
