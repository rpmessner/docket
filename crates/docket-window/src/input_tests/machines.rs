use super::Session;

mod revision;
mod selection;
pub(super) mod studio;
fn type_machine(s: &mut Session, address: bool, text: &str) {
    use gpui::EntityInputHandler;
    let editor = s
        .shell
        .update(&mut s.app, |shell, _| shell.add_editor(address));
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.update(cx, |input, cx| {
                assert!(input.focus.is_focused(w));
                input.replace_text_in_range(None, text, w, cx);
            });
        })
        .unwrap();
    s.draw();
}

#[test]
fn closing_a_pending_check_does_not_redirect_a_late_reply() {
    let mut s = Session::sized(658., 720.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.strip_fixture(&["laptop"]);
    });
    s.draw();
    s.hit("laptop");
    s.draw();
    s.hit("Add machine");
    s.draw();
    type_machine(&mut s, false, "studio");
    s.list_key("tab");
    type_machine(&mut s, true, "studio.example");
    s.list_key("enter");
    assert!(s.visible("Checking connection…"));
    s.list_key("escape");
    assert!(!s.visible("SSH address"));
    s.hit("Add machine");
    s.draw();
    type_machine(&mut s, false, "other");
    s.shell
        .update(&mut s.app, |shell, cx| shell.add_reply_fixture(true, cx));
    s.draw();
    assert!(s.visible("studio"));
    assert!(!s.visible("studio connected and added"));
    s.shell.update(&mut s.app, |shell, cx| {
        assert_eq!(shell.machines.selected.as_deref(), Some("laptop"));
        assert_eq!(shell.add_editor(false).read(cx).text, "other");
    });
}

#[test]
fn picker_follows_the_project_tabs_without_repeating_the_current_project() {
    for width in [520., 657., 658., 660., 720., 1198.] {
        let mut s = Session::sized(width, 720.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.strip_fixture(&["laptop", "workbench"]);
        });
        s.draw();
        let projects = s.bounds("Project scroller");
        let beta = s.bounds("repo frame beta");
        assert!(beta.right() <= projects.right());
        let picker = s.bounds("Project picker");
        assert!(picker.left() >= projects.right() && picker.right() <= gpui::px(width));
        let mark = s.bounds("project mark alpha AL").center();
        assert!(projects.contains(&mark) && !picker.contains(&mark));
        let local = s.bounds("Local machine");
        assert_eq!(projects.top() > local.bottom(), width < 900.);
    }
}

#[test]
fn inline_machine() {
    for width in [1198_u16, 658] {
        let mut s = Session::sized(f32::from(width), 720.);
        assert!(!s.visible("Add machine"));
        for (stage, names) in [
            ("local", vec![]),
            ("three", vec!["laptop", "workbench"]),
            ("overflow", vec!["laptop", "workbench", "long-machine-name"]),
            ("one", vec!["laptop"]),
        ] {
            s.shell
                .update(&mut s.app, |shell, _| shell.machines.strip_fixture(&names));
            s.draw();
            assert!(s.visible("Add machine"));
            assert!(s.bounds("Add machine").right() <= gpui::px(f32::from(width)));
            if stage == "three" {
                let projects = s.bounds("Project scroller");
                let beta = s.bounds("repo frame beta");
                assert!(
                    beta.right() <= projects.right(),
                    "{width}: beta {beta:?}, scroller {projects:?}"
                );
                assert!(s.bounds("needs you beta").right() <= projects.right());
            }
            if stage == "overflow" && width == 658 {
                let projects = s.bounds("Project scroller");
                assert!(s.bounds("repo frame alpha").right() <= projects.right());
                assert!(s.bounds("repo frame beta").right() <= projects.right());
            }
            capture(&mut s, width, stage);
        }
        s.hit("Add machine");
        s.draw();
        assert!(s.visible("Name"));
        assert!(!s.visible("Add"));
        s.list_key("escape");
        assert!(!s.visible("Name"));
        s.hit("Add machine");
        s.draw();
        s.hit("Cancel");
        s.draw();
        assert!(!s.visible("Name"));
        s.hit("Add machine");
        s.draw();
        capture(&mut s, width, "open");
        type_machine(&mut s, false, "studio");
        assert!(!s.visible("Add"));
        s.list_key("tab");
        type_machine(&mut s, true, "studio.example");
        assert!(s.visible("Add"));
        s.list_key("tab");
        s.list_key("tab");
        s.list_key("enter");
        assert!(s.visible("Checking connection…"));
        assert!(!s.visible("Add"));
        capture(&mut s, width, "checking");
        s.shell
            .update(&mut s.app, |shell, cx| shell.add_reply_fixture(false, cx));
        s.draw();
        assert!(s.visible("Couldn’t connect. No reply. Check the address."));
        s.shell.update(&mut s.app, |shell, cx| {
            assert_eq!(shell.add_editor(false).read(cx).text, "studio");
            assert_eq!(shell.add_editor(true).read(cx).text, "studio.example");
        });
        capture(&mut s, width, "failed");
        s.hit("Add");
        s.draw();
        s.shell
            .update(&mut s.app, |shell, cx| shell.add_reply_fixture(true, cx));
        s.draw();
        assert!(s.visible("studio connected and added"));
        assert!(s.visible("studio"));
        assert!(
            s.shell
                .update(&mut s.app, |shell, _| shell.machines.selected.is_none())
        );
        capture(&mut s, width, "result");
    }
}

