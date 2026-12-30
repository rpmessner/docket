//! Owner steps and delivery receipts are durable. Drafts and disclosure are local.
mod results;
mod rich;
use crate::{
    Shell,
    editor::Editor,
    selection::Pane::Steps as StepText,
    theme::{Icon, Theme},
    wake::{
        self,
        receipt::{self, Effect, Event, State as Delivery},
    },
};
use docket_core::{
    owner_ops::{self, StepError, StepNoticeAttempt as Attempt, StepOutcome},
    steps::{OwnerStep, State, Steps},
};
use gpui::{Div, Entity, ScrollHandle, SharedString, div, prelude::*, px, rgb};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    time::Duration,
};

#[derive(Clone)]
struct Line {
    root: PathBuf,
    id: String,
    outcome: String,
    destination: Option<String>,
    state: Delivery,
    reason: Option<String>,
}
impl Line {
    fn apply(&mut self, event: Event) -> Option<Effect> {
        let Ok(next) = receipt::step(self.state, event) else {
            return None;
        };
        self.state = next.to;
        next.effects.first().copied()
    }
    fn render(&self, t: Theme, route_problem: Option<&str>) -> Div {
        let (status, color) = match self.state {
            Delivery::Sending | Delivery::Resending | Delivery::Waiting | Delivery::Baseline => {
                ("Sending", t.muted)
            }
            Delivery::Retrying => ("Retrying", t.colors[0]),
            Delivery::Delivered => ("Delivered", t.closed),
            Delivery::Uncertain => ("Delivery uncertain", t.needs_you),
            Delivery::Failed | Delivery::Retired => ("Failed", t.colors[2]),
        };
        let mut text = format!("{} · {status}", self.outcome);
        if let Some(target) = &self.destination {
            text.push_str(target);
        }
        if let Some(why) = self
            .reason
            .as_deref()
            .filter(|why| Some(*why) != route_problem)
        {
            text.push_str(": ");
            text.push_str(why);
        }
        div()
            .relative()
            .text_size(px(13.))
            .map(crate::hit!(status))
            .map(crate::hit!(format!("receipt {text}")))
            .py_1()
            .text_color(rgb(color))
            .child(div().min_w_0().child(text))
    }
}
#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum Field {
    Reason,
    Result,
}

impl Field {
    pub(super) fn send_label(self) -> &'static str {
        match self {
            Self::Reason => "Send reason",
            Self::Result => "Done & send",
        }
    }
    pub(super) fn input(self, t: Theme, editor: Option<Entity<Editor>>, draft: &str) -> Div {
        let label = match self {
            Self::Reason => "Reason",
            Self::Result => "Result",
        };
        if self == Self::Reason
            && let Some(field) = &editor
        {
            return div()
                .flex()
                .items_center()
                .gap_2()
                .child(label)
                .child(div().flex_1().min_w_0().child(field.clone()));
        }
        let mut input = div()
            .min_w_0()
            .when(self == Self::Reason, |d| d.flex_1().h(px(34.)))
            .when(self == Self::Result, |d| d.rounded_md().bg(rgb(t.well)))
            .border_1()
            .border_color(rgb(t.accent))
            .px_2()
            .py_1()
            .overflow_hidden();
        input = match editor {
            Some(editor) => input.child(editor),
            None => input.child(
                div()
                    .when(self == Self::Result, |line| line.min_h(px(52.)))
                    .child(draft.to_owned()),
            ),
        };
        if self == Self::Result {
            return div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_color(rgb(t.accent))
                        .child(Icon::Pen.draw(15., t.accent))
                        .child(label),
                )
                .child(input);
        }
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(label)
            .child(input)
    }
}
#[derive(Default)]
pub(super) struct Panel {
    pub(super) scroll: ScrollHandle,
    pub(super) focus: Option<String>,
    expanded: BTreeSet<PathBuf>,
    opened: BTreeSet<String>,
    images: rich::Images,
    editing: Option<(String, Field)>,
    pub(super) editor: Option<Entity<Editor>>,
    draft: String,
    pending: BTreeSet<String>,
    errors: BTreeMap<String, String>,
    copies: Option<String>,
    copy_timer: Option<gpui::Task<()>>,
    notices: Vec<Line>,
    selected_result: Option<(PathBuf, String)>,
}
impl Panel {
    pub(crate) fn has_pending_write(&self) -> bool {
        !self.pending.is_empty()
    }
    pub(super) fn focus(&mut self, id: Option<String>) {
        self.focus = id;
        self.scroll = ScrollHandle::default();
    }
    pub(super) fn open_in_desk(&mut self, id: &str) {
        self.focus(Some(id.to_owned()));
        self.opened.insert(id.to_owned());
    }
    pub(super) fn snapshot(&self) -> Self {
        let scroll = ScrollHandle::default();
        scroll.set_offset(self.scroll.offset());
        Self {
            scroll,
            focus: self.focus.clone(),
            expanded: self.expanded.clone(),
            opened: self.opened.clone(),
            images: self.images.snapshot(),
            editing: self.editing.clone(),
            draft: self.draft.clone(),
            pending: self.pending.clone(),
            errors: self.errors.clone(),
            copies: self.copies.clone(),
            notices: self.notices.clone(),
            selected_result: self.selected_result.clone(),
            ..Self::default()
        }
    }
    fn cancel(&mut self) {
        if let Some((id, _)) = self.editing.take() {
            self.errors.remove(&id);
        }
        self.editor = None;
        self.draft.clear();
    }
}
fn step_outcome(response: Option<&(Field, String)>) -> StepOutcome<'_> {
    match response {
        None => StepOutcome::Done(None),
        Some((Field::Result, text)) => StepOutcome::Done(Some(text)),
        Some((Field::Reason, text)) => StepOutcome::CannotDo(text),
    }
}

