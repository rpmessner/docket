use super::{IMAGE, Repo, create, proposal, replace, setup, show};
use serde::Deserialize;
use std::{fs, process::Command};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Verification {
    version: u8,
    complete: bool,
    gaps: Vec<Gap>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Gap {
    subject: String,
    item: String,
    reason: String,
}

fn verify(repo: &Repo, args: &[&str], items: &[&str]) {
    let out = Command::new(env!("CARGO_BIN_EXE_docket"))
        .current_dir(repo.cwd.join("linked"))
        .env("HOME", &repo.cwd)
        .env_remove("HC_TERMINAL_ID")
        .envs(crate::support::sandbox(&repo.cwd))
        .arg("pull")
        .args(args)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(i32::from(!items.is_empty())),
        "{out:?}"
    );
    let result: Verification = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result.version, 1);
    assert_eq!(result.complete, items.is_empty());
    assert_eq!(
        result
            .gaps
            .iter()
            .map(|g| g.item.as_str())
            .collect::<Vec<_>>(),
        items,
        "{result:?}"
    );
    for gap in result.gaps {
        assert_ne!(gap.reason, "");
        assert!(gap.subject.is_empty() || gap.subject.starts_with("test-"));
    }
}

#[test]
fn a_closed_reader_cannot_turn_a_gap_into_success() {
    let repo = setup();
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let status = Command::new(env!("CARGO_BIN_EXE_docket"))
        .current_dir(&repo.cwd)
        .envs(crate::support::sandbox(&repo.cwd))
        .args(["pull", "verify-design", "invalid", "--json"])
        .stdout(writer)
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(!status.success());
}

fn stage(path: &std::path::Path, text: &str) {
    let staged = path.with_extension("tmp");
    super::super::seed(&staged, text);
    fs::rename(staged, path).unwrap();
}

#[test]
fn specified_posted_body_at_the_screenshot_limit() {
    use std::fmt::Write as _;
    let repo = setup();
    let ticket = repo.cwd.join("tickets/test-1.md");
    let original = fs::read_to_string(&ticket).unwrap();
    let specified = format!("{original}\n## Visual change\nSpecified\n> Match the local board.\n");
    stage(&ticket, &specified);
    let base = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let head = "cccccccccccccccccccccccccccccccccccccccc";
    let mut source = String::from(
        "## Summary\nTickets: test-1\nDesign: Specified: the owner described the look\n",
    );
    let mut table = String::from("| Change | Before | After |\n| --- | --- | --- |\n");
    for n in 1..=8 {
        let name = format!("far-board-{n}");
        writeln!(source, "Visual change: test-1/{name}: Match board {n}").unwrap();
        let image = |side: &str| IMAGE.replace("badge/a.png", &format!("{name}/{side}-{name}.png"));
        writeln!(
            table,
            "| test-1/{name} | ![]({}) | ![]({}) |",
            image("before"),
            image("after")
        )
        .unwrap();
    }
    write!(source, "\n## Evidence\n\n{table}\nCaptured: {base} {head}\n\n## Merge Danger\n\n**Door:** two-way\n").unwrap();
    let body = repo.cwd.join("linked/pr.md");
    let args = ["check-body", "pr.md", base, head, "test-1"];
    stage(&body, &source);
    verify(&repo, &args, &[]);
    stage(&body, &source.replacen("Visual change:", "Example:", 1));
    verify(&repo, &args, &["Evidence"]);
    stage(&body, &source.replacen("demo/alpha", "demo/beta", 1));
    verify(&repo, &args, &["Before"]);
    stage(&body, &source);
    stage(
        &ticket,
        &specified.replace("labels: []", "labels: [design]"),
    );
    let rows = &["Evidence"; 8][..];
    verify(
        &repo,
        &args,
        &[&["Design", "Design", "Visual change"], rows].concat(),
    );
    stage(&ticket, &original);
    verify(&repo, &args, &[&["Design", "design ticket"], rows].concat());
}

