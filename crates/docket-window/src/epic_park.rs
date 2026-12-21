use crate::{Shell, go::receipts, kit, theme::Theme};
use docket_core::{
    EpicParkPreview, ParkedEpic, Repository, Role, Status, TicketType, Triage, TriageReceipt,
};
use gpui::{Div, FocusHandle, FontWeight, SharedString, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Instant,
};

docket_fsm::machine! {
    states { Idle, Confirming, Parking, ParkedWithUndo, Undoing, BringingBack, Restored, Refused }
    events { Review, Cancel, Confirm, Undo, BringBack, Saved, RestoreSaved, Failed, Leave }
    effects { FocusConfirmation, FocusTrigger, ParkGroup, RestoreGroup, BringBackGroup, Clear }
    refusals { Unavailable }
    transitions {
        Idle | Confirming | ParkedWithUndo | Restored | Refused + Review => Confirming / [FocusConfirmation];
        Confirming + Cancel => Idle / [FocusTrigger];
        Confirming + Confirm => Parking / [ParkGroup];
        Parking + Saved => ParkedWithUndo;
        ParkedWithUndo + Undo => Undoing / [RestoreGroup];
        Idle | ParkedWithUndo | Restored | Refused + BringBack => BringingBack / [BringBackGroup];
        Undoing | BringingBack + RestoreSaved => Restored;
        Parking | Undoing | BringingBack + Failed => Refused;
        Confirming | ParkedWithUndo | Restored | Refused + Leave => Idle / [Clear];
    }
    refuse {
        Parking | Undoing | BringingBack + Review => Unavailable;
        Idle | Parking | ParkedWithUndo | Undoing | BringingBack | Restored | Refused + Cancel => Unavailable;
        Idle | Parking | ParkedWithUndo | Undoing | BringingBack | Restored | Refused + Confirm => Unavailable;
        Idle | Confirming | Parking | Undoing | BringingBack | Restored | Refused + Undo => Unavailable;
        Confirming | Parking | Undoing | BringingBack + BringBack => Unavailable;
        Idle | Confirming | ParkedWithUndo | Undoing | BringingBack | Restored | Refused + Saved => Unavailable;
        Idle | Confirming | Parking | ParkedWithUndo | Restored | Refused + RestoreSaved => Unavailable;
        Idle | Confirming | ParkedWithUndo | Restored | Refused + Failed => Unavailable;
        Idle | Parking | Undoing | BringingBack + Leave => Unavailable;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Target {
    root: PathBuf,
    id: String,
}

pub(crate) struct Panel {
    state: State,
    target: Option<Target>,
    preview: Option<EpicParkPreview>,
    receipt: Option<Box<TriageReceipt>>,
    problem: Option<&'static str>,
    from_backlog: bool,
    skipped: Vec<String>,
    confirm_focus: Option<FocusHandle>,
    focus_pending: Option<FocusHandle>,
    triggers: BTreeMap<PathBuf, BTreeMap<String, FocusHandle>>,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            state: State::Idle,
            target: None,
            preview: None,
            receipt: None,
            problem: None,
            from_backlog: false,
            skipped: Vec::new(),
            confirm_focus: None,
            focus_pending: None,
            triggers: BTreeMap::new(),
        }
    }
}

