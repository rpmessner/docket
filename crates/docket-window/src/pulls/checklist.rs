use super::{
    Pull, Shell,
    design::{
        Evidence,
        picture::{Picture, State as PictureState},
    },
};
use crate::theme::{Icon, Theme};
use docket_core::design_review::Review;
mod grid;

docket_fsm::machine! {
    states { Closed, Open }
    events { Toggle }
    effects {} refusals {}
    transitions {
        Closed + Toggle => Open;
        Open + Toggle => Closed;
    }
    refuse {}
}
use gpui::{Div, div, prelude::*, px, rgb};

fn checks(t: Theme, r: &Review) -> Div {
    let [_, good, bad] = t.colors;
    let mut row = div()
        .flex()
        .items_center()
        .min_h(px(26.))
        .cursor_default()
        .bg(rgb(t.chrome))
        .flex_wrap();
    for item in ["Tickets", "Design", "Captured"] {
        let missing = r.gaps.iter().any(|g| g.item == item);
        let color = if missing { bad } else { good };
        row = row.child(
            div()
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_1()
                .text_color(rgb(color))
                .map(crate::hit!(format!(
                    "{} {item}",
                    if missing { "×" } else { "✓" }
                )))
                .child(if missing { Icon::Error } else { Icon::Approved }.draw(14., color))
                .child(item),
        );
    }
    row
}

fn disclosure(
    p: &Pull,
    t: Theme,
    open: bool,
    passed: Option<usize>,
    cx: &Context<Shell>,
) -> gpui::Stateful<Div> {
    let url = p.url.clone();
    let verb = if open { "Hide" } else { "Show" };
    let label = match passed {
        None => format!("{verb} changes"),
        Some(1) => format!("{verb} 1 passed change"),
        Some(n) => format!("{verb} {n} passed changes"),
    };
    let icon = if open { Icon::Down } else { Icon::Right };
    let n = passed.unwrap_or(p.review.changes.len());
    let noun = if n == 1 { "change" } else { "changes" };
    let count = if passed.is_some() {
        format!("{n} passed {noun}")
    } else {
        format!("{n} {noun}")
    };
    crate::kit::disclosure(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .text_color(rgb(t.accent))
            .text_size(px(12.))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .h(px(32.))
            .px_2()
            .bg(rgb(t.chrome))
            .rounded_md()
            .child(icon.draw(14., t.accent))
            .child(count),
        gpui::SharedString::from(format!("changes-{url}")),
        "Changes",
        open,
    )
    .map(crate::hit!(label.clone()))
    .aria_label(label)
    .on_click(cx.listener(move |shell, _, _, cx| {
        cx.stop_propagation();
        let state = shell
            .pulls
            .disclosures
            .entry(url.clone())
            .or_insert(State::Closed);
        let Ok(next) = step(*state, Event::Toggle);
        *state = next.to;
        cx.notify();
    }))
}

fn picture_sign(state: PictureState, t: Theme) -> (Icon, u32, &'static str) {
    match state {
        PictureState::Retry => (Icon::Refresh, t.colors[0], "Download failed"),
        PictureState::Trying | PictureState::Checking => (Icon::Working, t.accent, "Checking"),
        PictureState::Replace => (Icon::Error, t.colors[2], "Replace"),
        PictureState::Missing => (Icon::Error, t.colors[2], "Missing"),
        PictureState::Setup => (Icon::Error, t.muted, "Cannot check"),
        PictureState::Passed => (Icon::Check, t.colors[1], "Passed"),
    }
}

