use super::{
    Div, FontWeight, Screen, Shell, Theme, blurb, card, div, heading, kit, muted, px, quiet_pill,
    rgb, row, stack,
};
use crate::view::picker::settings::custom_steps::{ERRORS, Form, LABELS, at};
use docket_core::settings::format::{CustomStep, StepPoint};
use gpui::prelude::*;

pub(super) fn count_label(count: usize) -> String {
    match count {
        0 => "No custom steps".into(),
        1 => "1 custom step".into(),
        _ => format!("{count} custom steps"),
    }
}

fn well(t: Theme) -> Div {
    stack()
        .px_3()
        .py_3()
        .rounded_md()
        .border_1()
        .border_color(rgb(t.border))
}

pub(super) fn pane(t: Theme, s: &Screen, point: StepPoint, cx: &Context<Shell>) -> Div {
    let after = point == StepPoint::AfterMerge;
    let title = if after {
        "Custom steps after the merge"
    } else {
        "Before the pull request"
    };
    let mut pane = card(t)
        .gap_3()
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(muted(t, blurb(s.step)));
    if let Some(error) = &s.error {
        pane = pane.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(t.colors[2]))
                .child(error.clone()),
        );
    }
    if after && !s.can_choose(super::Step::Install) {
        if let Some(form) = s.step_form.as_ref().filter(|form| form.is_replacement()) {
            pane = pane.child(editor(t, form, cx));
        } else {
            pane = pane.child(install_instructions(t, cx));
        }
    }
    let steps: Vec<_> = at(&s.draft_steps, point).collect();
    let add = || cx.listener(|s: &mut Shell, _, window, cx| s.open_custom_step(None, window, cx));
    if steps.is_empty() && s.step_form.is_none() && !after {
        return pane.child(
            well(t)
                .gap_2()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("No custom steps"),
                )
                .child(muted(
                    t,
                    "Nothing extra runs before the pull request opens.",
                ))
                .child(
                    row().pt_1().child(
                        kit::primary(t, "custom-step-add", "Add a step".into(), kit::State::Rest)
                            .map(crate::hit!("Add a step"))
                            .on_click(add()),
                    ),
                ),
        );
    }
    if !steps.is_empty() {
        pane = pane.child(step_list_heading(t, steps.len(), cx));
    } else if after && s.step_form.is_none() {
        pane = pane.child(muted(t, "No other custom steps after the merge."));
    }
    for (i, step) in steps.into_iter().enumerate() {
        let form = s
            .step_form
            .as_ref()
            .filter(|form| form.list_index() == Some(i));
        pane = pane.child(step_row(t, step, i, form.is_some(), cx));
        if let Some(form) = form {
            pane = pane.child(editor(t, form, cx));
        }
    }
    if let Some(form) = &s.step_form {
        pane.when(
            !form.is_replacement() && form.list_index().is_none(),
            |pane| pane.child(editor(t, form, cx)),
        )
    } else {
        let label = if after {
            "Add another step"
        } else {
            "Add a step"
        };
        pane.child(
            row().child(
                kit::secondary(t, "custom-step-add", label.into(), kit::State::Rest)
                    .map(crate::hit!(label))
                    .on_click(add()),
            ),
        )
    }
}

fn step_list_heading(t: Theme, count: usize, cx: &Context<Shell>) -> Div {
    row()
        .items_center()
        .gap_2()
        .flex_wrap()
        .child(heading(t, &count_label(count).to_uppercase()))
        .child(div().flex_1())
        .child(muted(t, "Template: No custom steps"))
        .child(
            kit::secondary(t, "custom-steps-reset", "Use this".into(), kit::State::Rest)
                .map(crate::hit!("Use custom steps template"))
                .on_click(cx.listener(|s, _, _, cx| s.with_settings(cx, Screen::use_template))),
        )
}

