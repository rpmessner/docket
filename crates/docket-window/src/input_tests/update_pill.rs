use super::*;
use crate::update::{Observed, RelaunchSession, State as PillState};
use std::path::PathBuf;

const REV_NEW: &str = "2222222222222222222222222222222222222222";
const CANDIDATE: &str = "build-0123456789abcdef0123456789abcdef";
const READY_AT: u64 = 1_700_000_000;
const DAY: u64 = 86_400;

const LIGHT_THEME: &str = "background='#ffffff'\nforeground='#202030'\nlighter_background='#eeeeff'\nselection='#ddddee'\nlight_foreground='#454555'\naccent='#2154aa'\nyellow='#865000'\nred='#ad2350'\ngreen='#006644'\nblue='#334488'";

fn write_text(path: &std::path::Path, text: &str) {
    fs::File::create(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn write_staged_ready(root: &std::path::Path, revision: &str, ready_since: u64) {
    let folder = root.join(CANDIDATE);
    fs::create_dir_all(&folder).unwrap();
    let receipt =
        format!(r#"{{"target":{{"generation":2,"revision":"{revision}"}},"files":{{}}}}"#);
    write_text(&folder.join("receipt.json"), &receipt);
    let status = format!(
        r#"{{"version":1,"state":"Scheduled","status":"ready","candidate":"{CANDIDATE}","generation":2,"revision":"{revision}","ready_since":{ready_since}}}"#
    );
    write_text(&root.join("schedule-status.json"), &status);
}

fn write_failed_status(root: &std::path::Path, stage: &str) {
    let status = format!(
        r#"{{"version":1,"state":"Scheduled","status":"retry","failure_stage":"{stage}"}}"#
    );
    write_text(&root.join("schedule-status.json"), &status);
}

fn write_current_status(root: &std::path::Path) {
    write_text(
        &root.join("schedule-status.json"),
        r#"{"version":1,"state":"Scheduled","status":"current"}"#,
    );
}

fn make_rail_fixture(width: f32, light: bool) -> Session {
    let mut s = Session::sized(width, 810.);
    let (repo, _) = machines::studio::seed(&s, "board");
    s.shell.update(&mut s.app, |shell, _| {
        let mut model = Model::default();
        model.add_repo(repo);
        if light {
            model.theme = crate::theme::Theme::parse(LIGHT_THEME);
        }
        shell.model = Some(model);
        shell.desk.layout = crate::desk::State::Focused;
    });
    s
}

fn pill_state(s: &Session) -> PillState {
    s.shell.read_with(&s.app, |shell, _| shell.update.state)
}

fn relaunch_calls(s: &Session) -> usize {
    s.shell
        .read_with(&s.app, |shell, _| shell.update.relaunch_calls)
}

fn refresh_at(s: &mut Session, now: u64) {
    s.shell.update(&mut s.app, |shell, cx| {
        shell.update.now_override = Some(now);
        shell.refresh_update_status(cx);
    });
    s.draw();
}

#[test]
fn pill_renders_all_states_from_updater_status_and_clicks_relaunch() {
    let mut s = make_rail_fixture(1198., false);
    let updater_root = tempfile::tempdir().unwrap();
    s.shell.update(&mut s.app, |shell, cx| {
        shell.update.root = Some(updater_root.path().to_owned());
        shell.update.now_override = Some(READY_AT + DAY);
        shell.update.relaunch_result = Some(Ok(()));
        shell.refresh_update_status(cx);
    });
    s.draw();
    assert_eq!(pill_state(&s), PillState::None);
    assert!(!s.visible("Relaunch to update"));
    let shot_before = s
        .shell
        .update(&mut s.app, |shell, _| shell.request(Request::Shot).1);

    // Fresh (< 2 days): quiet green outline pill beside Local.
    write_staged_ready(updater_root.path(), REV_NEW, READY_AT);
    refresh_at(&mut s, READY_AT + DAY);
    let shot_fresh = s
        .shell
        .update(&mut s.app, |shell, _| shell.request(Request::Shot).1);
    assert_ne!(
        shot_before, shot_fresh,
        "Request::Shot must render the visible update pill"
    );
    assert_eq!(pill_state(&s), PillState::Fresh);
    assert!(s.visible("Relaunch to update"));
    let local = s.bounds("Local decisions");
    let pill = s.bounds("Relaunch to update");
    let picker = s.bounds("Project picker");
    assert!(pill.left() >= local.right());
    assert!(pill.right() <= picker.left());

    // Aged (5 days) and Urgent (8 days).
    refresh_at(&mut s, READY_AT + 5 * DAY);
    assert_eq!(pill_state(&s), PillState::Aged);
    assert!(s.visible("Ready for 5 days · Relaunch to update"));

    refresh_at(&mut s, READY_AT + 8 * DAY);
    assert_eq!(pill_state(&s), PillState::Urgent);
    assert!(s.visible("Ready for 8 days · Relaunch to update"));

    // Owner click hands off once and enters Relaunching; second click or stale poll is ignored.
    s.hit("Ready for 8 days · Relaunch to update");
    s.draw();
    assert_eq!(pill_state(&s), PillState::Relaunching);
    assert_eq!(relaunch_calls(&s), 1);
    assert!(s.visible("Relaunching…"));

    s.hit("Relaunching…");
    refresh_at(&mut s, READY_AT + 8 * DAY);
    assert_eq!(pill_state(&s), PillState::Relaunching);
    assert_eq!(relaunch_calls(&s), 1);

    // Once updater reports current, the indicator disappears.
    write_current_status(updater_root.path());
    refresh_at(&mut s, READY_AT + 8 * DAY);
    assert_eq!(pill_state(&s), PillState::None);
    assert!(!s.visible("Relaunching…"));
    assert!(!s.visible("Relaunch to update"));
}

#[test]
fn saving_blocks_relaunch_and_returns_to_ready_without_auto_relaunch() {
    let mut s = make_rail_fixture(658., true);
    let updater_root = tempfile::tempdir().unwrap();
    write_staged_ready(updater_root.path(), REV_NEW, READY_AT);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.update.root = Some(updater_root.path().to_owned());
        shell.update.now_override = Some(READY_AT + 5 * DAY);
        shell.update.relaunch_result = Some(Ok(()));
        shell.update.saving_override = true;
        shell.refresh_update_status(cx);
    });
    s.draw();
    assert!(s.visible("Ready for 5 days · Relaunch to update"));

    // Clicking while a write is in flight enters Saving and never relaunches.
    s.hit("Ready for 5 days · Relaunch to update");
    s.draw();
    assert_eq!(pill_state(&s), PillState::Saving);
    assert_eq!(relaunch_calls(&s), 0);
    assert!(s.visible("Can’t relaunch · Saving draft…"));

    // Polling while still saving keeps Saving.
    refresh_at(&mut s, READY_AT + 5 * DAY);
    assert_eq!(pill_state(&s), PillState::Saving);

    // Finishing the write restores Ready (Aged) and waits for a new click.
    s.shell.update(&mut s.app, |shell, cx| {
        shell.update.saving_override = false;
        cx.notify();
    });
    s.draw();
    assert_eq!(pill_state(&s), PillState::Aged);
    assert_eq!(relaunch_calls(&s), 0);
    assert!(s.visible("Ready for 5 days · Relaunch to update"));

    // A fresh click now relaunches.
    s.hit("Ready for 5 days · Relaunch to update");
    s.draw();
    assert_eq!(pill_state(&s), PillState::Relaunching);
    assert_eq!(relaunch_calls(&s), 1);
}

#[test]
fn failed_state_offers_no_relaunch_and_relaunch_error_clears_session() {
    let mut s = make_rail_fixture(658., false);
    let updater_root = tempfile::tempdir().unwrap();
    let journal_dir = tempfile::tempdir().unwrap();
    write_failed_status(updater_root.path(), "build");
    s.shell.update(&mut s.app, |shell, cx| {
        shell.journal = Some(Journal(journal_dir.path().to_owned()));
        shell.update.root = Some(updater_root.path().to_owned());
        shell.update.relaunch_result = Some(Err("handoff failed".into()));
        shell.refresh_update_status(cx);
    });
    s.draw();
    assert_eq!(pill_state(&s), PillState::Failed);
    assert!(s.visible("Update build failed · Retrying"));

    // Clicking the failure notice does nothing.
    s.hit("Update build failed · Retrying");
    s.draw();
    assert_eq!(relaunch_calls(&s), 0);
    assert_eq!(pill_state(&s), PillState::Failed);

    // When a later build succeeds and relaunch handoff fails, enter Failed and remove the session file.
    write_staged_ready(updater_root.path(), REV_NEW, READY_AT);
    refresh_at(&mut s, READY_AT + DAY);
    s.hit("Relaunch to update");
    s.draw();
    assert_eq!(relaunch_calls(&s), 1);
    assert_eq!(pill_state(&s), PillState::Failed);
    assert!(s.visible("Update relaunch failed · Retrying"));
    assert!(!journal_dir.path().join("relaunch-session.json").exists());
}

#[test]
fn keyboard_activation_crowded_machine_bar_and_far_machine_screen() {
    let mut s = make_rail_fixture(1198., false);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.machines.strip_fixture(&["desktop", "work-mac"]);
        shell.update.relaunch_result = Some(Ok(()));
        shell.update.now_override = Some(READY_AT + 5 * DAY);
        shell.update.apply(
            Observed::Ready {
                revision: REV_NEW.into(),
                ready_since: READY_AT,
            },
            READY_AT + 5 * DAY,
            false,
        );
        cx.notify();
    });
    s.draw();

    // Even with multiple machines and the 5-day pill, pill stays in bounds without colliding with Projects.
    let pill = s.bounds("Ready for 5 days · Relaunch to update");
    let picker = s.bounds("Project picker");
    assert!(
        pill.right() <= picker.left(),
        "pill should reserve room before Projects: pill={pill:?} picker={picker:?}"
    );
    assert!(
        picker.right() <= px(1198.),
        "Projects button stays inside window: picker={picker:?}"
    );

    // On a far machine screen, the update pill stays visible and state().source_sha matches build SHA.
    s.shell.update(&mut s.app, |shell, cx| {
        shell.machines.selected = Some("desktop".into());
        cx.notify();
    });
    s.draw();
    assert!(s.visible("Ready for 5 days · Relaunch to update"));
    assert_eq!(
        s.state().source_sha.as_deref(),
        docket_wire::SOURCE_SHA,
        "far machine WindowState must report source_sha for relaunch verification"
    );

    // Keyboard activation on the focused pill triggers relaunch.
    for _ in 0..30 {
        s.list_key("tab");
        s.draw();
        let has_focus = s
            .app
            .update_window(s.handle.into(), |_, w, cx| w.focused(cx).is_some())
            .unwrap();
        if has_focus {
            s.dispatch(PlatformInput::KeyDown(gpui::KeyDownEvent {
                keystroke: gpui::Keystroke::parse("enter").unwrap(),
                is_held: false,
                prefer_character_input: false,
            }));
            s.draw();
            if relaunch_calls(&s) == 1 {
                break;
            }
        }
    }
    assert_eq!(
        relaunch_calls(&s),
        1,
        "Tab + Enter should activate the focused update pill"
    );
    assert_eq!(pill_state(&s), PillState::Relaunching);
}

