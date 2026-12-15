use super::{COMPLETE, Model, Session};
use docket_core::{Repository, Role::Owner, pickup::Hold};
use std::{fs, io::Write};

fn fixture(width: f32) -> Session {
    let mut s = Session::sized(width, 1960.);
    let mut model = Model::default();
    for name in ["alpha", "beta"] {
        let root = s.dir.path().join(name);
        for (id, title) in [
            (
                2,
                "Keep the selected route visible after refreshing the map",
            ),
            (
                3,
                "Flag stops with missing arrival times before publishing a timetable",
            ),
            (4, "Restore unsaved notes after reconnecting"),
            (
                5,
                "Restore the last set of route filters when a dispatcher switches depots and then returns to the original service area during the same shift",
            ),
            (
                6,
                "Recalculate transfer times when an express train skips a station",
            ),
            (7, "Import weekend service changes from the regional feed"),
            (8, "Compare two proposed detours on the same map"),
            (9, "Send delay alerts to the station display"),
            (10, "Include platform changes in the daily summary"),
            (11, "Deduplicate stops shared by local and express routes"),
        ] {
            let text = COMPLETE
                .replace("test-1", &format!("test-{id}"))
                .replace("Read me", title);
            let text = if id == 8 && name == "alpha" {
                text.replace("labels: []", "labels: [design]")
                    .replace("## Visual change\nNo", "## Visual change\nYes")
            } else {
                text
            };
            fs::File::create(root.join(format!("tickets/test-{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        let mut repo = Repository::load(&root).unwrap();
        for id in 5..=11 {
            repo.edit_go(&format!("test-{id}"), true, Some(Owner))
                .unwrap();
        }
        model.add_repo(repo);
        for (id, waits_on, reason) in [
            (7, "feed", "Waiting for the new feed."),
            (9, "owner", "View step"),
        ] {
            model.holds.entry(root.clone()).or_default().insert(
                format!("test-{id}"),
                Hold {
                    reason: reason.into(),
                    waits_on: waits_on.into(),
                    by: "coordinator".into(),
                    at: String::new(),
                    approved_at: String::new(),
                    ask_text: None,
                },
            );
        }
    }
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        // At 2398 the right pane is 1198 px after the divider.
        if width > 2000. {
            shell.divider.share = 5000;
        }
        shell.live = Some(["test-6".into(), "test-11".into()].into());
    });
    s.ask(None);
    s.shell.update(&mut s.app, |shell, _| {
        let q = shell
            .model
            .as_mut()
            .unwrap()
            .questions
            .values_mut()
            .next()
            .unwrap()
            .first_mut()
            .unwrap();
        q.header.kind = docket_core::question::Kind::Design;
        q.header.ticket = Some("test-8".into());
    });
    s.draw();
    if width < 800. {
        s.hit("Decisions");
    }
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s
}

fn capture(s: &mut Session, name: &str, width: f32) {
    if let Some(path) = std::env::var_os("DOCKET_APPROVED_FIXTURE") {
        let folder = std::path::PathBuf::from(path).join(format!("{name}{width}"));
        fs::create_dir_all(&folder).unwrap();
        s.save_offscreen_fixture(folder, "work");
    }
}

#[test]
fn approved_work() {
    for width in [658., 1198., 2398.] {
        let mut s = fixture(width);
        capture(&mut s, "approved", width);
        for label in [
            "Ready test-5",
            "Building test-6",
            "Held test-7",
            "Waiting on you test-9",
            "Open question test-8",
            "locked test-6",
        ] {
            assert!(s.visible(label), "{label}");
        }
        assert!(s.visible("Both actions are locked during a build."));
        assert!(!s.visible("Remove Go test-6"));
        assert!(!s.visible("Move to Backlog test-6"));
        s.hit("Approved 7");
        capture(&mut s, "queue", width);
        assert!(!s.visible("Remove Go test-5"));
        s.hit("Approved 7");
        let root = s.dir.path().join("alpha");
        let mark = root.join(".git/docket/go/test-5");
        let original = fs::read(&mark).unwrap();
        s.hit("Move to Backlog test-5");
        assert!(s.visible("Approved 6"));
        assert!(s.visible("Moved test-5 to Backlog and removed Go."));
        assert!(!mark.exists());
        assert!(
            Repository::load(&root)
                .unwrap()
                .get("test-5")
                .unwrap()
                .is_backlogged()
        );
        capture(&mut s, "undo", width);
        s.hit("Undo Go");
        assert_eq!(fs::read(&mark).unwrap(), original);
        s.hit("Remove Go test-5");
        assert!(s.visible("Removed Go and moved test-5 to Backlog."));
        assert!(!mark.exists());
        s.hit("Undo Go");
        assert_eq!(fs::read(&mark).unwrap(), original);
        s.hit("Approved 7");
        s.hit("beta");
        s.reveal("Work approvals", "›");
        s.hit("Work approvals");
        assert!(s.visible("Remove Go test-5"));
        capture(&mut s, "studio", width);
        s.hit("alpha");
        assert!(s.visible("Approved 7"));
        assert!(!s.visible("Remove Go test-5"));
    }
}

#[test]
fn approved_work_keyboard() {
    let mut s = fixture(658.);
    s.hit("Questions");
    let focused = |s: &mut Session| {
        s.app
            .update_window(s.handle.into(), |_, w, cx| w.focused(cx))
            .unwrap()
    };
    let previous = focused(&mut s);
    s.list_key("tab");
    assert_eq!(focused(&mut s), previous);
    s.hit("Work approvals");
    s.list_key("tab");
    s.list_key("enter");
    assert!(!s.visible("Remove Go test-5"));
    s.list_key("enter");
    assert!(s.visible("Remove Go test-5"));
    s.list_key("tab");
    s.list_key("enter");
    assert!(s.visible("Undo Go"));
}
