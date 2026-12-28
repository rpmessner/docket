use super::{COMPLETE, Model, Session};
use docket_core::Repository;
use std::{fs, io::Write};

const FULL: &str = "## For you
Each project name shows how many questions need your answer. Click the count to open the oldest question without losing your place on the board.
## Why now
Two builds paused yesterday. The machine total said 2, but you had to open six projects to find them.
## Touches
- Project buttons in the top bar
- The order in which questions open
- The last check-in time for remote projects
## Leaves alone
- Warning colours and build status dots
- Pull requests, steps and their counts
- How coordinators receive your answers
## How to check
Start with two questions in Atlas and one in Cedar. Click the 2 beside Atlas and answer the older question. Both counts should now read 1. The board should keep its selection.
## Risk or cost
A laptop can go offline after it reports a question. Its count may be stale, so we show when it last checked in rather than clearing the count.
## Visual change
Yes";

const LONG: &str = "## For you
Get one reminder if a build has waited an hour for your answer.
## Why now
A question can sit unnoticed after you dismiss the first alert.
## Touches
- Reminder timing for unanswered questions
- The record of which reminders went out
## Leaves alone
- The first alert and quiet hours
- Pull request notifications
## How to check
Leave a question open for an hour. Expect one reminder. Answer it, then wait another hour. No more reminders should arrive.
## Risk or cost
A laptop may be asleep when the reminder is due. On wake, it must check whether you already answered on another machine before it sends anything.

That check can delay the reminder if the other machine is offline. You may not hear about a waiting build until the two machines reconnect. For example, if you close your work laptop on Friday, a reminder due that evening might not arrive until Monday morning.

To avoid waking you with a backlog of alerts, the app groups overdue reminders by project. You will need to open the project to see which builds are waiting and how long each has been paused.

If the laptop sends the alert but loses power before saving the receipt, it may send the same reminder twice. The second alert does not mean a second build is waiting.
## Visual change
No";

const GAPS: &str = "## For you
Tell two reports apart without opening them.
## Why now
Reports saved on the same day have identical names.
## Touches
File names for new exports
## How to check
Export Atlas and Cedar on the same day. Both names should appear in Downloads.
## Visual change
No";

const SHORT: &str = "## For you
Open the guide from the README.
## Why now
The old link returns 404.
## Touches
One README link.
## Leaves alone
The guide itself.
## How to check
Click the link. The setup guide opens.
## Risk or cost
None.
## Visual change
No";

const NEW: &str = "## For you
Copy a working backup command.
## Why now
The example uses an old flag.
## Touches
The example in the guide.
## Leaves alone
Backup behaviour.
## How to check
Run the example. It creates one archive.
## Risk or cost
One temporary file.
## Visual change
No";

fn fixture(width: f32, height: f32, ids: &[u8]) -> Session {
    let mut s = Session::sized(width, height);
    let root = s.dir.path().join("alpha");
    fs::rename(root.join("tickets"), root.join("unused")).unwrap();
    fs::create_dir(root.join("tickets")).unwrap();
    fs::File::create_new(root.join("docket.toml"))
        .unwrap()
        .write_all(b"prefix='atlas'\n")
        .unwrap();
    for id in ids {
        let (title, body, kind, date) = match id {
            37 => (
                "Include the project name in exported reports",
                GAPS,
                "feature",
                "2026-12-11",
            ),
            39 => ("Fix the setup link", SHORT, "chore", "2026-12-12"),
            42 => (
                "Show which project needs your answer when several builds are waiting on the same machine",
                FULL,
                "feature",
                "2026-12-13",
            ),
            51 => (
                "Send a reminder when a project is still waiting for an answer",
                LONG,
                "feature",
                "2026-12-14",
            ),
            _ => ("Correct the backup example", NEW, "chore", "2026-12-15"),
        };
        let header = COMPLETE
            .split_once("Hello.")
            .unwrap()
            .0
            .replace("test-1", &format!("atlas-{id}"))
            .replace("Read me", title)
            .replace("task", kind)
            .replace(
                "2026-12-12",
                if ids.len() > 1 { "2026-12-11" } else { date },
            );
        let header = match id {
            42 => header.replace("labels: []", "labels: [design]"),
            54 => header.replace("status: open", "status: deferred"),
            _ => header,
        };
        let mut file = fs::File::create_new(root.join(format!("tickets/atlas-{id}.md"))).unwrap();
        writeln!(file, "{header}{body}").unwrap();
    }
    let mut model = Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    s.shell
        .update(&mut s.app, |shell, _| shell.model = Some(model));
    s.draw();
    if width < 800. {
        s.hit("Decisions");
    }
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s
}

