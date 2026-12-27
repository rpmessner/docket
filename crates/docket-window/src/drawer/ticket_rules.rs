use crate::{Shell, kit, theme::Theme, view::ticket_rule_words};
use docket_core::{
    Repository, Ticket,
    rules::{
        Settings,
        exception::{Actor, Exception, Field},
    },
    settings::{
        Direction, Reading, Store,
        store::{RuleChange, RulePreview, TicketRules},
    },
};
use gpui::{Div, ElementId, FontWeight, Stateful, div, prelude::*, px, rgb};
use std::path::{Path, PathBuf};

mod flow {
    docket_fsm::machine! {
        states { Viewing, Editing, Preview }
        events { Open, Compare, Cancel, Save }
        effects { Write }
        refusals { NotApplicable }
        transitions {
            Viewing + Open => Editing;
            Editing + Compare => Preview;
            Editing | Preview + Cancel => Viewing;
            Preview + Save => Viewing / [Write];
        }
        refuse {
            Editing | Preview + Open => NotApplicable;
            Viewing | Preview + Compare => NotApplicable;
            Viewing + Cancel => NotApplicable;
            Viewing | Editing + Save => NotApplicable;
        }
    }
}

pub(super) struct Card {
    project: Settings,
    rules: TicketRules,
}

impl Card {
    pub(super) fn read(root: &Path, ticket: &str) -> Option<Result<Self, String>> {
        let store = Store::following(root)?;
        Some(Self::load(&store, ticket))
    }

    fn load(store: &Store, ticket: &str) -> Result<Self, String> {
        let Reading::Readable { document, .. } = store.read(jiff::Timestamp::now()) else {
            return Err("Project settings can't be read.".to_owned());
        };
        let project = document.values().map_err(|e| e.to_string())?.settings();
        let rules = store.ticket_rules(ticket).map_err(|e| e.to_string())?;
        Ok(Self { project, rules })
    }
}

pub(crate) struct Editor {
    root: PathBuf,
    ticket: String,
    state: flow::State,
    field: Field,
    preview: Option<RulePreview>,
    error: Option<String>,
}

impl Editor {
    pub(super) fn matches(&self, root: &Path, ticket: &str) -> bool {
        self.root == root && self.ticket == ticket
    }
}

#[derive(Clone, Copy)]
enum Action {
    Open,
    Step(Field),
    Compare(RuleChange),
    Cancel,
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    step: &'static str,
    project: &'static str,
    ticket: &'static str,
    direction: Direction,
    actor: &'static str,
}

fn rows(project: Settings, entries: &[Exception]) -> Vec<Row> {
    let ticket = docket_core::rules::exception::effective(project, entries);
    entries
        .iter()
        .filter_map(|entry| {
            let field = entry.choice.field();
            let base = field.value(project);
            let changed = field.value(ticket);
            let (step, project) = ticket_rule_words(base);
            (base != changed).then_some(Row {
                step,
                project,
                ticket: ticket_rule_words(changed).1,
                direction: entry.direction,
                actor: match entry.by {
                    Actor::Owner => "Set by you",
                    Actor::Agent => "Set by an agent",
                },
            })
        })
        .collect()
}

fn button(
    t: Theme,
    id: impl Into<ElementId>,
    label: &'static str,
    style: (kit::Kind, kit::State),
    action: Action,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    kit::control(t, id, label.into(), style.0, t.accent, style.1).when(
        style.1 != kit::State::Disabled,
        |button| {
            button
                .on_click(cx.listener(move |shell, _, _, cx| shell.change_ticket_rule(action, cx)))
        },
    )
}

fn secondary(
    t: Theme,
    id: &'static str,
    label: &'static str,
    action: Action,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    button(
        t,
        id,
        label,
        (kit::Kind::Secondary, kit::State::Rest),
        action,
        cx,
    )
}

fn title(text: &'static str) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).child(text)
}

fn heading(text: &'static str) -> Div {
    title(text).text_base().font_weight(FontWeight::BOLD)
}

fn note(text: impl Into<gpui::SharedString>, t: Theme) -> Div {
    div()
        .text_xs()
        .text_color(rgb(t.foreground))
        .child(text.into())
}

fn box_card(t: Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .border_1()
        .border_color(rgb(t.border))
        .rounded_md()
        .bg(rgb(t.surface))
        .p_3()
}

fn compare(t: Theme, project: &'static str, ticket: &'static str) -> Div {
    let value = |label, setting: &'static str| {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .min_w_0()
            .flex_1()
            .child(note(label, t))
            .child(div().font_weight(FontWeight::MEDIUM).child(setting))
    };
    div()
        .flex()
        .gap_4()
        .child(value("Project", project))
        .child(value("This ticket", ticket))
}

fn direction(t: Theme, direction: Direction) -> Div {
    let (label, tone) = match direction {
        Direction::Stricter => ("Stricter", t.accent),
        Direction::Looser => ("Looser", t.needs_you),
    };
    t.pill(tone).text_color(rgb(t.foreground)).child(label)
}

