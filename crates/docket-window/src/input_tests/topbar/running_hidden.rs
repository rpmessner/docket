//! A project whose tab the narrow bar dropped still shows its running builds: the Projects
//! button counts them (`docket-ism`, owner's pick B) and opens the list with them first.
use super::*;

/// Five projects (ticket prefixes dy, dc, sk, hr, fb) with `dockyard` open. At 1225 px only the
/// last, `OVERFLOW_PROJECT` (fb), loses its tab.
fn session(width: f32, builds: &[&str]) -> Session {
    let (shell, dir) = chips_evidence::fixture_shell_with_last_project(OVERFLOW_PROJECT);
    let mut s = Session::with_shell(shell, dir, width, 720.);
    set_builds(&mut s, builds);
    s
}

fn set_builds(s: &mut Session, builds: &[&str]) {
    let live = builds.iter().map(ToString::to_string).collect();
    s.shell.update(&mut s.app, |shell, cx| {
        shell.builds = Some(live);
        cx.notify();
    });
    s.draw();
}

fn tabs_shown(s: &mut Session) -> usize {
    [
        "dockyard",
        "dotcraft",
        "skyline",
        "herald",
        OVERFLOW_PROJECT,
    ]
    .iter()
    .filter(|name| s.visible(&format!("repo frame {name}")))
    .count()
}

#[test]
fn hidden_running_builds_count_on_the_projects_button() {
    // Two in the hidden project; the open project's build is on its own tab, so it isn't counted.
    let mut s = session(1225., &["fb-1", "fb-2", "dy-1"]);
    assert!(!s.visible(&format!("repo frame {OVERFLOW_PROJECT}")));
    assert!(s.visible("Projects · 2 running"));
    assert!(!s.visible("Projects"));
}

#[test]
fn no_running_builds_in_hidden_projects_leaves_the_button_alone() {
    // Builds only where a tab is showing, or none at all.
    for builds in [&["dy-1", "dc-1", "hr-1"][..], &[]] {
        let mut s = session(1225., builds);
        assert!(s.visible("Projects"), "{builds:?}");
        assert!(!s.visible("Projects · 0 running"), "{builds:?}");
    }
}

#[test]
fn the_count_follows_the_builds_as_they_finish() {
    let mut s = session(1225., &["fb-1"]);
    assert!(s.visible("Projects · 1 running"));
    set_builds(&mut s, &["fb-1", "fb-2", "fb-3"]);
    assert!(s.visible("Projects · 3 running"));
    set_builds(&mut s, &[]);
    assert!(s.visible("Projects"));
}

#[test]
fn the_label_reserves_room_so_the_button_never_leaves_the_window() {
    let mut cost_a_tab = false;
    for width in (900..1300_u16).step_by(7).map(f32::from) {
        let mut quiet = session(width, &[]);
        let before = tabs_shown(&mut quiet);
        let mut busy = session(width, &["fb-1", "fb-2", "hr-1", "hr-2"]);
        let after = tabs_shown(&mut busy);
        cost_a_tab |= after < before;
        assert!(
            after <= before,
            "{width}: {after} tabs with a label, {before} without"
        );
        // The current tab is never dropped: where even the quiet bar overruns its gutter there
        // is nothing left to give up, so only check where the quiet bar fits.
        let edge = width - f32::from(gpui::Pixels::from(crate::theme::Theme::HEADER_GUTTER));
        let picker = busy.bounds("Project picker");
        if f32::from(quiet.bounds("Project picker").right()) <= edge {
            assert!(
                f32::from(picker.right()) <= edge,
                "{width}: Projects button ends at {:?}, edge {edge}",
                picker.right()
            );
        }
    }
    assert!(
        cost_a_tab,
        "no width in the sweep where the label took a tab's room"
    );
}

#[test]
fn the_list_puts_hidden_running_projects_first_each_tagged() {
    let mut s = session(1225., &["fb-1", "fb-2", "dy-1"]);
    s.hit("Projects · 2 running");
    s.draw();
    let hidden = s.bounds(&format!("Choose {OVERFLOW_PROJECT}"));
    let open = s.bounds("Choose dockyard");
    let all = s.bounds("Choose All projects");
    assert!(
        hidden.top() < open.top(),
        "hidden running project not first"
    );
    assert!(hidden.top() < all.top());
    assert!(s.visible("2 running"));
    // dockyard's one build is on its own tab: untagged.
    assert!(!s.visible("1 running"));
    s.hit(&format!("Choose {OVERFLOW_PROJECT}"));
    s.draw();
    assert_eq!(s.state().repo.as_deref(), Some(OVERFLOW_PROJECT));
}

