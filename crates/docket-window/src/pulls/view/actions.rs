use super::{Checkout, Event, Icon, Pull, Receipt, Shell, State, Theme, decision};
use crate::pulls::{
    design::{Evidence, picture},
    images, notice,
};
use crate::{
    kit::{self, State as Face},
    menu::row::{Item, desk_footer},
};
use docket_core::pull::sent_back::{self, Delivery, Record};
use gpui::{Div, Entity, SharedString, Stateful, div, prelude::*, px, rgb};
use std::path::PathBuf;

type Button = Stateful<Div>;
type Note = (String, u32);
const CARRY_PREFIX: &str = "Approval carried from ";

fn approved(t: Theme, receipt: Option<&Receipt>, parked: bool) -> Note {
    match receipt {
        Some(Receipt::Telling(target)) => (format!("Telling {target}…"), t.colors[0]),
        Some(Receipt::Sent(target)) => (format!("Coordinator notified · {target}"), t.colors[1]),
        Some(Receipt::Failed(target)) => (format!("Notice not delivered to {target}"), t.needs_you),
        Some(Receipt::Local) if parked => ("Project parked".into(), t.muted),
        Some(Receipt::Local) => ("No coordinator to tell".into(), t.needs_you),
        Some(Receipt::Unsaved(_) | Receipt::WorkBranchUnknown | Receipt::Saving) | None => {
            (String::new(), t.closed)
        }
    }
}

fn pull_note(reason: String, color: u32, carried: bool, cx: &gpui::App) -> Div {
    div()
        .h(px(18.))
        .flex_none()
        .line_height(px(18.))
        .text_right()
        .truncate()
        .text_size(px(12.))
        .text_color(rgb(color))
        .map(crate::hit!("pull reason"))
        .map(crate::hit!(reason.clone()))
        .child(if carried {
            super::identifier_note(reason, CARRY_PREFIX.len(), color, cx).into_any_element()
        } else {
            reason.into_any_element()
        })
}

fn sent_at(record: &Record) -> String {
    record.at.parse::<jiff::Timestamp>().map_or_else(
        |_| record.at.clone(),
        |at| {
            at.to_zoned(jiff::tz::TimeZone::system())
                .strftime("%b %d, %H:%M")
                .to_string()
        },
    )
}

fn sent(t: Theme, record: &Record, parked: bool) -> Note {
    let when = sent_at(record);
    let suffix = match &record.delivery {
        Delivery::Local if parked => "project parked".into(),
        Delivery::Local => "no coordinator to tell".into(),
        Delivery::Failed(target) => format!("notice not delivered to {target}"),
        Delivery::Sent(target) => return (format!("{when} · sent to {target}"), t.muted),
        Delivery::Unknown => "delivery unconfirmed".into(),
    };
    (format!("Sent back · {when} · {suffix}"), t.needs_you)
}

fn receipt_gap(p: &Pull, gap: &str) -> String {
    for capture in &p.review.images {
        let Some(reason) = gap.strip_prefix(&picture::record_prefix(capture)) else {
            continue;
        };
        let text = images::saved_size_reason(capture.side, reason).unwrap_or_else(|| {
            let wording = p
                .evidence
                .pictures()
                .iter()
                .find(|pic| pic.capture == *capture && pic.reason.replace(',', "") == reason);
            format!(
                "{} picture: {}",
                capture.side,
                wording.map_or(reason, |pic| &pic.reason)
            )
        });
        if p.review.changes.len() <= 1 {
            return text;
        }
        let (_, name) = capture.key.split_once('/').unwrap_or(("", &capture.key));
        return format!("{name}: {text}");
    }
    gap.to_owned()
}