fn capture(session: &mut Session, width: u16, name: &str) {
    if let Some(dir) = std::env::var_os("DOCKET_MACHINE_SHOTS") {
        session.save_offscreen_fixture(dir, &format!("{width}-{name}"));
    }
}

#[test]
fn split_far_desk_keeps_machine_controls_isolated() {
    let mut s = Session::sized(1198., 920.);
    let repo = docket_core::Repository::load(&s.dir.path().join("alpha")).unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.selected = Some("work_mac".into());
        shell.machines.limit_fixture(&repo);
    });
    s.draw();
    assert!(s.bounds("Board").right() < s.bounds("Divider").left());
    assert!(s.bounds("Divider").right() <= s.bounds("Decision strip").left());
    let before = s.state().screen;
    s.hit("Inbox");
    assert_eq!(s.state().screen, before);
    s.hit("Hide decisions");
    assert!(!s.visible("Decision strip") && !s.visible("Divider"));
    s.hit("Show decisions");
    s.hit("List");
    s.hit("Open project-a test-1");
    assert!(s.visible("Back to list") && s.visible("Decision strip"));
    s.hit("Work approvals");
    assert!(!s.visible("Back to list") && s.visible("Search tickets"));
    assert_eq!(s.state().machine, "work_mac");
}

#[test]
fn far_issue_chat_cards() {
    for tab in ["Questions", "Your steps", "Pull requests", "List"] {
        let mut s = Session::sized(1198., 1040.);
        let repo = docket_core::Repository::load(&s.dir.path().join("alpha")).unwrap();
        let (store, id) = s.ask(None);
        let question = store.show(&id).unwrap();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.selected = Some("work_mac".into());
            shell.machines.restart_answers(s.dir.path());
            shell.machines.chat_cards(&repo, question, example_step());
        });
        s.draw();
        s.hit(tab);
        if tab == "List" {
            s.hit("Open project-a test-1.1");
        }
        s.draw();
        assert!(s.visible("Open chat"), "{tab}");
    }
}
#[test]
fn far_reader_approval() {
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 920.);
        let mut repo = docket_core::Repository::load(&s.dir.path().join("alpha")).unwrap();
        repo.edit_go("test-1", true, Some(docket_core::Role::Owner))
            .unwrap();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.selected = Some("work_mac".into());
            shell.machines.restart_answers(s.dir.path());
            shell.machines.limit_fixture(&repo);
        });
        s.draw();
        if width == 658 {
            s.hit("Tickets");
        }
        s.hit("List");
        s.hit("Open project-a test-1.1");
        s.row_action("test-1.1", "Approve separately");
        let req = s
            .shell
            .update(&mut s.app, |shell, _| shell.machines.intent());
        let req: docket_core::remote::Request = serde_json::from_str(&req).unwrap();
        assert_eq!(req.op, "mark_go");
        assert_eq!(req.target, "test-1.1");
    }
}

#[test]
fn far_timeline_tools() {
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 820.);
        let repo = docket_core::Repository::load(&s.dir.path().join("alpha")).unwrap();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.selected = Some("work_mac".into());
            shell.machines.restart_answers(s.dir.path());
            shell.machines.limit_fixture(&repo);
        });
        s.draw();
        if width == 658 {
            s.hit("Tickets");
        }
        s.hit("Timeline");
        if width == 1198 {
            s.hit("Work approvals");
        }
        let row = s.bounds("test-1.1");
        s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position: row.center(),
            ..Default::default()
        }));
        s.draw();
        assert!(row.contains(&s.bounds("test-1.1 Still wanted").center()));
        s.hit("test-1.1 Close as stale");
        if width == 1198 {
            assert!(s.bounds("test-1.1 Cancel").right() < s.bounds("Divider").left());
        }
        s.hit("test-1.1 Cancel");
        s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position: row.center(),
            ..Default::default()
        }));
        s.draw();
        s.hit("test-1.1 Close as stale");
        s.hit("test-1.1 Confirm close");
        let req = s
            .shell
            .update(&mut s.app, |shell, _| shell.machines.intent());
        let req: docket_core::remote::Request = serde_json::from_str(&req).unwrap();
        assert_eq!(req.op, "close_stale");
        assert_eq!(req.target, "test-1.1");
    }
}

#[test]
fn far_approval_preview() {
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 920.);
        let repo = docket_core::Repository::load(&s.dir.path().join("alpha")).unwrap();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.selected = Some("work_mac".into());
            shell.machines.restart_answers(s.dir.path());
            shell.machines.limit_fixture(&repo);
        });
        s.draw();
        s.hit("Work approvals");
        s.hit("Approve all ready");
        s.hit("Cancel");
        s.hit("Approve all ready");
        s.hit("Confirm");
        let request = s
            .shell
            .update(&mut s.app, |shell, _| shell.machines.intent());
        let r: docket_core::remote::Request = serde_json::from_str(&request).unwrap();
        assert_eq!(r.project, "project-a");
        assert_eq!(r.op, "batch_go");
        assert!(
            matches!(r.args,docket_core::remote::Args::Batch{scope,ids} if scope=="ready" && ids==["test-1.1"])
        );
        s.shell
            .update(&mut s.app, |shell, _| shell.machines.confirm_work());
        s.draw();
        assert!(s.visible("Approved 1 on work_mac"));
        s.hit("Undo Go");
        let undo = s
            .shell
            .update(&mut s.app, |shell, _| shell.machines.intent());
        let undo: docket_core::remote::Request = serde_json::from_str(&undo).unwrap();
        assert_eq!(undo.op, "undo");
        assert_eq!(undo.version, "post-version");
        assert!(matches!(undo.args,docket_core::remote::Args::Undo{receipt} if receipt==r.id));
        assert!(!s.dir.path().join("alpha/.git/docket/go/test-1.1").exists());
    }
}

