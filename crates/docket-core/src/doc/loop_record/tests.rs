use super::parse;

const ROUND: &str = include_str!("../fixtures/round.txt");
const SWARM: &str = include_str!("../fixtures/swarm.txt");

fn home_relative_round() -> String {
    ROUND
        .replace("/work/example", "~/x")
        .replace("/work/builds/ex-42/brief-r2.md", "~")
        .replace("/work/builds/ex-42/report-r2.md", "~/report.md")
}

#[test]
fn reading_a_loop_expands_path_fields_but_leaves_the_record_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let folder = root.join("builds/ex-42");
    std::fs::create_dir_all(&folder).unwrap();
    let text = home_relative_round();
    let file = folder.join("loop.md");
    docket_platform::write_private_atomic(&folder, &file, text.as_bytes()).unwrap();
    let record = super::read_loop_in(&root, "ex-42").unwrap();
    let json = serde_json::to_value(record).unwrap();
    let home = docket_platform::expand_home("~".into());
    assert!(home.is_absolute(), "test requires a home directory");
    assert_eq!(json["worktree"], home.join("x").to_str().unwrap());
    assert_eq!(json["brief"], home.to_str().unwrap());
    assert_eq!(json["report"], home.join("report.md").to_str().unwrap());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), text);

    let literals = text
        .replace("Worktree: ~/x", "Worktree: ~user/x")
        .replace("Brief: ~\n", "Brief: ./~/brief.md\n")
        .replace("Report: ~/report.md", "Report: reports/~/report.md");
    docket_platform::write_private_atomic(&folder, &file, literals.as_bytes()).unwrap();
    let json = serde_json::to_value(super::read_loop_in(&root, "ex-42").unwrap()).unwrap();
    assert_eq!(json["worktree"], "~user/x");
    assert_eq!(json["brief"], "./~/brief.md");
    assert_eq!(json["report"], "reports/~/report.md");
}

#[test]
fn missing_home_leaves_the_loop_paths_unmatched() {
    let mut record = parse("ex-42", &home_relative_round()).unwrap();
    record.expand_paths(std::convert::identity);
    assert_eq!(
        record.launcher("ex-42", "t3", std::path::Path::new("/home/reader/x")),
        None
    );
    assert_eq!(
        record.build_checkout().unwrap().0,
        std::path::Path::new("~/x")
    );
    let json = serde_json::to_value(record).unwrap();
    assert_eq!(json["worktree"], "~/x");
    assert_eq!(json["brief"], "~");
    assert_eq!(json["report"], "~/report.md");
}

#[test]
fn round_preserves_history_and_unknown_lines() {
    let text = format!("{ROUND}- Design: second\n- Future-key: something: else\n");
    let record = parse("ex-42", &text).unwrap();
    assert_eq!(record.tickets, ["ex-42", "ex-43"]);
    assert_eq!(record.worktree.as_deref(), Some("/work/example"));
    assert_eq!(record.branch.as_deref(), Some("feat/example"));
    assert_eq!(record.startup.len(), 2);
    assert_eq!(record.design[1], "second");
    assert_eq!(record.unknown[0].text, "- Future-key: something: else");
    assert_eq!(record.previous_terminal.as_deref(), Some("t2"));
    assert_eq!(record.state, Some("round launched"));
    let prepared = ROUND.split_once("- Launch:").unwrap().0;
    assert_eq!(
        parse("ex-42", prepared).unwrap().state,
        Some("round prepared")
    );
}

#[test]
fn swarm_keeps_dates_and_does_not_infer_a_single_build() {
    let record = parse("ex-42", SWARM).unwrap();
    assert_eq!(record.entries[0].date, "2026-12-14");
    assert_eq!(record.entries[0].text, "ex-42: build example, terminal t3");
    assert_eq!(record.entries[1].text, "rounds retired");
    assert_eq!(record.unknown[1].line, 4);
    assert_eq!(record.terminal, None);
    assert_eq!(record.round, None);
    assert!(parse("ex-42", &SWARM.replace("12-14", "02-30")).is_err());
}

#[test]
fn self_build_is_not_a_pending_worker() {
    let header = ROUND.split_once("- Model:").unwrap().0;
    let text = format!("{header}- Coordinator: t1\n- Author: coordinator\n");
    assert_eq!(parse("ex-42", &text).unwrap().state, Some("coordinator"));
    assert!(parse("ex-42", &format!("{text}- Terminal: t3")).is_err());
}

#[test]
fn launch_attempt_is_recorded_before_a_terminal_exists() {
    let initial = ROUND
        .split_once("- Round HEAD:")
        .unwrap()
        .0
        .replace("Fix rounds: 1", "Fix rounds: 0");
    let record = parse("ex-42", &initial).unwrap();
    assert_eq!(record.round, Some(1));
    assert_eq!(record.state, Some("prepared"));
    let attempted = format!("{initial}- Launch: attempted\n- Check launch: timeout\n");
    let record = parse("ex-42", &attempted).unwrap();
    assert_eq!(record.state, Some("launched"));
    assert_eq!(record.terminal, None);
    assert_eq!(record.check_launch, ["timeout"]);
}

