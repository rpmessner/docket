use super::{IMAGE, Repo, create, proposal, read, replace, setup};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::process::{Command, Output};

/// A complete ticket body for a design change (docket refuses incomplete ones).
const DESIGN_BODY: &str = "## For you\nA badge.\n## Why now\nIt is missing.\n## Touches\nBadge.\n## Leaves alone\nSorting.\n## How to check\nLook at it.\n## Risk or cost\nNone.\n## Visual change\nYes\n";

fn docket(repo: &Repo, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_docket"))
        .current_dir(&repo.cwd)
        .env("HOME", &repo.cwd)
        .envs(crate::support::sandbox(&repo.cwd))
        .env("HC_TERMINAL_ID", "t42")
        .args(args)
        .arg("--json")
        .output()
        .expect("docket")
}

#[test]
fn hold_accepts_an_open_design_question_in_a_configured_repo() {
    let repo = setup();
    for args in [
        &[
            "update",
            "test-1",
            "--labels",
            "design",
            "--body",
            DESIGN_BODY,
        ][..],
        &["go", "test-1", "--owner"],
    ] {
        let out = docket(&repo, args);
        assert!(out.status.success(), "{out:?}");
    }
    let id = create(&repo, &proposal());
    let hold = [
        "hold",
        "test-1",
        "--reason",
        "Pick a badge",
        "--waits-on",
        &id,
    ];
    let unconfigured = docket(&repo, &hold);
    assert_eq!(unconfigured.status.code(), Some(2));
    assert!(
        std::str::from_utf8(&unconfigured.stderr)
            .expect("hold error")
            .contains("expected an open question or step in a configured repo")
    );
    std::fs::create_dir(repo.cwd.join("docket")).expect("config directory");
    super::super::seed(
        &repo.cwd.join("docket/config.toml"),
        &format!("repos = [{:?}]\n", repo.cwd),
    );
    let configured = docket(&repo, &hold);
    assert!(configured.status.success(), "{configured:?}");
    let holds = || {
        let out = docket(&repo, &["hold", "--list"]);
        assert!(out.status.success(), "{out:?}");
        serde_json::from_slice::<BTreeMap<String, docket_core::pickup::Hold>>(&out.stdout)
            .expect("holds")
    };
    assert_eq!(holds()["test-1"].waits_on, id);
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    assert!(holds().is_empty());
}

// Independent wire types: changing the core's spelling must fail this test.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Answer {
    Pick(Vec<String>),
    Write(String),
}

#[derive(Debug, Deserialize, PartialEq)]
struct Record {
    id: String,
    ticket: String,
    kind: String,
    status: String,
    answer: Option<Answer>,
    design_options: Option<BTreeMap<String, BTreeMap<String, Vec<String>>>>,
    proposal: Option<String>,
    approved_option: Option<String>,
    design_approved: Option<bool>,
}

fn record(repo: &Repo, id: &str) -> Record {
    read(repo, &["show", id])
}

