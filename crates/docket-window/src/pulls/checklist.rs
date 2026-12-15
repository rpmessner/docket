use super::{Pull, Shell, Trigger, design::Evidence};
use crate::theme::Theme;
use docket_core::design_review::Review;
use gpui::{Div, div, prelude::*, px, rgb};

fn checks(t: Theme, r: &Review, subject: &str, items: [&'static str; 3]) -> Div {
    let [_, good, bad] = t.colors;
    let mut row = div().flex().flex_wrap().gap_3();
    for item in items {
        let missing = r
            .gaps
            .iter()
            .any(|g| g.item == item && (subject.is_empty() || subject == g.subject));
        let (icon, color) = if missing { ("×", bad) } else { ("✓", good) };
        let text = format!("{icon} {item}");
        row = row.child(
            div()
                .text_color(rgb(color))
                .map(crate::hit!(text.clone()))
                .child(text),
        );
    }
    row
}

fn checklist(t: Theme, r: &Review) -> Div {
    let [_, good, bad] = t.colors;
    let count = r.gaps.len();
    let title = match count {
        0 => "Design evidence ready".into(),
        1 => "Not ready: 1 item missing".into(),
        _ => format!("Not ready: {count} items missing"),
    };
    let mut panel = div().flex().flex_col().gap_1().child(
        div()
            .flex()
            .flex_wrap()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(if count == 0 { good } else { bad }))
                    .map(crate::hit!(title.clone()))
                    .child(title),
            )
            .child(div().text_color(rgb(t.muted)).child(r.tickets.join(", "))),
    );
    for gap in &r.gaps {
        if count == 1 || gap.reason != "missing" || r.tickets.len() > 1 {
            let text = gap.to_string();
            panel = panel.child(
                div()
                    .text_color(rgb(bad))
                    .map(crate::hit!(text.clone()))
                    .child(text),
            );
        }
    }
    panel = panel.child(checks(t, r, "", ["Tickets", "Design", "Captured"]));
    let mut changes: Vec<_> = r.changes.iter().collect();
    changes.sort_by_key(|change| !r.gaps.iter().any(|g| g.subject == change.key));
    for change in changes {
        let label = if r.tickets.len() == 1 {
            change
                .key
                .split_once('/')
                .map_or(&*change.key, |(_, name)| name)
        } else {
            &change.key
        };
        let name = div()
            .min_w(px(0.))
            .max_w(px(320.))
            .child(
                div()
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(label.to_owned()),
            )
            .when_some(change.description.clone(), |d, text| {
                d.child(div().text_color(rgb(t.muted)).child(text))
            });
        panel = panel.child(
            div()
                .flex()
                .flex_wrap()
                .justify_between()
                .gap_1()
                .border_t_1()
                .border_color(rgb(t.border))
                .pt_1()
                .child(name)
                .child(checks(
                    t,
                    r,
                    &change.key,
                    ["Visual change", "Before", "After"],
                )),
        );
    }
    panel
}

impl Shell {
    pub(super) fn evidence_panel(p: &Pull, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let mut panel = div()
            .flex()
            .flex_col()
            .gap_1()
            .rounded_md()
            .p_2()
            .bg(rgb(t.background))
            .text_sm()
            .text_color(rgb(t.foreground));
        match &p.evidence {
            Evidence::Unmarked => return None,
            Evidence::Checking => panel = panel.child("Checking design evidence…"),
            Evidence::Failed(reason) => {
                let [_, _, bad] = t.colors;
                panel = panel.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_color(rgb(bad))
                                .child(format!("Cannot check design: {reason}.")),
                        )
                        .child(
                            t.button(("design-retry", p.number), "Retry".into(), false)
                                .map(crate::hit!("Retry design"))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    cx.stop_propagation();
                                    s.fetch_pulls(Trigger::Manual, cx);
                                })),
                        ),
                );
            }
            Evidence::Checked => panel = panel.child(checklist(t, &p.review)),
        }
        if !p.review.gaps.is_empty() && p.evidence != Evidence::Checked {
            panel = panel.child(checklist(t, &p.review));
        }
        Some(panel)
    }
}
