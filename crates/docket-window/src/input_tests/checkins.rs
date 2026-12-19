use super::*;
use crate::theme::Theme;
use docket_core::checkins::{CheckinReport, ErrorCode, InstallReceipt, Registry, Stage};
use docket_platform::Appearance::{Dark, Light};
use jiff::Timestamp;
use std::path::PathBuf;

const COMPLETE_TICKET: &str = include_str!("../../../docket-core/tests/fixtures/canonical.ticket");
const OLD_SHA: &str = "8f3c2a1000000000000000000000000000000001";
const NEW_SHA: &str = "c7e4a92000000000000000000000000000000002";
const ENROLL_CEDAR: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ENROLL_BIRCH: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const NOW_STR: &str = "2026-12-17T20:00:00Z";

fn now_ts() -> Timestamp {
    NOW_STR.parse().expect("ts")
}

fn report(
    alias: &str,
    attempt_id: &str,
    generation: u64,
    stage: Stage,
    error_code: Option<ErrorCode>,
    window_open: bool,
    observed_at: &str,
) -> CheckinReport {
    let enrollment_id = if alias == "birch-mac" {
        ENROLL_BIRCH
    } else {
        ENROLL_CEDAR
    };
    CheckinReport {
        version: 1,
        alias: alias.into(),
        enrollment_id: enrollment_id.into(),
        attempt_id: attempt_id.into(),
        generation,
        target_sha: NEW_SHA.into(),
        running_sha: if stage == Stage::Current {
            NEW_SHA.into()
        } else {
            OLD_SHA.into()
        },
        observed_at: observed_at.into(),
        window_open,
        stage,
        error_code,
    }
}

fn desktop_receipt() -> InstallReceipt {
    InstallReceipt {
        version: 1,
        generation: 15,
        source_sha: NEW_SHA.into(),
    }
}

fn apply_all(reports: &[CheckinReport]) -> Registry {
    let mut reg = Registry::default();
    for item in reports {
        reg.apply(item).expect("valid fixture report");
    }
    reg
}

fn current_pair() -> Registry {
    apply_all(&[
        report(
            "cedar-mac",
            "c-1",
            15,
            Stage::Current,
            None,
            true,
            "2026-12-17T19:58:00Z",
        ),
        report(
            "birch-mac",
            "b-1",
            15,
            Stage::Current,
            None,
            false,
            "2026-12-17T19:56:00Z",
        ),
    ])
}

fn updating_pair() -> Registry {
    apply_all(&[
        report(
            "cedar-mac",
            "c-1",
            15,
            Stage::Building,
            None,
            true,
            "2026-12-17T19:59:00Z",
        ),
        report(
            "birch-mac",
            "b-1",
            15,
            Stage::Ready,
            None,
            true,
            "2026-12-17T19:57:00Z",
        ),
    ])
}

fn failed_registry() -> Registry {
    apply_all(&[
        report(
            "cedar-mac",
            "c-1",
            15,
            Stage::Current,
            None,
            true,
            "2026-12-17T19:58:00Z",
        ),
        report(
            "birch-mac",
            "b-1",
            15,
            Stage::Failed,
            Some(ErrorCode::Build),
            true,
            "2026-12-17T19:59:00Z",
        ),
    ])
}

fn delayed_failure_pair() -> Registry {
    apply_all(&[
        report(
            "cedar-mac",
            "c-1",
            15,
            Stage::Current,
            None,
            false,
            "2026-12-17T19:57:00Z",
        ),
        report(
            "birch-mac",
            "b-2",
            15,
            Stage::Current,
            None,
            true,
            "2026-12-17T19:58:00Z",
        ),
        report(
            "birch-mac",
            "b-1",
            14,
            Stage::Failed,
            Some(ErrorCode::Build),
            true,
            "2026-12-17T19:59:00Z",
        ),
    ])
}

fn stale_pair() -> Registry {
    apply_all(&[
        report(
            "cedar-mac",
            "c-1",
            15,
            Stage::Current,
            None,
            true,
            "2026-12-17T19:58:00Z",
        ),
        report(
            "birch-mac",
            "b-1",
            15,
            Stage::Building,
            None,
            true,
            "2026-12-17T19:13:00Z",
        ),
    ])
}

fn configure_checkins(s: &mut Session, registry: Result<Registry, String>, open: bool) {
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().expect("loaded");
        model.checkins.registry = registry;
        model.checkins.receipt = Some(desktop_receipt());
        shell.checkins.now = Some(now_ts());
        if open && !shell.checkins.open() {
            shell.checkins.force_open();
        } else if !open {
            shell.checkins.close();
        }
        cx.notify();
    });
    s.draw();
}

