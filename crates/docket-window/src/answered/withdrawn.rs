use super::{line, subject};
use crate::{
    Shell,
    questions::Command,
    selection::Pane,
    theme::{Icon, Theme},
};
use docket_core::question::{Action, Question, State};
use gpui::{Div, FontWeight, MouseButton, Role, SharedString, div, prelude::*, px, rgb};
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

fn when(q: &Question, now: &Zoned) -> String {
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

impl Shell {
    pub(super) fn withdrawn_row(
        &self,
        index: usize,
        q: &Question,
        now: &Zoned,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let key = q.header.id.clone();
        let expanded = self.inbox.answers.expanded.as_ref() == Some(&key);
        let narrow = self.desk.layout.split() && self.decision_width() < 500;
        let icon = if expanded { Icon::Down } else { Icon::Right };
        let cell = |column, text| {
            Pane::Answers.list_cell(cx, index.saturating_mul(5).saturating_add(column), text)
        };
        let header = line()
            .items_start()
            .min_h(px(40.))
            .py_2()
            .id(SharedString::from(key.clone()))
            .map(crate::hit!(format!("answer {key}")))
            .on_mouse_down(MouseButton::Left, Pane::Answers.padding(cx))
            .cursor_pointer()
            .hover(|d| d.bg(rgb(t.surface)))
            .focus_visible(|d| d.bg(rgb(t.wash(t.accent, 15))))
            .focusable()
            .tab_stop(true)
            .role(Role::Button)
            .aria_expanded(expanded)
            .aria_label(format!("Withdrawn: {}", q.header.title))
            .on_key_down(crate::kit::tab_key)
            .on_click(cx.listener(move |s, event, _, cx| {
                if s.selection.is_click(event) {
                    s.toggle_withdrawn(&key, index);
                    cx.notify();
                }
            }))
            .when(narrow, |d| d.flex_col().items_stretch().gap_0())
            .child(
                line()
                    .min_w_0()
                    .when(!narrow, |d| d.flex_1().items_start())
                    .child(
                        div()
                            .map(crate::hit!(format!("answer title {}", q.header.id)))
                            .min_w_0()
                            .flex_1()
                            .when(narrow, Styled::truncate)
                            .when(!narrow, |d| d.whitespace_normal().overflow_hidden())
                            .text_size(px(14.))
                            .line_height(px(22.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(t.foreground))
                            .child(cell(2, q.header.title.clone())),
                    )
                    .when(narrow, |d| d.child(chevron(&icon, t))),
            )
            .child(
                line()
                    .h(px(22.))
                    .flex_none()
                    .whitespace_nowrap()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(
                        div()
                            .map(crate::hit!(format!("answer subject {}", q.header.id)))
                            .child(cell(3, subject(q))),
                    )
                    .child(
                        t.pill(t.muted)
                            .map(crate::hit!("withdrawn status"))
                            .child("Withdrawn"),
                    )
                    .child(
                        div()
                            .map(crate::hit!("withdrawal date"))
                            .child(cell(4, when(q, now))),
                    )
                    .when(!narrow, |d| d.child(chevron(&icon, t))),
            );
        div()
            .border_b_1()
            .border_color(rgb(t.border))
            .child(header)
            .when(expanded, |d| d.child(self.withdrawn_detail(q, t, cx)))
    }
}

fn chevron(icon: &Icon, t: Theme) -> Div {
    div()
        .map(crate::hit!("withdrawn chevron"))
        .flex_none()
        .child(icon.draw(14., t.muted))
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
    fn withdrawn_detail(&self, q: &Question, t: Theme, cx: &Context<Self>) -> Div {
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
