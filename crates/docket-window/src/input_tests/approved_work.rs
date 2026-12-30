use super::*;

#[test]
fn epic_number_does_not_navigate_when_copied() {
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 930.);
        s.graph();
        s.hit("Epic map");
        let position = s.bounds("tile-test-1").center();
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        s.draw();
        s.hit("Copy number test-1");
        s.draw();
        assert_eq!(s.clipboard().as_deref(), Some("test-1"));
        assert!(s.visible("Copied test-1"));
        assert_eq!(s.state().screen, "Graph");
    }
}

#[test]
fn parent_numbers_use_the_epic_not_the_child() {
    let mut s = Session::sized(658., 960.).on_list();
    s.copy_number("test-1");
    assert_eq!(s.clipboard().as_deref(), Some("test-1"));
}

#[test]
fn ticket_actions_capture() {
    let Some(dir) = std::env::var_os("DOCKET_ACTION_SHOTS") else {
        return;
    };
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 930.);
        s.graph();
        s.hit("Epic map");
        let position = s.bounds("tile-test-1").center();
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        s.draw();
        s.save_offscreen_fixture(&dir, &format!("numbers-{width}"));
    }
}