#[test]
fn far_build_limits() {
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 820.);
        let repo = docket_core::Repository::load(&s.dir.path().join("alpha")).unwrap();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.selected = Some("work_mac".into());
            shell.machines.restart_answers(s.dir.path());
            shell.machines.limit_fixture(&repo);
        });
        s.draw();
        assert!(s.visible("Actions apply to work_mac only."));
        s.hit("build indicator");
        s.draw();
        assert!(s.visible("Total: 10"));
        s.hit("Global-+");
        let request = s
            .shell
            .update(&mut s.app, |shell, _| shell.machines.intent());
        let r: docket_core::remote::Request = serde_json::from_str(&request).unwrap();
        assert_eq!(r.project, "");
        assert_eq!(r.op, "set_limit");
        assert_eq!(r.version, "global-token");
        assert!(matches!(
            r.args,
            docket_core::remote::Args::Limit { limit: Some(11) }
        ));
    }
}

#[test]
fn far_ticket_views() {
    for width in [658_u16, 1198] {
        for state in ["reader", "board", "stale"] {
            let failed = state == "stale";
            let mut s = Session::sized(f32::from(width), 820.);
            let repo = docket_core::Repository::load(&s.dir.path().join("alpha")).unwrap();
            s.shell.update(&mut s.app, |shell, _| {
                shell.machines.selected = Some("work_mac".into());
                shell.machines.ticket_fixture(&repo, failed);
            });
            s.draw();
            assert!(s.visible("Pull requests"));
            if width == 658 {
                s.hit("Tickets");
            } else {
                s.hit("Board");
            }
            if state != "board" {
                s.hit("List");
                s.hit("Open project-a test-1");
            }
            {
                s.draw();
                assert_eq!(s.visible("Tickets"), width == 658);
                assert_eq!(s.visible("Decisions"), width == 658);
                assert_eq!(s.visible("Divider"), width == 1198);
                for tab in ["Board", "List", "Graph", "Timeline", "Backlog", "Read only"] {
                    assert!(s.visible(tab), "{tab}");
                }
                assert!(s.visible(if state == "board" {
                    "Ticket scope All projects"
                } else {
                    "Ticket scope alpha"
                }));
                if state == "board" && width == 1198 {
                    assert!(!s.visible("test-4"));
                    s.hit("Show Done");
                    for label in [
                        "test-2",
                        "test-3",
                        "test-4",
                        "docs-1",
                        "docs-2",
                        "docs-3",
                        "docs-4",
                        "Blocked by test-2",
                    ] {
                        assert!(s.visible(label), "{label}");
                    }
                }
                assert!(s.visible("test-1"));
                assert!(!s.visible("Park") && !s.visible("Close ticket") && !s.visible("Approve"));
                assert_eq!(
                    s.visible("Couldn't read tickets on work_mac: Read timed out. Retry."),
                    failed
                );
                assert_eq!(s.visible("Retry"), failed);
                capture(&mut s, width, &format!("{state}-after"));
            }
            s.hit("Local machine");
            assert_eq!(s.state().machine, "Local");
            s.hit("work_mac");
            s.draw();
            assert!(s.visible("test-1"));
            s.hit("Project picker");
            s.assert_menu_stays_open("Choose beta");
            s.hit("Choose beta");
            s.draw();
            assert!(!s.visible("Ticket scope alpha"));
            assert!(s.visible("Ticket scope beta"));
            if state == "board" {
                // This fixture clones an epic with no children for every row.
                assert!(s.visible("No open work."));
                assert!(!s.visible("Search tickets"));
            } else {
                assert!(s.visible("docs-1"));
            }
            assert!(!s.visible("test-1"));
            s.hit("Project picker");
            s.hit("Choose All projects");
            s.draw();
            assert!(s.visible("Ticket scope All projects") && s.visible("test-1"));
            s.hit("Search tickets");
            s.list_key("p");
            s.list_key("u");
            s.list_key("b");
            s.draw();
            assert!(s.visible("docs-1") && !s.visible("test-1"));
            s.hit("Local machine");
            s.hit("work_mac");
            s.draw();
            assert!(s.visible("docs-1") && !s.visible("test-1"));
            s.hit("Clear filters");
            assert_ticket_finders(&mut s, failed);
        }
    }
}

