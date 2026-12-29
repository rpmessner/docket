use crate::input_tests::{COMPLETE, Model, Session};
use docket_core::{
    Repository,
    slots::{
        JobKind,
        reading::{Forecast, Queued, Reading},
    },
};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

const LONG_SOURCE: &str = "Capture and persist production-signed delivery events even when the screening service restarts in the middle of a batch, preserving the original signature and delivery order across all connected workspaces";

#[derive(Clone, Copy)]
enum Fixture {
    Standard,
    Ranked,
    Long,
}

fn provenance(id: &str) -> &'static str {
    match id {
        "relay-2" => {
            "provenance: {\"raised_by\":\"Sam\",\"source_kind\":\"owner_chat\",\"source_ref\":\"turn-41\",\"raised_at\":\"2026-12-18T09:00:00Z\"}\n"
        }
        "relay-4" => {
            "provenance: {\"raised_by\":\"Nora\",\"source_kind\":\"build_report\",\"source_ref\":\"builds/relay-1.2/report.md\",\"raised_at\":\"2026-12-16T15:20:00Z\"}\n"
        }
        _ => "",
    }
}

fn seed(root: &Path, source: &str) -> Repository {
    let put = |name: &str, text: &str| {
        File::create_new(root.join(name))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    fs::create_dir_all(root.join("tickets")).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .unwrap()
            .success()
    );
    put("docket.toml", "prefix='relay'\n");
    let ticket = |id: &str, title: &str, kind: &str, parent: &str, blockers: &str| {
        put(
            &format!("tickets/{id}.md"),
            &COMPLETE
                .replace("test-1", id)
                .replace("Read me", title)
                .replace("type: task", &format!("type: {kind}"))
                .replace(
                    "status: open",
                    if id == "relay-7" {
                        "status: closed"
                    } else {
                        "status: deferred"
                    },
                )
                .replace(
                    "closed: null",
                    if id == "relay-7" {
                        "closed: 2026-12-12"
                    } else {
                        "closed: null"
                    },
                )
                .replace("parent: null", &format!("parent: {parent}"))
                .replace("blocked_by: []", &format!("blocked_by: [{blockers}]"))
                .replace(
                    "discovered_from: null",
                    if id == "relay-1.1" {
                        "discovered_from: relay-3"
                    } else {
                        "discovered_from: null"
                    },
                )
                .replace(
                    "close_reason: null\n---",
                    &format!("close_reason: null\n{}---", provenance(id)),
                )
                .replace(
                    "Find archived notes.",
                    "Find archived notes. A second sentence adds detail.",
                )
                .replace(
                    "## Visual change\nNo",
                    if id == "relay-6" {
                        "## Visual change\nNo\n\n## Notes\n- 2026-12-12 owner: Backlog"
                    } else {
                        "## Visual change\nNo"
                    },
                ),
        );
    };
    ticket("relay-1", "Reliable delivery", "epic", "null", "");
    ticket(
        "relay-1.1",
        "Retry failed deliveries",
        "task",
        "relay-6",
        "relay-3, relay-7",
    );
    ticket("relay-2", "Show timestamps in UTC", "task", "null", "");
    ticket(
        "relay-6",
        "Maintain the delivery worker",
        "task",
        "relay-1",
        "",
    );
    ticket("relay-7", "Set up a signing key", "task", "relay-1", "");
    for (id, title, blocker) in [
        ("relay-3", source, ""),
        ("relay-4", "Replay missed events", "relay-1.1"),
        ("relay-5", "Summarize the replay", "relay-4"),
    ] {
        ticket(id, title, "task", "null", blocker);
    }
    Repository::load(root).unwrap()
}

fn scenario(width: f32, fixture: Fixture) -> Session {
    let mut s = Session::sized(width, 900.);
    let source = if matches!(fixture, Fixture::Long) {
        LONG_SOURCE
    } else {
        "Capture signed events"
    };
    let mut repo = seed(&s.dir.path().join("relay"), source);
    let ranked = matches!(fixture, Fixture::Ranked);
    if ranked {
        repo.approve_new("relay-4", Some(docket_core::Role::Owner))
            .unwrap();
    }
    let mut model = Model::default();
    model.add_repo(repo);
    model.limits.global = ranked.then_some(1);
    s.shell.update(&mut s.app, |shell, cx| {
        if ranked {
            shell.slots = Some(crate::SlotReading::Ranked(Box::new(Reading {
                free: 0,
                waiting: vec![Queued {
                    ticket: "relay-4".into(),
                    project: "relay".into(),
                    job: JobKind::New,
                    place: 1,
                    ahead: vec![],
                }],
                forecast: [
                    ("relay-1.1", Forecast::Place(2)),
                    ("relay-2", Forecast::Starts),
                    ("relay-4", Forecast::Place(9)),
                ]
                .map(|(id, outcome)| (id.to_owned(), outcome))
                .into_iter()
                .collect(),
                ..Reading::default()
            })));
        }
        shell.model = Some(model);
        if width >= 800. {
            shell.request(docket_wire::Request::Send(docket_wire::Action::Split(
                Some(46),
            )));
        }
        cx.notify();
    });
    s.draw();
    if width < 800. {
        s.hit("Decisions");
    }
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s
}

