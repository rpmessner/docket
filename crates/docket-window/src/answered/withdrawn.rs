use super::line;
use crate::{
    Shell,
    questions::Command,
    theme::{Icon, Theme},
};
use docket_core::question::{Action, Question, State};
use gpui::{Div, div, prelude::*, rgb};
use jiff::{Timestamp, Zoned};

pub(super) fn listed(q: &Question) -> bool {
    q.header.status == State::Withdrawn
}

pub(super) fn stamp(q: &Question) -> Option<Timestamp> {
    q.history
        .iter()
        .rev()
        .find(|entry| entry.action == Action::Withdraw)?
        .at
        .parse()
        .ok()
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
            .text_size(gpui::px(13.))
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
                .role(gpui::Role::Link)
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