fn assert_ticket_finders(s: &mut Session, failed: bool) {
    s.hit("Graph");
    assert!(s.visible("Blocked by test-2"));
    s.hit("Timeline");
    assert!(s.visible("test-1") && s.visible("test-1 track") && !s.visible("test-4"));
    s.hit("Backlog");
    assert!(!s.visible("test-1"));
    assert!(s.visible("Nothing in Backlog on work_mac."));
    s.list_key("alt-left");
    assert_eq!(s.state().screen, "Timeline");
    s.list_key("alt-right");
    assert_eq!(s.state().screen, "Backlog");
    if !failed {
        s.hit("List");
        s.hit("Open project-a test-1");
        s.hit("brief.md");
        assert!(s.visible("Ticket document from work_mac"));
        s.hit("Back to ticket");
        assert!(s.visible("brief.md"));
    }
    if s.visible("Decisions") {
        s.hit("Decisions");
    } else {
        s.hit("Pull requests");
    }
    assert!(s.visible("Pull requests"));
}

fn check_hc_footer(s: &mut Session, width: u16) {
    use std::io::ErrorKind;
    assert!(s.visible("Focus"));
    capture(s, width, "hc-live");
    for (kind, label) in [
        (ErrorKind::TimedOut, "hc-offline"),
        (ErrorKind::NotFound, "no-hc"),
    ] {
        let observed = docket_core::remote::Coordinator::observe(
            &docket_core::coordinator::Config::default(),
            &Err(kind.into()),
            "",
        )
        .unwrap();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.coordinator_fixture(observed.presence, None);
        });
        s.draw();
        assert!(!s.visible("Start") && !s.visible("Focus"));
        assert_eq!(
            s.visible("Coordinator: Herdr's hc not found at ~/.local/bin/hc or on PATH"),
            kind == ErrorKind::NotFound
        );
        capture(s, width, label);
    }
}

#[test]
fn far_coordinators() {
    use docket_core::remote::Presence;
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 720.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(s.dir.path());
            shell.machines.fixture("list", vec![]);
        });
        s.draw();
        s.hit("work_mac");
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.fixture("connected", vec![]);
            shell.machines.coordinator_fixture(
                Presence::Live {
                    address: "t7".into(),
                },
                None,
            );
        });
        s.draw();
        s.hit("Work approvals");
        s.hit("Project picker");
        s.hit("Choose alpha");
        check_hc_footer(&mut s, width);
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.coordinator_fixture(Presence::Missing, None);
        });
        s.draw();
        assert!(s.visible("Start"));
        s.hit("Start");
        assert!(!s.visible("Start"));
        capture(&mut s, width, "starting");
        coordinator_reply(&mut s, "start", false);
        assert!(s.visible("Refused · Launcher unavailable"));
        capture(&mut s, width, "start-failure");
        s.hit("Start");
        coordinator_reply(&mut s, "start", true);
        assert!(s.visible("Coordinator: alpha"));
        assert!(!s.visible("Coordinator: work_mac/t7"));
        capture(&mut s, width, "started");
        for (outcome, label) in [
            ("Focused in Herdr", "focused"),
            ("Could not focus coordinator. Check Herdr.", "focus-failure"),
        ] {
            s.hit("Focus");
            assert!(s.visible(outcome) && !s.visible("Start"));
            s.shell.update(&mut s.app, |shell, _| {
                assert_eq!(
                    shell.machines.recorded_focus(),
                    ["do", "agent.focus", "--terminal", "work_mac/t7"]
                );
            });
            capture(&mut s, width, label);
        }
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.coordinator_fixture(
                Presence::Live {
                    address: "t7".into(),
                },
                None,
            );
            shell.machines.change_before_focus();
        });
        s.draw();
        s.hit("Focus");
        assert!(s.visible("Could not focus coordinator. Check Herdr."));
        s.shell.update(&mut s.app, |shell, _| {
            assert_eq!(shell.machines.recorded_focus(), Vec::<String>::new());
            shell.machines.coordinator_fixture(Presence::Choose, None);
        });
        s.draw();
        capture(&mut s, width, "choose");
        s.hit("Use this one");
        coordinator_reply(&mut s, "choose_coordinator", true);
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.coordinator_fixture(
                Presence::Ended {
                    ended: docket_core::coordinator::link::Ended {
                        address: "t7".into(),
                        exit: 129,
                        when: u64::try_from(jiff::Timestamp::now().as_millisecond())
                            .unwrap()
                            .saturating_sub(240_000),
                    },
                },
                None,
            );
        });
        s.draw();
        assert!(s.visible("Start a new one"));
        capture(&mut s, width, "resume");
        s.hit("Resume coordinator");
        coordinator_reply(&mut s, "resume", true);
        assert!(s.visible("Focus"));
        capture(&mut s, width, "resumed");
    }
}

fn coordinator_reply(s: &mut Session, op: &str, success: bool) {
    use docket_core::remote::{Notice, Outcome, Presence, Request};
    s.shell.update(&mut s.app, |shell, _| {
        let req: Request = serde_json::from_str(&shell.machines.intent()).unwrap();
        assert_eq!(req.op, op);
        assert_eq!(req.project, "project-a");
        shell.machines.restart_answers(s.dir.path());
        let live = Presence::Live {
            address: "t7".into(),
        };
        let (presence, outcome) = if success {
            (
                live.clone(),
                Outcome::Confirmed {
                    version: format!("{live:?}"),
                    at: "2026-12-14T15:00:03Z".into(),
                    address: Some("t7".into()),
                    notice: Notice::None,
                },
            )
        } else {
            (
                Presence::Missing,
                Outcome::Refused {
                    reason: "Launcher unavailable".into(),
                },
            )
        };
        shell.machines.coordinator_fixture(presence, Some(outcome));
    });
    s.draw();
}

