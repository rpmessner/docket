use super::{
    Pull, Shell,
    design::{
        Evidence,
        picture::{Picture, State},
    },
};
use crate::theme::{Icon, Theme};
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
    fn picture_row(&self, p: &Pull, picture: &Picture, t: Theme, cx: &Context<Self>) -> Div {
        let (icon, color) = match picture.state {
            State::Retry => (Icon::Refresh, t.colors[0]),
            State::Trying | State::Checking => (Icon::Working, t.accent),
            State::Replace => (Icon::Error, t.colors[2]),
            State::Setup => (Icon::Error, t.muted),
            State::Passed => (Icon::Check, t.colors[1]),
        };
        let capture = &picture.capture;
        let key = if p.review.tickets.len() == 1 {
            capture
                .key
                .split_once('/')
                .map_or(&*capture.key, |(_, name)| name)
        } else {
            &capture.key
        };
        let title = format!("{key} {}", capture.side);
        let reason = if picture.state == State::Trying {
            "Retrying download…"
        } else {
            picture.reason.as_str()
        };
        let emphasis = reason.find(" The coordinator").unwrap_or(reason.len());
        let styled = gpui::StyledText::new(reason.to_owned()).with_highlights([(
            0..emphasis,
            gpui::HighlightStyle {
                color: Some(rgb(color).into()),
                font_weight: Some(gpui::FontWeight::SEMIBOLD),
                ..Default::default()
            },
        )]);
        let wide = self.size.width >= px(900.);
        let text = div()
            .flex()
            .flex_1()
            .min_w_0()
            .when(!wide, Styled::flex_col)
            .when(wide, Styled::gap_2)
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .when(wide, |d| d.w(px(168.)).max_w(gpui::relative(0.4)))
                    .map(crate::hit!(title.clone()))
                    .child(title),
            )
            .child(
                div()
                    .when(wide, |d| d.flex_1().min_w_0())
                    .map(crate::hit!(reason.to_owned()))
                    .child(styled),
            );
        let mut row = div().flex().items_center().gap_2().child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .gap(px(6.))
                .child(div().pt(px(2.)).child(icon.draw(16., color)))
                .child(text),
        );
        if picture.state == State::Retry {
            let review = std::sync::Arc::clone(&p.review);
            let url = capture.url.clone();
            row = row.child(
                t.button(
                    gpui::SharedString::from(format!("design-retry-{}-{url}", p.url)),
                    "Retry".into(),
                    false,
                )
                .border_color(rgb(t.muted))
                .flex_none()
                .map(crate::hit!("Retry design"))
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    s.retry_picture(std::sync::Arc::clone(&review), url.clone(), cx);
                })),
            );
        } else if picture.state == State::Trying {
            row = row.child(
                div()
                    .flex_none()
                    .h(px(32.))
                    .w(px(62.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(t.border))
                    .text_color(rgb(t.muted))
                    .text_size(px(12.5))
                    .id(gpui::SharedString::from(format!(
                        "trying-{}-{}",
                        p.url, capture.url
                    )))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child("Retry"),
            );
        }
        row
    }

    pub(super) fn evidence_panel(&self, p: &Pull, t: Theme, cx: &Context<Self>) -> Option<Div> {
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
                        .text_color(rgb(bad))
                        .child(format!("Cannot check design: {reason}.")),
                );
            }
            Evidence::Pictures(rows) => {
                for (index, picture) in rows.iter().enumerate() {
                    panel =
                        panel.child(self.picture_row(p, picture, t, cx).when(index > 0, |row| {
                            row.mt_1().pt_2().border_t_1().border_color(rgb(t.border))
                        }));
                }
            }
            Evidence::Checked => panel = panel.child(checklist(t, &p.review)),
        }
        if !p.review.gaps.is_empty() && p.evidence != Evidence::Checked {
            panel = panel.child(checklist(t, &p.review));
        }
        Some(panel)
    }
}
