use super::Repo;
use serde::Deserialize;
use std::collections::BTreeMap;

const IMAGE: &str = "https://github.com/demo/alpha/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/test-1/badge/a.png?raw=true";
fn proposal() -> Vec<String> {
    proposal_with(IMAGE)
}
fn proposal_with(image: &str) -> Vec<String> {
    let mut args: Vec<_> = "new --ticket test-1 --kind design --title Design --ask badge --option Blue --option Neither --evidence".split_whitespace().map(str::to_owned).collect();
    args.extend([
        image.into(),
        "--design-options".into(),
        format!(r#"{{"Blue":{{"badge":["{image}"]}},"Neither":{{}}}}"#),
    ]);
    args
}
fn setup() -> Repo {
    let repo = Repo::new();
    repo.git(&["remote", "add", "origin", "git@github.com:demo/alpha.git"]);
    repo.git(&["worktree", "add", "-q", "--orphan", "-b", "topic", "linked"]);
    repo
}
mod launcher;
mod verification;

fn enable_local_pictures(repo: &Repo) {
    let staged = repo.cwd.join("docket.toml.tmp");
    super::seed(&staged, "prefix = 'test'\nlocal_design_pictures = true\n");
    std::fs::rename(staged, repo.cwd.join("docket.toml")).expect("local config");
    repo.git(&["add", "docket.toml"]);
    repo.git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.invalid",
        "commit",
        "-qm",
        "Keep pictures local",
    ]);
}

fn local_design_repo() -> Repo {
    let repo = setup();
    enable_local_pictures(&repo);
    repo
}

#[test]
fn local_design_setting_names_a_saved_question_using_pr_assets() {
    let repo = setup();
    let args = proposal();
    let saved = repo.ok(&args.iter().map(String::as_str).collect::<Vec<_>>());
    enable_local_pictures(&repo);

    let out = repo.cmd(&["ls"]).output().expect("list");
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let error = std::str::from_utf8(&out.stderr).expect("error");
    assert!(
        error.contains(&format!(
            "Saved design question {} uses pr-assets URLs",
            saved.header.id
        )) && error.contains(
            "Turn on local_design_pictures only before a project's first design question"
        ),
        "{error}"
    );
}

#[test]
fn local_design_pick_is_approved_when_read_from_a_worktree() {
    let repo = local_design_repo();
    let image = "builds/test-1/evidence/blue.png";
    std::fs::create_dir_all(repo.cwd.join("builds/test-1/evidence")).expect("evidence dir");
    super::seed(&repo.cwd.join(image), "picture fixture");
    let args = proposal_with(image);
    let q = repo.ok(&args.iter().map(String::as_str).collect::<Vec<_>>());
    let id = &q.header.id;
    assert_eq!(q.evidence, [image]);
    assert!(!show(&repo, id).design_approved);
    repo.ok(&["answer", id, "--owner", "--pick", "Blue"]);
    let verdict = show(&repo, id);
    assert!(verdict.design_approved);
    assert_eq!(verdict.approved_option.as_deref(), Some("Blue"));
}

#[test]
fn local_design_question_refuses_a_valid_pr_assets_url() {
    let repo = local_design_repo();
    let args = proposal_with(IMAGE);
    let output = repo
        .cmd(&args.iter().map(String::as_str).collect::<Vec<_>>())
        .output()
        .expect("new");
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let error = std::str::from_utf8(&output.stderr).expect("error");
    assert!(
        error.contains("design images must be local paths"),
        "{error}"
    );
}

#[test]
fn local_design_question_refuses_an_escape_or_non_png_path() {
    let repo = local_design_repo();
    for image in ["../outside.png", "builds/test-1/evidence/blue.jpg"] {
        let args = proposal_with(image);
        let output = repo
            .cmd(&args.iter().map(String::as_str).collect::<Vec<_>>())
            .output()
            .expect("new");
        assert_eq!(output.status.code(), Some(2), "{image}: {output:?}");
        let error = std::str::from_utf8(&output.stderr).expect("error");
        assert!(
            error.contains("design images must be local paths to PNGs inside the ticket checkout"),
            "{image}: {error}"
        );
    }
}

