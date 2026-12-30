use super::*;

fn open_build_limit(s: &mut Session) {
    s.hit("List");
    let path = s.dir.path().join("config.toml");
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().expect("loaded").config_path = path;
    });
    s.hit("build indicator");
    s.draw();
    assert!(s.visible("Global-+"));
}

#[test]
fn build_limit_outside_click_closes_without_acting_on_the_card_behind() {
    let mut s = Session::open();
    s.hit("List");
    open_build_limit(&mut s);
    assert_eq!(s.state().selection, None);
    s.hit("test-1.1");
    assert!(!s.visible("Global-+"));
    assert_eq!(s.state().selection, None);
}

#[test]
fn build_limit_escape_closes_the_menu() {
    let mut s = Session::open();
    open_build_limit(&mut s);
    kit::key(&mut s, "escape");
    assert!(!s.visible("Global-+"));
    assert!(s.visible("build indicator"));
}

#[test]
fn build_limit_inside_plus_stays_open_and_changes_value() {
    let mut s = Session::open();
    open_build_limit(&mut s);
    s.hit("Global-+");
    assert!(s.visible("Limit for all projects: 1"));
    assert!(s.visible("Total: 1"));
    assert!(s.visible("Global-+"));
    s.hit("Global-+");
    assert!(s.visible("Limit for all projects: 2"));
    assert!(s.visible("Total: 2"));
    assert!(s.visible("Global-+"));
}

#[test]
fn builds_menu_shows_the_machine_allocation_not_the_pickup_count() {
    use docket_core::slots::reading::{Allocation, Usage};

    let mut s = Session::sized(1198., 760.).on_list();
    let path = s.dir.path().join("config.toml");
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().unwrap();
        model.config_path = path;
        model.limits.global = Some(8);
        shell.builds = Some(vec!["test-1".into()]);
        shell.allocation = Some(Allocation {
            total: 8,
            projects: ["docket", "skills", "dotfiles"].map(str::to_owned).into(),
            usage: Some(Usage {
                running: 6,
                granted: 1,
                waiting: 3,
                lent: 0,
            }),
        });
    });
    s.draw();
    assert!(s.visible("6 running in all projects · 1 granted · 3 waiting"));
    s.hit("build indicator");
    let guaranteed = s.bounds("Guaranteed: 3 (docket, skills, dotfiles)");
    let shared = s.bounds("Shared: 5");
    assert_eq!(guaranteed.top(), shared.top());
    assert!(guaranteed.right() <= shared.left());
    s.hit("Global-+");
    assert!(s.visible("Total: 9"));
    assert!(s.visible("Shared: 6"));
}

#[test]
fn builds_menu_explains_a_full_machine_with_more_projects_than_slots() {
    use docket_core::slots::reading::{Allocation, Usage};

    let mut s = Session::sized(1198., 760.).on_list();
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().limits.global = Some(3);
        shell.allocation = Some(Allocation {
            total: 3,
            projects: ["docket", "skills", "dotfiles", "test"]
                .map(str::to_owned)
                .into(),
            usage: Some(Usage {
                running: 2,
                granted: 1,
                waiting: 2,
                lent: 0,
            }),
        });
    });
    s.draw();
    assert!(s.visible("2 running in all projects · 1 granted · 2 waiting:"));
    assert!(s.visible("all slots busy"));
    s.hit("build indicator");
    let guarantee = s.bounds("Guaranteed: 3");
    let shared = s.bounds("Shared: 0 · 4 projects share 3 slots");
    assert!(shared.top() >= guarantee.bottom());

    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().limits.global = Some(1);
    });
    s.draw();
    assert!(s.visible("Shared: 0 · 4 projects share 1 slot"));
}

#[test]
fn builds_menu_brings_lent_slots_forward() {
    use docket_core::slots::reading::{Allocation, Usage};

    let mut s = Session::sized(1198., 760.).on_list();
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().limits.global = Some(8);
        shell.allocation = Some(Allocation {
            total: 8,
            projects: ["docket", "skills", "dotfiles", "test"]
                .map(str::to_owned)
                .into(),
            usage: Some(Usage {
                running: 6,
                granted: 1,
                waiting: 3,
                lent: 2,
            }),
        });
    });
    s.draw();
    assert!(s.visible("6 running in all projects · 1 granted · 3 waiting"));
    assert!(s.visible("· 2 lent"));
}

#[test]
fn build_limit_trigger_press_closes_its_own_menu_once() {
    let mut s = Session::open();
    open_build_limit(&mut s);
    s.hit("build indicator");
    assert!(!s.visible("Global-+"));
    s.hit("build indicator");
    assert!(s.visible("Global-+"));
}

#[test]
fn build_limit_escape_returns_focus_to_its_trigger() {
    let mut s = Session::open();
    open_build_limit(&mut s);
    kit::key(&mut s, "escape");
    assert!(!s.visible("Global-+"));
    let focused = s
        .app
        .update_window(s.handle.into(), |_, window, cx| {
            s.shell
                .read(cx)
                .limit_focus
                .as_ref()
                .is_some_and(|h| h.is_focused(window))
        })
        .expect("window");
    assert!(focused);
}

#[test]
fn checkins_trigger_press_switches_from_open_build_limit_in_one_click() {
    let mut s = Session::open();
    open_build_limit(&mut s);
    s.hit("Check-ins: 0 enrolled");
    assert!(!s.visible("Global-+"));
}