#[test]
fn footer_trigger_toggles_popover_mutually_excludes_limits_and_dismisses_on_escape_and_outside_click()
 {
    let mut s = Session::sized(1198., 810.);
    configure_checkins(&mut s, Ok(failed_registry()), false);

    assert!(s.visible("Check-ins: 1 failed"));
    assert!(!s.visible("checkins popover"));

    s.hit("Check-ins: 1 failed");
    assert!(s.visible("checkins popover"));
    assert!(s.visible("birch-mac"));
    assert!(s.visible("cedar-mac"));
    assert!(s.visible("Update failed: build. Still on 8f3c2a1. Retrying."));
    assert!(!s.visible("Retry"));
    assert!(!s.visible("Relaunch"));

    let inside = s.bounds("checkins popover").center();
    s.press(inside.x.into(), inside.y.into());
    s.release(inside.x.into(), inside.y.into());
    assert!(s.visible("checkins popover"));

    // A press outside an open menu only closes it; the control behind is not used.
    s.hit("Set build limit");
    assert!(!s.visible("checkins popover"));
    assert!(!s.visible("Global-+"));
    s.hit("Set build limit");
    assert!(s.visible("Global-+"));

    s.hit("Check-ins: 1 failed");
    assert!(!s.visible("Global-+"));
    assert!(!s.visible("checkins popover"));
    s.hit("Check-ins: 1 failed");
    assert!(s.visible("checkins popover"));
    assert!(!s.visible("Global-+"));

    kit::key(&mut s, "escape");
    assert!(!s.visible("checkins popover"));
    assert!(
        s.shell
            .update(&mut s.app, |shell, _| { shell.checkins.has_focus_handle() })
    );
    let focused = s
        .app
        .update_window(s.handle.into(), |_, window, cx| {
            s.shell.read(cx).checkins.trigger_focused(window)
        })
        .expect("window");
    assert!(focused);

    kit::key(&mut s, "enter");
    assert!(s.visible("checkins popover"));

    let outside = point(px(40.), px(200.));
    s.press(outside.x.into(), outside.y.into());
    s.release(outside.x.into(), outside.y.into());
    assert!(!s.visible("checkins popover"));
}

#[test]
fn unreadable_registry_shows_notice_and_never_claims_zero_enrolled() {
    let mut s = Session::sized(1198., 810.);
    configure_checkins(
        &mut s,
        Err("Could not read machine check-ins.".into()),
        false,
    );
    assert!(!s.visible("Check-ins: 0 enrolled"));
    assert!(s.visible("Check-ins: unavailable"));
    s.hit("Check-ins: unavailable");
    assert!(s.visible("Could not read machine check-ins."));
    assert!(!s.visible("No enrolled machines yet."));
}

#[test]
fn large_fleet_caps_popover_list_height_with_scroll() {
    let mut reports = Vec::new();
    for i in 1_u8..=8 {
        reports.push(report(
            &format!("mac-{i:02}"),
            &format!("att-{i}"),
            15,
            Stage::Current,
            None,
            true,
            "2026-12-17T19:58:00Z",
        ));
    }
    let mut s = Session::sized(1198., 810.);
    configure_checkins(&mut s, Ok(apply_all(&reports)), true);
    assert!(s.visible("Check-ins: 8 current"));
    let list = s.bounds("checkins list");
    assert!(list.size.height <= px(320.), "{list:?}");
    let popover = s.bounds("checkins popover");
    assert!(popover.top() >= px(0.), "{popover:?}");
    assert!(
        popover.bottom() <= s.bounds("footer panel").top(),
        "{popover:?}"
    );
}

#[test]
fn narrow_658_footer_fits_checkins_trigger_without_clipping() {
    let mut s = Session::sized(658., 810.);
    configure_checkins(&mut s, Ok(failed_registry()), false);
    let panel = s.bounds("footer panel");
    let trigger = s.bounds("1 failed");
    let builds = s.bounds("build indicator");
    assert!(trigger.left() >= panel.left(), "{trigger:?} {panel:?}");
    assert!(trigger.right() <= builds.left(), "{trigger:?} {builds:?}");
    assert!(builds.right() <= panel.right(), "{builds:?} {panel:?}");
    assert!(trigger.top() >= panel.top() && trigger.bottom() <= panel.bottom());
}

