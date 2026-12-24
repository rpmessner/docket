//! A timed-out answer notice is kept apart from a refused one (docket-1ph.16).
use super::{Session, coordinator_at, isolated_case, messages, reload_override, stub};
use docket_core::question::delivery::DeliveryError;
use docket_wire::{Action, Reply, Request, Response};

const TITLE: &str = "Default map layer";
const TERMINAL: &str = "docket-chat (t28)";

fn isolated(test: &str) -> bool {
    isolated_case(test, &format!("input_tests::wake::timeout::{test}"))
}

/// An answered question whose notice came back as `outcome`; History is open.
fn answered(
    test: &str,
    width: f32,
    outcome: fn() -> DeliveryError,
) -> Option<(Session, std::path::PathBuf, String)> {
    if !isolated(test) {
        return None;
    }
    let mut s = Session::sized(width, 720.);
    stub(s.dir.path(), "echo '[]'");
    let root = s.dir.path().join("alpha");
    let (_, id) = s.ask_named(None, "test-1.1", TITLE, "test-1.1", "Terrain");
    reload_override(&mut s);
    s.shell.update(&mut s.app, |shell, cx| {
        for action in [
            Action::Question(id.clone()),
            Action::Answer(id.clone(), Response::Accept),
        ] {
            let reply = shell.request(Request::Send(action)).0;
            assert!(matches!(reply, Reply::State(_)), "{reply:?}");
        }
        shell.deliver_using(cx, move |_, _, _, _, _| (TERMINAL.into(), Err(outcome())));
    });
    s.app.run_until_parked();
    s.draw();
    s.hit("Answered");
    s.draw();
    Some((s, root, id))
}

fn timed_out() -> DeliveryError {
    DeliveryError::Uncertain("hc timed out".into())
}
fn refused() -> DeliveryError {
    DeliveryError::Refused("no such terminal".into())
}

fn warning(s: &mut Session, root: &std::path::Path) -> Option<String> {
    s.shell
        .update(&mut s.app, |shell, _| shell.window_warning(root))
}

#[test]
fn a_timed_out_send_names_the_question_and_terminal_and_offers_resend_and_dismiss() {
    for width in [1198., 658.] {
        let Some((mut s, root, id)) = answered(
            "a_timed_out_send_names_the_question_and_terminal_and_offers_resend_and_dismiss",
            width,
            timed_out,
        ) else {
            return;
        };
        // docket-1ph.10: every unconfirmed answer shares the picked tab wording; the question
        // and terminal stay on the control surface and the Answered row.
        assert_eq!(
            warning(&mut s, &root).as_deref(),
            Some("1 answer was not delivered.\nChoose Resend on the Review desk.")
        );
        // The control surface always carries the full sentence.
        assert_eq!(
            s.state()
                .coordinator_warnings
                .get(&root)
                .map(String::as_str),
            Some("“Default map layer” may not have reached docket-chat (t28)")
        );
        assert_eq!(s.state().undelivered_answers.get(&root), Some(&1));
        let row = s.bounds(&format!("answer {id}"));
        assert!(row.size.height <= gpui::px(36.5), "{row:?}");
        for label in ["timeout note", "resend", "dismiss"] {
            let target = s.bounds(&format!("{label} {id}"));
            assert!(row.contains(&target.center()), "{label} {target:?} {row:?}");
        }
    }
}

#[test]
fn a_refused_send_still_warns_and_names_both_but_has_no_row_line() {
    let Some((mut s, root, id)) = answered(
        "a_refused_send_still_warns_and_names_both_but_has_no_row_line",
        1198.,
        refused,
    ) else {
        return;
    };
    assert_eq!(
        warning(&mut s, &root).as_deref(),
        // The tab tooltip uses the picked wording (docket-1ph.10); the question and terminal
        // stay on the control-surface warning.
        Some("1 answer was not delivered.\nChoose Resend on the Review desk.")
    );
    assert_eq!(
        s.state()
            .coordinator_warnings
            .get(&root)
            .map(String::as_str),
        Some(
            "Answer “Default map layer” not delivered to docket-chat (t28). Choose Resend in Questions."
        )
    );
    assert_eq!(s.state().undelivered_answers.get(&root), Some(&1));
    assert!(!s.visible(&format!("dismiss {id}")));
    assert!(!s.visible(&format!("timeout note {id}")));
}

#[test]
fn dismiss_clears_the_row_line_the_warning_and_the_mark_without_a_restart() {
    let Some((mut s, root, id)) = answered(
        "dismiss_clears_the_row_line_the_warning_and_the_mark_without_a_restart",
        1198.,
        timed_out,
    ) else {
        return;
    };
    s.hit(&format!("dismiss {id}"));
    s.draw();
    assert!(!s.visible(&format!("dismiss {id}")));
    assert!(!s.visible(&format!("timeout note {id}")));
    assert!(s.visible(&format!("answer {id}")));
    assert_eq!(warning(&mut s, &root), None);
    assert!(s.state().undelivered_answers.is_empty());
    assert!(s.state().coordinator_warnings.is_empty());
}

#[test]
fn resend_from_history_retries_delivery_and_clears_the_line() {
    let Some((mut s, root, id)) = answered(
        "resend_from_history_retries_delivery_and_clears_the_line",
        1198.,
        timed_out,
    ) else {
        return;
    };
    coordinator_at(&root);
    assert_eq!(messages(), "");
    s.hit(&format!("resend {id}"));
    s.app.run_until_parked();
    s.draw();
    assert!(messages().contains(&format!("[docket question {id}] answered.")));
    assert!(!s.visible(&format!("dismiss {id}")));
    assert!(s.state().undelivered_answers.is_empty());
    assert_eq!(warning(&mut s, &root), None);
}

#[test]
fn the_footer_leaves_out_a_coordinator_prefix_that_repeats_the_target() {
    let Some((mut s, root, _)) = answered(
        "the_footer_leaves_out_a_coordinator_prefix_that_repeats_the_target",
        1198.,
        timed_out,
    ) else {
        return;
    };
    for (name, expected) in [
        (
            "docket-chat",
            "docket-chat · 1 answer was not delivered.\nChoose Resend on the Review desk.",
        ),
        (
            "atlas-chat",
            "atlas-chat · 1 answer was not delivered.\nChoose Resend on the Review desk.",
        ),
    ] {
        s.shell.update(&mut s.app, |shell, _| {
            let link = shell
                .model
                .as_mut()
                .and_then(|m| m.routes.get_mut(&root))
                .expect("route");
            link.name = Some(name.into());
        });
        let text = s
            .shell
            .update(&mut s.app, |shell, _| shell.connection_text(&root, false));
        // The fixture's stale configured address adds its own suffix.
        assert!(
            text.as_deref().is_some_and(|t| t.starts_with(expected)),
            "{text:?}"
        );
    }
}