fn row(t: Theme, rule: Row) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .pt_2()
        .border_t_1()
        .border_color(rgb(t.border))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(title(rule.step))
                .child(direction(t, rule.direction))
                .child(note(rule.actor, t)),
        )
        .child(compare(t, rule.project, rule.ticket))
}

fn summary(rows: &[Row]) -> String {
    if rows.is_empty() {
        return "Follows project settings. No ticket exceptions.".to_owned();
    }
    let strict = rows
        .iter()
        .filter(|row| row.direction == Direction::Stricter)
        .count();
    let loose = rows.len().saturating_sub(strict);
    let count = rows.len();
    match (strict, loose) {
        (1, 0) => "1 stricter exception".to_owned(),
        (0, 1) => "1 looser exception".to_owned(),
        (_, 0) => format!("{count} stricter exceptions"),
        (0, _) => format!("{count} looser exceptions"),
        _ => format!("{count} exceptions: {strict} stricter, {loose} looser"),
    }
}

fn editor(t: Theme, card: &Card, edit: &Editor, cx: &Context<Shell>) -> Div {
    let project = edit.field.value(card.project);
    let current = edit.field.value(docket_core::rules::exception::effective(
        card.project,
        card.rules.entries(),
    ));
    let has_exception = card
        .rules
        .entries()
        .iter()
        .any(|e| e.choice.field() == edit.field);
    box_card(t)
        .child(heading("Change ticket rules"))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(Field::ALL.map(|field| {
                    let (step, _) = ticket_rule_words(field.value(card.project));
                    button(
                        t,
                        field.key(),
                        step,
                        (kit::Kind::Secondary, (field == edit.field).into()),
                        Action::Step(field),
                        cx,
                    )
                })),
        )
        .child(compare(
            t,
            ticket_rule_words(project).1,
            ticket_rule_words(current).1,
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .items_start()
                .children(edit.field.options().map(|choice| {
                    let (label, action, disabled) = if choice == project {
                        (
                            "Use project rule",
                            RuleChange::Clear(edit.field),
                            !has_exception,
                        )
                    } else {
                        (
                            ticket_rule_words(choice).1,
                            RuleChange::Set(choice),
                            choice == current,
                        )
                    };
                    div().max_w_full().child(button(
                        t,
                        choice.word(),
                        label,
                        (
                            kit::Kind::Secondary,
                            if disabled {
                                kit::State::Disabled
                            } else {
                                kit::State::Rest
                            },
                        ),
                        Action::Compare(action),
                        cx,
                    ))
                })),
        )
        .children(edit.error.as_ref().map(|error| note(error.clone(), t)))
        .child(div().self_end().child(secondary(
            t,
            "ticket-rules-cancel",
            "Cancel",
            Action::Cancel,
            cx,
        )))
}

fn preview(t: Theme, rule: &RulePreview, error: Option<&String>, cx: &Context<Shell>) -> Div {
    let (label, after) = ticket_rule_words(rule.after);
    box_card(t)
        .mt_3()
        .max_w(px(640.))
        .child(heading("Review ticket rule change"))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(title(label))
                .child(direction(t, rule.direction))
                .children((rule.direction == Direction::Looser).then(|| note("Owner only", t))),
        )
        .child(compare(t, ticket_rule_words(rule.project_value).1, after))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .rounded_md()
                .bg(rgb(t.wash(
                    if rule.direction == Direction::Looser {
                        t.needs_you
                    } else {
                        t.accent
                    },
                    12,
                )))
                .child(title("Applies immediately"))
                .child("This changes only this ticket, including its running build.")
                .child(note(
                    "One-way changes and protected folders still require Approve.",
                    t,
                )),
        )
        .children(error.map(|error| note(error.clone(), t)))
        .child(
            div()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap_2()
                .child(secondary(
                    t,
                    "ticket-rule-preview-cancel",
                    "Cancel",
                    Action::Cancel,
                    cx,
                ))
                .child(button(
                    t,
                    "ticket-rule-save",
                    "Save ticket rule",
                    (kit::Kind::Primary, kit::State::Rest),
                    Action::Save,
                    cx,
                )),
        )
}

fn merge(t: Theme, number: u64, exception: Exception, project: Settings) -> Div {
    let (label, _) = ticket_rule_words(exception.choice);
    let actor = match exception.by {
        Actor::Owner => "you set",
        Actor::Agent => "an agent set",
    };
    let without = if exception.choice.field().value(project).word() == "always" {
        format!("The project normally requires {label}.")
    } else {
        format!("The build would otherwise need {label}.")
    };
    box_card(t)
        .child(note(format!("Merge answer · Pull request #{number}"), t))
        .child(heading("May merge without Approve"))
        .child(format!(
            "The {label} exception {actor} allows this at the current commit. {without}"
        ))
}