impl Panel {
    fn advance(&mut self, event: Event) -> Option<&'static [Effect]> {
        let Ok(next) = step(self.state, event) else {
            return None;
        };
        self.state = next.to;
        Some(next.effects)
    }

    pub(crate) fn leave_for(&mut self, event: crate::Event) {
        use crate::Event::{ShowBacklog, ShowGraph, ShowList, ShowTimeline, Switch};
        if matches!(
            event,
            ShowBacklog | ShowGraph | ShowList | ShowTimeline | Switch
        ) && self
            .advance(Event::Leave)
            .is_some_and(|fx| fx.contains(&Effect::Clear))
        {
            *self = Self {
                triggers: std::mem::take(&mut self.triggers),
                ..Self::default()
            };
        }
    }

    pub(crate) fn prepare(&mut self, model: &crate::Model, cx: &Context<Shell>) {
        let mut previous = std::mem::take(&mut self.triggers);
        for repo in model
            .repos
            .iter()
            .filter_map(crate::model::Checkout::readable)
        {
            let mut old = previous.remove(&repo.root).unwrap_or_default();
            let slots = repo
                .list(None, Some("epic"))
                .into_iter()
                .map(|t| {
                    let focus = old
                        .remove(&t.id)
                        .unwrap_or_else(|| cx.focus_handle().tab_stop(true));
                    (t.id.clone(), focus)
                })
                .collect();
            self.triggers.insert(repo.root.clone(), slots);
        }
    }

    fn trigger_focus(&self, root: &Path, id: &str) -> Option<&FocusHandle> {
        self.triggers.get(root)?.get(id)
    }

    pub(crate) fn row_focused(&self, root: &Path, id: &str, w: &Window) -> bool {
        self.trigger_focus(root, id)
            .is_some_and(|f| f.is_focused(w))
            || (self.at(root, id) && self.confirm_focus.as_ref().is_some_and(|f| f.is_focused(w)))
    }

    fn at(&self, root: &Path, id: &str) -> bool {
        self.target
            .as_ref()
            .is_some_and(|target| target.root == root && target.id == id)
    }
}

