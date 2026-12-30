use super::{Session, coordinator_at, env, fs, isolated, reload, stub};
use gpui::px;

fn connected(width: f32, name: &str) -> Session {
    let mut s = Session::sized(width, 720.);
    let root = s.dir.path().join("alpha");
    stub(s.dir.path(), "echo '[]'");
    coordinator_at(&root);
    reload(&mut s, None);
    s.hit("List");
    fs::remove_file(env::temp_dir().join("root")).unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().unwrap();
        model.routes.get_mut(&root).unwrap().name = Some(name.into());
    });
    s.draw();
    s
}

#[test]
fn coordinator_label_fits() {
    if !isolated("chrome::coordinator_label_fits") {
        return;
    }
    let long = format!("docket-dnc.37.17 {}", "W".repeat(160));
    for width in [240., 260., 280., 658., 1198.] {
        for name in ["docket", "form-engine-playground", &long] {
            let mut s = connected(width, name);
            let panel = s.bounds("footer panel");
            let focus = s.bounds("Focus repo coordinator + chat");
            let running = s.bounds(if width < 860. {
                "0 running"
            } else {
                "0 running in all projects"
            });
            let limit = s.bounds("build indicator");
            for cell in [focus, running, limit] {
                assert!(
                    cell.left() >= panel.left()
                        && cell.right() <= panel.right()
                        && cell.top() >= panel.top()
                        && cell.bottom() <= panel.bottom()
                        && cell.size.width >= px(13.),
                    "{width} {cell:?} {panel:?}"
                );
            }
            assert!(focus.right() <= running.left() || focus.bottom() <= running.top());
            assert!(running.right() <= limit.left());
        }
    }
}
