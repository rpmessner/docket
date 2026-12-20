use super::line;
use crate::{
    Shell,
    questions::Command,
    theme::{Icon, Theme},
};
use docket_core::question::{Action, Question, State};
use gpui::{Div, Role, Stateful, div, prelude::*, px, rgb};
use jiff::{Timestamp, Zoned};

pub(super) fn listed(q: &Question) -> bool {
    q.header.status == State::Withdrawn
}

pub(super) fn stamp(q: &Question) -> Option<Timestamp> {
    let entry = q
        .history
        .iter()
        .rev()
        .find(|entry| entry.action == Action::Withdraw)?;
    let Ok(at) = entry.at.parse() else {
        return None;
    };
    Some(at)
}

pub(super) fn when(q: &Question, now: &Zoned) -> String {
    stamp(q).map_or_else(
        || "Withdrawn —".into(),
        |at| {
            let local = at.to_zoned(now.time_zone().clone());
            let pattern = if local.year() == now.year() {
                "%b %-d"
            } else {
                "%b %-d, %Y"
            };
            format!("Withdrawn {}", local.strftime(pattern))
        },
    )
}

pub(super) fn status(t: Theme) -> Div {
    div().flex().child(
        t.pill(t.muted)
            .map(crate::hit!("withdrawn status"))
            .child("Withdrawn"),
    )
}

pub(super) fn disclosure(
    row: Stateful<Div>,
    q: &Question,
    expanded: bool,
    t: Theme,
) -> Stateful<Div> {
    row.min_h(px(35.))
        .py_1p5()
        .hover(|d| d.bg(rgb(t.surface)))
        .focus_visible(|d| d.bg(rgb(t.wash(t.accent, 15))))
        .focusable()
        .tab_stop(true)
        .role(Role::Button)
        .aria_expanded(expanded)
        .aria_label(format!("Withdrawn: {}", q.header.title))
        .on_key_down(crate::kit::tab_key)
}

pub(super) fn chevron(expanded: bool, t: Theme) -> Div {
    let icon = if expanded { Icon::Down } else { Icon::Right };
    div()
        .w(px(5.))
        .flex_none()
        .flex()
        .justify_end()
        .child(icon.draw(12., t.muted))
}

fn option(text: &str, recommended: bool, t: Theme) -> Div {
    let label = div().min_w_0().child(text.to_owned());
    line()
        .flex_wrap()
        .gap_y_1()
        .child("•")
        .child(if recommended {
            label.map(crate::hit!("withdrawn recommended option"))
        } else {
            label.map(crate::hit!("withdrawn option"))
        })
        .when(recommended, |d| {
            d.child(
                t.pill(t.muted)
                    .map(crate::hit!("withdrawn recommendation"))
                    .child("Recommended"),
            )
        })
}

impl Shell {
    pub(super) fn withdrawn_detail(&self, q: &Question, t: Theme, cx: &Context<Self>) -> Div {
        let recommendation = q.header.recommendation.as_deref();
        let options = &q.header.options;
        let extra = recommendation.filter(|rec| !options.iter().any(|text| text == rec));
        let mut details = div()
            .ml_2()
            .mb_3()
            .pl_3()
            .border_l_1()
            .border_color(rgb(t.border))
            .flex()
            .flex_col()
            .gap_1()
            .text_color(rgb(t.muted))
            .text_size(px(13.))
            .child(
                div()
                    .mb_1()
                    .child(crate::prose::Prose::new(t, self, cx).ask(q)),
            )
            .children(
                options
                    .iter()
                    .map(|text| option(text, recommendation == Some(text), t)),
            )
            .children(extra.map(|text| option(text, true, t)));
        if !q.evidence.is_empty() {
            details = details.child(div().mt_1().text_xs().child("Evidence"));
        }
        for (i, name) in q.evidence.iter().enumerate() {
            let key = q.header.id.clone();
            details = details.child(
                crate::evidence::link(
                    ("withdrawn-evidence", i),
                    line()
                        .child(Icon::Document.draw(14., t.muted))
                        .child(div().min_w_0().child(name.clone())),
                    t,
                    cx,
                    true,
                    move |s, cx| s.click_question(&key, Command::Inspect(i), cx),
                )
                .map(crate::hit!("withdrawn evidence"))
                .text_color(rgb(t.muted))
                .role(Role::Link)
                .aria_label(name.clone())
                .focusable()
                .tab_stop(true)
                .focus_visible(Styled::underline)
                .on_key_down(crate::kit::tab_key),
            );
        }
        details.when_some(self.inbox.card_error(&q.header.id), |d, error| {
            d.child(div().text_color(rgb(t.colors[2])).child(error.to_owned()))
        })
    }
}
