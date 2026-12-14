use super::Session;
use std::{fs::File, io::Write, path::Path};

fn capture(session: &mut Session, width: u16, name: &str) {
    if let Some(dir) = std::env::var_os("DOCKET_MACHINE_SHOTS") {
        let png = session
            .shell
            .update(&mut session.app, |s, _| s.shot().expect("capture"));
        File::create_new(Path::new(&dir).join(format!("{width}-{name}.png")))
            .unwrap()
            .write_all(&png)
            .unwrap();
    }
}

#[test]
fn machine_switch() {
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 720.);
        let (store, id) = s.ask(None);
        let mut q = store.show(&id).unwrap();
        q.header.title = "Restore the selected project?".into();
        q.ask = "Should the next window open on the last project you visited?".into();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.fixture("list", vec![]);
        });
        s.draw();
        assert!(s.visible("Local machine"));
        s.hit("work_mac");
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.fixture("connected", vec![q.clone()]);
        });
        s.draw();
        assert!(s.visible("work_mac  2"));
        assert!(s.visible(&q.header.title));
        assert!(s.visible("work_mac · alpha"));
        capture(&mut s, width, "questions");
        s.hit("Pull requests");
        assert!(s.visible("GitHub · #42 · Keep the selected project"));
        capture(&mut s, width, "pulls");
        s.hit("Go");
        s.hit("Project picker");
        capture(&mut s, width, "picker");
        s.hit("alpha  Q 1  PR 1");
        assert!(s.visible(
            "No tickets need a Go decision on work_mac. Questions are on the Questions tab."
        ));
        assert!(s.visible("No approved work on work_mac. Go marks stay on each machine."));
        capture(&mut s, width, "go");
        s.hit("Local machine");
        assert_eq!(s.state().machine, "Local");
        capture(&mut s, width, "local");
        s.hit("work_mac");
        assert_eq!(s.state().screen, "Go");
        for (mode, status) in [
            ("stale", "Stale · 9"),
            ("offline", "Not connected to work_mac since"),
            ("missing", "Install docket on work_mac"),
            ("old", "Update docket on work_mac"),
        ] {
            s.shell
                .update(&mut s.app, |shell, _| shell.machines.fixture(mode, vec![]));
            s.draw();
            assert!(s.app.update(|cx| {
                cx.global::<super::Targets>()
                    .0
                    .keys()
                    .any(|text| text.contains(status) && text.contains("s old"))
            }));
            assert!(s.visible("Retry"));
            assert!(s.visible("work_mac  2"));
            capture(&mut s, width, mode);
            s.hit("Retry");
        }
        s.shell.update(&mut s.app, |shell, _| {
            let (reply, _) = shell.request(docket_wire::Request::Send(docket_wire::Action::Board));
            assert!(matches!(reply, docket_wire::Reply::Error(_)));
        });
        assert_eq!(
            store.show(&id).unwrap().header.status,
            docket_core::question::State::Open
        );
    }
}