fn fingerprint(row: &Record) -> String {
    let hash = row.proposal.as_ref().expect("design proposal");
    assert_eq!(hash.len(), 64);
    assert!(hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
    hash.clone()
}

#[derive(Deserialize)]
struct Ticket {
    id: String,
    labels: Vec<String>,
}

#[test]
fn launcher_contract() {
    let repo = setup();
    let id = create(&repo, &proposal());
    let open = record(&repo, &id);
    let mut expected = Record {
        id: id.clone(),
        ticket: "test-1".into(),
        kind: "design".into(),
        status: "open".into(),
        answer: None,
        design_options: Some(BTreeMap::from([
            (
                "Blue".into(),
                BTreeMap::from([("badge".into(), vec![IMAGE.into()])]),
            ),
            ("Neither".into(), BTreeMap::new()),
        ])),
        proposal: Some(fingerprint(&open)),
        approved_option: None,
        design_approved: Some(false),
    };
    assert_eq!(open, expected);
    repo.ok(&["answer", &id, "--owner", "--pick", "Neither"]);
    expected.status = "answered".into();
    expected.answer = Some(Answer::Pick(vec!["Neither".into()]));
    assert_eq!(record(&repo, &id), expected);

    repo.ok(&["reopen", &id, "--owner"]);
    repo.ok(&["answer", &id, "--owner", "Blue"]);
    expected.answer = Some(Answer::Write("Blue".into()));
    assert_eq!(record(&repo, &id), expected);

    repo.ok(&["reopen", &id, "--owner"]);
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    expected.answer = Some(Answer::Pick(vec!["Blue".into()]));
    expected.approved_option = Some("Blue".into());
    expected.design_approved = Some(true);
    let approved = record(&repo, &id);
    assert_eq!(approved, expected);

    let other = docket(
        &repo,
        &[
            "new",
            "Other badge",
            "--labels",
            "design",
            "--body",
            DESIGN_BODY,
        ],
    );
    assert!(other.status.success(), "{other:?}");
    let launch: Ticket = serde_json::from_slice(&other.stdout).expect("other ticket");
    assert_eq!(launch.labels, ["design"]);
    assert_ne!(approved.ticket, launch.id);
    assert_eq!(record(&repo, &id), approved);

    repo.ok(&["reopen", &id, "--owner"]);
    repo.ok(&["answer", &id, "--owner", "--needs-evidence"]);
    repo.ok(&["evidence", &id, "notes.md"]);
    let changed = record(&repo, &id);
    expected.status = "open".into();
    expected.answer = None;
    expected.approved_option = None;
    expected.design_approved = Some(false);
    expected.proposal = Some(fingerprint(&changed));
    assert_ne!(expected.proposal, approved.proposal);
    assert_eq!(changed, expected);

    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    expected.status = "answered".into();
    expected.answer = approved.answer;
    let picked = record(&repo, &id);
    assert_eq!(picked.proposal, expected.proposal);
    assert_eq!(picked.design_approved, Some(true));
    let _successor = replace(&repo, &id);
    assert_eq!(record(&repo, &id), expected);
}

#[test]
fn launcher_contract_rejects_a_proposal_edited_under_a_pick() {
    let repo = setup();
    let id = create(&repo, &proposal());
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    assert_eq!(record(&repo, &id).design_approved, Some(true));
    let path = repo.cwd.join(format!(".git/docket/questions/{id}.md"));
    let original = std::fs::read_to_string(&path).expect("proposal");
    let staged = path.with_extension("tmp");
    super::super::seed(
        &staged,
        &original.replace("a.png?raw=true", "b.png?raw=true"),
    );
    std::fs::rename(staged, path).expect("swap image");
    let out = docket(&repo, &["question", "show", &id]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let refusal: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(refusal["code"], "docket_failed");
    assert!(
        refusal["message"]
            .as_str()
            .unwrap()
            .contains("stale design proposal")
    );
    assert!(refusal.get("design_approved").is_none());
    assert!(
        std::str::from_utf8(&out.stderr)
            .expect("question error")
            .contains("stale design proposal")
    );
}

#[test]
fn launcher_contract_ordinary_choice_has_no_design_verdict() {
    let repo = setup();
    let args =
        "new --ticket test-1 --kind choice --title Colour --ask badge --option Blue --option Red";
    let id = repo
        .ok(&args.split_whitespace().collect::<Vec<_>>())
        .header
        .id;
    repo.ok(&["answer", &id, "--owner", "--pick", "Blue"]);
    assert_eq!(
        record(&repo, &id),
        Record {
            id,
            ticket: "test-1".into(),
            kind: "choice".into(),
            status: "answered".into(),
            answer: Some(Answer::Pick(vec!["Blue".into()])),
            design_options: None,
            proposal: None,
            approved_option: None,
            design_approved: None,
        }
    );
}