#[test]
fn check_body_accepts_new_before_for_an_after_only_pick() {
    let repo = setup();
    super::mark_design(&repo);
    let image = |file: &str| IMAGE.replace("badge/a.png", file);
    let toolbar = image("toolbar/blue.png");
    let shared_before = image("toolbar/current.png");
    let other_after = image("toolbar/green.png");
    let options = format!(
        r#"{{"Blue":{{"badge":{{"after":"{IMAGE}"}},"toolbar":{{"after":"{toolbar}"}}}},"Green":{{"toolbar":{{"before":"{shared_before}","after":"{other_after}"}}}}}}"#
    );
    let id = repo
        .ok(&[
            "new",
            "--ticket",
            "test-1",
            "--kind",
            "design",
            "--title",
            "Design",
            "--ask",
            "Compare badge and toolbar",
            "--option",
            "Blue",
            "--option",
            "Green",
            "--evidence",
            IMAGE,
            "--evidence",
            &toolbar,
            "--evidence",
            &shared_before,
            "--evidence",
            &other_after,
            "--design-options",
            &options,
        ])
        .header
        .id;
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    let hash = show(&repo, &id).proposal;
    let base = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let head = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let badge_after = format!("![]({})", image("badge/after.png"));
    let toolbar_before = format!("![]({})", image("toolbar/before.png"));
    let source = format!(
        "## Summary\nTickets: test-1\nDesign: test-1 {id} {hash} Blue\nVisual change: test-1/badge: New badge\nVisual change: test-1/toolbar: Updated toolbar\n\n## Evidence\nCaptured: {base} {head}\n\n| Change | Before | After |\n| --- | --- | --- |\n| test-1/badge | new | {badge_after} |\n| test-1/toolbar | {toolbar_before} | ![]({}) |",
        image("toolbar/after.png")
    );
    let body = repo.cwd.join("linked/pr.md");
    let args = ["check-body", "pr.md", base, head, "test-1"];
    stage(&body, &source);
    verify(&repo, &args, &[]);
    for (from, to, item) in [
        (toolbar_before.as_str(), "", "Before"),
        (toolbar_before.as_str(), "new", "Before"),
        (badge_after.as_str(), "", "After"),
    ] {
        stage(&body, &source.replace(from, to));
        verify(&repo, &args, &[item]);
    }
}

#[test]
fn linked_checkout_replays_the_current_pick_and_checks_the_body_without_writing() {
    let repo = setup();
    let id = create(&repo, &proposal());
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    let hash = show(&repo, &id).proposal;
    let line = format!("test-1 {id} {hash} Blue");
    let record = repo.cwd.join(format!(".git/docket/questions/{id}.md"));
    let original = fs::read(&record).unwrap();
    verify(&repo, &["verify-design", &line], &["design label"]);
    let ticket = repo.cwd.join("tickets/test-1.md");
    stage(
        &ticket,
        &fs::read_to_string(&ticket)
            .unwrap()
            .replace("labels: []", "labels: [design]"),
    );
    verify(&repo, &["verify-design", &line], &[]);
    for (from, to, item) in [
        (id.as_str(), "test-q-1234567890abcdef", "question"),
        (hash.as_str(), "0".repeat(64).as_str(), "proposal"),
        ("Blue", "Neither", "option"),
    ] {
        verify(&repo, &["verify-design", &line.replace(from, to)], &[item]);
    }
    let base = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let head = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let source = format!(
        "## Summary\nTickets: test-1\nDesign: {line}\nVisual change: test-1/badge: Blue\n\n## Evidence\nCaptured: {base} {head}\n\n| Change | Before | After |\n| --- | --- | --- |\n| test-1/badge | ![]({}) | ![]({}) |",
        IMAGE.replace("a.png", "before.png"),
        IMAGE.replace("a.png", "after.png")
    );
    let body = repo.cwd.join("linked/pr.md");
    let args = ["check-body", "pr.md", base, head, "test-1"];
    stage(&body, &source);
    verify(&repo, &args, &[]);
    for (from, to, items) in [
        (source.lines().last().unwrap(), "", &["Before", "After"][..]),
        (
            "/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/",
            "/blob/main/",
            &["Before"],
        ),
        (head, base, &["Captured"]),
        ("Visual change:", "Example:", &["Visual change"]),
        ("Blue\nVisual", "Neither\nVisual", &["Design"]),
        ("before.png", "a.png", &["Before"]),
    ] {
        stage(&body, &source.replacen(from, to, 1));
        verify(&repo, &args, items);
    }
    assert_eq!(fs::read(&record).unwrap(), original);
    let _next = replace(&repo, &id);
    verify(&repo, &["verify-design", &line], &["Design"]);
}