fn seed_tickets(dir: &std::path::Path) {
    let write = |id: &str, text: String| {
        fs::File::create_new(dir.join(format!("{id}.md")))
            .expect("ticket")
            .write_all(text.replace("test-1", id).as_bytes())
            .expect("write");
    };
    for (epic, title, tasks) in [
        (
            1,
            "Station signal timing",
            [
                "Check platform display refresh interval",
                "Verify amber hold before track switch",
                "Log timetable sync drift on startup",
            ],
        ),
        (
            2,
            "Yard maintenance schedule",
            [
                "Track evening inspection window",
                "Group overdue brake checks by depot",
                "Record sign-off from night dispatcher",
            ],
        ),
    ] {
        let parent = format!("rail-{epic}");
        write(
            &parent,
            COMPLETE_TICKET
                .replace("type: task", "type: epic")
                .replace("Read me", title),
        );
        for (i, task) in (1..).zip(tasks) {
            write(
                &format!("{parent}.{i}"),
                COMPLETE_TICKET
                    .replace("parent: null", &format!("parent: {parent}"))
                    .replace("Read me", task),
            );
        }
    }
}

fn capture_session(width: f32, appearance: docket_platform::Appearance) -> Session {
    let mut s = Session::sized(width, 810.);
    s.ask_named(
        None,
        "docs/winter-timetable.md",
        "Publish the winter timetable?",
        "test-1.1",
        "Yes",
    );
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().expect("loaded");
        model.theme = Theme::default().resolve(Some(appearance));
        model.limits.global = Some(3);
        let sample = model
            .questions
            .remove(&s.dir.path().join("alpha"))
            .expect("sample");
        model.repos.clear();
        for (name, count) in [("rail", 2), ("atlas", 1), ("loom", 3)] {
            let root = s.dir.path().join(name);
            let dir = root.join("tickets");
            fs::create_dir_all(&dir).expect("tickets");
            assert!(
                std::process::Command::new("git")
                    .args(["init", "-q"])
                    .current_dir(&root)
                    .status()
                    .expect("git")
                    .success()
            );
            if name == "rail" {
                seed_tickets(&dir);
            }
            model.add_repo(docket_core::Repository::load(&root).expect("load"));
            model
                .questions
                .insert(root, sample.iter().cycle().take(count).cloned().collect());
        }
        shell.builds = Some(vec!["rail-1.1".into()]);
        shell.repo = 0;
        shell.selected = Some("rail-1.1".into());
        cx.notify();
    });
    s.draw();
    s
}

fn save_shot(s: &mut Session, path: &std::path::Path) {
    s.draw();
    let (reply, png) = s.shell.update(&mut s.app, |shell, _| {
        shell.scale = 1.;
        shell.request(Request::Shot)
    });
    assert!(matches!(reply, docket_wire::Reply::Shot(_)));
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    if path.exists() {
        fs::remove_file(path).expect("replace");
    }
    docket_platform::save_capture(path, &png).expect("save");
}

#[test]
fn checkins_captures() {
    let temp = std::env::var_os("CHECKINS_OUT")
        .is_none()
        .then(|| tempfile::tempdir().expect("temp"));
    let out = std::env::var_os("CHECKINS_OUT").map_or_else(
        || temp.as_ref().expect("temp").path().to_path_buf(),
        PathBuf::from,
    );
    let stage = std::env::var("CHECKINS_STAGE").unwrap_or_else(|_| "after".into());
    for (change, width, appearance, open, registry) in [
        ("all-current", 1198., Dark, true, current_pair()),
        ("updating", 658., Light, true, updating_pair()),
        ("failed", 1198., Dark, true, failed_registry()),
        (
            "delayed-failure",
            1198.,
            Light,
            true,
            delayed_failure_pair(),
        ),
        ("missed-checkin", 658., Dark, true, stale_pair()),
        ("none-enrolled", 658., Light, true, Registry::default()),
        ("closed-failed", 658., Dark, false, failed_registry()),
    ] {
        let mut s = capture_session(width, appearance);
        configure_checkins(&mut s, Ok(registry), open);
        save_shot(&mut s, &out.join(format!("{change}-{stage}.png")));
    }
}

#[test]
fn checkins_outside_click_closes_without_acting_on_the_card_behind() {
    let mut s = Session::sized(1198., 810.);
    configure_checkins(&mut s, Ok(failed_registry()), false);
    s.hit("Check-ins: 1 failed");
    assert!(s.visible("checkins popover"));
    assert_eq!(s.state().selection, None);
    s.hit("test-1.1");
    assert!(!s.visible("checkins popover"));
    assert_eq!(s.state().selection, None);
}