fn mark_design(repo: &Repo) {
    let ticket = repo.cwd.join("tickets/test-1.md");
    let text = std::fs::read_to_string(&ticket).expect("ticket");
    let staged = ticket.with_extension("tmp");
    super::seed(&staged, &text.replace("labels: []", "labels: [design]"));
    std::fs::rename(staged, ticket).expect("design ticket");
}

fn layout_question(kind: &str) -> Vec<&str> {
    let mut args = vec![
        "new",
        "--ticket",
        "test-1",
        "--kind",
        kind,
        "--title",
        "Decision tabs: which structure to draw",
        "--ask",
        "Which layout?",
    ];
    if matches!(kind, "choice" | "multi" | "design") {
        args.extend(["--option", "One bar", "--option", "Two bars"]);
    }
    args
}

#[test]
fn design_ticket_refuses_choice_or_multi_without_enough_distinct_captures() {
    let repo = setup();
    mark_design(&repo);
    let wrong_ticket = IMAGE.replace("test-1", "test-2");
    for kind in ["choice", "multi"] {
        for evidence in [
            vec![],
            vec!["notes.md"],
            vec![IMAGE],
            vec![IMAGE, IMAGE],
            vec![IMAGE, &wrong_ticket],
        ] {
            let mut args = layout_question(kind);
            for item in evidence {
                args.extend(["--evidence", item]);
            }
            let out = repo.cmd(&args).output().expect("new");
            assert_eq!(out.status.code(), Some(2), "{out:?}");
            assert!(out.stdout.is_empty(), "{out:?}");
            let stderr = std::str::from_utf8(&out.stderr).expect("refusal");
            assert!(stderr.contains("Ask with --kind design and a capture for each option. A rough mockup is enough for a structure question."), "{stderr}");
        }
    }
    let out = repo.cmd(&["ls", "--json"]).output().expect("list");
    assert!(out.status.success(), "{out:?}");
    let questions: Vec<docket_core::question::Question> =
        serde_json::from_slice(&out.stdout).expect("JSON");
    assert!(questions.is_empty(), "{questions:?}");
}

#[test]
fn choice_without_captures_still_works_on_an_unlabelled_ticket() {
    let repo = Repo::new();
    assert_eq!(
        repo.ok(&layout_question("choice")).header.kind,
        docket_core::question::Kind::Choice
    );
}

#[test]
fn text_and_confirm_without_captures_still_work_on_a_design_ticket() {
    use docket_core::question::Kind;
    let repo = Repo::new();
    mark_design(&repo);
    for (kind, expected) in [("text", Kind::Text), ("confirm", Kind::Confirm)] {
        assert_eq!(repo.ok(&layout_question(kind)).header.kind, expected);
    }
}

#[test]
fn design_ticket_accepts_two_distinct_captures_on_a_choice() {
    let repo = setup();
    mark_design(&repo);
    let second = IMAGE.replace("a.png", "b.png");
    let mut args = layout_question("choice");
    args.extend(["--evidence", IMAGE, "--evidence", &second]);
    assert_eq!(repo.ok(&args).evidence, [IMAGE, second.as_str()]);
}

#[test]
fn linked_design_ticket_accepts_local_captures_on_a_multi_question() {
    let repo = Repo::new();
    mark_design(&repo);
    repo.git(&["init", "-q", "code"]);
    let staged = repo.cwd.join("docket.toml.tmp");
    super::seed(
        &staged,
        "prefix = 'test'\ncode_repo = './code'\nwork_branch = 'main'\n",
    );
    std::fs::rename(staged, repo.cwd.join("docket.toml")).expect("linked config");
    repo.git(&["add", "docket.toml"]);
    repo.git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.invalid",
        "commit",
        "-qm",
        "Link code",
    ]);
    let mut args = layout_question("multi");
    let first = "builds/test-1/evidence/one.png";
    let second = "builds/test-1/evidence/two.png";
    args.extend(["--evidence", first, "--evidence", second]);
    assert_eq!(repo.ok(&args).evidence, [first, second]);
}