pub(super) fn example_step() -> docket_core::steps::OwnerStep {
    use docket_core::steps::{OwnerStep, State};
    OwnerStep {
        id: "app-s-1".into(),
        repo: "app".into(),
        ticket: Some("app-1".into()),
        instruction: "Check the exported file".into(),
        then: "Publish the report".into(),
        copy: Some("open report.pdf".into()),
        evidence: vec![],
        result: None,
        asked_by: "t42".into(),
        created: "2026-12-14T14:00:00Z".into(),
        state: State::Open,
        reason: None,
        resolved: None,
        remote_id: None,
        details: None,
    }
}
#[test]
fn far_steps() {
    use docket_core::remote::Outcome;
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 1040.);
        let mut step = example_step();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(s.dir.path());
            shell.machines.fixture("list", vec![]);
        });
        s.draw();
        s.hit("work_mac");
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.step_fixture(None, None);
        });
        s.draw();
        s.hit("Your steps");
        assert!(s.visible("Choose a project on work_mac"));
        s.hit("Project picker");
        s.hit("Choose alpha");
        assert!(s.visible("Update docket on work_mac to see steps"));
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.step_fixture(Some(&step), None);
        });
        s.draw();
        assert_trailing_step_menu(&mut s, &step.id);
        s.row_action(&step.id, "Cannot do");
        assert!(!s.visible("Send reason"));
        let reason = "No access to the export";
        s.shell.update(&mut s.app, |shell, cx| {
            shell.machines.draft_text(cx, Some(reason))
        });
        s.draw();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(s.dir.path());
            shell.machines.fixture("offline", vec![]);
        });
        s.draw();
        assert!(s.visible("Draft kept here") && !s.visible("Send reason"));
        assert_eq!(
            s.shell
                .update(&mut s.app, |shell, cx| shell.machines.draft_text(cx, None)),
            reason
        );
        capture(&mut s, width, "step-draft");
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.step_fixture(Some(&step), None);
        });
        s.draw();
        s.hit("Send reason");
        assert!(s.visible("Sent"));
        capture(&mut s, width, "step-sent");
        let request = s.shell.update(&mut s.app, |shell, _| {
            let request = shell.machines.intent();
            shell.machines.restart_answers(s.dir.path());
            request
        });
        assert!(request.contains("step_cannot_do") && request.contains(reason));
        s.draw();
        assert!(s.visible("Sent, not confirmed") && !s.visible("Send again"));
        s.shell.update(&mut s.app, |shell, _| {
            shell
                .machines
                .step_fixture(Some(&step), Some(Outcome::Absent));
        });
        s.draw();
        capture(&mut s, width, "step-unconfirmed");
        s.hit("Send again");
        s.shell.update(&mut s.app, |shell, _| {
            assert_eq!(shell.machines.intent(), request);
            shell.machines.fixture("offline", vec![]);
            shell.machines.step_fixture(
                Some(&step),
                Some(Outcome::Refused {
                    reason: "Check the step.".into(),
                }),
            );
        });
        s.draw();
        assert!(s.visible("Refused · Check the step."));
        capture(&mut s, width, "step-refused");
        s.hit("Review step");
        step.instruction = "Check both pages of the exported file".into();
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.step_fixture(Some(&step), None);
        });
        s.draw();
        assert!(s.visible("Previously reviewed") && !s.visible("Send reason"));
        capture(&mut s, width, "step-changed");
        s.hit("Review step");
        s.hit("Cancel");
        s.row_action(&step.id, "Done with a result");
        finish_step(s, width, step);
    }
}
fn assert_trailing_step_menu(s: &mut Session, id: &str) {
    let done = s.bounds("Done");
    let more = format!("More actions for {id}");
    let menu = format!("row menu {id}");
    let trigger = s.bounds(&more);
    assert!(done.right() <= trigger.left());
    s.hit(&more);
    assert!(s.bounds(&menu).right() <= trigger.right());
    assert_eq!(s.bounds("Done"), done);
    s.list_key("escape");
    assert!(!s.visible(&menu));
    s.list_key("down");
    assert!(s.visible(&menu));
    s.list_key("escape");
}

