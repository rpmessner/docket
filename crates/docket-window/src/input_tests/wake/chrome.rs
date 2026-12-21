use super::{Session, coordinator_at, env, fs, isolated, reload, stub};
use gpui::px;

fn connected(width: f32, name: &str) -> Session {
    let mut s = Session::sized(width, 720.);
    let root = s.dir.path().join("alpha");
    stub(s.dir.path(), "echo '[]'");
    coordinator_at(&root);
    reload(&mut s, None);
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
            let mut start = panel.left();
            for label in [
                "coordinator status",
                "Focus",
                "running status",
                "build indicator",
            ] {
                let cell = s.bounds(label);
                assert!(
                    cell.left() >= start
                        && cell.right() <= panel.right()
                        && cell.top() >= panel.top()
                        && cell.bottom() <= panel.bottom()
                        && cell.size.width >= px(13.),
                    "{width} {label} {cell:?} {panel:?}"
                );
                start = cell.right();
            }
            let layouts = s.shell.update(&mut s.app, |shell, _| {
                shell.selection.pane_layouts(crate::selection::Pane::Status)
            });
            for (label, full) in [
                (
                    "coordinator status",
                    if width < 500. {
                        name.to_owned()
                    } else {
                        format!("Coordinator: {name}")
                    },
                ),
                (
                    "running status",
                    if width < 860. {
                        "0 running"
                    } else {
                        "0 running in all projects"
                    }
                    .to_owned(),
                ),
            ] {
                let cell = s.bounds(label);
                let layout = layouts
                    .iter()
                    .find(|l| cell.contains(&l.bounds().center()))
                    .unwrap();
                let lines = layout.line_layouts();
                let [line] = lines.as_slice() else {
                    panic!("{}", layout.text())
                };
                let text = layout.text();
                assert!(
                    line.wrap_boundaries().is_empty()
                        && layout.bounds().left() + line.width() <= cell.right()
                        && (text == full || text.ends_with('…')),
                    "{width} {text} {cell:?} {:?}",
                    line.width()
                );
                if name == long && label == "coordinator status" {
                    assert!(text.ends_with('…'));
                }
            }
        }
    }
}