pub(super) fn send_back_receipt(p: &Pull, state: State, t: Theme) -> Option<Div> {
    if state != State::SentBack {
        return None;
    }
    let record = p.delivered_fix()?;
    let when = sent_at(record);
    let receipt = p.sent_back_receipt.as_ref();
    let heading = receipt.map_or_else(|| "Sent back".into(), sent_back::Receipt::heading);
    let detail = receipt.and_then(sent_back::Receipt::detail);
    let automatic_rule = receipt.and_then(sent_back::Receipt::automatic_rule);
    let blockers = record
        .conflicts_with
        .iter()
        .map(|base| format!("Conflicts with {base}"))
        .chain((!record.checks.is_empty()).then(|| {
            let names: Vec<_> = record
                .checks
                .iter()
                .map(|check| check.name.as_str())
                .collect();
            format!("Checks failed: {}", names.join(", "))
        }))
        .chain(record.design_gaps.iter().map(|gap| receipt_gap(p, gap)))
        .filter(|text| Some(text.as_str()) != automatic_rule);
    Some(
        div()
            .flex()
            .items_start()
            .gap_2()
            .border_t_1()
            .border_color(rgb(t.border))
            .pt(px(6.))
            .text_size(px(12.))
            .line_height(px(17.))
            .map(crate::hit!("send-back receipt"))
            .child(Icon::Left.draw(13., t.colors[2]).mt(px(2.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_2()
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(rgb(t.colors[2]))
                                    .map(crate::hit!(heading.clone()))
                                    .child(heading),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb(t.muted))
                                    .map(crate::hit!(format!("send-back time {when}")))
                                    .child(when),
                            ),
                    )
                    .children(
                        detail
                            .map(str::to_owned)
                            .into_iter()
                            .chain(blockers)
                            .map(|text| {
                                div()
                                    .whitespace_normal()
                                    .text_color(rgb(t.foreground))
                                    .map(crate::hit!(text.clone()))
                                    .child(text)
                            }),
                    ),
            ),
    )
}

fn sent_back_actions(number: u64, row: Div, t: Theme, error: Option<&str>, cx: &gpui::App) -> Div {
    let approve = kit::primary(
        t,
        ("approve", number),
        "Approve on Local".into(),
        Face::Disabled,
    );
    let row = row.child(
        div()
            .id(("pull-actions", number))
            .map(crate::hit!("sent-back buttons"))
            .relative()
            .right_1()
            .flex()
            .items_center()
            .gap_2()
            .w(px(278.))
            .max_w_full()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .text_right()
                    .line_height(px(15.))
                    .text_size(px(12.))
                    .text_color(rgb(t.muted))
                    .child(
                        div()
                            .map(crate::hit!("Already sent back"))
                            .child("Already sent back"),
                    )
                    .child(
                        div()
                            .map(crate::hit!("Needs new commit"))
                            .child("Needs new commit"),
                    ),
            )
            .child(
                approve
                    .flex_shrink(1.)
                    .min_w_0()
                    .w(px(158.))
                    .px_0()
                    .text_size(px(13.))
                    .map(crate::hit!("approval slot")),
            )
            .on_click(|_, _, cx| cx.stop_propagation()),
    );
    if let Some(error) = error {
        div().flex().flex_col().gap_1().child(row).child(pull_note(
            error.to_owned(),
            t.colors[2],
            false,
            cx,
        ))
    } else {
        row
    }
}

