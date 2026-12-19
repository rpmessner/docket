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
