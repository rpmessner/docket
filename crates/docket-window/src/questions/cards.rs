use super::feedback::{COLLAPSE, State};
use super::{Action, Command, Kind, Question, Response, Shell, Status, Theme, waiting};
use crate::kit::{self, State as Rail};
use crate::selection::Pane::Questions;
use crate::theme::Icon;
use gpui::{
    Animation, AnimationExt, Div, FontWeight, MouseButton, SharedString, div, prelude::*, px, rgb,
};

pub(crate) struct Inputs<'a> {
    pub editor: Option<&'a gpui::Entity<crate::editor::Editor>>,
    pub marked: Option<&'a std::collections::BTreeSet<usize>>,
    pub always: Option<gpui::Stateful<Div>>,
    pub resend: bool,
    pub dismiss: bool,
    pub online: bool,
    pub remote_repeated: Option<bool>,
}

struct PullTitle(SharedString, Theme);

impl Render for PullTitle {
    fn render(&mut self, window: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        let t = self.1.for_window(window);
        div()
            .map(crate::hit!("full pull title"))
            .max_w(px(360.))
            .p_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.background))
            .text_color(rgb(t.foreground))
            .text_sm()
            .child(self.0.clone())
    }
}

impl Theme {
    pub(crate) fn recorded(self, message: String, warning: bool) -> Div {
        div()
            .truncate()
            .text_size(px(16.))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(if warning { self.needs_you } else { self.closed }))
            .child(message)
    }
}

fn stack() -> Div {
    div().flex().flex_col().gap_2().min_w_0()
}
fn row() -> Div {
    div().flex().flex_wrap().items_center().gap_2()
}
fn secondary_actions(
    t: Theme,
    ask: gpui::Stateful<Div>,
    later: Option<gpui::Stateful<Div>>,
) -> Div {
    match (t.is_light(), later) {
        (true, Some(later)) => {
            let fill = rgb(t.wash(t.foreground, 10));
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(ask.bg(fill))
                .child(later.bg(fill))
        }
        (_, later) => kit::group(t)
            .child(ask.border_0())
            .children(later.map(Styled::border_0)),
    }
}
fn label(text: &'static str, t: Theme) -> Div {
    div().text_xs().text_color(rgb(t.muted)).child(text)
}
fn check_mark(t: Theme, checked: bool) -> Div {
    div()
        .size(px(18.))
        .flex_none()
        .rounded(px(5.))
        .border_2()
        .border_color(rgb(t.needs_you))
        .bg(rgb(t.well))
        .when(checked, |b| b.child(Icon::Check.draw(14., t.accent)))
}
fn toggled(checked: bool) -> gpui::Toggled {
    if checked {
        gpui::Toggled::True
    } else {
        gpui::Toggled::False
    }
}
fn question_frame(t: Theme) -> Div {
    stack()
        .map(crate::hit!("measured question"))
        .p(px(18.))
        .gap(px(12.))
        .rounded(px(11.))
        .bg(rgb(t.surface))
        .border_1()
        .border_color(rgb(t.border))
}
fn card_text(text: impl IntoElement, compact: bool) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .whitespace_normal()
        .when(compact, |d| d.line_clamp(2).text_ellipsis())
        .child(text)
}
fn title_line(t: Theme, kind: Kind, title: impl IntoElement, first_line: bool) -> Div {
    let icon = match kind {
        Kind::Confirm => Icon::Approved,
        Kind::Design | Kind::Choice | Kind::Multi | Kind::Review => Icon::Layers,
        Kind::Text => Icon::Pen,
    };
    div()
        .flex()
        .items_center()
        .when(first_line, Styled::items_start)
        .gap_2()
        .text_color(rgb(t.foreground))
        .child(icon.draw(14., t.muted).when(first_line, |i| i.mt(px(5.))))
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
}
fn inline_recommendation(q: &Question) -> bool {
    waiting(q)
        && matches!(q.header.kind, Kind::Choice | Kind::Multi)
        && q.header
            .recommendation
            .as_ref()
            .is_some_and(|rec| q.header.options.contains(rec))
}
fn recommendation(t: Theme, text: impl IntoElement) -> Div {
    kit::group(t)
        .p_1()
        .px_2()
        .text_color(rgb(t.foreground))
        .items_center()
        .gap_2()
        .child(
            t.pill(t.accent)
                .map(crate::hit!("recommendation"))
                .rounded(px(6.))
                .h(px(20.))
                .px(px(7.))
                .child("Recommended"),
        )
        .child(text)
}
fn evidence_group(t: Theme) -> Div {
    stack().gap_1().child(label("Evidence", t))
}
fn meta_items() -> Div {
    row().gap_x_3().gap_y_1()
}
fn asker(q: &Question) -> &str {
    q.header
        .asked_by
        .as_ref()
        .map_or("No terminal", |a| a.name.as_deref().unwrap_or(&a.address))
}
fn answer(a: &Action) -> String {
    match a {
        Action::Accept => "Accepted".into(),
        Action::Write(s) => s.clone(),
        Action::Pick(items) | Action::AddEvidence(items) => items.join(", "),
        Action::SetAside => "Not now".into(),
        Action::RequestEvidence => "Asked for more evidence".into(),
        Action::Reopen => "Reopened".into(),
        Action::Withdraw => "Withdrawn".into(),
        Action::Review(verdict) => crate::results::verdict_label(verdict),
    }
}
pub(super) fn receipt(action: &Action) -> String {
    match action {
        Action::SetAside => "Set aside".into(),
        Action::Write(_) | Action::Pick(_) => format!(
            "Answered: {}",
            answer(action)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        ),
        Action::Accept
        | Action::RequestEvidence
        | Action::AddEvidence(_)
        | Action::Reopen
        | Action::Withdraw
        | Action::Review(_) => answer(action),
    }
}

