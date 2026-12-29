use super::{ASKS, NEW, STUCK, WORK};
use crate::input_tests::{COMPLETE, Model, Session};
use docket_core::question::{Draft, Kind, Questions};
use docket_core::{Repository, Role, pickup::Hold};
use std::{fs, io::Write};

pub(super) fn window(width: f32, height: f32, share: u32) -> Session {
    build(width, height, share, false)
}
pub(super) fn long_title(id: &str) -> String {
    let mut title = format!(
        "{id} {}",
        "Long archive description with moved attachments and old comments. ".repeat(3)
    );
    title.truncate(160);
    title
}
pub(super) fn build(width: f32, height: f32, share: u32, stress: bool) -> Session {
    let mut s = Session::sized(width, height);
    let root = s.dir.path().join("docket");
    let tickets = root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    fs::File::create_new(root.join("docket.toml"))
        .unwrap()
        .write_all(b"prefix='docket'\n")
        .unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["remote", "add", "origin", "git@github.com:demo/alpha.git"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    populate(&tickets, stress);
    let model = review(root);
    install(&mut s, model, share, width);
    s
}
fn populate(tickets: &std::path::Path, stress: bool) {
    let write = |id: &str, title: &str, kind: &str| {
        let long;
        let title = if stress && !matches!(kind, "closed" | "wait") {
            long = long_title(id);
            long.as_str()
        } else {
            title
        };
        let mut template = COMPLETE.replace("test-1", id).replace("Read me", title);
        if kind == "epic" {
            template = template.replace("type: task", "type: epic");
        } else if let Some((parent, _)) = id.rsplit_once('.') {
            template = template.replace("parent: null", &format!("parent: {parent}"));
        }
        match kind {
            "new" => template = template.replace("status: open", "status: deferred"),
            "closed" => {
                template = template
                    .replace("status: open", "status: closed")
                    .replace("closed: null", "closed: 2026-12-14")
                    .replace("close_reason: null", "close_reason: Verified");
            }
            "wait" => {
                template = template.replace("blocked_by: []", "blocked_by: [docket-dnc.38.4]");
            }
            "design" => {
                template = template
                    .replace("labels: []", "labels: [design]")
                    .replace("## Visual change\nNo", "## Visual change\nYes");
            }
            _ => {}
        }
        fs::File::create_new(tickets.join(format!("{id}.md")))
            .unwrap()
            .write_all(template.as_bytes())
            .unwrap();
    };
    for (n, title) in (36..=42).zip([
        super::EPIC,
        "Search results and discussion history",
        "Review notes and exports",
        "Recover deleted reviews",
        "Archive migration",
        "Attachment storage",
        "Release history",
    ]) {
        write(&format!("docket-dnc.{n}"), title, "epic");
    }
    for n in 1..=12 {
        write(
            &format!("docket-dnc.36.{n}"),
            &format!("Verify archive batch {n}"),
            "closed",
        );
    }
    for (id, title) in NEW {
        write(id, title, "new");
    }
    write("docket-dnc.42.7", "Restore release notes", "new");
    for (id, title, _) in ASKS.into_iter().chain(STUCK) {
        write(id, title, if id == ASKS[0].0 { "design" } else { "task" });
    }
    for (id, state, title) in WORK {
        write(
            id,
            title,
            if id == WORK[1].0 {
                "new"
            } else if state.starts_with("Mockups") {
                "design"
            } else {
                "task"
            },
        );
    }
    for (n, topic) in (10..27).zip([
        "authors",
        "tags",
        "folders",
        "branches",
        "approvals",
        "dates",
        "previews",
        "footnotes",
        "references",
        "comments",
        "owners",
        "links",
        "labels",
        "steps",
        "pull requests",
        "images",
        "diffs",
    ]) {
        write(
            &format!("docket-dnc.40.{n}"),
            &format!("Restore {topic} from the old archive"),
            "wait",
        );
    }
}
fn review(root: std::path::PathBuf) -> Model {
    let mut repo = Repository::load(&root).unwrap();
    let ids = repo
        .list(None, None)
        .into_iter()
        .filter(|r| {
            r.ticket_type != docket_core::TicketType::Epic
                && r.status() == docket_core::Status::Open
        })
        .map(|r| r.id.clone())
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 29);
    for id in ids {
        repo.edit_go(&id, true, Some(Role::Owner)).unwrap();
    }
    assert_eq!(repo.new_tickets().len(), 5);
    let mut model = Model::default();
    model.limits.global = Some(2);
    model.add_repo(repo);
    for (id, state, title) in WORK {
        if state == "Held" || state.starts_with("Mockups") {
            model.holds.entry(root.clone()).or_default().insert(
                id.into(),
                Hold {
                    reason: title.into(),
                    waits_on: "archive".into(),
                    by: "coordinator".into(),
                    at: String::new(),
                    approved_at: String::new(),
                    recheck: None,
                    ask_text: None,
                    owner: None,
                    clearable: None,
                },
            );
        }
    }
    let step = docket_core::steps::Steps::open(&root)
        .unwrap()
        .create(
            Some(ASKS[2].0),
            ASKS[2].1,
            "I will verify the restore.",
            None,
            "t99",
        )
        .unwrap();
    for (id, _, reason) in STUCK {
        model.holds.entry(root.clone()).or_default().insert(
            id.into(),
            Hold {
                reason: reason.into(),
                waits_on: "rescope".into(),
                by: "coordinator".into(),
                at: "2020-01-01T00:00:00Z".into(),
                approved_at: String::new(),
                recheck: None,
                ask_text: None,
                owner: None,
                clearable: None,
            },
        );
    }
    let store = Questions::open(&root).unwrap();
    let design = crate::input_tests::design::propose_for(&store, None, ASKS[0].0);
    model
        .questions
        .entry(root.clone())
        .or_default()
        .push(store.show(&design).unwrap());
    let (id, title, _) = ASKS[1];
    {
        let question = store
            .create(Draft {
                ticket: Some(id.into()),
                pull: None,
                kind: Kind::Confirm,
                title: title.into(),
                ask: title.into(),
                recommendation: Some("Yes".into()),
                options: Vec::new(),
                evidence: vec![id.into()],
                asked_by: None,
            })
            .unwrap();
        model
            .questions
            .entry(root.clone())
            .or_default()
            .push(question);
    }
    model.steps.insert(root, vec![step]);
    model
}
fn install(s: &mut Session, model: Model, share: u32, width: f32) {
    let sample = crate::pulls::tests::SAMPLE
        .replace("test-1.1", ASKS[3].0)
        .replace("pull/7", "pull/482")
        .replace("\"number\":7", "\"number\":482");
    crate::pulls::tests::stub(s.dir.path(), &format!("echo '{sample}'"));
    s.shell.update(&mut s.app, |shell, cx| {
        shell.pulls.path = Some(s.dir.path().into());
        shell.pulls.configure(&model);
        shell.model = Some(model);
        shell.activate_pulls(cx);
        shell.divider.share = share;
        let mut snapshot = docket_core::herdr::Snapshot::default();
        snapshot.builds = vec![WORK[1].0.into(), WORK[4].0.into()];
        shell.set_builds(Ok(snapshot));
    });
    s.app.run_until_parked();
    s.draw();
    s.hit("Backlog");
    s.hit("Approve docket-dnc.38.4");
    s.row_action("docket-dnc.42.7", "Keep in Backlog");
    if width < 800. {
        super::capture(s, "backlog");
    }
    if width < 800. {
        s.hit("Decisions");
    } else {
        s.hit("List");
    }
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s.draw();
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
}
