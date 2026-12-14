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
fn far_answers() {
    use docket_core::remote::Outcome;
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 720.);
        let (store, id) = s.ask(None);
        let mut q = store.show(&id).unwrap();
        q.header.title = "Restore the selected project?".into();
        q.ask = "Should the next window open on the last project you visited?".into();
        let dir = s.dir.path();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(dir);
            shell.machines.fixture("list", vec![]);
        });
        s.draw();
        s.hit("work_mac");
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.fixture("connected", vec![q.clone()]);
        });
        s.draw();
        let text = "Restore only pinned projects.";
        s.shell.update(&mut s.app, |shell, cx| {
            shell.machines.draft_text(cx, Some(text))
        });
        s.draw();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(s.dir.path());
            shell.machines.fixture("offline", vec![]);
        });
        s.draw();
        assert_eq!(
            s.shell
                .update(&mut s.app, |shell, cx| shell.machines.draft_text(cx, None)),
            text
        );
        assert!(s.visible("Draft kept here") && !s.visible("Send answer"));
        capture(&mut s, width, "draft");
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.fixture("connected", vec![q.clone()]);
        });
        s.draw();
        s.hit("Send answer");
        assert!(s.visible("Sent") && !s.visible("Send answer"));
        capture(&mut s, width, "sent");
        let request = s.shell.update(&mut s.app, |shell, _| {
            let req = shell.machines.intent();
            shell.machines.restart_answers(s.dir.path());
            req
        });
        s.draw();
        assert!(s.visible("Sent, not confirmed") && !s.visible("Send again"));
        s.shell.update(&mut s.app, |shell, _| {
            assert!(shell.machines.lookup_answer(&q, Outcome::Absent).is_empty());
        });
        s.draw();
        assert!(s.visible("Send again"));
        capture(&mut s, width, "unconfirmed");
        s.hit("Send again");
        assert_eq!(
            request,
            s.shell
                .update(&mut s.app, |shell, _| shell.machines.intent())
        );
        finish_answer(s, width, q, text, &request);
    }
}
fn finish_answer(
    mut s: Session,
    width: u16,
    mut q: docket_core::question::Question,
    text: &str,
    request: &str,
) {
    use docket_core::remote::{Notice, Outcome};
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.fixture("offline", vec![]);
        assert!(
            shell
                .machines
                .lookup_answer(
                    &q,
                    Outcome::Refused {
                        reason: "Check your answer.".into()
                    }
                )
                .is_empty()
        );
    });
    s.draw();
    assert!(s.visible("Refused · Check your answer."));
    capture(&mut s, width, "refused");
    s.hit("Review question");
    q.ask = "Should the next window always open on Local?".into();
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.fixture("connected", vec![q.clone()]);
    });
    s.draw();
    assert!(
        s.visible("This question changed. Review it again before sending.")
            && !s.visible("Send answer")
    );
    capture(&mut s, width, "changed");
    s.hit("Review question");
    s.hit("Send answer");
    s.shell.update(&mut s.app, |shell, _| {
        assert_ne!(request, shell.machines.intent());
        shell.machines.fixture("offline", vec![]);
        q.header.status = docket_core::question::State::Answered;
        q.header.answer = Some(docket_core::question::Action::Write(text.into()));
        let version = docket_core::remote::Card::new(q.clone()).unwrap().version;
        assert!(
            shell
                .machines
                .lookup_answer(
                    &q,
                    Outcome::Confirmed {
                        at: "2026-12-14T15:00:03Z".into(),
                        version,
                        notice: Notice::Failed
                    }
                )
                .is_empty()
        );
    });
    s.draw();
    assert!(
        s.visible("Confirmed · 2026-12-14T15:00:03Z · Notice not delivered") && s.visible("Resend")
    );
    capture(&mut s, width, "confirmed");
}

#[test]
fn a_lost_send_is_retired_only_after_a_complete_changed_read() {
    use docket_core::remote::Outcome;
    let mut s = Session::sized(658., 720.);
    let (store, id) = s.ask(None);
    let mut q = store.show(&id).unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.restart_answers(s.dir.path());
        shell.machines.fixture("list", vec![]);
    });
    s.draw();
    s.hit("work_mac");
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.fixture("connected", vec![q.clone()]);
    });
    s.draw();
    s.hit("Accept");
    assert!(s.visible("Sent"));
    q.evidence.push("test-12".into());
    s.shell.update(&mut s.app, |shell, _| {
        let m = &mut shell.machines;
        m.fixture("offline", vec![]);
        m.fixture("stale", vec![]);
        assert!(m.lookup_answer(&q, Outcome::Pending).is_empty());
        let retire = m.lookup_answer(&q, Outcome::Absent);
        assert_eq!(retire.len(), 1);
        assert_eq!(
            serde_json::to_string(retire.first().unwrap()).unwrap(),
            m.intent()
        );
    });
    s.draw();
    assert!(!s.visible("Send again") && !s.visible("Review question"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.restart_answers(s.dir.path());
        assert!(
            shell
                .machines
                .lookup_answer(
                    &q,
                    Outcome::Changed {
                        reason: "retired".into()
                    }
                )
                .is_empty()
        );
    });
    s.draw();
    assert!(s.visible("Review question") && !s.visible("Accept"));
    assert_eq!(
        store.show(&id).unwrap().header.status,
        docket_core::question::State::Open
    );
}

#[test]
fn machine_switch() {
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 720.);
        let (store, id) = s.ask(None);
        let mut q = store.show(&id).unwrap();
        q.header.title = "Restore the selected project?".into();
        q.ask = "Should the next window open on the last project you visited?".into();
        crate::pulls::tests::stub(s.dir.path(), "echo '[]'");
        s.shell.update(&mut s.app, |shell, cx| {
            shell.start_pulls(cx);
            shell.machines.fixture("list", vec![]);
        });
        s.draw();
        assert!(s.visible("Local machine"));
        assert!(s.visible("Local  3"));
        s.hit("work_mac");
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.fixture("connected", vec![q.clone()]);
        });
        s.draw();
        assert!(s.visible("work_mac  2"));
        assert!(!s.visible("Read only for now"));
        assert!(s.visible("Recommendation: Yes"));
        assert!(s.visible("Evidence"));
        assert!(s.visible("Accept"));
        assert!(
            s.bounds("Questions")
                .contains(&s.bounds("Questions badge 1").center())
        );
        assert!(
            s.bounds("Pull requests")
                .contains(&s.bounds("Pull requests badge 1").center())
        );
        assert!(s.bounds("Project picker").right() >= gpui::px(f32::from(width) - 16.));
        assert!(
            s.bounds("alpha")
                .contains(&s.bounds("alpha badge 1").center())
        );
        assert!(s.visible(&q.header.title));
        assert!(s.visible("work_mac · alpha"));
        capture(&mut s, width, "questions");
        s.hit("Pull requests");
        s.draw();
        assert!(s.visible("#42   Keep the selected project"));
        assert!(s.visible("Read only for now"));
        assert!(!s.visible("Approve"));
        capture(&mut s, width, "pulls");
        s.hit("Go");
        s.hit("Project picker");
        capture(&mut s, width, "picker");
        s.hit("Choose alpha");
        s.draw();
        assert!(s.visible("Go decisions") && s.visible("Approved"));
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
            ("stale", "Read timed out"),
            ("offline", "Not connected to work_mac for"),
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
                    .any(|text| text.contains(status) && text.contains("read 1 min ago"))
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