impl Shell {
    fn picture_row(&self, p: &Pull, picture: &Picture, t: Theme, cx: &Context<Self>) -> Div {
        let (icon, color, _) = picture_sign(picture.state, t);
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
        let reason = if picture.state == PictureState::Trying {
            if p.review.source.is_local() {
                "Checking local file…"
            } else {
                "Retrying download…"
            }
        } else {
            picture.reason.as_str()
        };
        let emphasis = reason
            .find(" The coordinator")
            .or_else(|| {
                p.review
                    .source
                    .is_local()
                    .then(|| reason.find(". ").map(|i| i.saturating_add(1)))
                    .flatten()
            })
            .unwrap_or(reason.len());
        let styled = gpui::StyledText::new(reason.to_owned()).with_highlights([(
            0..emphasis,
            gpui::HighlightStyle {
                color: Some(rgb(color).into()),
                font_weight: Some(gpui::FontWeight::SEMIBOLD),
                ..Default::default()
            },
        )]);
        let wide = if p.review.source.is_local() {
            self.decision_width() >= 700
        } else {
            self.size.width >= px(900.)
        };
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
        let row = div().flex().items_center().gap_2().child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .gap(px(6.))
                .child(div().pt(px(2.)).child(icon.draw(16., color)))
                .child(text),
        );
        row.children(Self::picture_action(p, picture, t, cx))
    }

    fn picture_action(
        p: &Pull,
        picture: &Picture,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        let capture = &picture.capture;
        if picture.state == PictureState::Retry {
            let review = std::sync::Arc::clone(&p.review);
            let url = capture.url.clone();
            Some(
                crate::kit::secondary(
                    t,
                    gpui::SharedString::from(format!("design-retry-{}-{url}", p.url)),
                    "Retry".into(),
                    crate::kit::State::Rest,
                )
                .flex_row_reverse()
                .child(Icon::Refresh.draw(14., t.foreground))
                .flex_none()
                .map(crate::hit!("Retry design"))
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    s.retry_picture(std::sync::Arc::clone(&review), url.clone(), cx);
                })),
            )
        } else if picture.state == PictureState::Missing {
            let review = std::sync::Arc::clone(&p.review);
            let url = capture.url.clone();
            Some(
                crate::kit::secondary(
                    t,
                    gpui::SharedString::from(format!("local-recheck-{}-{url}", p.url)),
                    "Check again".into(),
                    crate::kit::State::Rest,
                )
                .flex_row_reverse()
                .child(Icon::Refresh.draw(14., t.foreground))
                .flex_none()
                .map(crate::hit!("Check again"))
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    s.retry_picture(std::sync::Arc::clone(&review), url.clone(), cx);
                })),
            )
        } else if picture.state == PictureState::Trying {
            let label = if p.review.source.is_local() {
                "Check again"
            } else {
                "Retry"
            };
            Some(
                div()
                    .flex_none()
                    .h(px(32.))
                    .px_2()
                    .min_w(px(62.))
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
                    .child(label),
            )
        } else {
            None
        }
    }

    pub(super) fn evidence_panel(&self, p: &Pull, t: Theme, cx: &Context<Self>) -> Option<Div> {
        self.render_evidence_panel(p, t, cx, false)
    }

    pub(super) fn aligned_evidence_panel(
        &self,
        p: &Pull,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        self.render_evidence_panel(p, t, cx, true)
    }

    fn render_evidence_panel(
        &self,
        p: &Pull,
        t: Theme,
        cx: &Context<Self>,
        align_controls: bool,
    ) -> Option<Div> {
        // pull_actions already reserves 3.5px above the buttons while checking.
        let height = match (
            self.decision_width() < 400,
            p.evidence == Evidence::Checking,
        ) {
            (true, true) => 64.5,
            (true, false) => 68.,
            (false, true) => 44.5,
            (false, false) => 48.,
        };
        let mut panel = div()
            .flex()
            .flex_col()
            .gap_1()
            // The count disclosure wraps below the summary in the minimum pane.
            // Reserve its row even while the evidence check is running.
            .min_h(px(height))
            .line_height(px(18.))
            .justify_center()
            .rounded_md()
            .p_2()
            .bg(rgb(t.background))
            .text_sm()
            .text_color(rgb(t.foreground));
        match &p.evidence {
            Evidence::Unmarked => return None,
            Evidence::Checking => {
                panel = panel.child(
                    div()
                        .flex()
                        .gap_2()
                        .items_center()
                        .text_size(px(13.))
                        .text_color(rgb(t.colors[0]))
                        .child(Icon::Working.draw(16., t.colors[0]))
                        .child("Checking design evidence…"),
                );
            }
            Evidence::Failed(reason) => {
                let [_, _, bad] = t.colors;
                panel = panel.child(
                    div()
                        .text_color(rgb(bad))
                        .child(format!("Cannot check design: {reason}.")),
                );
            }
            Evidence::Pictures(_) | Evidence::Checked => {}
        }
        if !p.review.gaps.is_empty()
            || matches!(p.evidence, Evidence::Checked | Evidence::Pictures(_))
        {
            panel = grid::render(self, p, t, cx, panel, align_controls);
        }
        Some(panel.map(crate::hit!("evidence panel")))
    }
}
