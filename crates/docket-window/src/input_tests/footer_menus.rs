use super::*;

fn open_build_limit(s: &mut Session) {
    let path = s.dir.path().join("config.toml");
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().expect("loaded").config_path = path;
    });
    s.hit("Set build limit");
    s.draw();
    assert!(s.visible("Global-+"));
}

#[test]
fn build_limit_outside_click_closes_without_acting_on_the_card_behind() {
    let mut s = Session::open();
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
    assert!(s.visible("Set build limit"));
}

#[test]
fn build_limit_inside_plus_stays_open_and_changes_value() {
    let mut s = Session::open();
    open_build_limit(&mut s);
    s.hit("Global-+");
    assert!(s.visible("Build limit: 1"));
    assert!(s.visible("Global-+"));
    s.hit("Global-+");
    assert!(s.visible("Build limit: 2"));
    assert!(s.visible("Global-+"));
}

#[test]
fn build_limit_trigger_press_closes_its_own_menu_once() {
    let mut s = Session::open();
    open_build_limit(&mut s);
    s.hit("Set build limit");
    assert!(!s.visible("Global-+"));
    s.hit("Set build limit");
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

#[test]
fn far_build_limit_outside_press_closes_the_remote_menu() {
    let mut s = Session::sized(1198., 820.);
    let repo = docket_core::Repository::load(&s.dir.path().join("alpha")).unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.selected = Some("work_mac".into());
        shell.machines.restart_answers(s.dir.path());
        shell.machines.limit_fixture(&repo);
    });
    s.draw();
    s.hit("build indicator");
    s.draw();
    assert!(s.visible("Global-+"));
    let body = point(px(60.), px(300.));
    s.click(body.x.into(), body.y.into());
    assert!(!s.visible("Global-+"));
    let far = s
        .shell
        .update(&mut s.app, |shell, _| shell.machines.far_limits());
    assert_eq!(far, Some(crate::builds::State::Closed));
}