#[test]
fn design_ticket_accepts_a_design_question_with_a_capture_per_option() {
    let repo = setup();
    mark_design(&repo);
    let first = IMAGE.replace("badge", "layout");
    let second = first.replace("a.png", "b.png");
    let mapping =
        format!(r#"{{"One bar":{{"layout":["{first}"]}},"Two bars":{{"layout":["{second}"]}}}}"#);
    let mut args = layout_question("design");
    args.extend([
        "--evidence",
        &first,
        "--evidence",
        &second,
        "--design-options",
        &mapping,
    ]);
    let q = repo.ok(&args);
    assert_eq!(q.header.kind, docket_core::question::Kind::Design);
    assert_eq!(q.evidence, [first, second]);
}

#[derive(Deserialize)]
struct Verdict {
    design_approved: bool,
    approved_option: Option<String>,
    proposal: String,
    history: Vec<docket_core::question::Entry>,
}
fn read<T: serde::de::DeserializeOwned>(repo: &Repo, args: &[&str]) -> T {
    let out = repo
        .cmd(args)
        .current_dir(repo.cwd.join("linked"))
        .arg("--json")
        .output()
        .expect("cli");
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).expect("json")
}
fn show(repo: &Repo, id: &str) -> Verdict {
    read(repo, &["show", id])
}
fn refused(repo: &Repo, args: &[String]) {
    repo.refused(&args.iter().map(String::as_str).collect::<Vec<_>>());
}