impl Shell {
    pub(crate) fn epic_park_trigger(
        &self,
        repo: &Repository,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let epic = repo.get(id)?;
        let at = self.epic_park.at(&repo.root, id);
        if epic.ticket_type != TicketType::Epic
            || epic.status() == Status::Closed
            || epic.is_backlogged()
            || (at && matches!(self.epic_park.state, State::Confirming | State::Parking))
        {
            return None;
        }
        let target = Target {
            root: repo.root.clone(),
            id: id.to_owned(),
        };
        let focus = self.epic_park.trigger_focus(&repo.root, id)?;
        let keyboard = target.clone();
        let button = kit::secondary(
            t,
            SharedString::from(format!("park-epic-{id}")),
            "Move to Backlog".into(),
            kit::State::Rest,
        )
        .map(crate::hit!(format!("park epic {id}")))
        .aria_label(format!("Move {} to Backlog", epic.title))
        .aria_expanded(false)
        .track_focus(focus)
        .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, w, cx| {
            if !e.is_held && matches!(e.keystroke.key.as_str(), "enter" | "space") {
                cx.stop_propagation();
                w.prevent_default();
                s.review_epic_park(&keyboard, cx);
            }
        }))
        .on_click(cx.listener(move |s, _, _, cx| {
            cx.stop_propagation();
            s.review_epic_park(&target, cx);
        }));
        Some(
            div()
                .flex()
                .items_center()
                .mt_2()
                .child(button)
                .when(self.epic_park.focus_pending.as_ref() == Some(focus), |d| {
                    d.child(focus_when_painted(focus.clone(), cx))
                }),
        )
    }

    fn review_epic_park(&mut self, target: &Target, cx: &mut Context<Self>) {
        let Some(preview) = self
            .ticket_repos()
            .into_iter()
            .find(|r| r.root == target.root)
            .and_then(|repo| repo.preview_epic_park(&target.id, self.live.as_ref()))
        else {
            return;
        };
        let panel = &mut self.epic_park;
        if !panel
            .advance(Event::Review)
            .is_some_and(|fx| fx.contains(&Effect::FocusConfirmation))
        {
            return;
        }
        panel.target = Some(target.clone());
        panel.preview = Some(preview);
        panel.problem = None;
        panel.from_backlog = false;
        panel.skipped.clear();
        panel.receipt = None;
        let focus = cx.focus_handle().tab_stop(true);
        panel.confirm_focus = Some(focus.clone());
        panel.focus_pending = Some(focus);
        cx.notify();
    }

    pub(crate) fn cancel_epic_park(&mut self, cx: &mut Context<Self>) -> bool {
        let panel = &mut self.epic_park;
        if !panel
            .advance(Event::Cancel)
            .is_some_and(|fx| fx.contains(&Effect::FocusTrigger))
        {
            return false;
        }
        panel.focus_pending = panel
            .target
            .as_ref()
            .and_then(|target| panel.trigger_focus(&target.root, &target.id))
            .cloned();
        cx.notify();
        true
    }

    pub(crate) fn epic_park_inline(
        &self,
        root: &Path,
        id: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let panel = &self.epic_park;
        if !panel.at(root, id) || !matches!(panel.state, State::Confirming | State::Parking) {
            return None;
        }
        let review = panel.preview.as_ref()?;
        let busy = panel.state == State::Parking;
        let target = panel.target.clone()?;
        let keyboard = target.clone();
        let confirm = kit::primary(
            t,
            "confirm-epic-park",
            "Move to Backlog".into(),
            if busy {
                kit::State::Busy("Saving…")
            } else {
                kit::State::Rest
            },
        )
        .map(crate::hit!(format!("confirm park epic {id}")))
        .when_some(
            panel.confirm_focus.as_ref().filter(|_| !busy),
            InteractiveElement::track_focus,
        )
        .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, w, cx| {
            if !e.is_held && matches!(e.keystroke.key.as_str(), "enter" | "space") {
                cx.stop_propagation();
                w.prevent_default();
                s.confirm_epic_park(&keyboard, cx);
            }
        }))
        .on_click(cx.listener(move |s, _, _, cx| s.confirm_epic_park(&target, cx)));
        Some(
            panel_style(t)
                .border_color(rgb(t.accent))
                .max_w(px(512.))
                .when_some(panel.focus_pending.clone().filter(|_| !busy), |d, focus| {
                    d.child(focus_when_painted(focus, cx))
                })
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("Move {} to Backlog?", review.title)),
                )
                .child(park_counts(review))
                .child(running_count(review, t))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .child(
                            kit::secondary(
                                t,
                                "cancel-epic-park",
                                "Cancel".into(),
                                if busy {
                                    kit::State::Disabled
                                } else {
                                    kit::State::Rest
                                },
                            )
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.cancel_epic_park(cx);
                            })),
                        )
                        .child(confirm),
                ),
        )
    }

    fn confirm_epic_park(&mut self, target: &Target, cx: &mut Context<Self>) {
        let panel = &mut self.epic_park;
        let Some(preview) = panel
            .preview
            .clone()
            .filter(|_| panel.target.as_ref() == Some(target))
        else {
            return;
        };
        let target = target.clone();
        if !panel
            .advance(Event::Confirm)
            .is_some_and(|fx| fx.contains(&Effect::ParkGroup))
        {
            return;
        }
        let live = self.live.clone();
        Self::write_epic_park(
            target,
            Some(Triage::Park),
            move |root| {
                Repository::park_reviewed_epic(root, &preview, live.as_ref(), Role::Owner)
                    .map(|receipt| Saved::Parked(Box::new(receipt)))
            },
            cx,
        );
        cx.notify();
    }

    fn undo_epic_park(&mut self, cx: &mut Context<Self>) {
        let panel = &mut self.epic_park;
        let Some(target) = panel.target.clone() else {
            return;
        };
        if !panel
            .advance(Event::Undo)
            .is_some_and(|fx| fx.contains(&Effect::RestoreGroup))
        {
            return;
        }
        let Some(receipt) = panel.receipt.take() else {
            return;
        };
        Self::write_epic_park(
            target,
            None,
            move |root| {
                receipt
                    .undo(root, Role::Owner)
                    .map(|()| Saved::Restored(Vec::new()))
            },
            cx,
        );
        cx.notify();
    }

    fn write_epic_park(
        target: Target,
        action: Option<Triage>,
        write: impl FnOnce(&Path) -> Result<Saved, docket_core::RepositoryError> + Send + 'static,
        cx: &Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let root = target.root.clone();
            let result = cx.background_spawn(async move { write(&root) }).await;
            drop(this.update(cx, |s, cx| {
                let event = match &result {
                    Ok(Saved::Parked(_)) => Event::Saved,
                    Ok(Saved::Restored(_)) => Event::RestoreSaved,
                    Err(_) => Event::Failed,
                };
                let panel = &mut s.epic_park;
                if panel.advance(event).is_none() {
                    return;
                }
                match result {
                    Ok(saved) => {
                        match saved {
                            Saved::Parked(receipt) => panel.receipt = Some(receipt),
                            Saved::Restored(skipped) => panel.skipped = skipped,
                        }
                        if action == Some(Triage::BringBack)
                            && s.finder().backlog()
                            && s.ticket_repos()
                                .into_iter()
                                .any(|repo| repo.root == target.root)
                        {
                            s.activate(crate::Event::Home, None, cx);
                        }
                        s.triage.last_write = Some(Instant::now());
                        let address = s.model.as_ref().and_then(|m| m.coordinator(&target.root));
                        Self::wake(
                            &target.root,
                            address,
                            docket_core::question::delivery::Wake::Triage(target.id, action),
                            cx,
                        );
                    }
                    Err(error) => {
                        panel.problem = Some(park_problem(action, &error));
                    }
                }
                cx.notify();
            }));
        })
        .detach();
    }

    pub(crate) fn epic_park_feedback(
        &self,
        root: &Path,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let panel = &self.epic_park;
        let target = panel.target.as_ref().filter(|target| target.root == root)?;
        if panel.state == State::Refused && !panel.from_backlog {
            return panel
                .problem
                .map(|problem| feedback_line(problem.to_owned(), t).mx_4());
        }
        if panel.state == State::Restored && !panel.skipped.is_empty() {
            return Some(
                feedback_line(format!("Skipped: {}.", panel.skipped.join(", ")), t).mx_4(),
            );
        }
        if panel.state == State::Undoing {
            return Some(caption("Saving…".into(), t).mx_4().my_2());
        }
        let preview = panel
            .preview
            .as_ref()
            .filter(|_| panel.state == State::ParkedWithUndo)?;
        let (count, _, _) = preview.counts();
        let message = format!(
            "Moved {} and {} to Backlog.",
            preview.title,
            ticket_count(count)
        );
        let scope = target.clone();
        Some(
            receipts::row("undo-epic-park".into(), message, t, cx, move |s, cx| {
                if s.epic_park.target.as_ref() == Some(&scope) {
                    s.undo_epic_park(cx);
                }
            })
            .mx_4()
            .my_2(),
        )
    }

    pub(crate) fn epic_park_backlog_feedback(&self, root: &Path, t: Theme) -> Option<Div> {
        let panel = &self.epic_park;
        if panel.from_backlog
            && panel.state == State::Refused
            && panel
                .target
                .as_ref()
                .is_some_and(|target| target.root == root)
        {
            return panel
                .problem
                .map(|problem| feedback_line(problem.to_owned(), t));
        }
        None
    }

    pub(crate) fn parked_epic_card(
        &self,
        repo: &Repository,
        group: &ParkedEpic,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let title = repo.get(&group.id)?.title.clone();
        let target = Target {
            root: repo.root.clone(),
            id: group.id.clone(),
        };
        let busy = match self.epic_park.state {
            State::BringingBack if self.epic_park.target.as_ref() == Some(&target) => {
                kit::State::Busy("Saving…")
            }
            State::Parking | State::Undoing | State::BringingBack => kit::State::Disabled,
            State::Idle
            | State::Confirming
            | State::ParkedWithUndo
            | State::Restored
            | State::Refused => kit::State::Rest,
        };
        let count = group.members.len();
        let detail = if group.was_approved {
            format!(
                "Restores approval for the epic and its {count} parked {}.",
                if count == 1 { "ticket" } else { "tickets" }
            )
        } else {
            "Brings the epic back without approving it.".into()
        };
        let group = group.clone();
        let button = kit::primary(
            t,
            SharedString::from(format!("bring-back-epic-{}", group.id)),
            "Bring back epic".into(),
            busy,
        )
        .aria_label(format!("Bring back {title}"))
        .on_click(cx.listener(move |s, _, _, cx| s.bring_back_epic(&target, &group, cx)));
        Some(
            panel_style(t)
                .my_2()
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(t.pill(t.accent).child("Epic").w(px(34.)))
                                .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                                .child(caption(
                                    format!("{} parked with this epic", ticket_count(count)),
                                    t,
                                )),
                        )
                        .child(button),
                )
                .child(caption(detail, t)),
        )
    }

    fn bring_back_epic(&mut self, target: &Target, group: &ParkedEpic, cx: &mut Context<Self>) {
        let panel = &mut self.epic_park;
        if !panel
            .advance(Event::BringBack)
            .is_some_and(|fx| fx.contains(&Effect::BringBackGroup))
        {
            return;
        }
        panel.target = Some(target.clone());
        panel.preview = None;
        panel.receipt = None;
        panel.from_backlog = true;
        panel.problem = None;
        panel.skipped.clear();
        let group = group.clone();
        Self::write_epic_park(
            target.clone(),
            Some(Triage::BringBack),
            move |root| {
                Repository::bring_back_epic(root, &group.id, Some(&group), Role::Owner)
                    .map(|result| Saved::Restored(result.skipped))
            },
            cx,
        );
        cx.notify();
    }
}

