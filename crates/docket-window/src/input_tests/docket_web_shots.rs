// Whole-window captures for docket-web. Runs only when DOCKET_WEB_SHOTS names a directory:
// DOCKET_WEB_PREFIX=before|after selects the file prefix.
use super::{COMPLETE, Model, Session, Write, fs};
use crate::pulls::tests::stub;
use crate::theme::Theme;
use docket_core::{Repository, Role};
use docket_platform::Appearance::{self, Dark, Light};
use docket_wire::Request;

const APPROVED: [&str; 4] = ["harb-1", "harb-1.7", "harb-2", "harb-5"];

fn seed(root: &std::path::Path) {
    let write = |id: &str, title: &str, parent: Option<&str>, typ: &str, closed: bool| {
        let mut text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("type: task", &format!("type: {typ}"));
        if let Some(parent) = parent {
            text = text.replace("parent: null", &format!("parent: {parent}"));
        }
        if closed {
            text = text
                .replace("status: open", "status: closed")
                .replace("closed: null", "closed: 2026-12-14")
                .replace("close_reason: null", "close_reason: \"Verified\"");
        }
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    // Active epic: 6 of 7 children closed, one ready and approved.
    write(
        "harb-1",
        "Split desk layout and responsive panes",
        None,
        "epic",
        false,
    );
    for i in 1..=7 {
        write(
            &format!("harb-1.{i}"),
            &format!("Split desk task {i}"),
            Some("harb-1"),
            "task",
            i <= 6,
        );
    }
    // Finished epics: every child closed. harb-2 and harb-5 are open and ready to close.
    let finished = [
        (
            "harb-2",
            "Offline cache sync and mirror checksums",
            4,
            false,
        ),
        (
            "harb-5",
            "Signed far approval receipts across paired machines",
            6,
            false,
        ),
        (
            "harb-3",
            "Navigation and views: structure the window around what the owner is doing",
            12,
            true,
        ),
        (
            "harb-4",
            "Quiet-hour notification digests and escalation retries across paired hosts",
            8,
            true,
        ),
        (
            "harb-6",
            "Keep ticket reader focus and keyboard navigation steady on pane switches",
            5,
            true,
        ),
        (
            "harb-7",
            "Compact timeline triage groups with reversible deferral controls",
            4,
            true,
        ),
    ];
    for (id, title, children, closed) in finished {
        write(id, title, None, "epic", closed);
        for i in 1..=children {
            write(
                &format!("{id}.{i}"),
                &format!("{title} part {i}"),
                Some(id),
                "task",
                true,
            );
        }
    }
    let mut approved = Repository::load(root).unwrap();
    for id in APPROVED {
        approved.edit_go(id, true, Some(Role::Owner)).unwrap();
        approved = Repository::load(root).unwrap();
    }
}

fn harbor(width: f32, appearance: Appearance, split: Option<u8>) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("harbor");
    fs::rename(dir.path().join("alpha"), &root).unwrap();
    fs::remove_dir_all(root.join("tickets")).unwrap();
    fs::create_dir(root.join("tickets")).unwrap();
    seed(&root);
    let approved = Repository::load(&root).unwrap();
    let mut model = Model::default();
    model.add_repo(approved);
    model.theme = Theme::default().resolve(Some(appearance)).pinned();
    shell.model = Some(model);
    stub(dir.path(), "echo '[]'");
    let mut s = Session::with_shell(shell, dir, width, 760.);
    if let Some(percent) = split {
        s.shell.update(&mut s.app, |shell, _| {
            shell.set_split(Some(percent)).unwrap();
        });
    }
    s.draw();
    s.hit("Graph");
    s.hit("Epic map");
    s.draw();
    s
}

#[test]
fn docket_web_shots() {
    let Ok(out) = std::env::var("DOCKET_WEB_SHOTS") else {
        return;
    };
    let prefix = std::env::var("DOCKET_WEB_PREFIX").unwrap_or_else(|_| "after".into());
    let out = std::path::PathBuf::from(out);
    fs::create_dir_all(&out).unwrap();
    let views = [
        ("graph-map-658-dark", 658., Dark, None),
        ("graph-map-658-light", 658., Light, None),
        ("graph-map-1198-narrow-dark", 1198., Dark, Some(45)),
        ("graph-map-1198-split-dark", 1198., Dark, Some(65)),
        ("graph-map-1198-split-light", 1198., Light, Some(65)),
    ];
    for (view, width, appearance, split) in views {
        let mut s = harbor(width, appearance, split);
        s.hit("harb-2 Close epic");
        s.draw();
        // Hover after the click so the Active card shows its copy icon.
        let position = s.bounds("tile-harb-1").center();
        for _ in 0..2 {
            s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position,
                ..Default::default()
            }));
            s.draw();
        }
        let bytes = s.shell.update(&mut s.app, |shell, _| {
            let (reply, bytes) = shell.request(Request::Shot);
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        docket_platform::save_capture(&out.join(format!("{prefix}-{view}.png")), &bytes).unwrap();
    }
}
