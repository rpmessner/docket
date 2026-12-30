use super::{Job, Request, parse};
use crate::catalog::COMMANDS;

fn cases() -> &'static [(Job, &'static str)] {
    use Job::{Documents, Inbox, Questions, Read, Window, Write};
    &[
        (Read, "pull show URL"),
        (Read, "pull pair --list"),
        (Write, "pull unpair ID --epoch 1 --owner"),
        (Read, "pull verify-design LINE"),
        (Read, "pull check-body pr.md BASE HEAD app-1"),
        (Read, "pull sent-back"),
        (Read, "coordinator"),
        (Read, "stalled"),
        (Read, "branch"),
        (Read, "capacity"),
        (Read, "capacity report"),
        (Read, "capacity report --json"),
        (Read, "ready"),
        (Read, "ready --unmarked"),
        (Read, "ls"),
        (Read, "ages"),
        (Read, "show ID"),
        (Read, "tree"),
        (Read, "graph"),
        (Read, "check"),
        (Read, "check --clean-closed ID"),
        (Read, "check --clean-go --owner"),
        (Write, "repo add --owner"),
        (Write, "repo request"),
        (Read, "repo status"),
        (Read, "repo review-routing --json"),
        (Read, "contract --json"),
        (Write, "repo withdraw"),
        (Write, "registry adopt"),
        (Write, "init"),
        (Write, "new title"),
        (Write, "attach ID --picture defect.png"),
        (Write, "update ID"),
        (Write, "note ID text"),
        (Write, "close ID --reason done"),
        (Write, "reopen ID"),
        (Write, "build-limit 2 --owner"),
        (Write, "capacity set 2 --owner"),
        (Write, "capacity order /a /b --owner"),
        (Write, "work-branch staging --owner"),
        (Write, "work-branch --clear --owner"),
        (Write, "park-unmarked"),
        (Write, "park --owner"),
        (Write, "unpark --owner"),
        (Write, "triage ID park --owner"),
        (Write, "hold ID --reason wait"),
        (Write, "release ID"),
        (Write, "copy-records"),
        (Write, "go ID --owner"),
        (Write, "go ID --clear --owner"),
        (Write, "go --migrate --owner"),
        (Write, "stage ID review"),
        (Write, "score ID --size large --reason big"),
        (Write, "dep add ID OTHER"),
        (Write, "dep rm ID OTHER"),
        (Write, "step create task --then verify"),
        (
            Write,
            "step create task --then verify --machine work_mac --action list --run ls --expect files --note note --warning warning --image url --action check --expect done --report total",
        ),
        (Write, "step list"),
        (Write, "step show ID"),
        (Write, "step withdraw ID"),
        (Write, "step done ID --owner"),
        (Write, "step cannot-do ID --reason busy --owner"),
        (Documents, "doc path brief ID"),
        (Documents, "doc show loop ID --json"),
        (Write, "doc takeover ID"),
        (
            Questions,
            "question new --ticket ID --kind text --title test --ask why",
        ),
        (
            Questions,
            "question new --ticket ID --kind design --title test --ask badge --option Blue --design-options {} --supersedes OLD",
        ),
        (
            Write,
            "message new --from Atlas --asked Why --title Test --body Answer",
        ),
        (Write, "message ls --json"),
        (Write, "message show ID"),
        (Questions, "question ls"),
        (Questions, "question show ID"),
        (Questions, "question answer ID --owner --text yes"),
        (Questions, "question evidence ID file"),
        (Questions, "question withdraw ID"),
        (Questions, "question reopen ID --owner"),
        (Questions, "question wait ID"),
        (Questions, "review report ID --note notes/a.md"),
        (Inbox, "inbox"),
        (Window, "ui"),
        (Window, "ui install-launcher"),
        (Window, "ui state"),
        (Window, "ui shot file"),
        (Window, "ui events"),
        (Window, "ui send board"),
    ]
}

const PULL_GATE: &[(Job, &str)] = &[(Job::Write, "pull record-gate URL HEAD pass command")];

const STEERING: &[(Job, &str)] = &[
    (Job::Write, "first a-1 add --owner"),
    (Job::Write, "first a-1 earlier --owner --json"),
    (Job::Write, "pause ID --until OTHER --owner"),
    (Job::Write, "resume ID --owner"),
];

const RULES: &[(Job, &str)] = &[(Job::Read, "repo rules ID --pull URL")];