enum Saved {
    Parked(Box<TriageReceipt>),
    Restored(Vec<String>),
}

fn feedback_line(text: String, t: Theme) -> Div {
    copy_line(text).my_2().text_color(rgb(t.needs_you))
}

fn park_problem(action: Option<Triage>, error: &docket_core::RepositoryError) -> &'static str {
    if action != Some(Triage::Park) {
        "Couldn’t restore the epic. Review the current Backlog."
    } else if matches!(error, docket_core::RepositoryError::Io { source, .. } if source.to_string() == "Ticket changed. Review it before trying again.")
    {
        "Nothing moved. This epic changed. Review the updated counts."
    } else {
        "Couldn’t move the epic. Review the Board before trying again."
    }
}

fn focus_when_painted(focus: FocusHandle, cx: &Context<Shell>) -> impl IntoElement + use<> {
    let shell = cx.weak_entity();
    gpui::canvas(
        |_, _, _| (),
        move |_, (), w, cx| {
            w.defer(cx, move |w, cx| {
                drop(shell.update(cx, |s, cx| {
                    if s.epic_park.focus_pending.as_ref() == Some(&focus) {
                        s.epic_park.focus_pending = None;
                        focus.focus(w, cx);
                    }
                }));
            });
        },
    )
    .absolute()
}