#[test]
fn legacy_builds_keep_the_explicit_branch_and_ticket_order() {
    let text = ROUND
        .split_once("- Round HEAD:")
        .unwrap()
        .0
        .replace("Build name:", "Build:")
        .replace("Base SHA:", "Base:")
        .replace("ex-42 ex-43", "ex-42, ex-43")
        .replace(
            "Fix rounds: 1",
            "Fix rounds: 1 (brief-2.md, branch feat/fix)",
        );
    let record = parse(
        "ex-42",
        &format!("{text}- Terminal: t2 (previous session)\n"),
    )
    .unwrap();
    assert_eq!(record.tickets, ["ex-42", "ex-43"]);
    assert_eq!(record.round, Some(2));
    assert_eq!(record.branch.as_deref(), Some("feat/example"));
    assert_eq!(record.terminal.as_deref(), Some("t2"));
    assert_eq!(record.state, Some("launched"));
}

#[test]
fn malformed_builds_fail_closed() {
    for bad in [
        String::new(),
        ROUND.replace("# Loop: ex-42", "# Loop: ex-43"),
        ROUND.replace("Tickets: ex-42", "Tickets: ex-43"),
        ROUND.replace("Terminal: t3", "Terminal: invalid"),
        ROUND.replace("Fix rounds: 1", "Fix rounds: one"),
        ROUND.replace("Fix rounds: 1", "Fix rounds: 18446744073709551615"),
        format!("{ROUND}- Branch: other\n"),
    ] {
        assert!(parse("ex-42", &bad).is_err(), "{bad}");
    }
}

#[test]
fn taken_over_line_names_the_coordinator_and_rejects_bad_lines() {
    let text = format!("{ROUND}- Taken over: 2026-12-18T10:00:00Z by coordinator t7\n");
    let record = parse("ex-42", &text).unwrap();
    assert_eq!(record.takeover_coordinator(), Some("t7"));
    assert!(record.unknown.is_empty());
    assert!(
        parse(
            "ex-42",
            &format!("{ROUND}- Taken over: soon by coordinator t7\n")
        )
        .is_err()
    );
    assert!(
        parse(
            "ex-42",
            &format!("{ROUND}- Taken over: 2026-12-18T10:00:00Z by t7\n")
        )
        .is_err()
    );
    assert!(
        parse(
            "ex-42",
            &format!("{ROUND}- Taken over: 2026-12-18T10:00:00Z by coordinator x\n")
        )
        .is_err()
    );
    let twice = format!("{text}- Taken over: 2026-12-18T11:00:00Z by coordinator t8\n");
    assert!(parse("ex-42", &twice).is_err());
}

#[test]
fn stage_log_lines_are_typed_in_file_order() {
    let stage = r#"- Stage log: {"at":"2026-12-18T10:00:00Z","kind":"stage","from":"start","to":"select","graph":"allowed","reason":"go","evidence":"e1","foreman":"t1"}"#;
    let event = r#"- Stage log: {"at":"2026-12-18T10:05:00Z","kind":"event","event":"approved","stage":"select","future":"kept"}"#;
    let stage_two = r#"- Stage log: {"at":"2026-12-18T10:10:00Z","kind":"stage","from":"select","to":"prepare","graph":"off-graph","reason":"r","evidence":"e2","foreman":"t1"}"#;
    let text = format!("{ROUND}{stage}\n{event}\n{stage_two}\n");
    let record = parse("ex-42", &text).unwrap();
    assert!(record.unknown.is_empty());
    let log = &record.stage_log;
    assert_eq!(log.len(), 3);
    assert_eq!(log[0].at, "2026-12-18T10:00:00Z");
    assert_eq!(log[0].kind, "stage");
    assert_eq!(log[0].from.as_deref(), Some("start"));
    assert_eq!(log[0].to.as_deref(), Some("select"));
    assert_eq!(log[0].graph.as_deref(), Some("allowed"));
    assert_eq!(log[0].reason.as_deref(), Some("go"));
    assert_eq!(log[0].evidence.as_deref(), Some("e1"));
    assert_eq!(log[0].foreman.as_deref(), Some("t1"));
    assert_eq!(log[1].kind, "event");
    assert_eq!(log[1].from, None);
    assert_eq!(log[2].graph.as_deref(), Some("off-graph"));
    let json = serde_json::to_value(&record).unwrap();
    assert!(
        json["stage_log"][1]["raw"]
            .as_str()
            .unwrap()
            .contains(r#""event":"approved""#)
    );
    assert!(
        json["stage_log"][1]["raw"]
            .as_str()
            .unwrap()
            .contains(r#""future":"kept""#)
    );
    assert_eq!(json["stage_log"][2]["to"], "prepare");
}

#[test]
fn malformed_stage_log_line_is_kept_under_unknown_with_its_line_number() {
    let line = ROUND.lines().count() + 1;
    for bad in [
        "- Stage log: {not json".to_string(),
        r#"- Stage log: {"kind":"stage"}"#.to_string(),
        r#"- Stage log: {"at":"soon","kind":"stage"}"#.to_string(),
        r#"- Stage log: {"at":"2026-12-18T10:00:00Z","kind":"stage","to":5}"#.to_string(),
    ] {
        let record = parse("ex-42", &format!("{ROUND}{bad}\n")).unwrap();
        assert!(record.stage_log.is_empty(), "{bad}");
        assert_eq!(record.unknown.len(), 1, "{bad}");
        assert_eq!(record.unknown[0].line, line);
        assert_eq!(record.unknown[0].text, bad);
    }
}
