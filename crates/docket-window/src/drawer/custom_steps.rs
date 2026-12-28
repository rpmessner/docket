use crate::theme::Theme;
use docket_core::doc::{StepOutcome, StepResult, StepResultPoint};
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

fn muted(t: Theme, text: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .text_color(rgb(t.muted))
        .child(text.into())
}

pub(super) fn results(t: Theme, results: &[StepResult]) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .my_2()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(rgb(t.border))
        .bg(rgb(t.surface))
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("Custom step results"),
        )
        .children(results.iter().map(|step| result(t, step)))
}

fn result(t: Theme, step: &StepResult) -> Div {
    let (point, consequence) = match step.point {
        StepResultPoint::BeforePullRequest => (
            "BEFORE THE PULL REQUEST",
            "The pull request didn’t open. The build went back for a fix.",
        ),
        StepResultPoint::AfterMerge | StepResultPoint::Install => {
            ("AFTER THE MERGE", "Merged. The ticket stays open.")
        }
    };
    let label = if step.earlier_attempt {
        format!("{point} · EARLIER ATTEMPT")
    } else {
        point.into()
    };
    let (status, hue, detail) = match step.outcome {
        StepOutcome::Passed => (
            "Passed",
            t.colors[1],
            step.elapsed.map_or_else(
                || "The command finished successfully.".into(),
                |elapsed| {
                    if elapsed.as_secs() == 0 {
                        "Finished in under 1 s.".into()
                    } else {
                        format!("Finished in {:.0} s.", elapsed.as_secs_f64())
                    }
                },
            ),
        ),
        StepOutcome::Failed(code) => (
            "Failed",
            t.colors[2],
            format!("The command exited with code {code}."),
        ),
        StepOutcome::TimedOut(seconds) => (
            "Ran out of time",
            t.colors[2],
            format!(
                "Stopped at the {} limit.",
                crate::view::custom_step_limit(seconds)
            ),
        ),
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .px_3()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(rgb(t.border))
        .child(muted(t, label))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(step.name.clone()),
                )
                .child(
                    div()
                        .flex_none()
                        .rounded_full()
                        .px_2()
                        .text_size(px(11.))
                        .bg(rgb(t.wash(hue, 10)))
                        .text_color(rgb(hue))
                        .map(crate::hit!(format!("Custom step {} {status}", step.name)))
                        .child(status),
                ),
        )
        .child(muted(t, detail))
        .when(step.outcome != StepOutcome::Passed, |d| {
            d.child(div().text_size(px(12.)).child(consequence))
        })
}
