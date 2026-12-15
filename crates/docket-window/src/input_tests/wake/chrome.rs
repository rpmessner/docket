use super::{Session, coordinator_at, env, fs, isolated, reload, stub};
use crate::input_tests::TextTargets;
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
    for width in [240., 260., 280., 658., 1198.] {
        for name in ["docket", "form-engine-playground"] {
            let mut s = connected(width, name);
            let button = s.bounds(&format!("Coordinator: {name}"));
            assert!(
                button.top() > px(682.) && button.bottom() < px(714.),
                "{width} {name}: {button:?}"
            );
            // Hit targets span the inside of the 1 px border.
            assert_eq!(button.size.height, px(22.));
            let prefix = s.bounds("coordinator prefix");
            let project = s.bounds("coordinator name");
            let shown = s
                .app
                .update(|cx| cx.global::<TextTargets>().0["coordinator name"].text());
            if name == "docket" {
                assert_eq!(shown, name);
            } else {
                let (head, tail) = shown.split_once('…').expect("middle ellipsis");
                assert!(
                    !head.is_empty()
                        && !tail.is_empty()
                        && name.starts_with(head)
                        && name.ends_with(tail),
                    "{shown}"
                );
            }
            assert!(prefix.top() >= button.top() && prefix.bottom() <= button.bottom());
            assert!(project.top() >= button.top() && project.bottom() <= button.bottom());
            assert!(prefix.left() >= button.left() + px(10.) && prefix.right() < project.left());
            assert!(
                project.right() <= button.right() - px(10.),
                "{width}: {button:?} {project:?}"
            );
            assert!(
                button.left() >= px(0.) && button.right() <= s.bounds("build indicator").left()
            );
        }
    }
}