#[test]
fn queue_captures() {
    let Some(path) = std::env::var_os("DOCKET_SCOPE_FIXTURE") else {
        return;
    };
    for width in [658., 1198.] {
        for (name, ids) in [
            ("full", &[42][..]),
            ("risk", &[51]),
            ("mix", &[37, 39, 42, 51]),
            ("new", &[54, 37, 39, 42, 51]),
        ] {
            let mut s = fixture(width, 1400., ids);
            s.save_offscreen_fixture(&path, &format!("{name}-{width}"));
        }
    }
}

#[test]
fn long_proposal_precedes_actions() {
    for width in [658., 1198.] {
        let mut s = fixture(width, 510., &[51]);
        let root = s.dir.path().join("alpha");
        let load = || Repository::load(&root).unwrap();
        assert!(s.bounds("mark go atlas-51").top() > gpui::px(510.));
        let mut last = s.bounds("read go atlas-51").top();
        for label in [
            "For you",
            "Why now",
            "Touches",
            "Leaves alone",
            "How to check",
            "Risk or cost",
            "Visual change",
        ] {
            let top = s.bounds(&format!("proposal {label}")).top();
            assert!(top > last);
            last = top;
        }
        assert!(last < s.bounds("mark go atlas-51").top());
        s.hit("read go atlas-51");
        s.hit("Close");
        s.scroll_at(width - 100., -800.);
        assert!(s.bounds("mark go atlas-51").bottom() <= gpui::px(510.));
        s.hit("mark go atlas-51");
        assert!(load().go_source("atlas-51").is_some());
        s.hit("Undo Go");
        assert!(load().go_source("atlas-51").is_none());
        let mut s = fixture(width, 510., &[51]);
        s.scroll_at(width - 100., -800.);
        s.row_action("atlas-51", "Move to Backlog");
        s.scroll_at(width - 100., -800.);
        s.hit("Park");
        let parked = Repository::load(&s.dir.path().join("alpha")).unwrap();
        assert_eq!(parked.backlog()[0].ticket.id, "atlas-51");
    }
}

#[test]
fn unseen_changes_refuse_new_and_legacy_approval() {
    for (id, button) in [(54, "Approve atlas-54"), (39, "mark go atlas-39")] {
        let mut s = fixture(1198., 900., &[id]);
        let root = s.dir.path().join("alpha");
        let path = root.join(format!("tickets/atlas-{id}.md"));
        let original = fs::read_to_string(&path).unwrap();
        let replace = |text: &str| {
            fs::File::create(&path)
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        };
        let reload = |s: &mut Session| {
            let mut model = Model::default();
            model.add_repo(Repository::load(&root).unwrap());
            s.shell
                .update(&mut s.app, |shell, _| shell.model = Some(model));
            s.draw();
        };
        replace(&original.replace("## Risk or cost", "## Risk or cost\nAdditional cost."));
        s.hit(button);
        assert!(
            Repository::load(&root)
                .unwrap()
                .go_source(&format!("atlas-{id}"))
                .is_none()
        );
        assert!(s.app.update(|cx| {
            cx.global::<super::Targets>()
                .0
                .keys()
                .any(|label| label.starts_with("Not saved.") && label.contains("Review"))
        }));
        replace(&original.replace("## How to check", "## Other"));
        s.hit(button);
        assert!(
            s.app.update(|cx| {
                cx.global::<super::Targets>().0.keys().any(|label| {
                    label.starts_with("Not saved.")
                        && label.contains("out of date")
                        && label.contains("How to check")
                })
            }),
            "{button}"
        );
        assert!(
            Repository::load(&root)
                .unwrap()
                .go_source(&format!("atlas-{id}"))
                .is_none()
        );
        reload(&mut s);
        assert!(!s.visible(button));
        assert!(s.visible("Missing: How to check."));
        if id == 54 {
            assert!(!s.visible("Show proposal atlas-54"));
            s.hit("More actions for atlas-54");
            assert!(s.visible("Keep in Backlog atlas-54"));
            s.list_key("escape");
        } else {
            assert!(!s.visible("Approve all ready"));
        }
        replace(&original);
        reload(&mut s);
        s.hit(button);
        assert!(
            Repository::load(&root)
                .unwrap()
                .go_source(&format!("atlas-{id}"))
                .is_some()
        );
    }
}

#[test]
fn mixed_queue_excludes_incomplete_proposals() {
    for width in [658., 1198.] {
        let mut s = fixture(width, 1400., &[37, 39, 42, 51]);
        assert!(s.visible("3 ready · 1 not ready"));
        assert!(s.visible("Missing: Leaves alone, Risk or cost."));
        assert!(!s.visible("mark go atlas-37"));
        assert!(s.visible("More actions for atlas-37"));
        s.hit("Approve all ready");
        s.hit("Confirm");
        let repo = Repository::load(&s.dir.path().join("alpha")).unwrap();
        assert!(repo.go_source("atlas-37").is_none());
        for id in ["atlas-39", "atlas-42", "atlas-51"] {
            assert!(repo.go_source(id).is_some(), "{id}");
        }
    }
}