fn seed_beta_repo(dir: &std::path::Path) -> (PathBuf, docket_core::Repository, String) {
    let beta_root = dir.join("beta");
    fs::create_dir_all(beta_root.join("tickets")).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&beta_root)
            .status()
            .unwrap()
            .success()
    );
    write_text(&beta_root.join("docket.toml"), "prefix='beta'\n");
    write_text(
        &beta_root.join("tickets/beta-1.md"),
        &COMPLETE
            .replace("test-1", "beta-1")
            .replace("Read me", "Beta task"),
    );
    let beta_repo = docket_core::Repository::load(&beta_root).unwrap();
    let beta_qs = docket_core::question::Questions::open(&beta_root).unwrap();
    let q_beta = beta_qs
        .create(docket_core::question::Draft {
            ticket: Some("beta-1".into()),
            pull: None,
            kind: docket_core::question::Kind::Confirm,
            title: "Beta question?".into(),
            ask: "Need your decision.".into(),
            recommendation: Some("Yes".into()),
            options: Vec::new(),
            evidence: Vec::new(),
            asked_by: None,
        })
        .unwrap()
        .header
        .id;
    (beta_root, beta_repo, q_beta)
}

#[test]
fn relaunch_saves_and_restores_window_selection_and_drafts() {
    let journal_dir = tempfile::tempdir().unwrap();
    let mut s1 = Session::sized(1198., 810.);
    let (_, q_alpha) = s1.ask(None);
    let alpha_root = s1.dir.path().join("alpha");
    let (beta_root, beta_repo, q_beta) = seed_beta_repo(s1.dir.path());
    let beta_list = docket_core::question::Questions::open(&beta_root)
        .unwrap()
        .list()
        .unwrap();

    // Seed drafts in alpha and beta, select beta + ticket + question, then click relaunch.
    s1.shell.update(&mut s1.app, |shell, cx| {
        shell.journal = Some(Journal(journal_dir.path().to_owned()));
        let t = shell
            .model
            .as_ref()
            .map_or_else(crate::theme::Theme::default, |m| m.theme);
        shell.inbox.editors.insert(
            q_alpha.clone(),
            cx.new(|cx| crate::editor::Editor::draft(t, "alpha unsent answer".into(), cx)),
        );
        let model = shell.model.as_mut().unwrap();
        model.add_repo(beta_repo);
        model.questions.insert(beta_root.clone(), beta_list.clone());
        shell.change_repo(1);
        shell.inbox.editors.insert(
            q_beta.clone(),
            cx.new(|cx| crate::editor::Editor::draft(t, "beta unsent answer".into(), cx)),
        );
        shell.selected = Some("beta-1".into());
        shell.desk.question = Some(q_beta.clone());
        shell.update.relaunch_result = Some(Ok(()));
        shell.update.apply(
            Observed::Ready {
                revision: REV_NEW.into(),
                ready_since: READY_AT,
            },
            READY_AT + DAY,
            false,
        );
        cx.notify();
    });
    s1.draw();
    s1.hit("Relaunch to update");
    s1.draw();
    assert_eq!(relaunch_calls(&s1), 1);

    // A fresh Shell launched with the same journal consumes and restores the session and both drafts.
    let taken = RelaunchSession::take(Some(&Journal(journal_dir.path().to_owned()))).unwrap();
    assert!(!journal_dir.path().join("relaunch-session.json").exists());
    assert_eq!(taken.repo.as_ref(), Some(&beta_root));

    let mut s2 = Session::sized(1198., 810.);
    let alpha_repo = docket_core::Repository::load(&alpha_root).unwrap();
    let beta_repo = docket_core::Repository::load(&beta_root).unwrap();
    let alpha_list = docket_core::question::Questions::open(&alpha_root)
        .unwrap()
        .list()
        .unwrap();
    s2.shell.update(&mut s2.app, |shell, cx| {
        let mut model = Model::default();
        model.add_repo(alpha_repo);
        model.add_repo(beta_repo);
        model.questions.insert(alpha_root.clone(), alpha_list);
        model.questions.insert(beta_root.clone(), beta_list);
        shell.model = Some(model);
        shell.pending_session = Some(taken);
        shell.restore_relaunch_session(cx);
    });
    s2.draw();
    s2.shell.read_with(&s2.app, |shell, cx| {
        assert_eq!(shell.repo, 1);
        assert_eq!(shell.selected.as_deref(), Some("beta-1"));
        assert_eq!(shell.desk.question.as_deref(), Some(q_beta.as_str()));
        assert_eq!(
            shell
                .inbox
                .editors
                .get(&q_beta)
                .map(|e| e.read(cx).text.as_str()),
            Some("beta unsent answer")
        );
        assert_eq!(
            shell
                .inboxes
                .get(&alpha_root)
                .and_then(|i| i.editors.get(&q_alpha))
                .map(|e| e.read(cx).text.as_str()),
            Some("alpha unsent answer")
        );
    });
}