#[test]
fn the_plain_button_opens_the_list_untagged() {
    let mut s = session(1225., &["dy-1"]);
    s.hit("Projects");
    s.draw();
    assert!(!s.visible("1 running"));
    assert!(s.visible("Choose dockyard"));
}

/// A sixth project makes the bar rank its tabs: only the open, pinned or waiting ones keep a
/// tab, so `zeta-garage` (zg), with its one ticket closed and nothing waiting, gets none.
fn crowded(builds: &[&str]) -> Session {
    let mut s = session(1225., &[]);
    let dir = s.dir.path().to_owned();
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        let root = dir.join("zeta-garage");
        let tickets = root.join("tickets");
        fs::create_dir_all(&tickets).unwrap();
        chips_evidence::write_ticket(
            &tickets,
            "zg-1",
            &chips_evidence::task_md("zg-1", "null", "Garden planner", "closed", 1, &[]),
        );
        chips_evidence::init_git(&root, "zeta-garage");
        model.add_repo(docket_core::Repository::load(&root).unwrap());
        cx.notify();
    });
    set_builds(&mut s, builds);
    s
}

#[test]
fn projects_without_a_tab_because_they_are_unranked_count_too() {
    let mut s = crowded(&["zg-1", "zg-2", "dy-1"]);
    let waiting = s.shell.update(&mut s.app, |shell, _| shell.needs_you(5));
    assert_eq!(waiting, 0, "zeta-garage must not wait on the owner");
    assert!(!s.visible("repo frame zeta-garage"));
    // Its two builds; the open project's own build is on its tab.
    assert!(s.visible("Projects · 2 running"));
    s.hit("Projects · 2 running");
    s.draw();
    let zeta = s.bounds("Choose zeta-garage");
    assert!(zeta.top() < s.bounds("Choose dockyard").top());
    assert!(zeta.top() < s.bounds("Choose All projects").top());
    assert!(s.visible("2 running"));
}

/// Pictures for the owner: `DOCKET_ISM_OUT` names the folder; made-up projects and builds.
/// Writes `<folder>/<change>/<NAME>.png` for each change in `CHANGES`, `NAME` from
/// `DOCKET_ISM_NAME` (`before` or `after`).
#[test]
fn running_hidden_capture() {
    use docket_platform::Appearance::{Dark, Light};
    let (Some(out), Ok(name)) = (
        std::env::var_os("DOCKET_ISM_OUT"),
        std::env::var("DOCKET_ISM_NAME"),
    ) else {
        return;
    };
    let out = std::path::Path::new(&out);
    for (change, width, appearance, open_list) in [
        ("topbar-1087", 1087_u16, Dark, false),
        ("topbar-658-light", 658, Light, false),
        ("opens-1087", 1087, Dark, true),
    ] {
        let (shell, dir) = chips_evidence::fixture_shell_with_last_project("form-bench");
        let mut s = Session::with_shell(shell, dir, f32::from(width), 720.);
        set_builds(&mut s, &["fb-1", "fb-2", "fb-3", "fb-4", "fb-5", "dy-1"]);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().theme = crate::theme::Theme::default()
                .resolve(Some(appearance))
                .pinned();
            cx.notify();
        });
        s.draw();
        if open_list {
            s.hit("Project picker");
            s.draw();
        }
        let png = s.shell.update(&mut s.app, |shell, _| {
            let (reply, bytes) = shell.request(Request::Shot);
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        let img = image::load_from_memory(&png).unwrap();
        let k = img.width() / u32::from(width);
        let rows = match (open_list, width < 900) {
            (true, _) => 300,
            (false, true) => 108,
            (false, false) => 56,
        };
        let cropped = img.crop_imm(0, 0, img.width(), rows * k);
        let mut bytes = std::io::Cursor::new(Vec::new());
        cropped
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        let folder = out.join(change);
        fs::create_dir_all(&folder).unwrap();
        docket_platform::write_private_atomic(
            &folder,
            &folder.join(format!("{name}.png")),
            &bytes.into_inner(),
        )
        .unwrap();
    }
}