#[derive(Clone, Copy)]
enum Action<'a> {
    Approve,
    Review(&'a str),
    Fix(Event),
    Sending(&'a Receipt),
    Saving,
    None,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::pulls) enum Group {
    Approve,
    Other,
    Waiting,
}

impl Shell {
    fn card_action(&self, repo: &Checkout, p: &Pull, state: State) -> Action<'_> {
        match decision::action(state, p.sent_back.as_ref()) {
            Some(Event::Approve) => {
                if matches!(self.pulls.receipts.get(&p.url), Some(Receipt::Saving)) {
                    return Action::Saving;
                }
                if let Some(q) = self
                    .checkout_questions(&repo.root)
                    .iter()
                    .find(|q| q.open_confirmation(&p.url))
                    && !q.can_accept_pull(&p.url)
                {
                    return Action::Review(&q.header.id);
                }
                Action::Approve
            }
            event => match self.pulls.sending.get(&p.key()) {
                Some(active) => Action::Sending(active),
                None => event.map_or(Action::None, Action::Fix),
            },
        }
    }

    pub(in crate::pulls) fn pull_group(&self, repo: &Checkout, p: &Pull, state: State) -> Group {
        match self.card_action(repo, p, state) {
            Action::Approve => Group::Approve,
            Action::Fix(_) | Action::Review(_) => Group::Other,
            Action::Sending(_) | Action::Saving | Action::None => Group::Waiting,
        }
    }

    fn fix_button(
        &self,
        repo: &Checkout,
        p: &Pull,
        state: State,
        desk: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Button, Note) {
        let key = p.key();
        let button = |label: &str, face| {
            let key = ("send-back", p.number);
            if desk {
                kit::primary(t, key, label.into(), face)
            } else {
                kit::secondary(t, key, label.into(), face)
            }
        };
        let action = self.card_action(repo, p, state);
        if let Action::Sending(active) = action {
            let text = if let Receipt::Telling(target) = active {
                format!("Sent back · telling {target}…")
            } else {
                "Saving the request for a fix…".into()
            };
            return (
                button("Send back", Face::Busy("Sending…")),
                (text, t.colors[0]),
            );
        }
        let note = if let Some(error) = self.pulls.fix_errors.get(&key) {
            (error.clone(), t.colors[2])
        } else if let Some(record) = &p.sent_back {
            sent(t, record, self.parked(&repo.root))
        } else {
            let text = if state == State::Conflicts {
                format!(
                    "Resolve conflicts with {} before approving",
                    p.base_ref_name
                )
            } else if state == State::Failing {
                "Checks must pass before approval".into()
            } else if p.review.source.is_local() && !p.evidence.pictures().is_empty() {
                "Missing local picture blocks approval".into()
            } else {
                "Design evidence is missing".into()
            };
            (text, t.colors[2])
        };
        let Action::Fix(event) = action else {
            let bad = t.colors[2];
            return (
                kit::status_receipt("Sent back".into(), bad, None)
                    .h(px(32.))
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .id(("send-back", p.number))
                    .map(crate::hit!("sent back")),
                note,
            );
        };
        let label = if event == Event::Retry {
            "Send again"
        } else {
            "Send back"
        };
        let root = repo.root.clone();
        let pull = p.clone();
        let send = button(label, Face::Rest)
            .when(event == Event::SendBack, |b| {
                b.when(!desk, |b| {
                    b.flex_row_reverse()
                        .child(Icon::Left.draw(14., t.foreground))
                })
                .map(crate::hit!("Send back for a fix"))
            })
            .when(event == Event::Retry, |b| {
                b.on_click(cx.listener(move |shell, _, _, cx| {
                    cx.stop_propagation();
                    shell.pull_click(&format!("{label} #{}", pull.number));
                    shell.send_back(&root, &pull, event, "", cx);
                }))
            });
        (send, note)
    }

    pub(super) fn approval_notice_line(
        &self,
        repo: &Checkout,
        p: &Pull,
        state: State,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        const WARNING: &str = "Approval notice not confirmed";
        if state != State::Approved {
            return None;
        }
        let busy = self.approval_notice(repo, p)? == notice::State::Resending;
        let copy = div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(t.colors[0]))
                    .map(crate::hit!(WARNING))
                    .child(WARNING),
            )
            .child(div().text_color(rgb(t.muted)).child(if busy {
                "Waiting for delivery confirmation."
            } else {
                "Docket stopped trying to notify the coordinator."
            }));
        let root = repo.root.clone();
        let pull = p.clone();
        let face = if busy {
            Face::Busy("Resending…")
        } else {
            Face::Rest
        };
        let button = kit::secondary(
            t,
            ("resend-approval-notice", p.number),
            "Resend notice".into(),
            face,
        )
        .map(crate::hit!(if busy {
            "Resending…"
        } else {
            "Resend notice"
        }))
        .on_click(cx.listener(move |shell, _, _, cx| {
            cx.stop_propagation();
            shell.resend_approval(&root, &pull, cx);
        }));
        Some(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x_3()
                .gap_y_1()
                .text_size(px(13.))
                .child(copy)
                .child(button),
        )
    }

    fn approval_button(
        &self,
        repo: &Checkout,
        p: &Pull,
        state: State,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Button, Note) {
        let receipt = self.pulls.receipts.get(&p.url);
        let button = |face| kit::primary(t, ("approve", p.number), "Approve on Local".into(), face);
        let [wait, good, bad] = t.colors;
        if state == State::Approved {
            let done = kit::status_receipt("Approved on Local".into(), good, Some(Icon::Approved))
                .h(px(32.))
                .border_1()
                .border_color(gpui::transparent_black())
                .id(("approve", p.number))
                .map(crate::hit!("Approved on Local"));
            let receipt = if self.approval_notice(repo, p).is_some() {
                None
            } else {
                self.resent_approval(repo, p).or(receipt)
            };
            let note = p.carried_from.as_deref().map_or_else(
                || approved(t, receipt, self.parked(&repo.root)),
                |head| {
                    (
                        format!("{CARRY_PREFIX}{}", head.get(..7).unwrap_or(head)),
                        t.muted,
                    )
                },
            );
            return (done, note);
        }
        if state == State::Checking {
            if p.evidence == Evidence::Checking {
                return (
                    button(Face::Busy("Checking…")),
                    ("Approval waits for verified pictures".into(), wait),
                );
            }
            if p.evidence
                .pictures()
                .iter()
                .any(|pic| matches!(pic.state, picture::State::Checking | picture::State::Trying))
            {
                return (
                    button(Face::Busy("Loading…")),
                    ("Loading required pictures…".into(), wait),
                );
            }
            return (
                button(Face::Disabled),
                ("Design evidence could not be verified".into(), bad),
            );
        }
        let action = self.card_action(repo, p, state);
        if matches!(action, Action::Saving) {
            return (
                button(Face::Busy("Saving…")),
                ("Approval does not merge this pull request".into(), wait),
            );
        }
        self.review_or_approve(repo, p, action, t, cx)
    }

    fn review_or_approve(
        &self,
        repo: &Checkout,
        p: &Pull,
        action: Action<'_>,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Button, Note) {
        let root = repo.root.clone();
        if let Action::Review(id) = action {
            let id = id.to_owned();
            let url = p.url.clone();
            let review = kit::navigation_link(
                t,
                ("review", p.number),
                "Review in Questions".into(),
                kit::LinkArrow::Forward,
                Face::Rest,
            )
            .on_click(cx.listener(move |shell, _, _, cx| {
                cx.stop_propagation();
                shell.review_question(&root, &url, &id, cx);
            }));
            return (
                review,
                ("Review the open confirmation first".into(), t.muted),
            );
        }
        let watched = repo.watched();
        let pull = p.clone();
        let button = if p.status().1.is_none() {
            kit::primary
        } else {
            kit::secondary
        };
        let approve = button(
            t,
            ("approve", p.number),
            "Approve on Local".into(),
            Face::Rest,
        );
        let approve =
            approve
                .map(crate::hit!("Approve"))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    cx.stop_propagation();
                    shell.pull_click(&format!("Approve #{}", pull.number));
                    if shell
                        .pull_action_checkout(&root, &pull.url)
                        .is_some_and(|r| watched == r.watched())
                    {
                        shell.approve(&root, &pull, cx);
                    }
                }));
        let note = self.pulls.failure(&p.url).map_or_else(
            || {
                let text = if p.open_blockers().is_empty() {
                    "Send back is available only for blockers"
                } else {
                    ""
                };
                (text.into(), t.muted)
            },
            |error| (error, t.colors[2]),
        );
        (approve, note)
    }

    pub(super) fn record_actions(
        &self,
        repo: &Checkout,
        p: &Pull,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let busy = self.pulls.recording.contains(&p.url);
        let face = if busy {
            Face::Busy("Recording…")
        } else {
            Face::Rest
        };
        let root = repo.root.clone();
        let pull = p.clone();
        let record = kit::primary(t, ("record", p.number), "Record in Docket".into(), face)
            .w(px(158.))
            .map(crate::hit!("Record in Docket"))
            .on_click(cx.listener(move |shell, _, _, cx| {
                cx.stop_propagation();
                if !busy {
                    shell.pull_click(&format!("Record #{}", pull.number));
                    shell.record_pull(&root, &pull, cx);
                }
            }));
        let (reason, color) = if let Some(error) = self.pulls.record_errors.get(&p.url) {
            (error.clone(), t.colors[2])
        } else if busy {
            ("Recording in this ticket folder…".into(), t.colors[0])
        } else {
            ("Recording lets you approve it here.".into(), t.muted)
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap_2()
                    .pt_1()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(t.muted))
                            .map(crate::hit!("Not from Docket. Managed on GitHub."))
                            .child("Not from Docket. Managed on GitHub."),
                    )
                    .child(record),
            )
            .child(
                div()
                    .h(px(18.))
                    .flex_none()
                    .line_height(px(18.))
                    .text_right()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(rgb(color))
                    .map(crate::hit!(reason.clone()))
                    .child(reason),
            )
    }

    pub(super) fn desk_pull_actions(
        &self,
        repo: &Checkout,
        p: &Pull,
        state: State,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let id = format!("PR #{}", p.number);
        let chat = repo.readable().and_then(|r| {
            p.ticket_hint(r)
                .and_then(|id| self.desk_chat_for(r, id, t, cx))
        });
        let mut column = div().flex().flex_col().gap_1();
        if state == State::Mergeable {
            let (approve, (reason, color)) = self.approval_button(repo, p, state, t, cx);
            let items = vec![Item::refused(
                "Send back",
                Icon::Left,
                "Send back is available when there are blockers.",
            )];
            return column
                .child(desk_footer(
                    "pull",
                    &id,
                    approve.map(crate::hit!("approval slot")),
                    items,
                    chat,
                    t,
                    cx.weak_entity(),
                ))
                .child(pull_note(reason, color, false, cx));
        }
        let (send, (reason, color)) = self.fix_button(repo, p, state, true, t, cx);
        let why = if state == State::Conflicts {
            "Resolve conflicts with the base branch first."
        } else if state == State::Failing {
            "Checks must pass before approval."
        } else {
            "Required design evidence is missing."
        };
        let items = vec![Item::refused("Approve", Icon::Approved, why)];
        column = column.child(pull_note(reason, color, false, cx));
        if matches!(
            self.card_action(repo, p, state),
            Action::Fix(Event::SendBack)
        ) {
            column.child(ReasonEntry {
                theme: t,
                root: repo.root.clone(),
                pull: p.clone(),
                shell: cx.entity(),
                send,
                desk: Some(DeskReason { id, items, chat }),
            })
        } else {
            column.child(desk_footer(
                "pull",
                &id,
                send,
                items,
                chat,
                t,
                cx.weak_entity(),
            ))
        }
    }

    pub(super) fn pull_actions(
        &self,
        repo: &Checkout,
        p: &Pull,
        state: State,
        row: Div,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let muted = |text: &'static str| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_2()
                .when(state != State::Release, Styled::pt_1)
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(t.muted))
                        .map(crate::hit!(text))
                        .child(text),
                )
        };
        if state == State::SentBack && p.delivered_fix().is_some() {
            let error = self.pulls.fix_errors.get(&p.key()).map(String::as_str);
            return sent_back_actions(p.number, row, t, error, cx);
        }
        let (send, approve, (reason, color)) = match state {
            State::OtherTarget => return muted("You merge and deploy this one yourself."),
            State::Release => return muted("Release branch"),
            State::Stacked => return muted("Waiting for the one below it."),
            State::Unrecorded => return muted("Not from Docket. Managed on GitHub."),
            State::Failing | State::Conflicts | State::SentBack | State::MissingEvidence => {
                let (send, note) = self.fix_button(repo, p, state, false, t, cx);
                (
                    send,
                    kit::primary(
                        t,
                        ("approve", p.number),
                        "Approve on Local".into(),
                        Face::Disabled,
                    ),
                    note,
                )
            }
            State::Approved
            | State::Checking
            | State::Draft
            | State::Pending
            | State::Mergeable => {
                let (approve, note) = self.approval_button(repo, p, state, t, cx);
                (
                    kit::secondary(
                        t,
                        ("send-back", p.number),
                        "Send back".into(),
                        Face::Disabled,
                    ),
                    approve,
                    note,
                )
            }
        };
        let (send, reason_entry) = if matches!(
            self.card_action(repo, p, state),
            Action::Fix(Event::SendBack)
        ) {
            (
                None,
                Some(ReasonEntry {
                    theme: t,
                    root: repo.root.clone(),
                    pull: p.clone(),
                    shell: cx.entity(),
                    desk: None,
                    send: action_slot(send, 112.)
                        .flex_none()
                        .border_color(rgb(t.muted)),
                }),
            )
        } else {
            (Some(action_slot(send, 112.)), None)
        };
        let buttons = action_slots(p.number, send, action_slot(approve, 158.));
        div()
            .flex()
            .flex_col()
            .gap_1()
            // Match the checklist's 26px disclosure while its 22.5px checking line is shown.
            .when(p.evidence == Evidence::Checking, |d| d.mt(px(3.5)))
            .child(row.child(buttons))
            .child(pull_note(
                reason,
                color,
                state == State::Approved && p.carried_from.is_some(),
                cx,
            ))
            .children(reason_entry)
    }
}