#[test]
fn capture_update_pill_evidence() {
    let out = std::env::var_os("DOCKET_UPDATE_PILL_SHOTS").map(PathBuf::from);
    if let Some(dir) = &out {
        fs::create_dir_all(dir).unwrap();
    }
    let cases: &[(&str, f32, bool, &str)] = &[
        ("fresh", 1198., false, "Relaunch to update"),
        (
            "aged-wide",
            1198.,
            false,
            "Ready for 5 days · Relaunch to update",
        ),
        ("fresh-narrow", 658., true, "Relaunch to update"),
        ("aged", 658., true, "Ready for 5 days · Relaunch to update"),
        ("relaunching", 1198., true, "Relaunching…"),
        ("failed", 658., false, "Update build failed · Retrying"),
        ("saving", 658., true, "Can’t relaunch · Saving draft…"),
    ];
    for &(name, width, light, expected_label) in cases {
        let mut s = make_rail_fixture(width, light);
        let updater_root = tempfile::tempdir().unwrap();
        s.shell.update(&mut s.app, |shell, _| {
            shell.update.root = Some(updater_root.path().to_owned());
            shell.update.relaunch_result = Some(Ok(()));
        });
        s.draw();
        assert!(!s.visible(expected_label), "{name} before should hide pill");
        if let Some(dir) = &out {
            machines::studio::capture(&mut s, &dir.join(format!("before-{name}.png")));
        }

        match name {
            "fresh" | "fresh-narrow" => {
                write_staged_ready(updater_root.path(), REV_NEW, READY_AT);
                refresh_at(&mut s, READY_AT + DAY);
            }
            "aged-wide" | "aged" => {
                write_staged_ready(updater_root.path(), REV_NEW, READY_AT);
                refresh_at(&mut s, READY_AT + 5 * DAY);
            }
            "relaunching" => {
                write_staged_ready(updater_root.path(), REV_NEW, READY_AT);
                refresh_at(&mut s, READY_AT + DAY);
                s.hit("Relaunch to update");
                s.draw();
            }
            "failed" => {
                write_failed_status(updater_root.path(), "build");
                refresh_at(&mut s, READY_AT + DAY);
            }
            "saving" => {
                write_staged_ready(updater_root.path(), REV_NEW, READY_AT);
                s.shell.update(&mut s.app, |shell, _| {
                    shell.update.saving_override = true;
                });
                refresh_at(&mut s, READY_AT + 5 * DAY);
                s.hit("Ready for 5 days · Relaunch to update");
                s.draw();
            }
            _ => panic!("unknown case {name}"),
        }
        assert!(
            s.visible(expected_label),
            "{name} after should show {expected_label}"
        );
        let local = s.bounds("Local decisions");
        let pill = s.bounds(expected_label);
        let picker = s.bounds("Project picker");
        assert!(pill.left() >= local.right());
        assert!(pill.right() <= px(width));
        assert!(picker.right() <= px(width));
        if let Some(dir) = &out {
            machines::studio::capture(&mut s, &dir.join(format!("after-{name}.png")));
        }
    }
}