fn step_error(error: &StepError) -> String {
    match error {
        StepError::EmptyReason => "Enter a reason before sending.".into(),
        StepError::EmptyResult => "Enter a result or cancel and choose Done.".into(),
        StepError::Save(e) => format!("Could not save step: {e}"),
    }
}

fn outcome(state: State) -> &'static str {
    match state {
        State::Done => "Done",
        State::CannotDo => "Cannot do",
        State::Withdrawn => "Withdrawn",
        State::Open => "Open",
    }
}
pub(super) fn history_row(record: &OwnerStep, t: Theme, cx: &Context<Shell>) -> Div {
    let date = match record
        .resolved
        .as_ref()
        .map(|s| s.parse::<jiff::Timestamp>())
    {
        Some(Ok(ts)) => ts.to_zoned(jiff::tz::TimeZone::system()).date().to_string(),
        Some(Err(_)) | None => "Date unavailable".to_owned(),
    };
    let label = outcome(record.state);
    let prefix = format!("{date} · ");
    let suffix = format!(" · {}", record.instruction);
    let runs = (record.state == State::CannotDo).then(|| {
        let run = |text: &str, color| {
            let mut run = gpui::TextStyle::default().to_run(text.len());
            if let Some(family) = docket_platform::bundled_ui_font() {
                run.font.family = family.into();
            }
            run.color = rgb(color).into();
            run
        };
        vec![
            run(&prefix, t.foreground),
            run(label, t.colors[2]),
            run(&suffix, t.foreground),
        ]
    });
    div()
        .relative()
        .map(crate::hit!(format!("history {}", record.id)))
        .py_1()
        .text_size(px(13.))
        .flex()
        .flex_wrap()
        .gap_x_2()
        .when(record.state == State::Done, |d| {
            d.child(Icon::Check.draw(13., t.closed))
        })
        .child(div().min_w_0().truncate().child(StepText.styled(
            cx,
            format!("{prefix}{label}{suffix}").into(),
            runs,
            std::convert::identity,
        )))
        .when_some(record.result.as_ref(), |row, result| {
            row.child(
                div()
                    .w_full()
                    .min_w_0()
                    .map(crate::hit!(format!("Result {}", record.id)))
                    .child(StepText.plain(cx, format!("Result: {result}"))),
            )
        })
        .when_some(record.reason.as_ref(), |row, reason| {
            row.child(
                div()
                    .min_w_0()
                    .text_color(rgb(t.muted))
                    .child(StepText.plain(cx, format!("Reason: {reason}"))),
            )
        })
}
fn step_warning(t: Theme, id: &str) -> Div {
    crate::kit::unreadable_record(t, "Step unreadable")
        .mt_3()
        .mb_2()
        .child(
            div()
                .w_full()
                .truncate()
                .font_family("monospace")
                .text_size(px(11.))
                .text_color(rgb(t.muted))
                .child(id.escape_debug().to_string()),
        )
        .map(crate::hit!(format!("step unreadable {id}")))
}