fn park_counts(review: &EpicParkPreview) -> Div {
    let (moving, staying, _) = review.counts();
    let moves = if moving == 1 {
        "ticket moves"
    } else {
        "tickets move"
    };
    let stays = if staying == 1 {
        "ticket stays"
    } else {
        "tickets stay"
    };
    div()
        .child(copy_line(format!("{moving} {moves} with this epic.")))
        .child(copy_line(format!(
            "{staying} separately approved {stays} approved."
        )))
}

fn running_count(review: &EpicParkPreview, t: Theme) -> Div {
    let (_, _, running) = review.counts();
    let builds = if running == 1 {
        "build already running is not"
    } else {
        "builds already running are not"
    };
    caption(format!("{running} {builds} stopped."), t)
}

fn panel_style(t: Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(rgb(t.border))
        .bg(rgb(t.surface))
        .text_size(px(13.))
}

fn ticket_count(count: usize) -> String {
    format!("{count} {}", if count == 1 { "ticket" } else { "tickets" })
}

fn copy_line(text: String) -> Div {
    div().map(crate::hit!(text.clone())).child(text)
}

fn caption(text: String, t: Theme) -> Div {
    copy_line(text).text_size(px(12.5)).text_color(rgb(t.muted))
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, State, TABLE, step};

    #[test]
    fn only_a_confirmed_move_parks_and_only_a_live_receipt_undoes() {
        for row in TABLE {
            for &state in row.from {
                let effects = step(state, row.event).map_or(&[][..], |next| next.effects);
                assert_eq!(
                    effects.contains(&Effect::ParkGroup),
                    state == State::Confirming && row.event == Event::Confirm
                );
                assert_eq!(
                    effects.contains(&Effect::RestoreGroup),
                    state == State::ParkedWithUndo && row.event == Event::Undo
                );
            }
        }
    }
}
