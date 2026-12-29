use super::{GoText, Shell, Theme, column, line};
use docket_core::work_approval::{Gap, Verdict};
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

pub(in crate::go) fn header(meta: Div, proposal: &Verdict, t: Theme) -> Div {
    let [_, ready, stopped] = t.colors;
    let (label, color) = if proposal.gaps.is_empty() {
        ("Ready for review", ready)
    } else {
        ("Not ready", stopped)
    };
    line()
        .justify_between()
        .child(meta)
        .child(t.pill(color).child(label))
}

fn notice(color: u32, text: String, background: u32, cx: &Context<Shell>) -> Div {
    div()
        .rounded_md()
        .border_l_4()
        .border_color(rgb(color))
        .bg(rgb(background))
        .text_color(rgb(color))
        .font_weight(FontWeight::MEDIUM)
        .px_3()
        .py(px(7.))
        .map(crate::hit!(text.clone()))
        .child(GoText.plain(cx, text))
}

pub(in crate::go) fn problem(gap: &Gap) -> String {
    match gap {
        Gap::OutOfOrder(names) => format!("Out of order: {}.", names.join(", ")),
        Gap::AddDesign => "Missing: design label.".into(),
        Gap::DesignConflict => "Visual change conflicts with the design label.".into(),
        Gap::Missing(_) | Gap::Duplicate(_) | Gap::InvalidVisual => gap.to_string(),
    }
    .replace("## ", "")
}

fn prose(text: &str, scope: bool, cx: &Context<Shell>) -> Div {
    let mut body = column().gap_0();
    let mut paragraph = false;
    for raw in text.lines() {
        let value = raw.trim();
        if value.is_empty() {
            paragraph = true;
            continue;
        }
        let bullet = scope
            .then(|| {
                value
                    .strip_prefix(['-', '*', '+'])?
                    .strip_prefix(char::is_whitespace)
            })
            .flatten();
        let row = div().min_w_0().when(paragraph, |d| d.mt(px(6.)));
        body = body.child(if let Some(item) = bullet {
            row.flex()
                .child(div().w(px(15.)).flex_none().text_center().child("•"))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(GoText.plain(cx, item.to_owned())),
                )
        } else {
            row.child(GoText.plain(cx, value.to_owned()))
        });
        paragraph = false;
    }
    body
}

pub(in crate::go) fn answers(
    proposal: Verdict,
    expanded: bool,
    t: Theme,
    cx: &Context<Shell>,
) -> Div {
    let mut body = column().gap(px(6.)).text_size(px(12.)).line_height(px(18.));
    for (heading, text) in proposal.answers {
        let label = heading.trim_start_matches("## ");
        let scope = match label {
            "Touches" => Some(t.accent),
            "Leaves alone" => Some(t.identity),
            _ => None,
        };
        let answer = if label == "Visual change" && text == "Yes" {
            notice(
                t.needs_you,
                "Visual change: Yes · Design approval required".into(),
                t.wash(t.needs_you, 12),
                cx,
            )
        } else {
            column()
                .gap_0()
                .when_some(scope, |d, color| {
                    d.rounded_md().px_2().py(px(6.)).bg(rgb(t.wash(color, 10)))
                })
                .when(label != "For you", |d| {
                    d.child(
                        div()
                            .text_color(rgb(scope.unwrap_or(t.muted)))
                            .font_weight(FontWeight::MEDIUM)
                            .child(GoText.plain(cx, label)),
                    )
                })
                .child(
                    if expanded
                        && label == "Visual change"
                        && let Some(docket_core::work_approval::Visual::Specified(text)) =
                            &proposal.visual
                    {
                        column().gap_0().child(GoText.plain(cx, "Specified")).child(
                            div()
                                .text_size(px(12.5))
                                .border_l_2()
                                .border_color(rgb(t.muted))
                                .pl_3()
                                .py_1()
                                .map(crate::hit!(text.clone()))
                                .child(GoText.plain(cx, text.clone())),
                        )
                    } else {
                        prose(&text, scope.is_some(), cx)
                    },
                )
        };
        body = body.child(answer.map(crate::hit!(format!("proposal {label}"))));
    }
    if !proposal.gaps.is_empty() {
        let text = proposal
            .gaps
            .iter()
            .map(problem)
            .collect::<Vec<_>>()
            .join(" ");
        body = body.child(notice(t.colors[2], text, t.wash(t.colors[2], 15), cx));
    }
    body
}