impl Shell {
    pub(super) fn owner_rows(&self, index: usize) -> &[OwnerStep] {
        self.model
            .as_ref()
            .and_then(|m| m.steps.get(&m.repos.get(index)?.root))
            .map_or(&[], Vec::as_slice)
    }
    pub(super) fn step_badge(&self, index: usize) -> usize {
        self.owner_rows(index)
            .iter()
            .filter(|r| r.state == State::Open)
            .count()
    }
    pub(crate) fn needs_you_step(
        &self,
        index: usize,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let root = &self.model.as_ref()?.repos.get(index)?.root;
        let record = self.owner_rows(index).iter().find(|step| step.id == id)?;
        let route = self
            .model
            .as_ref()?
            .routes
            .get(root)
            .filter(|route| route.route.address().is_none())
            .map(|route| route.route.to_string());
        let mut content = div()
            .flex()
            .flex_col()
            .px_4()
            .pt_2()
            .children(self.result_list(root, route.as_deref(), t, cx));
        let mut rail = None;
        if record.state == State::Open {
            let (fields, actions) = self.step_response_controls(record, true, t, cx);
            content = content.child(self.step_row(record, t, cx)).children(fields);
            rail = Some(Self::review_action_rail(actions.justify_end(), t));
        } else {
            content = content.child(
                history_row(record, t, cx).when_some(record.ticket.as_deref(), |row, id| {
                    crate::number::named_line(row, &record.id, id, t)
                }),
            );
        }
        Some(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .child(crate::scroll_cue::wrap(
                    div()
                        .id("review-step")
                        .track_scroll(&self.steps.scroll)
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(content),
                    &self.steps.scroll,
                    t.background,
                    t,
                ))
                .children(rail),
        )
    }
    pub(super) fn step_list(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut list = div()
            .flex()
            .flex_col()
            .flex_none()
            .px_4()
            .on_key_down(cx.listener(Self::decision_tab_key));
        let Some(repo) = self.repo() else {
            return list;
        };
        let root = repo.root.clone();
        if self
            .model
            .as_ref()
            .is_some_and(|m| m.unreadable_steps.contains(&root))
        {
            return list.child(
                div()
                    .py_3()
                    .child("Could not read your steps. Check the repository notice."),
            );
        }
        let unreadable = self
            .model
            .as_ref()
            .and_then(|m| m.unreadable_step_records.get(&root))
            .map_or(&[][..], Vec::as_slice);
        list = list.children(unreadable.iter().map(|id| step_warning(t, id)));
        // The footer already explains the current missing or ambiguous route.
        // Preserve unrelated send failures and receipts from an earlier route.
        let route_problem = self
            .model
            .as_ref()
            .and_then(|m| m.routes.get(&root))
            .filter(|link| link.route.address().is_none())
            .map(|link| link.route.to_string());
        if let Some(results) = self.result_list(&root, route_problem.as_deref(), t, cx) {
            list = list.child(results);
        }
        let (mut open, mut done): (Vec<_>, Vec<_>) = self
            .owner_rows(self.repo)
            .iter()
            .partition(|s| s.state == State::Open);
        open.sort_by_key(|s| Some(&s.id) != self.steps.focus.as_ref());
        if open.is_empty() && unreadable.is_empty() {
            list = list.child(
                div()
                    .relative()
                    .map(crate::hit!("Nothing needs you here."))
                    .py_3()
                    .child("Nothing needs you here."),
            );
        }
        for record in open {
            list = list.child(self.step_row(record, t, cx));
        }
        if done.is_empty() {
            return list;
        }
        let expanded = self.steps.expanded.contains(&root);
        let label = format!(
            "{} done ({})",
            if expanded { "Hide" } else { "Show" },
            done.len()
        );
        list = list.child(
            crate::kit::disclosure(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(32.))
                    .mt_3()
                    .mb_1()
                    .px_2()
                    .rounded_md()
                    .bg(rgb(t.chrome))
                    .text_size(px(12.5))
                    .text_color(rgb(t.accent))
                    .child(if expanded { Icon::Down } else { Icon::Right }.draw(16., t.accent))
                    .child(format!("Completed steps · {}", done.len())),
                "step-history",
                "Completed steps",
                expanded,
            )
            .map(crate::hit!(label.clone()))
            .aria_label(label)
            .on_click(cx.listener(move |s, _, _, cx| {
                if !s.steps.expanded.remove(&root) {
                    s.steps.expanded.insert(root.clone());
                }
                cx.notify();
            })),
        );
        if expanded {
            done.sort_by(|a, b| b.resolved.cmp(&a.resolved));
            list = list.children(done.into_iter().map(|s| {
                history_row(s, t, cx).when_some(s.ticket.as_deref(), |row, id| {
                    crate::number::named_line(row, &s.id, id, t)
                })
            }));
        }
        list
    }
    pub(super) fn next_action(
        r: &OwnerStep,
        pane: crate::selection::Pane,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let follow_up = r.then.trim();
        if follow_up.is_empty()
            || r.ticket
                .as_ref()
                .is_some_and(|id| follow_up == format!("Resume {id}"))
        {
            return div().hidden();
        }
        div()
            .text_color(rgb(t.muted))
            .text_size(px(13.))
            .child(pane.plain(cx, format!("Agent's next step: {follow_up}")))
    }

    pub(super) fn trial_card(
        &self,
        id: &str,
        pane: crate::selection::Pane,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let index = self.step_action_index()?;
        let model = self.model.as_ref()?;
        let repo = model.repos.get(index)?.readable()?;
        let hold = repo.owner_hold(id, self.live.as_ref())?;
        let step = model.complete_steps(&repo.root).iter().find(|s| {
            s.ticket.as_deref() == Some(id) && s.created == hold.at && s.state == State::Open
        })?;
        let row = div()
            .flex()
            .flex_col()
            .gap_1()
            .py_1()
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(pane.plain(cx, step.instruction.clone())),
            )
            .child(Self::next_action(step, pane, t, cx))
            .when_some(self.steps.errors.get(&step.id), |d, error| {
                d.child(div().text_color(rgb(t.colors[2])).child(error.clone()))
            });
        Some(self.step_actions(step, row, t, cx))
    }

    fn step_link(r: &OwnerStep, name: String, t: Theme, cx: &Context<Self>) -> gpui::Stateful<Div> {
        let target = name.clone();
        let ticket = r.ticket.as_ref() == Some(&name);
        #[cfg(test)]
        let hit = format!("{} link {name}", r.id);
        let id = SharedString::from(format!("{}-{name}", r.id));
        let link = if ticket {
            crate::kit::control(
                t,
                id,
                name,
                crate::kit::Kind::Link,
                t.accent,
                crate::kit::State::Rest,
            )
            .px_0()
            .h(px(20.))
        } else {
            crate::kit::named_link(t, id, name, Icon::Document)
        };
        link.on_click(cx.listener(move |s, event, _, cx| {
            if s.selection.is_click(event) {
                if ticket {
                    if let Some(root) = s.ledger_work_root().map(std::path::Path::to_owned)
                        && s.all_projects()
                        && !s.target_project(&root)
                    {
                        return;
                    }
                    s.evidence.error = s.open_decision_ticket(&target).err();
                } else {
                    s.open_step_link(&target);
                }
                cx.notify();
            }
        }))
        .map(crate::hit!(hit))
    }
    fn step_row(&self, r: &OwnerStep, t: Theme, cx: &Context<Self>) -> Div {
        let link = |name| Self::step_link(r, name, t, cx);
        let links = crate::prose::step_links(r, self.evidence_root(true));
        if let Some(details) = &r.details {
            let heading = self
                .rich_heading(r, details, t, cx)
                .when_some(r.ticket.clone(), |d, id| {
                    d.child(div().flex_none().child(link(id)))
                });
            let links = (!links.is_empty()).then(|| {
                div()
                    .min_w_0()
                    .max_w_full()
                    .flex()
                    .flex_wrap()
                    .gap_x_3()
                    .children(links.into_iter().map(link))
            });
            return self.rich_step(r, details, heading, links, t, cx);
        }
        let text = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_start()
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .text_size(px(13.))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .when(self.steps.focus.as_ref() == Some(&r.id), |d| {
                                d.text_color(rgb(t.accent))
                            })
                            .map(crate::hit!(format!("Instruction {}", r.id)))
                            .child(StepText.plain(cx, r.instruction.clone())),
                    )
                    .when_some(r.ticket.clone(), |d, id| {
                        d.child(div().flex_none().text_size(px(12.)).child(link(id)))
                    }),
            )
            .child(
                Self::next_action(r, StepText, t, cx)
                    .map(crate::hit!(format!("Follow-up {}", r.id))),
            )
            .when(!links.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_x_3()
                        .text_size(px(13.))
                        .children(links.into_iter().map(link)),
                )
            })
            .when_some(self.steps.errors.get(&r.id), |d, error| {
                d.child(div().text_color(rgb(t.colors[2])).child(error.clone()))
            });
        let row = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap_1()
            .py_2()
            .border_b_1()
            .border_color(rgb(t.border))
            .child(self.step_heading(r, text, t, cx))
            .when_some(self.decision_root(), |d, root| {
                d.child(crate::menu::mark(
                    cx,
                    crate::menu::Subject::Step(root.to_owned(), r.id.clone()),
                ))
            });
        self.step_actions(r, row, t, cx)
    }
    pub(super) fn copy_command(&mut self, key: String, command: &str, cx: &mut Context<Self>) {
        docket_platform::copy_text(cx, command);
        self.steps.copies = Some(key);
        self.steps.copy_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1500))
                .await;
            drop(this.update(cx, |s, cx| {
                s.steps.copies = None;
                cx.notify();
            }));
        }));
        cx.notify();
    }
    pub(super) fn copy_line(&self, id: &str, text: &str, t: Theme, cx: &Context<Self>) -> Div {
        let compact = self.decision_width() < 400;
        // Keep single-line commands one selectable block. GPUI wraps at hyphens,
        // so give longer commands separate argument boxes instead.
        let available = self
            .decision_width()
            .saturating_sub(if compact { 160 } else { 200 });
        let fits = usize::try_from(available / 8).is_ok_and(|columns| text.len() <= columns);
        let command = text.to_owned();
        let key = id.to_owned();
        let label = if self.steps.copies.as_deref() == Some(id) {
            "Copied"
        } else {
            "Copy"
        };
        div()
            .flex()
            .map(crate::hit!(format!("command {id}")))
            .items_start()
            .gap_2()
            .min_w_0()
            .w_full()
            .p_2()
            .rounded_md()
            .bg(rgb(t.well))
            .when(compact, |d| d.px_1().gap_1())
            .when(!compact, |d| d.child(Icon::Terminal.draw(16., t.muted)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.))
                    .line_height(px(19.))
                    .font_family(crate::theme::mono(cx))
                    .flex()
                    .flex_col()
                    .when(fits, |d| d.child(StepText.plain(cx, text.to_owned())))
                    .when(!fits, |d| {
                        d.children(text.split('\n').map(|line| {
                            div().flex().flex_wrap().min_h(px(19.)).children(
                                line.split_inclusive(' ').enumerate().map(|(i, arg)| {
                                    div().flex_none().max_w_full().child(
                                        crate::selection::Pane::command_part(
                                            cx,
                                            arg.to_owned(),
                                            i != 0,
                                        ),
                                    )
                                }),
                            )
                        }))
                    }),
            )
            .child(
                crate::kit::secondary(
                    t,
                    SharedString::from(format!("copy-{id}")),
                    label.into(),
                    crate::kit::State::Rest,
                )
                .aria_label("Copy command")
                .w(px(if compact { 70. } else { 80. }))
                .px_1()
                .flex_row_reverse()
                .child(Icon::Files.draw(15., t.foreground))
                .map(crate::hit!(format!("Copy {id}")))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.copy_command(key.clone(), &command, cx);
                })),
            )
    }
    fn step_actions(&self, record: &OwnerStep, row: Div, t: Theme, cx: &Context<Self>) -> Div {
        if self.desk_step_reader(&record.id) {
            return row;
        }
        let (fields, actions) = self.step_response_controls(record, false, t, cx);
        row.children(fields).child(actions)
    }
    fn step_response_controls(
        &self,
        record: &OwnerStep,
        desk: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Vec<Div>, Div) {
        use crate::{
            kit::{self, State::Rest},
            menu::row::desk_footer,
        };
        let mut fields = Vec::new();
        let id = record.id.clone();
        let mut actions = div().flex().flex_wrap().items_center().gap_2().pt_1();
        let editing = self
            .steps
            .editing
            .as_ref()
            .filter(|(key, _)| key == &id)
            .map(|(_, field)| *field);
        if let Some(text) = &record.copy {
            let line = self.copy_line(&id, text, t, cx);
            if !desk && self.desk.layout.narrow() && editing.is_none() {
                actions = actions.child(line);
            } else {
                fields.push(line);
            }
        }
        if self.steps.pending.contains(&id) {
            return (fields, actions.child("Saving…"));
        }
        if let Some(field) = editing {
            let send = field.send_label();
            fields.push(field.input(t, self.steps.editor.clone(), &self.steps.draft));
            actions = actions
                .child(
                    kit::secondary(t, "step-cancel", "Cancel".into(), Rest).on_click(cx.listener(
                        |s, _, _, cx| {
                            s.steps.cancel();
                            cx.notify();
                        },
                    )),
                )
                .child(
                    kit::primary(t, "step-send", send.into(), Rest).on_click(cx.listener(
                        move |s, event, _, cx| {
                            if s.selection.is_click(event)
                                && let Some(input) = &s.steps.editor
                            {
                                s.respond_step(&id, Some((field, input.read(cx).text.clone())), cx);
                            }
                        },
                    )),
                );
        } else if desk {
            return (fields, self.desk_step_actions(record, t, cx));
        } else {
            actions = actions.child(Self::done_button(id.clone(), t, cx));
            for (kind, label) in [(Field::Result, "Add result"), (Field::Reason, "Cannot do")] {
                let key = id.clone();
                actions = actions.child(
                    kit::secondary(
                        t,
                        SharedString::from(format!("{label}-{id}")),
                        label.into(),
                        Rest,
                    )
                    .map(crate::hit!(format!("{label} {id}")))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.edit_step(key.clone(), kind, t, w, cx);
                    })),
                );
            }
        }
        let ticket = record.ticket.as_deref();
        if desk {
            let chat = ticket.and_then(|id| self.desk_chat(id, t, cx));
            (
                fields,
                desk_footer(
                    "step",
                    &record.id,
                    actions,
                    Vec::new(),
                    chat,
                    t,
                    cx.weak_entity(),
                ),
            )
        } else {
            (
                fields,
                actions.children(ticket.and_then(|id| self.local_chat(id, t, cx))),
            )
        }
    }
    fn desk_step_actions(&self, record: &OwnerStep, t: Theme, cx: &Context<Self>) -> Div {
        use crate::menu::row::{Item, desk_footer};
        let items = [
            (Field::Result, "Done with a result", Icon::Pen),
            (Field::Reason, "Cannot do", Icon::Error),
        ]
        .into_iter()
        .map(|(kind, label, icon)| {
            let id = record.id.clone();
            Item::action(label, icon, move |s, w, cx| {
                s.edit_step(id.clone(), kind, t, w, cx);
            })
        })
        .collect();
        let chat = record
            .ticket
            .as_deref()
            .and_then(|id| self.desk_chat(id, t, cx));
        let primary = Self::done_button(record.id.clone(), t, cx);
        desk_footer(
            "step",
            &record.id,
            primary,
            items,
            chat,
            t,
            cx.weak_entity(),
        )
    }

    fn step_heading(&self, step: &OwnerStep, text: Div, t: Theme, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .items_start()
            .gap_2()
            .child(self.step_checkbox(step, t, cx))
            .child(text.min_w_0().flex_1())
    }
    fn step_checkbox(&self, step: &OwnerStep, t: Theme, cx: &Context<Self>) -> gpui::Stateful<Div> {
        use crate::kit::{self, State};
        let id = &step.id;
        let name = format!("Mark done: {}", step.instruction);
        let enabled = !self.steps.pending.contains(id)
            && self.steps.editing.as_ref().is_none_or(|(key, _)| key != id);
        kit::checkbox(
            t,
            SharedString::from(format!("check-{id}")),
            name,
            if enabled {
                State::Rest
            } else {
                State::Disabled
            },
            true,
        )
        .when(enabled, |d| d.on_click(Self::complete_step(id.clone(), cx)))
    }
    fn done_button(id: String, t: Theme, cx: &Context<Self>) -> gpui::Stateful<Div> {
        crate::kit::primary(
            t,
            SharedString::from(format!("done-{id}")),
            "Done".into(),
            crate::kit::State::Rest,
        )
        .map(crate::hit!(format!("Done {id}")))
        .on_click(Self::complete_step(id, cx))
    }
    fn complete_step(
        id: String,
        cx: &Context<Self>,
    ) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
        cx.listener(move |s, event, _, cx| {
            if s.selection.is_click(event) {
                s.respond_step(&id, None, cx);
            }
        })
    }
    fn edit_step(
        &mut self,
        key: String,
        kind: Field,
        t: Theme,
        w: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        self.steps.cancel();
        let field = cx.new(|cx| match kind {
            Field::Reason => Editor::reason(t, cx),
            Field::Result => Editor::new(t, cx),
        });
        field.read(cx).focus.clone().focus(w, cx);
        cx.observe(&field, |s, field, cx| {
            if s.steps.editor.as_ref() == Some(&field) {
                s.steps.draft.clone_from(&field.read(cx).text);
            }
        })
        .detach();
        self.steps.editor = Some(field);
        self.steps.editing = Some((key, kind));
        cx.notify();
    }
    fn step_action_index(&self) -> Option<usize> {
        if self.ledger_work_root().is_some() {
            self.decision_index()
        } else {
            self.ticket_index()
        }
    }
    fn respond_step(
        &mut self,
        id: &str,
        response: Option<(Field, String)>,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self.step_action_index() else {
            return;
        };
        let Some(root) = self
            .model
            .as_ref()
            .and_then(|model| model.repos.get(index))
            .map(|repo| repo.root.clone())
        else {
            return;
        };
        let Some(seen) = self.owner_rows(index).iter().find(|r| r.id == id).cloned() else {
            return;
        };
        if let Err(error) = step_outcome(response.as_ref()).validate() {
            self.steps.errors.insert(id.to_owned(), step_error(&error));
            cx.notify();
            return;
        }
        if !self.steps.pending.insert(id.to_owned()) {
            return;
        }
        let id = id.to_owned();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let target = root.clone();
            let result = cx
                .background_spawn(async move {
                    owner_ops::respond_step(&target, &seen, step_outcome(response.as_ref()))
                })
                .await;
            drop(this.update(cx, |s, cx| {
                s.steps.pending.remove(&id);
                cx.notify();
                match result {
                    Ok((record, notice)) => {
                        s.last_write = Some(std::time::Instant::now());
                        if s.steps.editing.as_ref().is_some_and(|(key, _)| key == &id) {
                            s.steps.cancel();
                        }
                        s.steps.errors.remove(&id);
                        let label = results::label(&record);
                        if let Some(model) = s.model.as_mut() {
                            // One step can account for tickets in several checkouts.
                            // Only update the view; the next scan confirms retirement on disk.
                            for holds in model.holds.values_mut() {
                                holds.retain(|_, hold| hold.waits_on != record.id);
                            }
                            if let Some(ticket) = &record.ticket
                                && let Some(holds) = model.holds.get_mut(&root)
                                && holds.get(ticket).is_some_and(|h| {
                                    h.waits_on == "owner" && h.at == record.created
                                })
                            {
                                holds.remove(ticket);
                                if let Some(checkout) =
                                    model.repos.iter_mut().find(|r| r.root == root)
                                    && let crate::model::Health::Readable(repo) =
                                        &mut checkout.health
                                {
                                    repo.observe_step_outcome(&record);
                                }
                            }
                            if let Some(row) = model
                                .steps
                                .get_mut(&root)
                                .and_then(|rows| rows.iter_mut().find(|r| r.id == id))
                            {
                                *row = record;
                            }
                        }
                        if let Some(notice) = notice {
                            s.send_step(root, id, label, Attempt::First(notice), cx);
                        }
                    }
                    Err(e) => {
                        s.steps.errors.insert(id, step_error(&e));
                    }
                }
            }));
        })
        .detach();
    }
    fn send_step(
        &mut self,
        root: PathBuf,
        id: String,
        label: String,
        attempt: Attempt,
        cx: &Context<Self>,
    ) {
        self.steps
            .notices
            .retain(|l| l.root != root || (l.id != id && l.state != Delivery::Delivered));
        let resent = matches!(attempt, Attempt::Resend(_));
        let mut line = Line {
            root: root.clone(),
            id: id.clone(),
            outcome: label,
            destination: None,
            state: Delivery::Waiting,
            reason: None,
        };
        if line.apply(Event::Reachable) != Some(Effect::Send) {
            return;
        }
        self.steps.notices.push(line);
        cx.spawn(async move |this, cx| {
            let mut attempt = attempt;
            let mut delays = wake::BACKOFF.iter();
            loop {
                let target = root.clone();
                let (saved, result) = cx
                    .background_spawn(async move { attempt.run(&target) })
                    .await;
                let event = wake::response(&result, delays.len() > 0);
                let Ok(Some(Effect::Schedule)) = this.update(cx, |s, cx| {
                    cx.notify();
                    if let Some(model) = &mut s.model {
                        s.last_write = Some(std::time::Instant::now());
                        let key = (root.clone(), id.clone());
                        if let Some(receipt) = &saved {
                            model.step_results.insert(key, receipt.clone());
                        } else {
                            model.step_results.remove(&key);
                        }
                    }
                    let line = s
                        .steps
                        .notices
                        .iter_mut()
                        .find(|l| l.root == root && l.id == id)?;
                    line.reason = result
                        .err()
                        .map(docket_core::question::delivery::DeliveryError::reason);
                    let effect = line.apply(event);
                    if line.state == Delivery::Delivered
                        && let Some(address) = saved.as_ref().and_then(|r| r.address.as_ref())
                    {
                        if resent {
                            line.outcome.push_str(" · Resent");
                            line.destination = Some(format!(" to coordinator {address}"));
                        } else {
                            line.destination = Some(format!(" to current coordinator {address}"));
                        }
                    }
                    s.steps.notices.retain(|l| l.state != Delivery::Failed);
                    effect
                }) else {
                    break;
                };
                let Some(failed) = saved else { break };
                attempt = Attempt::Resend(failed);
                let Some(&delay) = delays.next() else {
                    break;
                };
                cx.background_executor()
                    .timer(Duration::from_secs(delay))
                    .await;
                if !matches!(
                    this.update(cx, |s, _| s
                        .steps
                        .notices
                        .iter_mut()
                        .find(|l| l.root == root && l.id == id)?
                        .apply(Event::Due)),
                    Ok(Some(Effect::Send))
                ) {
                    break;
                }
            }
        })
        .detach();
    }
}