fn action_slot(button: Button, width: f32) -> Button {
    button
        .flex_shrink(1.)
        .min_w_0()
        .w(px(width))
        .px_0()
        .text_size(px(13.))
}

fn action_slots(number: u64, send: Option<Button>, approve: Button) -> Button {
    div()
        .id(("pull-actions", number))
        .relative()
        .when(send.is_some(), Styled::right_1)
        .flex()
        .items_center()
        .gap_2()
        .w(px(if send.is_some() { 278. } else { 158. }))
        .max_w_full()
        .min_w_0()
        .children(send.map(|send| send.map(crate::hit!("send slot"))))
        .child(approve.map(crate::hit!("approval slot")))
        .on_click(|_, _, cx| cx.stop_propagation())
}

#[derive(IntoElement)]
struct ReasonEntry {
    theme: Theme,
    root: PathBuf,
    pull: Pull,
    shell: Entity<Shell>,
    send: Button,
    desk: Option<DeskReason>,
}

struct DeskReason {
    id: String,
    items: Vec<Item>,
    chat: Option<(Div, Option<Div>)>,
}

impl RenderOnce for ReasonEntry {
    fn render(self, w: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let id = SharedString::from(format!(
            "pull-reason:{}:{}",
            self.pull.url, self.pull.head_ref_oid
        ));
        let editor = w.use_keyed_state(id.clone(), cx, |_, cx| {
            crate::editor::Editor::pull_reason(self.theme, cx)
        });
        let input = editor.clone();
        let shell = self.shell;
        let pull = self.pull;
        let root = self.root;
        let weak = shell.downgrade();
        let send = self
            .send
            .map(crate::hit!("send slot"))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                let reason = input.read(cx).text.clone();
                shell.update(cx, |shell, cx| {
                    shell.pull_click(&format!("Send back #{}", pull.number));
                    shell.send_back(&root, &pull, Event::SendBack, &reason, cx);
                });
            });
        let is_desk = self.desk.is_some();
        let actions = if let Some(DeskReason { id, items, chat }) = self.desk {
            desk_footer("pull", &id, send, items, chat, self.theme, weak)
        } else {
            div().child(send)
        };
        div()
            .id(id)
            .flex()
            .gap_2()
            .when(is_desk, |d| d.flex_col().w_full())
            .when(!is_desk, |d| {
                d.items_end().ml_auto().max_w_full().w(px(382.))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(self.theme.foreground))
                            .map(crate::hit!("Reason (optional)"))
                            .child("Reason (optional)"),
                    )
                    .child(editor),
            )
            .child(actions)
            .on_click(|_, _, cx| cx.stop_propagation())
    }
}