#[test]
fn shared_before_requires_after_and_is_filed_once() {
    let repo = setup();
    let mut args = proposal();
    args.truncate(args.len().saturating_sub(2));
    let blue = IMAGE.replace("a.png", "blue.png");
    let red = IMAGE.replace("a.png", "red.png");
    let mapping = |first: &str, second: &str| {
        format!(r#"{{"Blue":{{"badge":{first}}},"Neither":{{}},"Red":{{"badge":{second}}}}}"#)
    };
    let old = format!(r#"{{"before":"{IMAGE}"}}"#);
    let first = format!(r#"{{"before":"{IMAGE}","after":"{blue}"}}"#);
    let second = format!(r#"{{"after":"{red}"}}"#);
    args.extend([
        "--option".into(),
        "Red".into(),
        "--evidence".into(),
        blue,
        "--evidence".into(),
        red.clone(),
        "--design-options".into(),
        mapping(&old, &second),
    ]);
    let out = repo
        .cmd(&args.iter().map(String::as_str).collect::<Vec<_>>())
        .output()
        .expect("cli");
    assert!(!out.status.success());
    assert!(
        std::str::from_utf8(&out.stderr)
            .expect("utf8")
            .contains("after"),
        "{out:?}"
    );
    *args.last_mut().expect("mapping") = mapping(&first, &format!(r#"["{red}"]"#));
    refused(&repo, &args);
    let copy = IMAGE.replace("a.png", "copy.png");
    let mut twice = args.clone();
    let at = twice.len().saturating_sub(4);
    twice.splice(at..at, ["--evidence".into(), copy.clone()]);
    *twice.last_mut().expect("mapping") =
        mapping(&first, &format!(r#"{{"before":"{copy}","after":"{red}"}}"#));
    refused(&repo, &twice);
    *args.last_mut().expect("mapping") = mapping(&first, &second);
    let id = create(&repo, &args);
    repo.ok(&["answer", &id, "--owner", "--pick", "Red"]);
    assert!(show(&repo, &id).design_approved);
}

#[test]
fn tracked_files_cannot_supply_design_approval() {
    let repo = setup();
    let id = create(&repo, &proposal());
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    let legacy = repo.cwd.join("questions");
    std::fs::create_dir(&legacy).expect("legacy");
    let file = format!("{id}.md");
    std::fs::rename(
        repo.cwd.join(".git/docket/questions").join(&file),
        legacy.join(file),
    )
    .expect("simulate legacy");
    repo.refused(&["show", &id]);
    repo.refused(&["ls"]);
}

#[test]
fn reject_excess_images_and_out_of_order_evidence() {
    let repo = setup();
    let mut args = proposal();
    args.truncate(args.len().saturating_sub(4));
    let mut urls = Vec::new();
    for n in 0..17 {
        let url = IMAGE.replace("a.png", &format!("{n}.png"));
        args.extend(["--evidence".into(), url.clone()]);
        urls.push(url);
    }
    let mapping = |items: &[String]| format!(r#"{{"Blue":{{"badge":{items:?}}},"Neither":{{}}}}"#);
    args.extend(["--design-options".into(), mapping(&urls)]);
    refused(&repo, &args);
    args.truncate(args.len().saturating_sub(4));
    urls.truncate(16);
    urls.reverse();
    args.extend(["--design-options".into(), mapping(&urls)]);
    refused(&repo, &args);
    urls.reverse();
    *args.last_mut().expect("mapping") = mapping(&urls);
    let _id = create(&repo, &args);
}

#[test]
fn invalid_design_evidence_never_publishes() {
    let repo = setup();
    for url in [
        IMAGE.replace("demo/alpha", "demo/beta"),
        IMAGE.replace("test-1", "test-2"),
        IMAGE.replace("badge", "wrong"),
        IMAGE.replace("badge", ".."),
        IMAGE.replace("a.png", "%2e%2e.png"),
        IMAGE.replace("a.png", "nested/a.png"),
        IMAGE.replace("?raw=true", ""),
        IMAGE.replace(super::HEAD, "main"),
        IMAGE.replace(super::HEAD, &super::HEAD.to_ascii_uppercase()),
        super::URL.to_owned(),
        "file.png".into(),
    ] {
        refused(
            &repo,
            &proposal()
                .iter()
                .map(|s| s.replace(IMAGE, &url))
                .collect::<Vec<_>>(),
        );
    }
    let mut extra = proposal();
    extra.extend(["--evidence".into(), "notes.md".into()]);
    refused(&repo, &extra);
    let _id = create(&repo, &proposal());
}

#[test]
fn ambiguous_design_mappings_are_refused() {
    let repo = setup();
    for mapping in [
        r#"{"Blue":{"badge":["URL"]},"Blue":{},"Neither":{}}"#,
        r#"{"Blue":{"badge":[],"badge":["URL"]},"Neither":{}}"#,
        r#"{"Blue":{"badge":["URL"]}}"#,
        r#"{"Blue":{"badge":["URL"]},"Other":{}}"#,
        r#"{"Blue":{"badge":[]},"Neither":{}}"#,
        r#"{"Blue":{},"Neither":{}}"#,
    ] {
        let mut args = proposal();
        *args.last_mut().expect("mapping") = mapping.replace("URL", IMAGE);
        refused(&repo, &args);
    }
    let mut args = proposal();
    args.extend(["--option".into(), "Blue".into()]);
    refused(&repo, &args);
    let _id = create(&repo, &proposal());
}

#[test]
fn agent_answers_multi_picks_and_text_never_approve() {
    let repo = setup();
    let id = create(&repo, &proposal());
    repo.refused(&["answer", &id, "--pick", "Blue"]);
    repo.refused(&["answer", &id, "--owner", "--pick", "Blue", "Neither"]);
    repo.refused(&["answer", &id, "--owner", "--accept"]);
    repo.ok(&["answer", &id, "--owner", "yes"]);
    let verdict = show(&repo, &id);
    assert!(!verdict.design_approved);
    assert!(verdict.approved_option.is_none());
}

#[test]
fn broken_chain_fails_closed_on_replay() {
    let repo = setup();
    let id = create(&repo, &proposal());
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    let next = replace(&repo, &id);
    let path = repo.cwd.join(format!(".git/docket/questions/{next}.md"));
    let record = std::fs::read_to_string(&path).expect("successor");
    for bad in [
        record.replace(&id, "test-q-0123456789abcdef"),
        record.replace(&id, &next),
        record.replace("test-1", "test-2"),
    ] {
        let staged = path.with_extension("tmp");
        super::seed(&staged, &bad);
        std::fs::rename(staged, &path).expect("bad successor");
        repo.refused(&["show", &id]);
        repo.refused(&["ls"]);
        repo.refused(&["reopen", &id, "--owner"]);
    }
}

#[test]
fn successor_blocks_previous_pick_even_after_withdrawal() {
    let repo = setup();
    let id = create(&repo, &proposal());
    // The same open ask is reused, not filed twice.
    assert_eq!(create(&repo, &proposal()), id);
    let mut next = proposal();
    next.extend(["--supersedes".into(), id.clone()]);
    refused(&repo, &next);
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    assert!(show(&repo, &id).design_approved);
    let successor = replace(&repo, &id);
    assert!(!show(&repo, &id).design_approved);
    repo.ok(&["withdraw", &successor]);
    assert!(!show(&repo, &id).design_approved);
    assert!(!show(&repo, &successor).design_approved);
    refused(&repo, &next);
    repo.refused(&["reopen", &id, "--owner"]);
    let _new = replace(&repo, &successor);
}

#[test]
fn replay_each_revision_and_reject_stale_card() {
    use docket_core::question::{Action, Questions};
    let repo = setup();
    let id = create(&repo, &proposal());
    let store = Questions::open(&repo.cwd).expect("store");
    let card = store.show(&id).expect("card");
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    let first = show(&repo, &id);
    repo.ok(&["reopen", &id, "--owner"]);
    repo.ok(&["answer", &id, "--owner", "--needs-evidence"]);
    for invalid in [
        IMAGE,
        super::URL,
        "other.PNG",
        "https://example.com/b.jpg?x",
    ] {
        repo.refused(&["evidence", &id, invalid]);
    }
    repo.ok(&["evidence", &id, "notes.md"]);
    assert!(
        store
            .respond(&card, Action::Pick(vec!["Blue".into()]))
            .is_err()
    );
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    let second = show(&repo, &id);
    assert!(second.design_approved);
    assert_ne!(first.proposal, second.proposal);
    assert_eq!(second.history[0].proposal.as_ref(), Some(&first.proposal));
}

fn create(repo: &Repo, args: &[String]) -> String {
    repo.ok(&args.iter().map(String::as_str).collect::<Vec<_>>())
        .header
        .id
}
fn replace(repo: &Repo, id: &str) -> String {
    let mut next = proposal();
    next.extend(["--supersedes".into(), id.into()]);
    create(repo, &next)
}
#[test]
fn design_round_trip_and_current_owner_only_in_linked_checkout() {
    #[derive(Deserialize)]
    struct Listed {
        design_options: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    }
    let repo = setup();
    let id = create(&repo, &proposal());
    assert!(!show(&repo, &id).design_approved);
    let list: Vec<Listed> = read(&repo, &["ls"]);
    assert_eq!(list[0].design_options["Blue"]["badge"], [IMAGE]);
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    let picked = show(&repo, &id);
    assert!(picked.design_approved);
    assert_eq!(picked.approved_option.as_deref(), Some("Blue"));
    assert_eq!(Some(&picked.proposal), picked.history[0].proposal.as_ref());
    assert_eq!(picked.proposal.len(), 64);
    repo.ok(&["reopen", &id, "--owner"]);
    assert!(!show(&repo, &id).design_approved);
    repo.ok(&["answer", &id, "--owner", "--pick", "Neither"]);
    assert!(!show(&repo, &id).design_approved);
    let successor = replace(&repo, &id);
    assert!(!show(&repo, &successor).design_approved);
    repo.refused(&["reopen", &id, "--owner"]);
}