impl Shell {
    pub(super) fn ticket_rule_previewing(&self) -> bool {
        self.ticket_rule_editor
            .as_ref()
            .is_some_and(|e| e.state == flow::State::Preview)
    }

    pub(super) fn ticket_rules_card(
        &self,
        card: Option<&Result<Card, String>>,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let card = match card? {
            Ok(card) => card,
            Err(error) => {
                return Some(
                    box_card(t)
                        .my_3()
                        .child(heading("Ticket rules"))
                        .child(note(error.clone(), t)),
                );
            }
        };
        if let Some(edit) = self
            .ticket_rule_editor
            .as_ref()
            .filter(|e| e.matches(&repo.root, &ticket.id))
        {
            if let Some(rule) = &edit.preview {
                return Some(preview(t, rule, edit.error.as_ref(), cx));
            }
            return Some(div().my_3().child(editor(t, card, edit, cx)));
        }
        let rows = rows(card.project, card.rules.entries());
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .my_3()
                .child(
                    box_card(t)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(heading("Ticket rules"))
                                        .child(note(summary(&rows), t)),
                                )
                                .child(secondary(
                                    t,
                                    "ticket-rules-change",
                                    "Change rules",
                                    Action::Open,
                                    cx,
                                )),
                        )
                        .children(rows.into_iter().map(|rule| row(t, rule))),
                )
                .children(
                    self.ticket_merge_exceptions(repo, &ticket.id, card.rules.entries())
                        .map(|(number, e)| merge(t, number, e, card.project)),
                ),
        )
    }

    fn change_ticket_rule(&mut self, action: Action, cx: &mut Context<Self>) {
        if matches!(action, Action::Open)
            && self.ticket_rule_editor.is_none()
            && let Some((repo, id)) = self.repo().zip(self.ticket_id())
            && let Ok(next) = flow::step(flow::State::Viewing, flow::Event::Open)
        {
            self.ticket_rule_editor = Some(Editor {
                root: repo.root.clone(),
                ticket: id.to_owned(),
                state: next.to,
                field: Field::Go,
                preview: None,
                error: None,
            });
        }
        let Some(edit) = &mut self.ticket_rule_editor else {
            return;
        };
        let Some(store) = Store::following(&edit.root) else {
            self.ticket_rule_editor = None;
            self.refresh_drawer();
            cx.notify();
            return;
        };
        let now = jiff::Timestamp::now();
        match action {
            Action::Step(field) if edit.state == flow::State::Editing => {
                edit.field = field;
                edit.error = None;
            }
            Action::Compare(change) => {
                if let Ok(next) = flow::step(edit.state, flow::Event::Compare) {
                    match store.preview_ticket_rule(&edit.ticket, change, Actor::Owner, now) {
                        Ok(preview) => {
                            edit.preview = Some(preview);
                            edit.state = next.to;
                            edit.error = None;
                        }
                        Err(error) => edit.error = Some(error.to_string()),
                    }
                }
            }
            Action::Cancel => {
                if flow::step(edit.state, flow::Event::Cancel).is_ok() {
                    self.ticket_rule_editor = None;
                }
            }
            Action::Save => {
                if let Ok(next) = flow::step(edit.state, flow::Event::Save)
                    && next.effects.contains(&flow::Effect::Write)
                    && let Some(preview) = &edit.preview
                {
                    match store.save_ticket_rule(preview, now) {
                        Ok(_) => {
                            let root = edit.root.clone();
                            self.ticket_rule_editor = None;
                            self.refresh_drawer();
                            self.refresh_ticket_merge(&root, cx);
                        }
                        Err(error) => edit.error = Some(error.to_string()),
                    }
                }
            }
            Action::Open | Action::Step(_) => {}
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use docket_core::rules::{Template, When, exception::Choice};

    #[test]
    fn card_shows_none_stricter_looser_and_both_in_the_settings_words() {
        let project = Settings {
            review: When::Risky,
            ..Settings::template(Template::Production)
        };
        let strict = Exception {
            choice: Choice::Review(When::Always),
            direction: Direction::Stricter,
            by: Actor::Agent,
        };
        let loose = Exception {
            choice: Choice::Approve(When::Never),
            direction: Direction::Looser,
            by: Actor::Owner,
        };
        assert_eq!(rows(project, &[]), []);
        let expected_strict = Row {
            step: "Review",
            project: "Only for risky changes",
            ticket: "Always",
            direction: Direction::Stricter,
            actor: "Set by an agent",
        };
        let expected_loose = Row {
            step: "Approve",
            project: "Always",
            ticket: "Never, except one-way changes and protected folders",
            direction: Direction::Looser,
            actor: "Set by you",
        };
        assert_eq!(rows(project, &[strict]), [expected_strict]);
        assert_eq!(rows(project, &[loose]), [expected_loose]);
        assert_eq!(
            rows(project, &[strict, loose]),
            [expected_strict, expected_loose]
        );
    }
}