const SETTINGS: &[(Job, &str)] = &[
    (Job::Read, "settings show"),
    (Job::Read, "settings history"),
    (Job::Write, "settings change approve=risky --owner"),
    (Job::Write, "settings preview --owner"),
    (Job::Write, "settings save --why trial --owner"),
    (Job::Write, "settings discard --owner"),
    (Job::Write, "settings restore 1 --owner"),
    (Job::Write, "settings resolve approve mine --owner"),
    (Job::Write, "settings template-update --owner"),
    (Job::Write, "settings rule-copy ID"),
    (
        Job::Write,
        "settings connect ssh://git@example.test/private studio --owner",
    ),
    (Job::Write, "settings sync --owner"),
    (Job::Read, "settings sync-status"),
    (Job::Write, "settings resolve 2 approve first --owner"),
    (Job::Write, "settings local approve=always --owner"),
    (Job::Read, "ticket-rules show ID"),
    (Job::Write, "ticket-rules set ID review=always"),
    (Job::Write, "ticket-rules clear ID review --owner"),
];

const PROJECT_SETTINGS: &[(Job, &str)] = &[(Job::Write, "project-type personal --owner")];

const SLOTS: &[(Job, &str)] = &[
    (Job::Write, "slot ask ID fix_round"),
    (Job::Write, "slot withdraw ID fix_round"),
    (Job::Write, "slot self ID"),
    (Job::Write, "slot redeem ID fix_round 42 --self --json"),
    (Job::Write, "slot launch-failed ID 42"),
    (Job::Write, "slot notice 42 --result delivered --json"),
    (Job::Write, "slot release ID"),
];

const MODEL_DEFAULTS: &[(Job, &str)] = &[
    (Job::Read, "model-defaults show --json"),
    (Job::Write, "model-defaults set chats=automatic --owner"),
];

const INSTRUCTIONS: &[(Job, &str)] = &[
    (Job::Write, "instruction abandon ID --reason changed"),
    (Job::Read, "instruction list --json"),
    (Job::Write, "instruction new ID --text work"),
    (Job::Write, "instruction stop ID WORD done --evidence ok"),
    (Job::Write, "instruction resume ID"),
    (Job::Read, "instruction status ID"),
    (Job::Read, "instruction pending"),
    (Job::Read, "instruction check ID"),
    (
        Job::Write,
        "instruction outcome ID --acceptance TOKEN --detail verified",
    ),
];

const TICKET_STATE: &[(Job, &str)] = &[
    (Job::Read, "ticket-state"),
    (Job::Read, "ticket-state --all-projects --json"),
    (Job::Read, "column preview --json"),
    (
        Job::Write,
        "column switch preview.json --owner --legacy-stopped --resolve resolutions.json",
    ),
    (
        Job::Write,
        "column wait ID --reason waiting --waits-on app-3",
    ),
    (Job::Write, "column clear ID"),
];

#[test]
fn capacity_report_accepts_bounds_and_project_totals() {
    let input = [
        "capacity",
        "report",
        "--since",
        "2026-12-20T16:01:42Z",
        "--until=2026-12-27T16:01:42Z",
        "--by-project",
        "--json",
    ]
    .map(str::to_owned);
    assert!(matches!(parse(&input), Ok(Request::Run(args))
        if args.cmd.path == "capacity report" && args.json
            && args.options.get("--since") == Some(&"2026-12-20T16:01:42Z")
            && args.options.get("--until") == Some(&"2026-12-27T16:01:42Z")
            && args.options.contains_key("--by-project")));
}

const CONNECTION: &[(Job, &str)] = &[
    (Job::Connect, "connect"),
    (Job::Connect, "connect --schema"),
    (Job::Write, "connect end app-1 --reason retired"),
];

#[test]
fn catalog_routes_keep_their_jobs() {
    let mut covered = std::collections::BTreeSet::new();
    for &(job, line) in cases()
        .iter()
        .chain(SLOTS)
        .chain(INSTRUCTIONS)
        .chain(PROJECT_SETTINGS)
        .chain(TICKET_STATE)
        .chain(STEERING)
        .chain(SETTINGS)
        .chain(MODEL_DEFAULTS)
        .chain(RULES)
        .chain(PULL_GATE)
        .chain(CONNECTION)
    {
        let input: Vec<_> = line.split_whitespace().map(str::to_owned).collect();
        let request = parse(&input).expect(line);
        assert!(matches!(&request, Request::Run(_)), "{line}");
        if let Request::Run(args) = request {
            assert_eq!(args.cmd.job, job, "{line}");
            covered.insert(args.cmd.path);
        }
    }
    for cmd in COMMANDS {
        let input: Vec<_> = format!("help {}", cmd.path)
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        assert!(matches!(parse(&input), Ok(Request::Help(Some(c))) if std::ptr::eq(cmd, c)));
        if !matches!(
            cmd.path,
            "pull"
                | "column"
                | "repo"
                | "dep"
                | "doc"
                | "instruction"
                | "step"
                | "question"
                | "message"
                | "review"
                | "slot"
                | "registry"
                | "settings"
                | "ticket-rules"
                | "model-defaults"
        ) {
            assert!(covered.contains(cmd.path), "{}", cmd.path);
        }
    }
}
