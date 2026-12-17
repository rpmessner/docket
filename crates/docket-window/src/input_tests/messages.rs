use super::Session;
use crate::view::messages::Folder;
use crate::{Shell, State};
use docket_core::message::{Action, Draft};
use gpui::px;
use std::{fs, io::Write};

fn project() -> (std::path::PathBuf, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("docket");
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
    let add = |key: &str, title: &str, parent: &str| {
        let mut text = include_str!("../../../docket-core/tests/fixtures/complete.ticket")
            .replace("test-1", key)
            .replace("Read me", title);
        if parent.is_empty() {
            text = text.replace("type: task", "type: epic");
        } else {
            text = text.replace("parent: null", &format!("parent: {parent}"));
        }
        fs::File::create_new(tickets.join(format!("{key}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    for (i, key) in ["dnc", "prg", "tim", "rec", "idx", "win"]
        .iter()
        .enumerate()
    {
        add(&format!("docket-{key}"), EPICS[i], "");
    }
    add(
        "docket-dnc.37",
        "Explain delays in approved work",
        "docket-dnc",
    );
    for (i, title) in SUBJECTS.iter().enumerate() {
        let key = id(i);
        let parent = key.rsplit_once('.').unwrap().0;
        add(
            &key,
            if i == 12 {
                "Keep local calendar dates consistent across the timeline, board and exported Markdown when the clock changes during a continuing review in a different time zone"
            } else {
                title
            },
            parent,
        );
    }
    (root, dir)
}
pub(super) fn fixture() -> (Shell, tempfile::TempDir) {
    use docket_core::{question as q, steps};
    let (root, dir) = project();
    let messages = docket_core::message::Messages::open(&root).unwrap();
    for i in (0..30).rev() {
        let item = letter(i);
        let row = messages
            .file(Draft {
                author: item.agent.into(),
                title: if i == 12 {
                    "W".repeat(160)
                } else {
                    item.title.into()
                },
                body: item.body,
                asked: item.question.map(str::to_owned),
                ticket: Some(item.ticket),
                evidence: vec!["docs/specs/docket.md".into()],
            })
            .unwrap();
        if !item.unread {
            let read = messages
                .change(&row, Action::Open, Some(docket_core::Role::Owner))
                .unwrap();
            if item.saved {
                messages
                    .change(&read, Action::Save, Some(docket_core::Role::Owner))
                    .unwrap();
            }
        }
        assert!(item.time.contains(':'));
    }
    let mut model = crate::Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    let created = String::from("2026-12-15T20:05:00Z");
    let header = q::Header {
        id: "docket-q7f3".into(),
        ticket: Some(id(0)),
        pull: None,
        title: ASK.into(),
        kind: q::Kind::Choice,
        options: vec!["Open tickets only".into(), "All tickets".into()],
        design_options: None,
        supersedes: None,
        recommendation: Some("Open tickets only".into()),
        asked_by: None,
        status: q::State::Open,
        created: created.clone(),
        answered: None,
        answer: None,
    };
    let ask = "Including closed tickets adds 340 results. I recommend keeping them out until you choose All tickets.";
    model.questions.insert(
        root.clone(),
        vec![q::Question {
            header,
            ask: ask.into(),
            evidence: vec![],
            history: vec![],
        }],
    );
    model.steps.insert(
        root,
        vec![steps::OwnerStep {
            id: "docket-s5a8".into(),
            repo: "docket".into(),
            ticket: Some(id(3)),
            instruction: STEP.into(),
            then: "I’ll compare the timeline against your saved filters.".into(),
            copy: None,
            evidence: vec![],
            result: None,
            asked_by: "Finch".into(),
            created,
            state: steps::State::Open,
            reason: None,
            resolved: None,
            remote_id: None,
            details: None,
        }],
    );
    let mut shell = Shell::empty(None);
    shell.model = Some(model);
    shell.screen = State::List;
    shell.divider.share = 4700;
    (shell, dir)
}
#[test]
fn message_actions() {
    let (mut shell, dir) = fixture();
    shell.desk.layout = crate::desk::State::NarrowDecisions;
    let mut s = Session::with_shell(shell, dir, 658., 960.);
    let stalled = s.state().stalled_by_repo;
    s.bounds("tab Inbox 5");
    s.hit("Inbox");
    s.bounds("tab Inbox 5");
    s.hit("mail Search now includes archived notes");
    s.bounds("tab Inbox 4");
    s.hit("Mark unread");
    s.bounds("tab Inbox 5");
    s.hit("mail Search now includes archived notes");
    s.hit("Save");
    s.hit("Undo Saved.");
    s.hit("mail Search now includes archived notes");
    s.hit("Dismiss");
    s.hit("Undo Dismissed.");
    s.hit("Saved");
    s.hit("mail Where the draft goes on restart");
    s.hit("Dismiss");
    s.hit("Dismissed");
    s.hit("mail Where the draft goes on restart");
    s.hit("Restore");
    s.hit("Saved");
    s.hit("mail Where the draft goes on restart");
    s.hit("Move to inbox");
    assert_eq!(s.state().stalled_by_repo, stalled);
}
#[test]
fn inbox_folder_reselect() {
    for (layout, width) in [
        (crate::desk::State::NarrowDecisions, 658.),
        (crate::desk::State::SplitDecisions, 1198.),
    ] {
        let (mut shell, dir) = fixture();
        shell.desk.layout = layout;
        let mut s = Session::with_shell(shell, dir, width, 960.);
        let tab_bounds = s.bounds("Inbox");
        s.hit("Inbox");
        let saved_bounds = s.bounds("Saved");
        let folder_inbox_bounds = s.bounds("Inbox");
        assert_ne!(
            folder_inbox_bounds.origin.y, tab_bounds.origin.y,
            "expected Inbox folder button below tab row"
        );
        assert_eq!(
            folder_inbox_bounds.origin.y, saved_bounds.origin.y,
            "expected Inbox folder button in the same row as Saved"
        );
        assert!(s.visible("mail Search now includes archived notes"));

        s.hit("Saved");
        assert!(
            s.shell
                .read_with(&s.app, |shell, _| shell.desk.mail.folder == Folder::Saved)
        );
        assert!(!s.visible("mail Search now includes archived notes"));
        assert!(s.visible("mail Where the draft goes on restart"));

        let p = s.bounds("Inbox").center();
        s.click(p.x.into(), p.y.into());
        assert!(
            s.shell
                .read_with(&s.app, |shell, _| shell.desk.mail.folder == Folder::Inbox),
            "clicking Inbox folder after Saved should return to Folder::Inbox"
        );
        assert!(s.visible("mail Search now includes archived notes"));

        s.hit("Dismissed");
        assert!(s.shell.read_with(&s.app, |shell, _| {
            shell.desk.mail.folder == Folder::Dismissed
        }));
        assert!(!s.visible("mail Search now includes archived notes"));

        let p = s.bounds("Inbox").center();
        s.click(p.x.into(), p.y.into());
        assert!(
            s.shell
                .read_with(&s.app, |shell, _| shell.desk.mail.folder == Folder::Inbox),
            "clicking Inbox folder after Dismissed should return to Folder::Inbox"
        );
        assert!(s.visible("mail Search now includes archived notes"));
    }
}
#[test]
fn message_keyboard_and_scroll() {
    let (mut shell, dir) = fixture();
    shell.desk.layout = crate::desk::State::NarrowDecisions;
    let mut s = Session::with_shell(shell, dir, 658., 960.);
    s.hit("Inbox");
    for _ in 0..4 {
        s.list_key("tab");
    }
    s.list_key("down");
    s.list_key("down");
    s.bounds("tab Inbox 5");
    s.list_key("enter");
    s.bounds("Read full message");
    s.hit("Read full message");
    let list = s.bounds("message list");
    let actions = s.bounds("message actions");
    let position = s.bounds("message reader").center();
    let code = s.bounds("code block");
    s.dispatch(gpui::PlatformInput::Scroll(gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-350.))),
        ..Default::default()
    }));
    s.draw();
    assert_eq!(s.bounds("message list"), list);
    assert_eq!(s.bounds("message actions"), actions);
    assert!(s.bounds("code block").origin.y < code.origin.y);
    s.list_key("escape");
    assert!(!s.visible("message reader"));
}
#[test]
fn message_measurements() {
    for width in [658., 1198., 1000.] {
        for length in [120, 160] {
            let (mut shell, dir) = fixture();
            shell.desk.layout = if width < 700. {
                crate::desk::State::NarrowDecisions
            } else {
                crate::desk::State::SplitDecisions
            };
            if width < 1100. {
                shell.divider.share = 9900;
            }
            let mail = shell
                .model
                .as_mut()
                .unwrap()
                .messages
                .values_mut()
                .next()
                .unwrap();
            let m = mail.rows.get_mut(1).unwrap();
            m.content.title = "W".repeat(length);
            let key = m.id.clone();
            shell.desk.mail.active = true;
            shell.desk.mail.opened = Some(key.clone());
            let mut s = Session::with_shell(shell, dir, width, 960.);
            let sender = s.bounds(&format!("sender {key}"));
            let title = s.bounds(&format!("subject {key}"));
            let time = s.bounds(&format!("time {key}"));
            let list = s.bounds("message list");
            let actions = s.bounds("message actions");
            let ticket = s.bounds("docket-dnc.37.17");
            let heading = s.bounds("message heading");
            assert!(heading.origin.x >= list.origin.x && heading.right() <= list.right());
            assert!(
                sender.origin.x >= list.origin.x
                    && sender.right() <= title.origin.x
                    && title.size.width > px(12.)
                    && title.right() <= time.origin.x
                    && time.right() <= list.right()
            );
            assert!(title.origin.y >= list.origin.y && title.bottom() <= list.bottom());
            assert!(ticket.origin.x >= list.origin.x && ticket.right() <= list.right());
            assert!(actions.bottom() <= px(916.) && actions.origin.y >= list.bottom());
        }
    }
}
#[test]
fn capture_round() {
    use gpui::{AppContext, HeadlessAppContext, size};
    let day: Vec<_> = (0..30).map(letter).collect();
    assert_eq!(day.iter().filter(|m| m.unread).count(), 5);
    assert_eq!(day.iter().filter(|m| m.saved).count(), 3);
    assert_eq!(day.iter().filter(|m| m.question.is_some()).count(), 6);
    assert_eq!(
        day.iter().filter(|m| m.body.lines().count() == 30).count(),
        2
    );
    assert_eq!(
        day.iter().filter(|m| m.body.lines().count() == 3).count(),
        28
    );
    let mut app = HeadlessAppContext::new(docket_platform::headless_text_system());
    let (shell, dir) = fixture();
    let entity = app.new(|_| shell);
    for (width, w) in [(658, 658.), (1198, 1198.)] {
        for saved in [false, true] {
            let folder = std::env::var_os("DOCKET_INBOX_CAPTURE")
                .map_or_else(|| dir.path().to_owned(), std::path::PathBuf::from)
                .join(format!(
                    "inbox-{}{width}",
                    if saved { "saved-" } else { "" }
                ));
            fs::create_dir_all(&folder).unwrap();
            let bytes = entity.update(&mut app, |shell, cx| {
                shell.size = size(px(w), px(960.));
                shell.desk.layout = if width == 658 {
                    crate::desk::State::NarrowDecisions
                } else {
                    crate::desk::State::SplitDecisions
                };
                shell.desk.mail.active = true;
                shell.desk.mail.folder = if saved { Folder::Saved } else { Folder::Inbox };
                let rows = &mut shell
                    .model
                    .as_mut()
                    .unwrap()
                    .messages
                    .values_mut()
                    .next()
                    .unwrap()
                    .rows;
                for (m, item) in rows.iter_mut().zip(&day) {
                    let today = jiff::Zoned::now();
                    let local: jiff::civil::DateTime = format!("{}T{}:00", today.date(), item.time)
                        .parse()
                        .unwrap();
                    m.created = local
                        .to_zoned(today.time_zone().clone())
                        .unwrap()
                        .timestamp()
                        .to_string();
                }
                shell.desk.mail.opened = Some(rows[if saved { 6 } else { 1 }].id.clone());
                shell.graph.capture_motion = Some(cx.reduce_motion());
                let (reply, bytes) = shell.request(docket_wire::Request::Shot);
                shell.graph.capture_motion = None;
                assert!(!bytes.is_empty(), "{reply:?}");
                bytes
            });
            docket_platform::save_capture(&folder.join("after.png"), &bytes).unwrap();
            assert_eq!(image::load_from_memory(&bytes).unwrap().height(), 960);
        }
    }
}
const SUBJECTS: [&str; 30] = [
    "Search now includes archived notes",
    "Why two tabs show the same step",
    "A renamed branch hides its checks",
    "Try the narrower timeline",
    "Retries can send two notices",
    "One approval still points at the old commit",
    "Where the draft goes on restart",
    "Try the new graph filters",
    "The export omits private notes",
    "Board counts now match List",
    "Which files travel with a clone",
    "Local dates survive export",
    "The March gap is daylight saving time",
    "Try keyboard navigation in Graph",
    "The missing ticket is parked",
    "Why the sidebar reopens",
    "Only the last retry was recorded",
    "Try the compact history rows",
    "The read receipt arrived late",
    "A stale snapshot explains the count",
    "What blocks the release",
    "Try restoring closed tabs",
    "Five labels differ only in case",
    "Saved views follow the project",
    "The preview works offline",
    "Why the graph skips a parent",
    "Try filtering by epic",
    "Drafts stay on this machine",
    "The slow query reads every branch",
    "Try the new date picker",
];
const EPICS: [&str; 6] = [
    "Decisions and owner handoff",
    "Review checks and branch history",
    "Timeline and graph controls",
    "Local records and export",
    "Search across tickets, saved views, archived notes and worktrees without losing my filters",
    "Desktop session recovery",
];
const ASK: &str = "Should search include closed tickets by default?";
const STEP: &str = "Sign in to the preview account";
fn id(i: usize) -> String {
    if i == 1 {
        "docket-dnc.37.17".into()
    } else {
        format!(
            "docket-{}.{}",
            ["dnc", "prg", "tim", "rec", "idx", "win"][i % 6],
            i.saturating_add(1)
        )
    }
}
struct Letter {
    title: &'static str,
    agent: &'static str,
    time: String,
    question: Option<&'static str>,
    unread: bool,
    saved: bool,
    ticket: String,
    body: String,
}
fn letter(i: usize) -> Letter {
    let question = match i {
        1 => Some("Why do we have Your steps and Waiting on you under Work approvals?"),
        6 => Some("If I close the window before I send an answer, do I lose the draft?"),
        10 => Some("What gets copied when I clone the repo?"),
        15 => Some("Why does the sidebar open again?"),
        20 => Some("What's holding up the release?"),
        25 => Some("Why is the parent missing from Graph?"),
        _ => None,
    };
    let (lead, a, b, c, cmd, link) = if i == 6 {
        (
            "No. Docket keeps the draft on this machine. Reopening the same project restores the text, but never sends it.",
            "Reopen the window|Draft restored",
            "Switch projects and back|Draft restored",
            "Clone on another machine|No local draft",
            "cargo test -p docket-window draft",
            "Draft recovery checks",
        )
    } else {
        (
            "There’s only one step. Your steps lists what you need to do. Work approvals links to it so you can see why work stopped.",
            "Your steps|The action itself",
            "Waiting on you|A link to the action",
            "After you finish|Both entries disappear",
            "docket show docket-dnc.37.17",
            "Approved work ledger",
        )
    };
    let notes = if i == 6 {
        "## What survived\n\nI typed a two-paragraph reply.\nThen I closed the app without sending.\n\nOn restart, both paragraphs came back.\nThe question stayed open.\nThe agent received no reply.\n\n## Another checkout\n\nI opened the same project from a clone.\nThe clone had no copy of the draft.\nReturning to the first project restored it.\n\n## Limits\n\nI tested a clean exit, not a crash.\n"
    } else {
        "## One request, two views\n\nI followed the link from Work approvals.\nIt opened the same sign-in request.\n\n## What changes when you finish\n\nThe step moves to history.\nThe approval stays in place.\nThe agent gets one reply.\n\n## Why the counts can differ\n\nA step can exist before approval.\nAn approved ticket can have several steps.\nA question can also stop work.\n\nThat’s why the two counts need not match.\n"
    };
    let body = if matches!(i, 1 | 6) {
        let header = if i == 6 {
            "What I tried|Result"
        } else {
            "Where|What you see"
        };
        format!("{lead}\n\n{header}\n---|---\n{a}\n{b}\n{c}\n\n```sh\n{cmd}\n```\n{link}\n{notes}")
    } else {
        format!(
            "{}\nI checked the desktop build with a fresh checkout.\nThe test notes are attached.",
            SUBJECTS[i]
        )
    };
    let minutes = 987usize.saturating_sub(i.saturating_mul(13));
    Letter {
        title: SUBJECTS[i],
        agent: ["Mira", "Atlas", "Rowan", "Finch"][i % 4],
        time: format!("{}:{:02}", minutes / 60, minutes % 60),
        question,
        unread: matches!(i, 0 | 2 | 3 | 4 | 5),
        saved: matches!(i, 6..=8),
        ticket: id(i),
        body,
    }
}
