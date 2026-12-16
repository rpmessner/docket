use super::{COMPLETE, Model, Session};
use std::{fs, io::Write, path::Path};

const EPICS: [&str; 6] = [
    "Keep ticket details and selection in sync between the Board and the graph",
    "Review changes without leaving the pull reader",
    "Find and resume work across machines",
    "Make keyboard navigation predictable in every reader",
    "Switch projects without losing your place",
    "Keep long discussions readable",
];
const TITLES: [&str; 30] = [
    "Keep the selected ticket in view when switching to Timeline",
    "Restore the Graph menu after a project switch",
    "Keep the divider where I left it when I reopen the window on a smaller monitor then restore the original split when I move it back to my desk at the main office",
    "Show blocked tickets on the Board",
    "Keep the date ruler visible while scrolling",
    "Show the reviewed commit next to each approval",
    "Compare screenshots without losing the selected row",
    "Wrap long branch names in the pull reader",
    "Refresh review counts after a push",
    "Open the checks that failed in the browser",
    "Remember the last machine used for a project",
    "Show which terminal has the build",
    "Distinguish disconnected machines from idle ones",
    "Restore the active tab on reconnect",
    "Refresh machine names after a rename",
    "Return focus to the row after closing a ticket",
    "Let Escape close the filter menu first",
    "Move between attachments with arrow keys",
    "Skip disabled buttons in the tab order",
    "Keep the search field focused while typing",
    "Sort recently visited projects first",
    "Match project aliases in the picker",
    "Show the full path for duplicate names",
    "Hide archived projects by default",
    "Keep pinned projects above search results",
    "Group messages by day",
    "Link replies to their original requests",
    "Preserve line breaks in pasted excerpts",
    "Show who sent each update",
    "Copy a message with its timestamp",
];
const MESSAGES: [(&str, &str, i8, i8); 4] = [
    (
        "Keep my ticket in view when I switch to Timeline.",
        "t84",
        10,
        42,
    ),
    (
        "Please fix the Graph menu after switching projects.",
        "t84",
        10,
        36,
    ),
    (
        "When I take the laptop off the dock, the divider jumps back to the middle. Can you remember the split I had on the big screen and put it back when I plug the laptop in again at my desk?",
        "t72",
        9,
        18,
    ),
    ("Please show blocked tickets on the Board too.", "t72", 9, 2),
];