fn finish_step(mut s: Session, width: u16, mut step: docket_core::steps::OwnerStep) {
    use docket_core::remote::{self, Notice, Outcome};
    let result = "Both pages look good.";
    s.shell.update(&mut s.app, |shell, cx| {
        shell.machines.draft_text(cx, Some(result))
    });
    s.draw();
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.restart_answers(s.dir.path());
    });
    s.draw();
    s.hit("Done & send");
    let at = "2026-12-14T15:00:03Z";
    s.shell.update(&mut s.app, |shell, _| {
        let req = shell.machines.intent();
        assert!(req.contains("step_done") && req.contains(result));
        shell.machines.fixture("offline", vec![]);
        step.resolved = Some(at.into());
        step.result = Some(result.into());
        step.state = docket_core::steps::State::Done;
        shell.machines.step_fixture(
            Some(&step),
            Some(Outcome::Confirmed {
                at: at.into(),
                version: remote::step_version(&step).unwrap(),
                address: None,
                notice: Notice::Delivered,
            }),
        );
    });
    s.draw();
    assert!(s.visible("history app-s-1") && !s.visible("Done"));
    assert!(s.visible(&format!(
            "Confirmed · {} · Notice delivered",
            at.parse::<jiff::Timestamp>()
                .unwrap()
                .to_zoned(jiff::tz::TimeZone::system())
                .strftime("%F %H:%M")
        )));
    capture(&mut s, width, "step-confirmed");
}
#[test]
fn far_answers() {
    use docket_core::remote::Outcome;
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 1040.);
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
    s.assert_ink("Refused · Check your answer.", |t| t.colors[2]);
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
                        address: None,
                        notice: Notice::Failed
                    }
                )
                .is_empty()
        );
    });
    s.draw();
    assert!(s.visible(&format!(
            "Confirmed · {} · Notice not delivered",
            "2026-12-14T15:00:03Z"
                .parse::<jiff::Timestamp>()
                .unwrap()
                .to_zoned(jiff::tz::TimeZone::system())
                .strftime("%F %H:%M")
        )));
    s.hit(&format!("More actions for {}", q.header.id));
    assert!(s.visible("menu Resend"));
    s.list_key("escape");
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
fn command_and_swipe_history_stay_on_the_remote_machine() {
    let mut s = Session::open();
    s.app
        .update(|cx| cx.set_global(docket_platform::KeyMap::Command));
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.fixture("list", vec![]);
    });
    s.draw();
    s.hit("work_mac");
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.fixture("connected", vec![]);
    });
    s.draw();
    s.hit("Work approvals");
    s.list_key("alt-left");
    assert_eq!(s.state().screen, "Go");
    s.list_key("cmd-[");
    assert_eq!(s.state().screen, "Questions");
    s.list_key("cmd-]");
    assert_eq!(s.state().screen, "Go");
    assert_eq!(s.state().machine, "work_mac");
    // GPUI emits just Navigate down for a three-finger swipe.
    for (direction, screen) in [
        (gpui::NavigationDirection::Back, "Questions"),
        (gpui::NavigationDirection::Forward, "Go"),
    ] {
        s.dispatch(gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
            button: gpui::MouseButton::Navigate(direction),
            click_count: 1,
            ..Default::default()
        }));
        s.draw();
        assert_eq!(s.state().screen, screen);
        assert_eq!(s.state().machine, "work_mac");
    }
    s.swipe(gpui::NavigationDirection::Back);
    assert_eq!(s.state().screen, "Questions");
    s.swipe(gpui::NavigationDirection::Forward);
    assert_eq!(s.state().screen, "Go");
    assert_eq!(s.state().machine, "work_mac");
}

#[test]
fn local_pull_reference() {
    use crate::pulls::tests::{SAMPLE, stub};
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 1040.);
        super::design::charts(s.dir.path());
        let body = "Restore the last selection when the window opens.\n![Chart preview](https://github.com/user-attachments/assets/abc)";
        let data = SAMPLE.replace(
            r#""body":"""#,
            &format!(r#""body":{}"#, serde_json::to_string(body).unwrap()),
        );
        stub(
            s.dir.path(),
            &format!(
                "if [ \"$1\" = api ]; then exec /bin/cat '{}/peak.png'; fi\nprintf '%s' '{data}'",
                s.dir.path().display()
            ),
        );
        s.shell.update(&mut s.app, |shell, _| {
            shell.pulls.path = Some(s.dir.path().into());
        });
        if width == 658 {
            s.hit("Decisions");
        }
        s.hit("Pull requests");
        s.draw();
        let row = s.bounds("pull row");
        s.click(
            (row.left() + gpui::px(12.)).into(),
            (row.top() + gpui::px(12.)).into(),
        );
        s.draw();
        s.draw();
        assert!(s.visible("Chart preview"));
        capture(&mut s, width, "local-pull");
        s.hit("Chart preview");
        assert_eq!(
            s.state().viewer.as_deref(),
            Some("https://github.com/user-attachments/assets/abc")
        );
    }
}

#[test]
fn far_card_alignment_keeps_the_pairing_note_above_actions() {
    let mut s = Session::sized(1198., 1040.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.fixture("list", vec![]);
    });
    s.draw();
    s.hit("work_mac");
    for (blocked, action) in [(false, "Pair windows"), (true, "Send back")] {
        s.shell
            .update(&mut s.app, |shell, _| shell.machines.pull_fixture(blocked));
        s.draw();
        s.hit("Pull requests");
        let note =
            s.bounds("Pair both windows to approve here. You can still approve on work_mac.");
        assert!(
            note.bottom() <= s.bounds(action).top(),
            "note must be above {action}"
        );
    }
}

#[test]
fn far_card_alignment_keeps_backlog_priorities_in_one_column() {
    use std::{fs::File, io::Write as _};

    let mut s = Session::sized(1198., 920.);
    let root = s.dir.path().join("alpha");
    for (id, kind) in [("test-70", "epic"), ("test-71", "task")] {
        let ticket = super::COMPLETE
            .replace("test-1", id)
            .replace("type: task", &format!("type: {kind}"))
            .replace("status: open", "status: deferred");
        File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(ticket.as_bytes())
            .unwrap();
    }
    let repo = docket_core::Repository::load(&root).unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.studio(&repo, &[], "backlog");
    });
    s.draw();
    assert_eq!(
        s.bounds("Bring back epic work:test-70").right(),
        s.bounds("Bring back work:test-71").right()
    );
    assert_eq!(
        s.bounds("priority test-70").right(),
        s.bounds("priority test-71").right()
    );
}

