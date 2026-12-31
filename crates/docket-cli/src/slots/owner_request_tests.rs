use super::{Machine, Pulls, Read, Reader, Slots};
use docket_core::{
    Repository, SourceKind,
    column::Column,
    coordinator::Config,
    herdr::{self, Snapshot},
    slots::{ProjectSlots, SlotSettings},
};
use std::{collections::BTreeMap, path::Path, process::Command};

#[test]
fn owner_request_is_saved_attribution_and_cannot_get_a_start_grant() {
    herdr::isolate_client(None).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .unwrap()
            .success()
    );
    Repository::init(root, "test").unwrap();
    let body = include_str!("../../../docket-core/tests/fixtures/complete.ticket")
        .split_once("\n---\n")
        .unwrap()
        .1;
    let quote = "Private message: restore the navigation menu";
    assert_refusals(root, body, quote);
    let before = jiff::Timestamp::now();
    let saved = Repository::write(root, |repo| {
        crate::write::new_ticket(
            repo,
            &["Restore navigation"],
            BTreeMap::from([("--body", body), ("--owner-request", quote)]),
            &[],
            Some("t84"),
        )
    })
    .unwrap();
    let repo = Repository::load(root).unwrap();
    let ticket = repo.get(&saved.id).unwrap();
    let provenance = ticket.provenance.as_ref().unwrap();
    assert_eq!(provenance.raised_by, "owner");
    assert_eq!(provenance.source_kind, SourceKind::OwnerChat);
    assert_eq!(provenance.source_ref.as_deref(), Some("t84"));
    let at: jiff::Timestamp = provenance.raised_at.parse().unwrap();
    assert!((before..=jiff::Timestamp::now()).contains(&at));
    let file = root.join("tickets").join(format!("{}.md", ticket.id));
    assert!(!std::fs::read_to_string(file).unwrap().contains(quote));
    assert!(!root.join(".git/docket/go").exists());
    assert_eq!(ticket.column(), Column::Backlog);
    assert_eq!(repo.ready(None, None), Vec::<&docket_core::Ticket>::new());
    assert_no_grant(root, &repo);
}

fn assert_refusals(root: &Path, body: &str, quote: &str) {
    for (options, terminal, refusal) in [
        (
            BTreeMap::from([
                ("--body", body),
                ("--owner-request", quote),
                ("--provenance", "{}"),
            ]),
            Some("t84"),
            "not both",
        ),
        (
            BTreeMap::from([("--body", body), ("--owner-request", " \n")]),
            Some("t84"),
            "nonblank quote",
        ),
        (
            BTreeMap::from([("--body", body), ("--owner-request", quote)]),
            None,
            "requires HC_TERMINAL_ID",
        ),
    ] {
        let error = Repository::write(root, |repo| {
            crate::write::new_ticket(repo, &["Restore navigation"], options, &[], terminal)
        })
        .unwrap_err();
        assert!(error.to_string().contains(refusal), "{error}");
    }
}

fn assert_no_grant(root: &Path, repo: &Repository) {
    let config = Config::default();
    let machine = Machine::load(repo, &config).unwrap();
    let settings = SlotSettings {
        total: 1,
        projects: vec![ProjectSlots {
            name: "test".into(),
            parked: false,
            cap: None,
        }],
        ..SlotSettings::default()
    };
    let (_, slots) = machine
        .read_with(
            repo,
            &config,
            &settings,
            Reader::Coordinator(None),
            Read {
                snapshot: || Ok(Snapshot::default()),
                pulls: |_: &Path| Pulls::default(),
                data_dir: Ok(root.join("data")),
                poll: None,
                notify: |_: &[_]| {},
            },
        )
        .unwrap();
    let Slots::Ranked(reading) = slots else {
        panic!("expected a real slot reading");
    };
    assert_eq!(reading.free, 1);
    assert_eq!(reading.granted.as_slice(), &[]);
}