fn question_warning(t: Theme, record: &docket_core::question::UnreadableQuestion) -> Div {
    let subject = record.ticket.as_ref().unwrap_or(&record.id);
    kit::unreadable_record(t, format!("{subject} · Question unreadable"))
        .mt_3()
        .map(crate::hit!(format!("question unreadable {subject}")))
}

impl Shell {
    pub(crate) fn ticket_question(
        &mut self,
        root: &std::path::Path,
        id: &str,
        cx: &mut Context<Self>,
    ) {
        if self.all_projects() {
            if self.transition(crate::Event::ShowQuestions, None).is_ok() {
                self.set_row(crate::scope::Row::Question(root.to_owned(), id.to_owned()));
                self.scroll.questions = gpui::ScrollHandle::default();
                cx.notify();
            }
        } else if self.checkout_root() == Some(root) {
            self.click_question(id, Command::Focus, cx);
        }
    }
    pub(crate) fn badge(
        &self,
        repo: &docket_core::Repository,
        ticket: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        let id = self
            .checkout_questions(&repo.root)
            .iter()
            .find(|q| q.header.ticket.as_deref() == Some(ticket) && waiting(q))?
            .header
            .id
            .clone();
        let root = repo.root.clone();
        Some(
            div()
                .id(SharedString::from(format!("badge-{ticket}")))
                .map(crate::hit!("question badge"))
                .size(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(Icon::Question.draw(14., t.needs_you))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    s.ticket_question(&root, &id, cx);
                })),
        )
    }
    // The watcher can reorder the store immediately after a write. Keep the
    // original sort keys and card until its own exit has completed.
    pub(crate) fn waiting_cards(&self) -> (Vec<&Question>, usize) {
        let exits = &self.inbox.exits;
        let mut open: Vec<_> = self
            .questions()
            .iter()
            .filter(|q| waiting(q) && !exits.contains_key(&q.header.id))
            .chain(exits.values().map(|exit| &exit.original))
            .collect();
        open.sort_by_key(|q| {
            (
                self.desk.question.as_ref() != Some(&q.header.id),
                q.header.status == Status::SetAside,
                &q.header.created,
                &q.header.id,
            )
        });
        (open, self.waiting_count(self.repo))
    }
    pub(crate) fn question_cards(&self, t: Theme, cx: &Context<Self>) -> Div {
        if self.all_projects() {
            return self.combined_questions(t, cx);
        }
        let (open, count) = self.waiting_cards();
        let unreadable = self
            .checkout_root()
            .zip(self.model.as_ref())
            .map_or(&[][..], |(root, model)| model.partial_questions(root));
        let title = if count == 0 && self.inbox.highlight.is_none() {
            if unreadable.is_empty() {
                "Nothing is waiting on you. See Answered for past decisions.".to_owned()
            } else {
                "Questions".to_owned()
            }
        } else {
            format!("Waiting on you · {count}")
        };
        let mut list = stack().p_4().gap_0().child(
            div()
                .when(
                    count != 0 || !unreadable.is_empty() || self.inbox.highlight.is_some(),
                    |d| d.text_size(px(18.)),
                )
                .when(self.inbox.highlight.is_some(), |d| {
                    d.text_color(rgb(t.closed))
                })
                .child(title),
        );
        list = list.children(unreadable.iter().map(|record| question_warning(t, record)));
        for q in open {
            list = list.child(self.waiting_card(q, t, cx));
        }
        let mut items = self
            .questions()
            .iter()
            .rev()
            .filter(|q| {
                q.header.status == Status::NeedsEvidence
                    && !self.inbox.exits.contains_key(&q.header.id)
            })
            .peekable();
        if items.peek().is_some() {
            list = list.child(
                div()
                    .pt_3()
                    .text_size(px(16.))
                    .child("Waiting for evidence"),
            );
        }
        for q in items {
            list = list.child(div().pt_3().child(self.question_card(q, t, cx)));
        }
        list
    }
    fn combined_questions(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut list = stack().p_3();
        if let crate::scope::Row::Question(root, id) = self.combined_row() {
            list = list.child(
                row()
                    .justify_between()
                    .child(crate::model::name(root))
                    .child(
                        kit::navigation_link(
                            t,
                            "all-questions",
                            "Back to questions".into(),
                            kit::LinkArrow::Back,
                            Rail::Rest,
                        )
                        .tab_stop(false)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.navigate(crate::Event::ShowQuestions, cx);
                        })),
                    ),
            );
            return match self
                .inbox
                .exits
                .get(id)
                .map(|e| &e.original)
                .or_else(|| self.question(id))
            {
                Some(q) => list.child(self.waiting_card(q, t, cx)),
                None => list.child("This question is no longer available."),
            };
        }
        let mut items = Vec::new();
        for (i, repo) in self
            .model
            .iter()
            .flat_map(crate::model::Model::active_projects)
        {
            for q in self
                .repo_questions(i)
                .iter()
                .filter(|q| waiting(q) || q.header.status == Status::NeedsEvidence)
            {
                items.push((&repo.root, q));
            }
        }
        items.sort_by_key(|(root, q)| (&q.header.created, *root, &q.header.id));
        list = list.child(format!(
            "{} waiting · Oldest first",
            self.queue_count(false)
        ));
        if let Some(model) = &self.model {
            list = list.children(model.active_projects().flat_map(|(_, repo)| {
                model
                    .partial_questions(&repo.root)
                    .iter()
                    .map(|record| question_warning(t, record))
            }));
        }
        for (i, (root, q)) in items.into_iter().enumerate() {
            let name = crate::model::name(root);
            let target = crate::scope::Row::Question(root.clone(), q.header.id.clone());
            list = list.child(
                stack()
                    .id(("combined-question", i))
                    .gap_1()
                    .rounded_md()
                    .p_3()
                    .bg(rgb(t.surface))
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(t.border)))
                    .map(crate::hit!(format!("Question {name}")))
                    .child(
                        div()
                            .text_color(rgb(t.accent))
                            .child(format!("{name} · {}", q.header.status.as_str())),
                    )
                    .child(q.header.title.clone())
                    .when_some(q.header.ticket.as_deref(), |row, id| {
                        crate::number::reveal(row, id, false, t)
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if s.all_projects() {
                            s.set_row(target.clone());
                            s.scroll.questions = gpui::ScrollHandle::default();
                            cx.notify();
                        }
                    })),
            );
        }
        list
    }
    pub(crate) fn needs_you_question(&self, id: &str, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let card = self
            .inbox
            .exits
            .get(id)
            .map(|exit| &exit.original)
            .or_else(|| self.question(id))?;
        let (content, actions) = self.question_parts(card, true, t, cx);
        Some(
            stack()
                .gap_0()
                .flex_1()
                .min_h_0()
                .child(crate::scroll_cue::wrap(
                    div()
                        .id("review-desk-question")
                        .track_scroll(&self.scroll.questions)
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(content),
                    &self.scroll.questions,
                    t.background,
                    t,
                ))
                .children(actions.map(|actions| Self::review_action_rail(actions, t))),
        )
    }

    fn waiting_card(&self, q: &Question, t: Theme, cx: &Context<Self>) -> gpui::AnyElement {
        let id = &q.header.id;
        let content = div().pt_3().child(self.question_card(q, t, cx));
        let shell = cx.entity();
        let key = id.clone();
        let Some(exit) = self.inbox.exits.get(id) else {
            return div()
                .child(content)
                .on_children_prepainted(move |bounds, _, cx| {
                    if let Some(card) = bounds.first() {
                        shell.update(cx, |s, _| {
                            if let Some(height) = s.inbox.heights.get_mut(&key) {
                                *height = card.size.height;
                            }
                        });
                    }
                })
                .into_any_element();
        };
        let height = exit.height;
        let wrapper = div()
            .overflow_hidden()
            .child(content.when(height > px(0.), |d| d.h(height)));
        if height <= px(0.) {
            return wrapper.into_any_element();
        }
        let resize = move |d: Div, fraction: f32| {
            d.h(px(f32::from(height).mul_add(fraction, 0.)))
                .opacity(fraction)
        };
        if exit.phase != State::Leaving || self.inbox.snapshot {
            return resize(wrapper, exit.remaining).into_any_element();
        }
        wrapper
            .with_animation(
                SharedString::from(format!("collapse-{id}")),
                // Use GPUI's timer-backed wakes: Wayland can coalesce frame
                // callbacks for the entire exit on a busy display.
                Animation::new(COLLAPSE)
                    .with_max_fps(60.)
                    .with_easing(gpui::ease_in_out),
                move |d, progress| {
                    let key = key.clone();
                    let shell = shell.clone();
                    let fraction = progress.mul_add(-1., 1.);
                    // ui shot renders a new window. Freeze the last painted frame
                    // there rather than starting another animation at full height.
                    resize(d, fraction).on_children_prepainted(move |_, _, cx| {
                        shell.update(cx, |s, _| {
                            if let Some(exit) = s.inbox.exits.get_mut(&key) {
                                exit.remaining = fraction;
                            }
                        });
                    })
                },
            )
            .into_any_element()
    }
    fn question_ticket(
        &self,
        q: &Question,
        ticket: &str,
        label: Div,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        if !self.all_projects()
            || self.inbox.exits.contains_key(&q.header.id)
            || self
                .decision_checkout()
                .and_then(crate::model::Checkout::readable)
                .is_none_or(|r| r.get(ticket).is_none())
        {
            return label;
        }
        let id = q.header.id.clone();
        let target = ticket.to_owned();
        div().child(
            crate::evidence::link("question-ticket", label, t, cx, true, move |s, cx| {
                s.inbox.error = s
                    .open_target(&target, Some(&id), &[])
                    .err()
                    .map(|error| (id.clone(), error));
                cx.notify();
            })
            .map(crate::hit!(format!("question ticket {ticket}"))),
        )
    }

    fn question_meta(&self, q: &Question, t: Theme, cx: &Context<Self>) -> Div {
        let h = &q.header;
        let id = &h.id;
        let exit = self.inbox.exits.get(id);
        // Gaps separate whole items without leaving punctuation at line breaks.
        let item = |text: String| {
            div()
                .max_w_full()
                .truncate()
                .child(Questions.plain(cx, text))
        };
        let mut items = meta_items();
        let needs_you = waiting(q)
            && (!self.desk_question_reader(id) || h.status == Status::Open)
            && exit.is_none()
            && (h.kind != Kind::Design || self.superseded_by(id).is_none());
        if needs_you {
            items = items.child(item(format!(
                "For {}",
                self.owner_name().unwrap_or("the owner")
            )));
        }
        let asker = asker(q);
        let mut meta = stack().gap_1().text_xs().text_color(rgb(t.muted));
        if let Some(url) = &h.pull
            && let Some((repo, number)) = docket_core::question::pull_identity(url)
            && let Some(n) = q.evidence.iter().position(|item| item == url)
        {
            let key = id.clone();
            let title = self
                .pull_title(url)
                .map_or_else(String::new, |title| format!(" · {title}"));
            let subject = SharedString::from(format!("{repo} #{number}{title} ↗"));
            meta = meta.child(
                div()
                    .id("pull-subject")
                    .map(crate::hit!("pull subject"))
                    .w_full()
                    .truncate()
                    .text_color(rgb(t.accent))
                    .child(Questions.plain(cx, subject.clone()))
                    .tooltip(move |_, cx| cx.new(|_| PullTitle(subject.clone(), t)).into())
                    .when(exit.is_none(), |link| {
                        link.cursor_pointer()
                            .hover(Styled::underline)
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.click_question(&key, Command::Inspect(n), cx);
                            }))
                    }),
            );
        } else if let Some(ticket) = &h.ticket {
            let subject = if h.kind == Kind::Design {
                t.pill(t.accent)
                    .max_w_full()
                    .child(item(format!("Design for {ticket}")))
            } else {
                item(ticket.clone()).map(crate::hit!("question number"))
            };
            items = items.child(self.question_ticket(q, ticket, subject, t, cx));
        }
        let status = if exit.is_some() {
            "recorded"
        } else {
            h.status.as_str()
        };
        if h.kind == Kind::Design && self.split_visible() && self.decision_width() < 560 {
            meta = meta.child(items);
            items = meta_items();
        }
        let meta = meta.child(
            items
                .child(item(asker.to_owned()))
                .child(item(status.to_owned()))
                .child(item(id.clone())),
        );
        div()
            .flex()
            .gap_2()
            .items_center()
            .child(div().flex_1().min_w_0().text_size(px(11.5)).child(meta))
            .when(needs_you, |d| {
                d.child(
                    t.pill(t.needs_you)
                        .map(crate::hit!("question needs you"))
                        .child("Needs you"),
                )
            })
    }
    pub(crate) fn engage_question(&mut self, id: String, cx: &mut Context<Self>) {
        self.begin_visit();
        self.desk.engaged = Some(id);
        self.layout(crate::desk::Event::Decisions);
        cx.notify();
    }
    // Plain references only: the interactive ask renderer resolves links in the active checkout.
    pub(crate) fn far_question(
        q: &Question,
        source: &str,
        t: Theme,
        interactive: bool,
        cx: &Context<Self>,
    ) -> Div {
        let h = &q.header;
        let meta = meta_items()
            .text_xs()
            .text_color(rgb(t.muted))
            .child(
                div()
                    .map(crate::hit!(source.to_owned()))
                    .child(Questions.plain(cx, source.to_owned())),
            )
            .child(Questions.plain(cx, "For the owner"))
            .children(h.ticket.clone().map(|id| Questions.plain(cx, id)))
            .children(h.pull.clone().map(|url| Questions.plain(cx, url)))
            .child(Questions.plain(cx, asker(q).to_owned()))
            .child(Questions.plain(cx, h.status.as_str()))
            .child(Questions.plain(cx, h.id.clone()));
        let mut card = question_frame(t)
            // Review can nest a second, previously viewed question in the same card.
            .gap_1()
            .p_3()
            .flex_none()
            .child(meta)
            .child(
                title_line(t, h.kind, Questions.plain(cx, h.title.clone()), false)
                    .map(crate::hit!(h.title.clone())),
            )
            .child(Questions.plain(cx, q.ask.clone()));
        if !(interactive && waiting(q) && matches!(h.kind, Kind::Choice | Kind::Multi)) {
            for option in &h.options {
                card = card.child(Questions.plain(cx, format!("• {option}")));
            }
        }
        if let Some(rec) = &h.recommendation
            && !(interactive && inline_recommendation(q))
        {
            #[cfg(test)]
            let text = format!("Recommendation: {rec}");
            card = card.child(recommendation(
                t,
                div()
                    .map(crate::hit!(text.clone()))
                    .child(Questions.plain(cx, rec.clone())),
            ));
        }
        if !q.evidence.is_empty() {
            let mut evidence = evidence_group(t).map(crate::hit!("Evidence"));
            for (i, name) in q.evidence.iter().enumerate() {
                // A previous review cannot fetch against a newer record version.
                let name = if docket_core::forge::image_repo(name).is_some() {
                    name.split_once("/blob/")
                        .map_or(name.as_str(), |(_, path)| {
                            path.trim_end_matches("?raw=true")
                        })
                } else {
                    name.as_str()
                };
                evidence = evidence.child(
                    div()
                        .text_color(rgb(t.accent))
                        .child(Questions.plain(cx, format!("{}. {name}", i.saturating_add(1)))),
                );
            }
            card = card.child(evidence);
        }
        if let Some(a) = &h.answer {
            card = card.child(Questions.plain(cx, format!("Your answer: {}", answer(a))));
        }
        card
    }
    fn compact_question(&self, q: &Question) -> bool {
        let h = &q.header;
        h.kind != Kind::Design
            && h.status == Status::Open
            && self.desk.engaged.as_ref() != Some(&h.id)
    }
    fn previous_answer(q: &Question, t: Theme, cx: &Context<Self>) -> Option<Div> {
        if q.header.status != Status::Open {
            return None;
        }
        let reopen = q
            .history
            .iter()
            .rposition(|entry| entry.action == Action::Reopen)?;
        let previous = q.history.get(..reopen)?.iter().rev().find(|entry| {
            matches!(
                entry.action,
                Action::Accept | Action::Write(_) | Action::Pick(_)
            )
        })?;
        let now = jiff::Zoned::now();
        let date = |value: &str| {
            value.parse().map_or_else(
                |_| value.to_owned(),
                |at| crate::answered::date(at, &now, false),
            )
        };
        let reopened = date(&q.history.get(reopen)?.at);
        let asked = date(&q.header.created);
        Some(
            stack()
                .gap_1()
                .p_3()
                .rounded_md()
                .bg(rgb(t.surface))
                .map(crate::hit!("previous answer"))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(t.foreground))
                        .child(format!("Reopened {reopened} · Originally asked {asked}")),
                )
                .child(Questions.plain(
                    cx,
                    format!(
                        "Previous answer · {}: {}",
                        date(&previous.at),
                        answer(&previous.action)
                    ),
                )),
        )
    }

    fn question_title(&self, q: &Question, t: Theme, cx: &Context<Self>) -> Div {
        let h = &q.header;
        let title = card_text(
            Questions.plain(cx, h.title.clone()),
            self.compact_question(q),
        )
        .map(crate::hit!("title slot"));
        title_line(t, h.kind, title, h.kind != Kind::Design)
    }
    fn question_recommendation(&self, q: &Question, t: Theme, cx: &Context<Self>) -> Option<Div> {
        if inline_recommendation(q) && !self.inbox.exiting(&q.header.id) {
            return None;
        }
        let rec = q.header.recommendation.as_ref()?;
        let text = card_text(Questions.plain(cx, rec.clone()), false)
            .map(crate::hit!("recommendation slot"));
        Some(recommendation(t, text))
    }
    pub(crate) fn question_card(
        &self,
        q: &Question,
        t: Theme,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let (card, actions) = self.question_parts(q, false, t, cx);
        card.children(actions)
    }

    pub(crate) fn question_parts(
        &self,
        q: &Question,
        desk: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> (gpui::Stateful<Div>, Option<Div>) {
        let h = &q.header;
        let id = &h.id;
        let exit = self.inbox.exits.get(id);
        let key = id.clone();
        let mut card = question_frame(t)
            .on_key_down(kit::tab_key)
            .when(h.kind == Kind::Design, |frame| frame.gap_1().p_3())
            .id(SharedString::from(id.clone()))
            .when(exit.is_none() && !q.evidence.is_empty(), |d| {
                d.when_some(self.inbox_root(), |d, root| {
                    d.child(crate::menu::mark(
                        cx,
                        crate::menu::Subject::Question(root.to_owned(), id.clone()),
                    ))
                })
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, _, _, cx| {
                    if !s.selection.defer_question(&key) {
                        s.engage_question(key.clone(), cx);
                    }
                }),
            )
            .when(exit.is_some(), Styled::h_full)
            .border_color(rgb(if exit.is_some() {
                t.muted
            } else if self.desk.question.as_ref() == Some(id) {
                t.accent
            } else {
                t.border
            }))
            .when(desk, |frame| {
                frame.border_0().bg(rgb(t.background)).p_5().gap_3()
            })
            .text_size(px(if desk { 15. } else { 13. }))
            .text_color(rgb(t.muted))
            .child(self.question_meta(q, t, cx))
            .child(if desk {
                div()
                    .text_size(px(23.))
                    .line_height(px(29.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(t.foreground))
                    .map(crate::hit!("title slot"))
                    .child(Questions.plain(cx, h.title.clone()))
            } else {
                self.question_title(q, t, cx)
            })
            .children(desk.then(|| Self::previous_answer(q, t, cx)).flatten())
            .child(if exit.is_some() {
                Questions.plain(cx, q.ask.clone())
            } else {
                div()
                    .map(crate::hit!("ask text"))
                    .child(crate::prose::Prose::new(t, self, cx).ask(q))
                    .into_any_element()
            })
            .children(self.question_recommendation(q, t, cx));
        let mut skip = 0;
        if let Some(exit) = exit
            && h.kind == Kind::Design
        {
            return (
                card.child(t.recorded(format!("✓  {}", exit.label), false)),
                None,
            );
        }
        let mut confirm = None;
        if h.kind == Kind::Design {
            let (proposal, count, expanded) =
                if desk && waiting(q) && self.superseded_by(id).is_none() {
                    let (view, count, action) = self.design_desk(q, t, cx);
                    confirm = action;
                    (view, count, true)
                } else {
                    self.design_card(q, t, cx)
                };
            card = card.child(proposal);
            if !expanded {
                return (card, None);
            }
            skip = count;
        }
        if q.evidence.len() > skip {
            card = card.child(self.question_evidence(q, skip, t, cx));
        }
        if let Some(exit) = exit {
            return (
                card.child(t.recorded(format!("✓  {}", exit.label), false)),
                None,
            );
        }
        self.question_reply(card, q, desk, confirm, t, cx)
    }
    fn question_evidence(&self, q: &Question, skip: usize, t: Theme, cx: &Context<Self>) -> Div {
        let id = &q.header.id;
        let exit = self.inbox.exits.get(id);
        let mut evidence = evidence_group(t);
        for (n, name) in q.evidence.iter().enumerate().skip(skip) {
            let key = id.clone();
            evidence = evidence.child(
                crate::evidence::link(
                    ("evidence", n),
                    Questions.plain(cx, format!("{}. {name}", n.saturating_add(1))),
                    t,
                    cx,
                    exit.is_none(),
                    move |s, cx| {
                        s.click_question(&key, Command::Inspect(n), cx);
                    },
                )
                .map(crate::hit!("evidence"))
                .flex()
                .items_center()
                .gap_2()
                .rounded_md()
                .px_2()
                // Keep a list of files compact enough for the card's evidence menu.
                .when(q.evidence.len().saturating_sub(skip) == 1, Styled::py_2)
                .bg(rgb(t.chrome))
                .underline()
                .when(exit.is_none(), |link| {
                    link.role(gpui::Role::Link)
                        .aria_label(name.clone())
                        .focusable()
                        .tab_stop(true)
                        .focus_visible(|d| kit::ring(d, t))
                })
                .child(Icon::Document.draw(14., t.accent)),
            );
        }
        evidence
    }
    fn question_reply(
        &self,
        mut card: gpui::Stateful<Div>,
        q: &Question,
        desk: bool,
        confirm: Option<gpui::Stateful<Div>>,
        t: Theme,
        cx: &Context<Self>,
    ) -> (gpui::Stateful<Div>, Option<Div>) {
        let h = &q.header;
        let id = &h.id;
        if let Some(error) = self.inbox.card_error(id) {
            card = card.child(
                div()
                    .text_color(rgb(t.colors[2]))
                    .child(Questions.plain(cx, error.to_owned())),
            );
        }
        if let Some(a) = &h.answer {
            card = card.child(
                stack()
                    .gap_1()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(t.well))
                    .child(
                        row()
                            .child(Icon::Approved.draw(14., t.muted))
                            .child(label("Your answer", t)),
                    )
                    .child(Questions.plain(cx, answer(a))),
            );
        }
        if h.kind == Kind::Design && self.superseded_by(id).is_some() {
            return (card, None);
        }
        let (inputs, actions) = self.responses(q, desk, confirm, t, cx);
        let rendered = card.children(self.delivery_notice(q, t));
        if desk {
            (rendered.child(inputs), Some(actions))
        } else {
            (rendered.child(inputs.child(actions)), None)
        }
    }
    fn delivery_notice(&self, q: &Question, t: Theme) -> Option<Div> {
        let h = &q.header;
        let id = &h.id;
        let notice = self
            .inbox
            .notices
            .get(id)
            .filter(|n| n.revision == q.history.len())?;
        let verb = match h.status {
            Status::Answered => "Answered",
            Status::NeedsEvidence => "Evidence requested",
            Status::Open => "Reopened",
            Status::SetAside | Status::Withdrawn | Status::Absent => "Saved",
        };
        let target = &notice.target;
        let message = match &notice.result {
            Some(Ok(())) => format!("{verb} · sent to {target}"),
            None => format!("{verb} · sending notice…"),
            Some(Err(reason)) => format!(
                "{verb} · notice not delivered to {target}: {reason}. Saved on disk. Choose Resend to try again."
            ),
        };
        Some(
            div()
                .text_color(rgb(if matches!(notice.result, Some(Err(_))) {
                    t.needs_you
                } else {
                    t.closed
                }))
                .child(message),
        )
    }
    // A delayed click belongs to the painted checkout, even when the next
    // checkout has a question with the same id.
    pub(super) fn reply_to(
        &self,
        id: &str,
    ) -> impl Fn(&mut Self, Response, &mut Context<Self>) + Clone + use<> {
        let root = self.inbox_root().map(std::path::Path::to_owned);
        let id = id.to_owned();
        move |shell, response, cx| {
            if root.is_some() && shell.inbox_root() == root.as_deref() {
                shell.click_question(&id, Command::Reply(response), cx);
            }
        }
    }
    fn always_checkbox(
        &self,
        q: &Question,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        if !waiting(q) || !q.header.kind.allows_standing_answer() {
            return None;
        }
        let root = self.inbox_root()?.to_owned();
        let id = q.header.id.clone();
        let revision = q.history.len();
        let checked = self.inbox.always.get(&id) == Some(&revision);
        let text = "Always give this answer";
        Some(
            kit::control(
                t,
                "always",
                text.into(),
                kit::Kind::Check,
                t.accent,
                Rail::Rest,
            )
            .bg(gpui::transparent_black())
            .border_color(gpui::transparent_black())
            .px_1()
            .gap_2()
            .when(q.header.kind == Kind::Choice, |d| d.h(px(26.)))
            .aria_toggled(toggled(checked))
            .child(check_mark(t, checked))
            .child(text)
            .on_click(cx.listener(move |s, _, _, cx| {
                if s.inbox_root() == Some(root.as_path())
                    && s.question(&id).is_some_and(|q| {
                        waiting(q)
                            && q.header.kind.allows_standing_answer()
                            && q.history.len() == revision
                    })
                {
                    if s.inbox.always.get(&id) == Some(&revision) {
                        s.inbox.always.remove(&id);
                    } else {
                        s.inbox.always.insert(id.clone(), revision);
                    }
                    cx.notify();
                }
            })),
        )
    }
    fn responses(
        &self,
        q: &Question,
        desk: bool,
        confirm: Option<gpui::Stateful<Div>>,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Div, Div) {
        let id = &q.header.id;
        let inputs =
            Inputs {
                editor: self.inbox.editors.get(id),
                marked: self.inbox.marked.get(id),
                always: self.always_checkbox(q, t, cx),
                online: true,
                remote_repeated: None,
                resend: self.inbox.notices.get(id).is_some_and(|n| {
                    n.revision == q.history.len() && matches!(n.result, Some(Err(_)))
                }),
                dismiss: self.timed_out_target(q).is_some(),
            };
        let ticket = q.header.ticket.as_deref();
        let reply = self.reply_to(id);
        if desk {
            let chat = ticket.and_then(|ticket| self.desk_chat(ticket, t, cx));
            return Self::desk_answer_sections(q, t, cx, inputs, chat, confirm, reply);
        }
        let chat = ticket.and_then(|ticket| self.local_chat(ticket, t, cx));
        Self::answer_sections(q, t, cx, inputs, chat, reply)
    }

    pub(crate) fn desk_answer_sections(
        q: &Question,
        t: Theme,
        cx: &Context<Self>,
        mut inputs: Inputs<'_>,
        chat: Option<(Div, Option<Div>)>,
        confirm: Option<gpui::Stateful<Div>>,
        reply: impl Fn(&mut Self, Response, &mut Context<Self>) + Clone + 'static,
    ) -> (Div, Div) {
        use crate::menu::row::{Item, desk_footer, trailing_desk_footer};
        let h = &q.header;
        let mut body = stack()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(kit::tab_key);
        let mut primary = div().children(confirm);
        let mut menu = Vec::new();
        let item = |label, icon, response: Response| {
            let reply = reply.clone();
            Item::action(label, icon, move |shell, _, cx| {
                reply(shell, response.clone(), cx);
            })
        };
        if waiting(q) {
            let mut always = inputs.always.take();
            let choices = matches!(h.kind, Kind::Choice | Kind::Multi);
            if inputs.online && choices {
                body = body.child(Self::options(
                    q,
                    t,
                    cx,
                    inputs.marked,
                    always.take(),
                    reply.clone(),
                ));
            }
            let (fields, written) =
                Self::desk_written_answer(body, h.kind, &inputs, t, cx, reply.clone());
            let typed = written.is_some();
            body = fields.children(always);
            primary = primary.children(written);
            if !inputs.online {
                return (body, div());
            }
            if h.kind == Kind::Confirm {
                if typed {
                    menu.push(item(
                        "Accept the recommendation",
                        Icon::Approved,
                        Response::Accept,
                    ));
                } else {
                    primary = primary.child(Self::response_buttons(t, cx, reply.clone())(
                        "accept",
                        "Accept",
                        inputs.remote_repeated != Some(true),
                        Response::Accept,
                    ));
                }
            }
            menu.push(item(
                "Ask for more evidence",
                Icon::Document,
                Response::RequestEvidence,
            ));
            if h.status == Status::Open {
                menu.push(item("Not now", Icon::Archive, Response::SetAside));
            }
        } else if inputs.online && h.status == Status::Answered {
            primary = primary.child(Self::response_buttons(t, cx, reply.clone())(
                "reopen",
                "Change answer",
                false,
                Response::Reopen,
            ));
        }
        if inputs.online && inputs.resend {
            menu.push(item("Resend", Icon::Refresh, Response::Resend));
        }
        if inputs.online && inputs.dismiss {
            let id = h.id.clone();
            menu.push(Item::action("Dismiss", Icon::Error, move |s, _, cx| {
                s.dismiss_notice(&id);
                cx.notify();
            }));
        }
        let footer = if inputs.remote_repeated.is_some() {
            trailing_desk_footer(
                "far-question",
                &h.id,
                primary,
                menu,
                chat,
                t,
                cx.weak_entity(),
            )
        } else {
            desk_footer("question", &h.id, primary, menu, chat, t, cx.weak_entity())
        };
        (body, footer)
    }
    fn desk_written_answer(
        mut body: Div,
        kind: Kind,
        inputs: &Inputs<'_>,
        t: Theme,
        cx: &Context<Self>,
        reply: impl Fn(&mut Self, Response, &mut Context<Self>) + 'static,
    ) -> (Div, Option<gpui::Stateful<Div>>) {
        let Some(input) = inputs.editor else {
            return (body, None);
        };
        body = body
            .child(label(
                if kind == Kind::Text {
                    "Write your answer"
                } else {
                    "Or write an answer"
                },
                t,
            ))
            .child(input.clone());
        if !inputs.online || (kind != Kind::Design && input.read(cx).text.trim().is_empty()) {
            return (body, None);
        }
        let (caption, inline) = match kind {
            Kind::Design => ("Send written answer", true),
            Kind::Choice | Kind::Multi => ("Send answer", true),
            Kind::Confirm | Kind::Text | Kind::Review => ("Send answer", false),
        };
        let filled = !inline && inputs.remote_repeated != Some(true);
        let button = Self::write_answer_button(filled, caption, input.clone(), t, cx, reply);
        if inline {
            (body.child(row().child(button)), None)
        } else {
            (body, Some(button))
        }
    }

    fn write_answer_button(
        filled: bool,
        label: &'static str,
        input: gpui::Entity<crate::editor::Editor>,
        t: Theme,
        cx: &Context<Self>,
        reply: impl Fn(&mut Self, Response, &mut Context<Self>) + 'static,
    ) -> gpui::Stateful<Div> {
        let style = if filled {
            kit::Kind::Primary
        } else {
            kit::Kind::Secondary
        };
        kit::control(t, "write", label.into(), style, t.accent, Rail::Rest)
            .px_2()
            .on_click(cx.listener(move |s, _, _, cx| {
                let text = input.read(cx).text.clone();
                reply(s, Response::Write(text), cx);
            }))
    }

    fn response_buttons<'a>(
        t: Theme,
        cx: &'a Context<Self>,
        reply: impl Fn(&mut Self, Response, &mut Context<Self>) + Clone + 'static,
    ) -> impl Fn(&'static str, &'static str, bool, Response) -> gpui::Stateful<Div> + 'a {
        move |name, text, primary, response| {
            let send = reply.clone();
            let kind = if primary {
                kit::Kind::Primary
            } else {
                kit::Kind::Secondary
            };
            kit::control(t, name, text.into(), kind, t.accent, Rail::Rest)
                .px_2()
                .on_click(cx.listener(move |s, _, _, cx| {
                    send(s, response.clone(), cx);
                }))
        }
    }

    fn dismiss_button(id: &str, t: Theme, cx: &Context<Self>) -> gpui::Stateful<Div> {
        let id = id.to_owned();
        kit::control(
            t,
            "dismiss",
            "Dismiss".into(),
            kit::Kind::Secondary,
            t.accent,
            Rail::Rest,
        )
        .px_2()
        .on_click(cx.listener(move |s, _, _, cx| {
            s.dismiss_notice(&id);
            cx.notify();
        }))
    }

    fn answer_sections(
        q: &Question,
        t: Theme,
        cx: &Context<Self>,
        inputs: Inputs<'_>,
        mut chat: Option<Div>,
        reply: impl Fn(&mut Self, Response, &mut Context<Self>) + Clone + 'static,
    ) -> (Div, Div) {
        let h = &q.header;
        let button = Self::response_buttons(t, cx, reply.clone());
        // Expanding a compact title on press moves the button before release.
        let mut body = stack()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(kit::tab_key);
        let mut actions = row().justify_between();
        let mut always = inputs.always;
        if waiting(q) {
            if inputs.online && h.kind == Kind::Confirm {
                let button = button("accept", "Accept", true, Response::Accept);
                body = body.child(row().child(button).children(chat.take()));
            }
            if inputs.online && matches!(h.kind, Kind::Choice | Kind::Multi) {
                body = body.child(Self::options(
                    q,
                    t,
                    cx,
                    inputs.marked,
                    always.take(),
                    reply.clone(),
                ));
            }
            if let Some(input) = inputs.editor {
                body = body
                    .child(label(
                        if h.kind == Kind::Text {
                            "Write your answer"
                        } else {
                            "Or write an answer"
                        },
                        t,
                    ))
                    .child(input.clone());
                if !inputs.online {
                    return (body, div());
                }
                let submit = Self::write_answer_button(
                    h.kind == Kind::Text,
                    "Send answer",
                    input.clone(),
                    t,
                    cx,
                    reply,
                );
                if let Some(always) = always {
                    actions = actions.child(row().child(submit).child(always));
                } else {
                    actions = actions.child(submit);
                }
            }
            if !inputs.online {
                return (body, div());
            }
            let ask = button(
                "ask",
                "Ask for more evidence",
                false,
                Response::RequestEvidence,
            );
            let later = (h.status == Status::Open)
                .then(|| button("later", "Not now", false, Response::SetAside));
            actions = actions.child(secondary_actions(t, ask, later).ml_auto());
        } else if inputs.online && h.status == Status::Answered {
            actions = actions.child(button("reopen", "Change answer", false, Response::Reopen));
        }
        if inputs.online && inputs.resend {
            actions = actions.child(button("retry", "Resend", false, Response::Resend));
        }
        if inputs.online && inputs.dismiss {
            actions = actions.child(Self::dismiss_button(&h.id, t, cx));
        }
        (body, actions.children(chat))
    }
    fn options(
        q: &Question,
        t: Theme,
        cx: &Context<Self>,
        checked: Option<&std::collections::BTreeSet<usize>>,
        always: Option<gpui::Stateful<Div>>,
        reply: impl Fn(&mut Self, Response, &mut Context<Self>) + Clone + 'static,
    ) -> Div {
        let multi = q.header.kind == Kind::Multi;
        let heading = label(
            if multi {
                "Choose one or more"
            } else {
                "Choose one to answer"
            },
            t,
        );
        let heading = match always {
            Some(always) => row().justify_between().child(heading).child(always),
            None => heading,
        };
        let mut options = stack().gap_1().child(heading);
        let mut selected = Vec::new();
        for (n, opt) in q.header.options.iter().enumerate() {
            let marked = checked.is_some_and(|set| set.contains(&n));
            if marked {
                selected.push(opt.clone());
            }
            let send = reply.clone();
            let response = if multi {
                Response::Mark(n)
            } else {
                Response::Pick(vec![opt.clone()])
            };
            let recommended = q.header.recommendation.as_ref() == Some(opt);
            let kind = if multi {
                kit::Kind::Check
            } else {
                kit::Kind::Status
            };
            let text = stack()
                .flex_1()
                .gap_1()
                .when(recommended, |d| {
                    d.child(
                        div()
                            .map(crate::hit!("Recommended"))
                            .text_xs()
                            .text_color(rgb(t.accent))
                            .child("Recommended"),
                    )
                })
                .child(Questions.plain(cx, opt.clone()));
            options = options.child(
                kit::control(t, ("option", n), opt.clone(), kind, t.accent, Rail::Rest)
                    .when(recommended, |d| d.aria_label(format!("Recommended: {opt}")))
                    .h_auto()
                    .min_h(px(32.))
                    .px_2()
                    .py_1()
                    .whitespace_normal()
                    .text_size(px(13.))
                    .bg(rgb(if recommended || marked {
                        t.wash(t.accent, 15)
                    } else {
                        t.background
                    }))
                    .border_color(rgb(if recommended { t.accent } else { t.background }))
                    .when(multi, |d| {
                        d.aria_toggled(toggled(marked)).child(check_mark(t, marked))
                    })
                    .child(text)
                    .when(!multi, |d| d.child(Icon::Right.draw(14., t.accent)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        send(s, response.clone(), cx);
                    })),
            );
        }
        if !selected.is_empty() {
            let send = reply;
            options = options.child(row().child(
                kit::primary(t, "submit-picks", "Send choices".into(), Rail::Rest).on_click(
                    cx.listener(move |s, _, _, cx| {
                        send(s, Response::Pick(selected.clone()), cx);
                    }),
                ),
            ));
        }
        options
    }
}