#[test]
fn far_pull_card() {
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 1040.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(s.dir.path());
            shell.machines.fixture("list", vec![]);
        });
        s.draw();
        s.hit("work_mac");
        super::design::charts(s.dir.path());
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.image_fixture.insert(
                "https://github.com/user-attachments/assets/abc".into(),
                std::fs::read(s.dir.path().join("peak.png")).unwrap(),
            );
            shell.machines.pull_fixture(false);
        });
        s.draw();
        s.hit("Pull requests");
        assert!(s.visible("Pair both windows to approve here. You can still approve on work_mac."));
        assert!(s.visible("src/selection.rs   +18 −4"));
        assert!(!s.visible("Approve on work_mac") && !s.visible("Send back"));
        let pair = s.bounds("Pair windows");
        let more = s.bounds("More actions for PR #42");
        assert!(pair.right() <= more.left());
        s.hit("More actions for PR #42");
        assert!(s.visible("Pair both windows to approve here."));
        s.list_key("escape");
        capture(&mut s, width, "pull-details");
        assert!(!s.visible("Load image"));
        s.hit("Chart preview");
        assert!(s.visible("Close"));
        capture(&mut s, width, "pull-image");
        s.hit("Close");
        s.shell
            .update(&mut s.app, |shell, _| shell.machines.pull_fixture(true));
        s.draw();
        capture(&mut s, width, "pull-conflict");
        s.hit("Send back");
        assert!(s.visible("Sent"));
        assert!(!s.visible("Send back"));
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.fixture("offline", vec![]);
        });
        s.draw();
        assert!(s.visible("Sent, not confirmed"));
        assert!(!s.visible("Send again"));
        let intent = s.shell.update(&mut s.app, |shell, _| {
            let m = &mut shell.machines;
            m.restart_answers(s.dir.path());
            m.pull_reply(docket_core::remote::Outcome::Absent);
            m.intent()
        });
        s.draw();
        s.hit("Send again");
        assert_eq!(
            intent,
            s.shell
                .update(&mut s.app, |shell, _| shell.machines.intent())
        );
        let req: docket_core::remote::Request = serde_json::from_str(&intent).unwrap();
        assert_eq!(req.op, "send_back");
        assert_eq!(req.project, "project-a");
    }
}

#[test]
fn machine_switch() {
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 920.);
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
        let picker = s.bounds("Project picker");
        assert!(
            picker.left() >= s.bounds("alpha").right()
                && picker.right() <= gpui::px(f32::from(width))
        );
        assert_eq!(
            picker.top() > s.bounds("Local machine").bottom(),
            width == 658
        );
        assert!(
            s.bounds("alpha")
                .contains(&s.bounds("alpha badge 2").center())
        );
        assert!(s.visible(&q.header.title));
        assert!(s.visible("work_mac · alpha"));
        capture(&mut s, width, "questions");
        assert!(s.visible("Your steps"));
        s.hit("Pull requests");
        s.draw();
        let setup_note = "Pair both windows to approve here. You can still approve on work_mac.";
        assert!(s.visible("#42   Keep the selected project") && s.visible(setup_note));
        assert!(!s.visible("Approve on work_mac"));
        capture(&mut s, width, "pulls");
        s.hit("Work approvals");
        s.hit("Project picker");
        capture(&mut s, width, "picker");
        s.hit("Choose alpha");
        s.draw();
        assert!(s.visible("Awaiting approval") && s.visible("Approved"));
        assert!(
            s.visible("No tickets need approval on work_mac. Questions are on the Questions tab.")
        );
        assert!(s.visible("No approved work on work_mac. Approvals stay on each machine."));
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

#[test]
fn signed_far_approval_destination_card_flows_and_copy() {
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 1040.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(s.dir.path());
            shell.machines.signed_pull_setup("desktop");
        });
        s.draw();
        s.hit("Pull requests");
        // Default production Rule 1 gate is off -> Setup state.
        assert!(s.visible("Pair both windows to approve here. You can still approve on desktop."));
        assert!(!s.visible("Approve on desktop"));

        // Enable verified pairing + signed review (my_mac -> desktop) -> Ready state.
        s.shell.update(&mut s.app, |shell, cx| {
            shell.machines.signed_pull_fixture("desktop", "my_mac");
            cx.notify();
        });
        s.draw();
        assert!(s.visible("Approve on desktop"));
        assert!(s.visible("Paired with desktop"));

        // One click activates -> Busy state with kit busy button & short head check.
        s.hit("Approve on desktop");
        assert!(s.visible("Approving…"));
        assert!(s.visible("Checking a41bc27…"));
        assert!(s.visible("moving edge"));
        assert!(!s.visible("Approve on desktop"));

        // Reduced motion renders static busy edge instead of moving edge.
        s.app.update(|cx| cx.set_reduce_motion(true));
        s.draw();
        assert!(s.visible("static edge"));
        s.app.update(|cx| cx.set_reduce_motion(false));

        // Reply lost on disconnect -> Unknown state with Refresh, never retry.
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.signed_pull_disconnect();
        });
        s.draw();
        assert!(s.visible("Checking whether desktop saved your approval…"));
        assert!(s.visible("Refresh"));
        assert!(!s.visible("Approve on desktop"));

        // Verified receipt arrives -> Receipt replaces the button with provenance.
        s.shell.update(&mut s.app, |shell, _| {
            shell
                .machines
                .signed_pull_outcome(docket_core::remote::Outcome::Confirmed {
                    address: None,
                    at: "2026-12-17T14:32:00Z".into(),
                    version: "rev-1".into(),
                    notice: docket_core::remote::Notice::None,
                });
        });
        s.draw();
        assert!(s.visible("Approved from my_mac · a41bc27 · 14:32 UTC"));
        assert!(!s.visible("Approve on desktop"));
        assert!(!s.visible("Approving…"));
        assert_signed_refusals_and_keyboard(&mut s, width);
    }
}

