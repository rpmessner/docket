use super::{
    Model, Session, approve_epic, fs, install, isolated, messages, reload, stub, watch_shot,
};
use crate::input_tests::COMPLETE;
use std::env;
use std::io::Write;

fn parked(s: &Session, project: &str, id: &str, title: &str, parent: Option<&str>, reason: &str) {
    let mut text = COMPLETE
        .replace("test-1", id)
        .replace("Read me", title)
        .replace("status: open", "status: deferred");
    if let Some(parent) = parent {
        text = text.replace("parent: null", &format!("parent: {parent}"));
    }
    if id == "at-3kj" {
        text = text.replace("type: task", "type: epic");
    }
    if id == "at-4f2.6" {
        text = text.replace("## For you", "Summary");
    }
    let date = match id {
        "at-4f2.2" | "st-621" => "2026-12-10",
        "at-4f2.6" | "st-j8m.4" => "2026-12-11",
        "at-3kj" | "st-x95" => "2026-12-12",
        _ => "2026-12-13",
    };
    let path = s.dir.path().join(project).join(format!("tickets/{id}.md"));
    writeln!(
        fs::File::create_new(path).unwrap(),
        "{text}\n## Notes\n- {date} owner: Backlog: {reason}"
    )
    .unwrap();
}

fn incomplete(s: &Session) {
    parked(
        s,
        "alpha",
        "at-4f2.6",
        "Restore the last route and all its waypoints when the phone loses signal halfway through a hike",
        Some("test-1"),
        "Parked until we can test in the mountains.",
    );
    approve_epic(&s.dir.path().join("alpha"));
}

fn reload_both(s: &mut Session) {
    let mut model = Model::default();
    for project in ["alpha", "beta"] {
        let root = s.dir.path().join(project);
        model.add_repo(docket_core::Repository::load(&root).unwrap());
        model.routing.repos.push(root);
    }
    install(s, model);
}

fn projects(width: f32) -> Session {
    let mut s = Session::sized(width, 1900.);
    stub(s.dir.path(), "echo '[]'");
    writeln!(
        fs::File::create(env::temp_dir().join("root")).unwrap(),
        "{}",
        s.dir.path().join("alpha").display()
    )
    .unwrap();
    for (project, title) in [("alpha", "Offline maps"), ("beta", "Live recording")] {
        let file = s.dir.path().join(project).join("tickets/test-1.md");
        let epic = fs::read_to_string(&file).unwrap().replace("Read me", title);
        fs::File::create(file)
            .unwrap()
            .write_all(epic.as_bytes())
            .unwrap();
    }
    incomplete(&s);
    approve_epic(&s.dir.path().join("beta"));
    for (project, id, title, parent, reason) in [
        (
            "alpha",
            "at-4f2.2",
            "Keep downloaded trail maps available after a restart",
            Some("test-1"),
            "Wait for the new map format.",
        ),
        (
            "alpha",
            "at-3kj",
            "Plan a trip with friends",
            None,
            "Revisit after the first group walk.",
        ),
        (
            "alpha",
            "at-q81",
            "Show the distance to the next water stop",
            None,
            "The trail survey only covers the north loop. Wait for the rangers to check the seasonal springs along the southern ridge before showing distances that hikers might rely on during the dry season.",
        ),
        (
            "beta",
            "st-f42",
            "Trim silence at the end of a take",
            None,
            "Wait for a sample.",
        ),
        (
            "beta",
            "st-621",
            "Keep the count-in out of the exported recording",
            Some("test-1"),
            "Wait for the next recording session.",
        ),
        (
            "beta",
            "st-j8m.4",
            "Let two musicians record different takes of the same part without overwriting the original performance or changing the mix that everyone else hears in their headphones during a live session",
            None,
            "The rehearsal room only has one audio interface.",
        ),
        (
            "beta",
            "st-x95",
            "Print a set list with song keys and tempos",
            None,
            "Use the shared document for this tour.",
        ),
        (
            "beta",
            "st-625",
            "Mark clipped notes on the waveform",
            Some("test-1"),
            "Check with the sound engineer after Friday’s show.",
        ),
    ] {
        parked(&s, project, id, title, parent, reason);
    }
    reload_both(&mut s);
    s.hit("Project picker");
    s.hit("All projects");
    if width < 800. {
        s.hit("Tickets");
    } else {
        s.hit("Hide decisions");
    }
    s.hit("Backlog tab");
    s
}

#[test]
fn locked() {
    if !isolated("backlog::locked") {
        return;
    }
    for width in [658., 1198.] {
        let mut s = projects(width);
        s.hit("backlog Approve st-f42");
        reload_both(&mut s);
        assert!(s.visible("backlog Undo st-f42"));
        assert!(s.visible("Approved"));
        assert!(!s.visible("backlog Use epic approval at-3kj"));
        assert!(s.visible("Proposal incomplete"));
        watch_shot(&mut s, &format!("before-{width}"));
        let count = || {
            messages()
                .lines()
                .filter(|line| {
                    line.contains("t42 [docket] Backlog:")
                        && line.contains("at-4f2.6")
                        && line.contains("Missing: ## For you")
                })
                .count()
        };
        let before = count();
        s.hit(if width < 800. {
            "backlog Use epic approval at-4f2.6"
        } else {
            "backlog Approve at-4f2.6"
        });
        s.draw();
        assert!(s.visible("Coordinator notified"), "{}", messages());
        watch_shot(&mut s, &format!("refused-{width}"));
        reload_both(&mut s);
        s.hit("backlog Approve at-4f2.6");
        s.hit("backlog Use epic approval at-4f2.6");
        s.draw();
        assert_eq!(count(), before + 1);
        assert!(
            s.state().backlog[&s.dir.path().join("alpha")]
                .iter()
                .any(|id| id == "at-4f2.6")
        );
        assert!(s.visible("backlog Undo st-f42"));
        s.hit("backlog Use epic approval at-4f2.2");
        reload_both(&mut s);
        let repo = docket_core::Repository::load(&s.dir.path().join("alpha")).unwrap();
        assert_eq!(repo.go_source("at-4f2.2").unwrap().id, "test-1");
        assert!(s.visible("Coordinator notified"));
        s.hit("backlog Undo at-4f2.2");
        reload_both(&mut s);
        assert!(s.visible("backlog Approve at-4f2.2"));
    }
}

#[test]
fn unreachable() {
    if !isolated("backlog::unreachable") {
        return;
    }
    for width in [658., 1198.] {
        let before = messages()
            .matches("Backlog: owner tried to approve at-4f2.6")
            .count();
        let mut s = Session::sized(width, 800.);
        incomplete(&s);
        reload(&mut s, None);
        s.hit("Backlog tab");
        // Tab order starts at the group's fold control, then the row's actions.
        s.list_key("tab");
        s.list_key("tab");
        s.list_key("enter");
        s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        }));
        s.draw();
        assert!(s.visible("Coordinator unreachable"), "{width}");
        assert!(!s.visible("Coordinator notified"));
        assert_eq!(
            messages()
                .matches("Backlog: owner tried to approve at-4f2.6")
                .count(),
            before
        );
        reload(&mut s, Some("t99"));
        reload(&mut s, Some("t99"));
        assert!(s.visible("Coordinator notified"), "{}", messages());
        assert_eq!(
            messages()
                .matches("Backlog: owner tried to approve at-4f2.6")
                .count(),
            before + 1
        );
    }
}
