use super::parse;

const ROUND: &str = include_str!("../fixtures/round.txt");
const SWARM: &str = include_str!("../fixtures/swarm.txt");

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