fn assert_signed_refusals_and_keyboard(s: &mut Session, width: u16) {
    // Test refusal copy: Stale, Expired, Unpaired.
    let refusals = [
        (
            docket_core::remote::Outcome::Changed {
                reason: "Version changed".into(),
            },
            "Version changed on desktop. Refresh and review the new version.",
        ),
        (
            docket_core::remote::Outcome::Refused {
                reason: "Request expired. Refresh and approve again.".into(),
            },
            "Request expired. Refresh and approve again.",
        ),
        (
            docket_core::remote::Outcome::Refused {
                reason: "Pairing ended.".into(),
            },
            "Pairing ended. Pair both windows again or approve on desktop.",
        ),
    ];
    for (outcome, expected) in refusals {
        s.shell.update(&mut s.app, |shell, cx| {
            shell.machines.signed_pull_reset();
            shell.machines.signed_pull_fixture("desktop", "my_mac");
            cx.notify();
        });
        s.draw();
        s.hit("Approve on desktop");
        s.shell.update(&mut s.app, |shell, cx| {
            shell.machines.signed_pull_outcome(outcome);
            cx.notify();
        });
        s.draw();
        assert!(
            s.visible(expected) && !s.visible("Approve on desktop"),
            "missing: {expected}"
        );
    }

    // Verify keyboard Tab reaches the Ready Destination button and Enter activates it.
    s.shell.update(&mut s.app, |shell, cx| {
        shell.machines.signed_pull_reset();
        shell.machines.signed_pull_fixture("desktop", "my_mac");
        cx.notify();
    });
    s.draw();
    let mut focused = false;
    for _ in 0..40 {
        s.list_key("tab");
        s.draw();
        if s.app
            .update_window(s.handle.into(), |_, w, _| {
                w.context_stack().iter().any(|c| c.contains("FarApprove"))
            })
            .unwrap()
        {
            focused = true;
            break;
        }
    }
    assert!(
        focused,
        "keyboard Tab must focus Approve on desktop at width {width}"
    );
    super::kit::key(s, "enter");
    assert!(
        s.visible("Approving…"),
        "Enter must activate Approve on desktop at width {width}"
    );
}

#[test]
fn far_pull_card_opens_github() {
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 1040.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.machines.restart_answers(s.dir.path());
            shell.machines.fixture("list", vec![]);
        });
        s.draw();
        s.hit("work_mac");
        s.shell
            .update(&mut s.app, |shell, _| shell.machines.pull_fixture(false));
        s.draw();
        s.hit("Pull requests");
        s.draw();
        assert!(s.visible("Open on GitHub ↗"));
        s.hit("Open on GitHub ↗");
        // The far machines view returns its own state without recorded_open,
        // so read the opener's record from the shell.
        let opened = s
            .shell
            .update(&mut s.app, |shell, _| shell.evidence.recorded.clone());
        assert_eq!(
            opened.as_deref(),
            Some("https://github.com/demo/alpha/pull/42")
        );
    }
}

#[test]
fn far_pull_card_shots() {
    let Some(dir) = std::env::var_os("DOCKET_FAR_PULL_SHOTS") else {
        return;
    };
    let suffix =
        std::env::var("DOCKET_FAR_PULL_SHOT_SUFFIX").unwrap_or_else(|_| "after".to_owned());
    for width in [1198_u16, 658] {
        for (theme_name, appearance) in [
            ("dark", docket_platform::Appearance::Dark),
            ("light", docket_platform::Appearance::Light),
        ] {
            let mut s = Session::sized(f32::from(width), 1040.);
            s.shell.update(&mut s.app, |shell, _| {
                shell.machines.restart_answers(s.dir.path());
                shell.machines.fixture("list", vec![]);
            });
            s.draw();
            s.hit("work_mac");
            s.shell.update(&mut s.app, |shell, _| {
                shell.machines.pull_fixture(false);
                if let Some(model) = shell.model.as_mut() {
                    model.theme = crate::theme::Theme::default()
                        .resolve(Some(appearance))
                        .pinned();
                }
            });
            s.draw();
            s.hit("Pull requests");
            s.draw();
            s.save_offscreen_fixture(&dir, &format!("far-pull-{width}-{theme_name}-{suffix}"));
        }
    }
}