fn put(path: &Path, text: &str) {
    fs::File::create_new(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn seed(root: &Path, messages: bool) {
    let go = root.join(".git/docket/go");
    fs::create_dir_all(go.join("history")).unwrap();
    put(&root.join("docket.toml"), "prefix='docket'\n");
    let now = jiff::Zoned::now();
    let day = if now.hour() < 11 {
        now.date().yesterday().unwrap()
    } else {
        now.date()
    };
    for (index, title) in EPICS.iter().enumerate() {
        let id = format!("docket-dnc.{}", 37_usize.saturating_add(index));
        let epic = COMPLETE
            .replace("test-1", &id)
            .replace("Read me", title)
            .replace("type: task", "type: epic");
        put(&root.join(format!("tickets/{id}.md")), &epic);
    }
    for (index, title) in TITLES.iter().enumerate() {
        let parent = format!("docket-dnc.{}", 37_usize.saturating_add(index / 5));
        let id = format!("{parent}.{}", 14_usize.saturating_add(index % 5));
        let text = COMPLETE
            .replace("test-1", &id)
            .replace("Read me", title)
            .replace("parent: null", &format!("parent: {parent}"));
        put(&root.join(format!("tickets/{id}.md")), &text);
        let mut mark = r#"{"by":"owner","at":"2026-12-15T12:00:00Z"}"#.to_owned();
        if messages && let Some(&(quote, terminal, hour, minute)) = MESSAGES.get(index) {
            let at = day
                .at(hour, minute, 0, 0)
                .to_zoned(now.time_zone().clone())
                .unwrap()
                .timestamp()
                .to_string();
            let record = docket_core::owner_request::Request {
                id: id.clone(),
                quote: quote.into(),
                terminal: terminal.into(),
                at: at.clone(),
            };
            put(
                &go.join("history").join(&id),
                &serde_json::to_string(&record).unwrap(),
            );
            mark = format!(r#"{{"by":"owner_request","at":"{at}"}}"#);
        }
        put(&go.join(id), &mark);
    }
}

pub(super) fn open(width: f32, messages: bool) -> Session {
    let mut s = Session::sized(width, 1420.);
    let root = s.dir.path().join("docket");
    fs::create_dir_all(root.join("tickets")).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    seed(&root, messages);
    let mut model = Model::default();
    model.limits.global = Some(1);
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    s.shell.update(&mut s.app, |shell, _| {
        shell.divider.share = 4700;
        shell.model = Some(model);
        let mut observation = docket_core::herdr::Snapshot::default();
        observation.builds = vec!["docket-dnc.37.15".into()];
        shell.set_builds(Ok(observation));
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
fn request_wait_is_not_a_stall_with_a_free_slot() {
    let mut s = Session::sized(658., 960.);
    let root = s.dir.path().join("alpha");
    let id = "test-1.1";
    let go = root.join(".git/docket/go");
    fs::create_dir_all(go.join("history")).unwrap();
    let at = jiff::Timestamp::now().to_string();
    let request = docket_core::owner_request::Request {
        id: id.into(),
        terminal: "t72".into(),
        quote: "Restore search".into(),
        at: at.clone(),
    };
    put(
        &go.join("history").join(id),
        &serde_json::to_string(&request).unwrap(),
    );
    put(
        &go.join(id),
        &format!(r#"{{"by":"owner_request","at":"{at}"}}"#),
    );
    let mut model = Model::default();
    model.limits.global = Some(1);
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
    });
    s.draw();
    s.hit("Decisions");
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.bounds("Started from your message 1");
    assert!(s.state().stalled[&root].is_empty());
    assert!(!s.visible("stalled label"));
    assert!(!s.visible("Stuck · nobody on it"));
}

#[test]
fn request_undo_locks_when_herdr_disappears() {
    let mut s = open(658., true);
    s.bounds("Undo docket-dnc.37.14");
    s.shell.update(&mut s.app, |shell, _| {
        shell.set_builds(Err(std::io::Error::other("Herdr unavailable")));
    });
    s.draw();
    s.bounds("Build state unknown · Undo locked");
    assert!(!s.visible("Undo docket-dnc.37.14"));
}

#[test]
fn request_group() {
    for width in [658., 1198.] {
        for messages in [false, true] {
            let mut s = open(width, messages);
            let name = if messages {
                s.bounds("Started from your message 4");
                s.bounds("Building · Undo locked");
                assert!(!s.visible("Undo docket-dnc.37.15"));
                s.hit("Undo docket-dnc.37.17");
                s.bounds("Moved docket-dnc.37.17 to Backlog.");
                s.bounds("Started from your message 3");
                s.bounds("Approved 26");
                "after.png"
            } else {
                s.bounds("Approved 30");
                "before.png"
            };
            if let Some(dir) = std::env::var_os("DOCKET_REQUEST_SHOTS") {
                let folder = Path::new(&dir).join(format!("own-request-{width}"));
                fs::create_dir_all(&folder).unwrap();
                let bytes = s.shell.update(&mut s.app, |shell, cx| {
                    shell.scale = 1.;
                    shell.graph.capture_motion = Some(cx.reduce_motion());
                    let (reply, bytes) = shell.request(docket_wire::Request::Shot);
                    shell.graph.capture_motion = None;
                    assert!(!bytes.is_empty(), "{reply:?}");
                    bytes
                });
                docket_platform::save_capture(&folder.join(name), &bytes).unwrap();
            }
        }
    }
}