fn install_instructions(t: Theme, cx: &Context<Shell>) -> Div {
    well(t)
        .gap_2()
        .child(div().font_weight(FontWeight::SEMIBOLD).child("Install"))
        .child(div().child("Written in the project’s instructions"))
        .child(muted(
            t,
            "Docket leaves those instructions alone until you save an install step.",
        ))
        .child(muted(
            t,
            "After you save, the Install setting controls when that step runs.",
        ))
        .child(
            row().pt_1().child(
                kit::primary(
                    t,
                    "replace-install",
                    "Replace with a step".into(),
                    kit::State::Rest,
                )
                .map(crate::hit!("Replace with a step"))
                .on_click(cx.listener(|s, _, w, cx| s.open_install_replacement(w, cx))),
            ),
        )
}

fn step_row(t: Theme, step: &CustomStep, index: usize, editing: bool, cx: &Context<Shell>) -> Div {
    let n = index.saturating_add(1);
    row()
        .rounded_md()
        .border_1()
        .border_color(rgb(t.border))
        .px_3()
        .py_2()
        .gap_3()
        .items_center()
        .child(muted(t, n.to_string()))
        .child(
            stack()
                .gap_0()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(step.name.clone()),
                )
                .child(muted(
                    t,
                    format!(
                        "{} · {} limit",
                        step.command,
                        crate::view::custom_step_limit(step.limit_seconds)
                    ),
                )),
        )
        .when(editing, |d| d.child(quiet_pill(t, "editing")))
        .when(!editing, |d| {
            d.child(
                kit::secondary(
                    t,
                    ("custom-step-edit", index),
                    "Edit".into(),
                    kit::State::Rest,
                )
                .map(crate::hit!(format!("Edit custom step {n}")))
                .on_click(cx.listener(move |s, _, w, cx| s.open_custom_step(Some(index), w, cx))),
            )
            .child(
                kit::secondary(
                    t,
                    ("custom-step-remove", index),
                    "Remove".into(),
                    kit::State::Rest,
                )
                .map(crate::hit!(format!("Remove custom step {n}")))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.with_settings(cx, |s| s.remove_custom_step(index));
                })),
            )
        })
}

fn editor(t: Theme, form: &Form, cx: &Context<Shell>) -> Div {
    let editing = form.is_editing();
    let validation = form.validation();
    let errors = validation.as_ref().err().copied().unwrap_or_default();
    let mut pane =
        well(t)
            .gap_3()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(if editing {
                "Edit step"
            } else {
                "Add a step"
            }));
    let fields = LABELS.into_iter().zip(ERRORS).zip(&form.text);
    for (i, ((label, message), text)) in fields.enumerate() {
        let bad = errors.get(i) == Some(&true) && form.touched.get(i) == Some(&true);
        let field = div()
            .rounded_sm()
            .bg(rgb(t.background))
            .border_1()
            .border_color(rgb(if bad { t.colors[2] } else { t.control_border() }))
            .when_some(
                form.fields
                    .as_ref()
                    .and_then(|fields| fields.get(i))
                    .cloned(),
                ParentElement::child,
            )
            .when(form.fields.is_none(), |d| {
                d.px_2().py_1().child(text.clone())
            });
        let field = stack()
            .gap_1()
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label),
            )
            .child(field)
            .when(i == 2, |d| d.w(px(160.)));
        pane = pane.child(stack().gap_1().child(field).when(bad, |d| {
            d.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(t.colors[2]))
                    .map(crate::hit!(message))
                    .child(message),
            )
        }));
    }
    let commit = if editing {
        "Apply to draft"
    } else {
        "Add to draft"
    };
    let state = if validation.is_ok() {
        kit::State::Rest
    } else {
        kit::State::Disabled
    };
    pane.child(
        row()
            .gap_2()
            .items_center()
            .flex_wrap()
            .child(muted(
                t,
                "Changes here aren’t saved until you use Preview and save.",
            ))
            .child(div().flex_1())
            .child(
                kit::secondary(t, "custom-step-cancel", "Cancel".into(), kit::State::Rest)
                    .map(crate::hit!("Cancel custom step"))
                    .on_click(
                        cx.listener(|s, _, _, cx| s.with_settings(cx, Screen::close_custom_step)),
                    ),
            )
            .child(
                kit::primary(t, "custom-step-apply", commit.into(), state)
                    .map(crate::hit!(commit))
                    .on_click(cx.listener(|s, _, w, cx| s.apply_custom_step(w, cx))),
            ),
    )
}