#[test]
fn epic_context_stays_under_the_ticket_when_the_proposal_opens() {
    for width in [658., 1198.] {
        let mut s = scenario(width, Fixture::Standard);
        let title = s.bounds("read go relay-1.1");
        let progress = "context relay-1.1: Reliable delivery · 1\u{a0}of\u{a0}2\u{a0}done";
        let fact = s.bounds(progress);
        assert!(fact.top() >= title.bottom());
        assert!(!s.visible("context Epic relay-2"));
        s.hit("Show proposal relay-1.1");
        assert_eq!(s.bounds(progress), fact);
        s.bounds("context relay-1.1: Find archived notes.");
        let origin =
            s.bounds("context relay-1.1: From relay-3 · Capture signed events · Filed Dec 12");
        let answer = s.bounds("proposal For you");
        assert_eq!(answer.top(), origin.bottom() + gpui::px(12.));
        assert!(answer.left() < fact.left());
    }
}

#[test]
fn dependency_context_names_direct_edges_only() {
    let mut s = scenario(1198., Fixture::Standard);
    for label in ["Waits on", "Unblocks"] {
        s.bounds(&format!("context {label} relay-1.1"));
        assert!(!s.visible(&format!("context {label} relay-2")));
    }
    s.bounds("context relay-1.1: Capture signed events");
    s.bounds("context relay-1.1: Replay missed events");
    assert!(!s.visible("context relay-1.1: Replay missed events, Summarize the replay"));
}

#[test]
fn queue_context_distinguishes_current_place_from_current_counts() {
    let mut s = scenario(1198., Fixture::Ranked);
    s.bounds("context relay-1.1: 1 waiting · 0 free");
    s.bounds("context relay-4: #1 in line · 0 free");
    let mut s = scenario(1198., Fixture::Standard);
    assert!(!s.visible("context Queue relay-1.1"));
}

#[test]
fn queue_hint_sits_muted_under_the_counts_of_unapproved_rows_only() {
    for width in [658., 1198.] {
        let mut s = scenario(width, Fixture::Ranked);
        let counts = s.bounds("context relay-1.1: 1 waiting · 0 free");
        let hint = s.bounds("context relay-1.1: If approved now: #2 in line");
        assert_eq!(hint.left(), counts.left());
        assert!(hint.top() >= counts.bottom());
        s.bounds("context relay-2: If approved now: slot available");
        // An approved ticket keeps its real place; a forecast never replaces it.
        s.bounds("context relay-4: #1 in line · 0 free");
        assert!(!s.visible("context relay-4: If approved now: #9 in line"));
        let mut s = scenario(width, Fixture::Standard);
        assert!(!s.visible("context relay-1.1: If approved now: #2 in line"));
    }
}

#[test]
fn origin_context_names_the_recorded_source_and_labels_the_filing_date() {
    let mut s = scenario(1198., Fixture::Standard);
    s.bounds("context relay-1.1: From relay-3 · Capture signed events · Filed Dec 12");
    s.bounds("context relay-3: Filed Dec 12");
}

#[test]
fn origin_context_labels_who_raised_it_and_from_what() {
    for width in [658., 1198.] {
        let mut s = scenario(width, Fixture::Standard);
        for (id, by, source) in [
            ("relay-2", "Sam · Dec 18", "Owner chat"),
            ("relay-4", "Nora · Dec 16", "Build report · relay-1.2"),
        ] {
            let raised = s.bounds(&format!("context {id}: {by}"));
            let from = s.bounds(&format!("context {id}: {source}"));
            let raised_label = s.bounds(&format!("context Raised by {id}"));
            let source_label = s.bounds(&format!("context Source {id}"));
            assert_eq!(raised.left(), from.left(), "values align");
            assert_eq!(raised_label.left(), source_label.left(), "labels align");
            assert_eq!(from.top(), raised.bottom(), "two lines, no gap");
            assert!(!s.visible(&format!("context Origin {id}")));
        }
        assert!(!s.visible("context relay-2: Filed Dec 12"));
    }
}

#[test]
fn long_context_wraps_inside_the_row() {
    for width in [658., 1198.] {
        let mut s = scenario(width, Fixture::Long);
        let value = s.bounds(&format!("context relay-1.1: {LONG_SOURCE}"));
        let row = s.bounds("ledger row relay-1.1");
        let next = s.bounds("context Unblocks relay-1.1");
        assert!(value.size.height > gpui::px(17.));
        assert!(value.right() < row.right());
        assert!(value.bottom() <= next.top());
        let origin = s.bounds(&format!(
            "context relay-1.1: From relay-3 · {LONG_SOURCE} · Filed Dec 12"
        ));
        assert!(origin.size.height > gpui::px(17.));
        assert!(origin.right() < row.right() && origin.bottom() < row.bottom());
    }
}
