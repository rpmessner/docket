use crate::{Shell, editor::Editor, kit, theme::Theme, triage_page::Selection};
use docket_core::{
    PauseBuilds, PauseImpact, PauseReceipt, Repository, Role, Status, Ticket, TicketType,
};
use gpui::{Div, Entity, FontWeight, SharedString, Stateful, Window, div, prelude::*, px, rgb};
use std::{
    collections::BTreeSet,
    io::{self, Write as _},
    path::PathBuf,
    time::Instant,
};

docket_fsm::machine! {
    states { Closed, Confirming, Picking, Saving, Failed, Receipt }
    events { Open, Pick, Chosen, Cancel, Submit, Saved, Undone, Error, Recheck, Retry }
    effects { Show, Search, Select, Dismiss, Write, OfferUndo, Explain }
    refusals { Unavailable }
    transitions {
        Closed | Receipt + Open => Confirming / [Show];
        Confirming + Pick => Picking / [Search];
        Picking + Chosen => Confirming / [Select];
        Confirming | Picking | Failed | Receipt + Cancel => Closed / [Dismiss];
        Closed | Confirming | Receipt + Submit => Saving / [Write];
        Saving + Saved => Receipt / [OfferUndo];
        Saving + Undone => Closed / [Dismiss];
        Saving + Error => Failed / [Explain];
        Failed + Recheck => Confirming / [Show];
        Failed + Retry => Saving / [Write];
    }
    refuse {
        Confirming | Picking | Saving | Failed + Open => Unavailable;
        Closed | Picking | Saving | Failed | Receipt + Pick => Unavailable;
        Closed | Confirming | Saving | Failed | Receipt + Chosen => Unavailable;
        Closed | Saving + Cancel => Unavailable;
        Picking | Saving | Failed + Submit => Unavailable;
        Closed | Confirming | Picking | Failed | Receipt + Saved => Unavailable;
        Closed | Confirming | Picking | Failed | Receipt + Undone => Unavailable;
        Closed | Confirming | Picking | Failed | Receipt + Error => Unavailable;
        Closed | Confirming | Picking | Saving | Receipt + Recheck => Unavailable;
        Closed | Confirming | Picking | Saving | Receipt + Retry => Unavailable;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Target {
    root: PathBuf,
    id: String,
}

impl Target {
    fn new(repo: &Repository, ticket: &Ticket) -> Self {
        Self {
            root: repo.root.clone(),
            id: ticket.id.clone(),
        }
    }
}

#[derive(Clone)]
enum Write {
    Pause {
        until: Option<String>,
        reviewed: PauseImpact,
    },
    Resume,
    Undo(PauseReceipt),
}

pub(super) struct Panel {
    state: State,
    target: Option<Target>,
    until: Option<(String, String)>,
    search: Option<Entity<Editor>>,
    receipt: Option<PauseReceipt>,
    pending: Option<Write>,
    focus: Option<gpui::FocusHandle>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            state: State::Closed,
            target: None,
            until: None,
            search: None,
            receipt: None,
            pending: None,
            focus: None,
        }
    }
}

impl Panel {
    fn advance(&mut self, event: Event) -> bool {
        let Ok(transition) = step(self.state, event) else {
            return false;
        };
        self.state = transition.to;
        for effect in transition.effects {
            match effect {
                Effect::Show => {
                    self.receipt = None;
                    self.until = None;
                }
                Effect::Select => {
                    self.search = None;
                }
                Effect::Dismiss => *self = Self::default(),
                Effect::OfferUndo => self.pending = None,
                Effect::Search | Effect::Write | Effect::Explain => (),
            }
        }
        true
    }
}

pub(crate) fn badge(t: Theme) -> Div {
    t.pill(t.colors[0]).child("Paused")
}

fn panel(t: Theme, accent: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .mb_2()
        .px_3()
        .py_3()
        .rounded(px(5.))
        .border_l_2()
        .border_color(rgb(accent))
        .bg(rgb(t.wash(accent, 8)))
        .text_size(px(13.))
}

fn heading(text: SharedString) -> Div {
    div()
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

fn button(t: Theme, id: &'static str, label: &'static str) -> Stateful<Div> {
    kit::secondary(t, id, label.into(), kit::State::Rest)
}

fn impact_copy(impact: &PauseImpact) -> String {
    let count = impact.not_starting;
    let running = impact.finishing;
    let ticket = if count == 1 { "ticket" } else { "tickets" };
    let build = if running == 1 {
        "running build"
    } else {
        "running builds"
    };
    format!("{count} {ticket} won’t start. {running} {build} will finish.")
}

fn waiting_copy(impact: &PauseImpact) -> String {
    match impact.waiting.as_slice() {
        [] => "Your approval stays.".into(),
        [title] => format!("Also waits: {title}. Your approval stays."),
        [title, more @ ..] => format!(
            "Also waits: {title} and {} more. Your approval stays.",
            more.len()
        ),
    }
}

fn format_target(ticket: &Ticket) -> String {
    format!("{} ({})", ticket.title, ticket.id)
}

impl Shell {
    fn pause_ticket(&self) -> Option<(&Repository, &Ticket)> {
        if self.machines.selected.is_some() || self.screen.document() {
            return None;
        }
        if self.screen == crate::State::Triage {
            return self.triage_ticket();
        }
        let repo = self.repo()?;
        let ticket = repo.get(self.ticket_id()?)?;
        Some((repo, ticket))
    }

    fn pause_matches(&self, repo: &Repository, ticket: &Ticket) -> bool {
        self.pause
            .target
            .as_ref()
            .is_some_and(|target| target.root == repo.root && target.id == ticket.id)
    }

    pub(super) fn reconcile_pause_reader(&mut self) {
        if self.pause.state != State::Saving
            && !self
                .pause_ticket()
                .is_some_and(|(repo, ticket)| self.pause_matches(repo, ticket))
        {
            self.pause.advance(Event::Cancel);
        }
    }

    fn pause_build_reading(&self) -> Option<PauseBuilds> {
        let mut builds = PauseBuilds::from_live(self.live.as_ref()?, &self.terminals);
        if let Some(crate::SlotReading::Ranked(reading)) = self.ranked_slots() {
            for build in &reading.self_builds {
                builds.include_self(&build.ticket);
            }
        }
        Some(builds)
    }

    pub(super) fn triage_pause_for(
        &mut self,
        selection: &Selection,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.pause.state, State::Closed | State::Receipt)
            && self
                .triage_lookup(selection)
                .is_some_and(|(repo, ticket)| self.pause_action(repo, ticket).is_some())
        {
            self.resume_from_triage(&selection.root, &selection.id, cx);
            self.open_pause(w, cx);
        }
    }

    pub(super) fn triage_resume_for(&mut self, selection: Selection, cx: &mut Context<Self>) {
        if self.triage_resume_available() {
            self.resume_from_triage(&selection.root, &selection.id, cx);
            self.save_pause(
                Target {
                    root: selection.root,
                    id: selection.id,
                },
                Write::Resume,
                false,
                cx,
            );
        }
    }

    fn triage_resume_available(&self) -> bool {
        matches!(self.pause.state, State::Closed | State::Receipt)
    }

    fn open_pause(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some((repo, ticket)) = self.pause_ticket() else {
            return;
        };
        let target = Target::new(repo, ticket);
        if self.pause.advance(Event::Open) {
            self.pause.target = Some(target);
            self.close_first_preview();
            let focus = cx.focus_handle();
            w.focus(&focus, cx);
            self.pause.focus = Some(focus);
            cx.notify();
        }
    }

    fn cancel_pause(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.pause.advance(Event::Cancel) {
            if let Some(focus) = &self.desk_focus {
                w.focus(focus, cx);
            }
            cx.notify();
        }
    }

    fn pause_picker(&mut self, t: Theme, w: &mut Window, cx: &mut Context<Self>) {
        if self.pause.advance(Event::Pick) {
            let search = cx.new(|cx| {
                Editor::search_hinted(t, String::new(), "Search tickets or epics", "", cx)
            });
            cx.observe(&search, |_, _, cx| cx.notify()).detach();
            search.read(cx).focus.clone().focus(w, cx);
            self.pause.search = Some(search);
            cx.notify();
        }
    }

    fn choose_pause_until(
        &mut self,
        until: Option<(String, String)>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.pause.advance(Event::Chosen) {
            self.pause.until = until;
            if let Some(focus) = &self.pause.focus {
                w.focus(focus, cx);
            }
            cx.notify();
        }
    }

    fn save_pause(&mut self, target: Target, change: Write, retry: bool, cx: &mut Context<Self>) {
        if !self
            .pause_ticket()
            .is_some_and(|(repo, ticket)| repo.root == target.root && ticket.id == target.id)
            || !self
                .pause
                .advance(if retry { Event::Retry } else { Event::Submit })
        {
            return;
        }
        let roots = self
            .model
            .as_ref()
            .map_or_else(Vec::new, |model| model.routing.repos.clone());
        self.pause.target = Some(target.clone());
        self.pause.pending = Some(change.clone());
        cx.spawn(async move |this, cx| {
            let root = target.root.clone();
            let id = target.id.clone();
            let (result, snapshot) = cx
                .background_spawn(async move {
                    let result = match change {
                        Write::Pause { until, reviewed } => Repository::pause_reviewed(
                            &root,
                            &id,
                            until.as_deref(),
                            &roots,
                            &reviewed,
                            Role::Owner,
                        )
                        .map(Some),
                        Write::Resume => {
                            Repository::resume(&root, &id, Some(Role::Owner)).map(Some)
                        }
                        Write::Undo(receipt) => receipt.undo(&roots, Role::Owner).map(|()| None),
                    };
                    let snapshot = if result.is_ok() {
                        match Repository::load_with(&root, Some(&roots)) {
                            Ok(repo) => Some(repo),
                            Err(error) => {
                                drop(writeln!(io::stderr().lock(), "read after pause: {error}"));
                                None
                            }
                        }
                    } else {
                        None
                    };
                    (result, snapshot)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                if shell.pause.target.as_ref() != Some(&target) {
                    return;
                }
                let event = match result {
                    Ok(Some(receipt)) => {
                        shell.pause.receipt = Some(receipt);
                        Event::Saved
                    }
                    Ok(None) => Event::Undone,
                    Err(error) => {
                        drop(writeln!(io::stderr().lock(), "pause: {error}"));
                        Event::Error
                    }
                };
                if !shell.pause.advance(event) {
                    return;
                }
                if !matches!(event, Event::Error) {
                    shell.last_write = Some(Instant::now());
                    if let Some(repo) = snapshot {
                        shell.install_triage_snapshot(repo);
                    }
                    shell.graph.invalidate();
                    shell.refresh_drawer();
                    shell.wake_ready(cx);
                }
                cx.notify();
            }));
        })
        .detach();
    }

    pub(crate) fn pause_action(
        &self,
        repo: &Repository,
        ticket: &Ticket,
    ) -> Option<crate::menu::row::Item> {
        let same = self.pause_matches(repo, ticket);
        (ticket.status() != Status::Closed
            && !ticket.is_backlogged()
            && repo.pause_for(&ticket.id).is_none()
            && (!same || matches!(self.pause.state, State::Closed | State::Receipt)))
        .then(|| {
            crate::menu::row::Item::action("Pause", crate::theme::Icon::Pause, Self::open_pause)
        })
    }

    pub(super) fn triage_pause_button(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Stateful<Div>> {
        self.pause_action(repo, ticket)?;
        Some(
            button(t, "triage-pause", "Pause")
                .map(crate::hit!("Pause"))
                .on_click(cx.listener(|s, _, w, cx| s.open_pause(w, cx))),
        )
    }

    pub(super) fn triage_resume(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        compact: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let target = Target::new(repo, ticket);
        let id = format!("triage-resume-{}", ticket.id);
        let enabled = self.triage_resume_available();
        let state = if enabled {
            kit::State::Rest
        } else {
            kit::State::Disabled
        };
        let button = if compact {
            kit::secondary(t, SharedString::from(id), "Resume".into(), state)
                .h(px(26.))
                .px_2()
        } else {
            kit::primary(t, SharedString::from(id), "Resume".into(), state)
        };
        button
            .map(crate::hit!(format!("Resume {}", ticket.id)))
            .when(enabled, |button| {
                button.on_click(cx.listener(move |s, _, _, cx| {
                    s.triage_resume_for(
                        Selection {
                            root: target.root.clone(),
                            id: target.id.clone(),
                        },
                        cx,
                    );
                    cx.stop_propagation();
                }))
            })
    }

    pub(crate) fn pause_question_open(&self, repo: &Repository, ticket: &Ticket) -> bool {
        self.pause_matches(repo, ticket)
            && matches!(self.pause.state, State::Confirming | State::Picking)
    }

    pub(crate) fn pause_notice(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let same = self.pause_matches(repo, ticket);
        let epic = ticket.ticket_type == TicketType::Epic;
        let target = Target::new(repo, ticket);
        if same {
            match self.pause.state {
                State::Confirming | State::Picking => {
                    return Some(self.pause_question(repo, ticket, t, cx));
                }
                State::Saving => return Some(panel(t, t.accent).child("Saving…")),
                State::Failed => return self.pause_failure(target, t, cx),
                State::Closed | State::Receipt => (),
            }
        }
        let receipt = same.then(|| self.pause.receipt.clone()).flatten();
        let undo = |receipt: PauseReceipt, target: Target| {
            button(t, "pause-undo", "Undo")
                .map(crate::hit!("Undo pause change"))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.save_pause(target.clone(), Write::Undo(receipt.clone()), false, cx);
                }))
        };
        if self.screen == crate::State::Triage {
            let saved = receipt.filter(|receipt| receipt.record() == repo.pause_for(&ticket.id))?;
            let child = self.triage_child_is_open(repo, ticket);
            let notice = triage_receipt(ticket, saved.record().is_some(), child, t);
            return Some(notice.child(undo(saved, target)));
        }
        let Some(pause) = repo.pause_for(&ticket.id) else {
            let receipt = receipt.filter(|receipt| receipt.record().is_none())?;
            let title = if epic {
                "Epic resumed"
            } else {
                "Ticket resumed"
            };
            let detail = if epic {
                "New builds can start when a build slot is free."
            } else {
                "This ticket can start when a build slot is free."
            };
            return Some(
                panel(t, t.accent)
                    .child(settled(title, detail.into(), "").child(undo(receipt, target))),
            );
        };
        let until = pause.until.as_ref().map(|id| {
            self.ticket_repos()
                .into_iter()
                .find_map(|source| source.get(id))
                .map_or_else(|| id.clone(), format_target)
        });
        let inherited = pause.ticket != ticket.id;
        let by = if inherited {
            format!(
                "Paused by you through {}",
                repo.get(&pause.ticket)
                    .map_or_else(|| pause.ticket.clone(), format_target)
            )
        } else {
            "Paused by you".into()
        };
        let detail = until.as_ref().map_or_else(
            || format!("{by} until you resume it."),
            |name| format!("{by} until {name} is done."),
        );
        let title = if epic { "Epic paused" } else { "Ticket paused" };
        let running = self
            .pause_build_reading()
            .map_or(0, |builds| repo.pause_builds(&pause.ticket, &builds));
        let row = settled(title, detail, paused_effect(epic, running, until.is_some()));
        let row = if inherited {
            row.children(
                receipt
                    .filter(|saved| saved.record().is_none())
                    .map(|saved| undo(saved, target)),
            )
        } else {
            row.child(
                div()
                    .flex()
                    .gap_2()
                    .children(
                        receipt
                            .filter(|saved| saved.record() == Some(pause))
                            .map(|saved| undo(saved, target.clone())),
                    )
                    .child(
                        button(t, "reader-resume", "Resume")
                            .map(crate::hit!("Resume"))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.save_pause(target.clone(), Write::Resume, false, cx);
                            })),
                    ),
            )
        };
        Some(panel(t, t.colors[0]).child(row))
    }

    fn pause_failure(&self, target: Target, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let pending = self.pause.pending.clone()?;
        Some(
            panel(t, t.colors[0])
                .child("Couldn't save that. Nothing changed.")
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            button(t, "pause-dismiss-error", "Cancel")
                                .on_click(cx.listener(|s, _, w, cx| s.cancel_pause(w, cx))),
                        )
                        .child(button(t, "pause-retry", "Try again").on_click(cx.listener(
                            move |s, _, w, cx| {
                                if matches!(&pending, Write::Pause { .. }) {
                                    let until = s.pause.until.clone();
                                    if s.pause.advance(Event::Recheck) {
                                        s.pause.until = until;
                                        if let Some(focus) = &s.pause.focus {
                                            w.focus(focus, cx);
                                        }
                                        cx.notify();
                                    }
                                } else {
                                    s.save_pause(target.clone(), pending.clone(), true, cx);
                                }
                            },
                        ))),
                ),
        )
    }

    fn pause_question(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let in_triage = self.screen == crate::State::Triage;
        let (label, heading_text) = pause_prompt(in_triage, ticket);
        let target = Target::new(repo, ticket);
        let until = self.pause.until.clone();
        let option = until_option(in_triage, until.as_ref().map(|(_, title)| title.as_str()));
        let impact = self
            .pause_build_reading()
            .and_then(|builds| repo.pause_impact(&ticket.id, &builds));
        let section = panel(t, t.colors[0])
            .when(in_triage, |d| {
                d.border_1()
                    .border_color(rgb(t.needs_you))
                    .bg(rgb(t.wash(t.needs_you, 9)))
                    .mb_0()
            })
            .when_some(self.pause.focus.as_ref(), InteractiveElement::track_focus)
            .on_key_down(cx.listener(|s, key: &gpui::KeyDownEvent, w, cx| {
                if key.keystroke.key == "escape" {
                    cx.stop_propagation();
                    s.cancel_pause(w, cx);
                }
            }))
            .child(
                div()
                    .map(crate::hit!(heading_text.clone()))
                    .child(if in_triage {
                        div().child(heading_text)
                    } else {
                        heading(heading_text.into())
                    }),
            )
            .child(self.pause_review_details(repo, ticket, impact.as_ref()));
        let picking = self.pause.state == State::Picking;
        let choice = if in_triage {
            kit::secondary(t, "pause-until", option, picking.into())
        } else {
            kit::control(
                t,
                "pause-until",
                option,
                kit::Kind::Menu,
                t.accent,
                picking.into(),
            )
        };
        let choice = choice
            .map(crate::hit!("Pause until"))
            .on_click(cx.listener(move |s, _, w, cx| s.pause_picker(t, w, cx)));
        section
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .when(!in_triage, |d| d.child("Pause until"))
                    .child(choice)
                    .child(div().flex_1().min_w(px(16.)))
                    .child(
                        button(t, "pause-cancel", "Cancel")
                            .map(crate::hit!("Cancel pause"))
                            .on_click(cx.listener(|s, _, w, cx| s.cancel_pause(w, cx))),
                    )
                    .child(
                        kit::primary(
                            t,
                            "pause-confirm",
                            label.into(),
                            if impact.is_some() && !picking {
                                kit::State::Rest
                            } else {
                                kit::State::Disabled
                            },
                        )
                        .map(crate::hit!(label))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if let Some(reviewed) = impact.clone() {
                                s.save_pause(
                                    target.clone(),
                                    Write::Pause {
                                        until: until.as_ref().map(|(id, _)| id.clone()),
                                        reviewed,
                                    },
                                    false,
                                    cx,
                                );
                            }
                        })),
                    ),
            )
            .when(picking, |d| {
                d.children(self.pause_choices(&ticket.id, t, cx))
            })
    }

    fn pause_review_details(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        impact: Option<&PauseImpact>,
    ) -> Div {
        let Some(impact) = impact else {
            return div()
                .child("Couldn’t read what would wait. Check the build state before pausing.");
        };
        let counts = impact_copy(impact);
        let body = div().flex().flex_col().gap_2();
        if self.screen != crate::State::Triage {
            return body
                .child(div().map(crate::hit!(counts.clone())).child(counts))
                .child(waiting_copy(impact));
        }
        let first = self.triage_first_waiting(repo, ticket);
        let detail = if first.is_empty() {
            (!impact.waiting.is_empty()).then(|| {
                waiting_copy(impact)
                    .trim_end_matches(" Your approval stays.")
                    .to_owned()
            })
        } else {
            Some(format!("This also holds up {}.", first.join(", ")))
        };
        body.child(
            div()
                .map(crate::hit!(counts.clone()))
                .child(format!("{counts} Your approval stays.")),
        )
        .when_some(detail, |d, text| {
            d.child(div().map(crate::hit!(text.clone())).child(text))
        })
    }

    fn pause_choices(&self, id: &str, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let search = self.pause.search.as_ref()?;
        let query = search.read(cx).text.trim().to_lowercase();
        let local = self.pause_ticket()?.0;
        let choices = if self.screen == crate::State::Triage {
            self.triage_sources().collect()
        } else {
            self.ticket_repos()
        };
        let repos = std::iter::once(local)
            .chain(choices.into_iter().filter(|repo| repo.root != local.root));
        let mut ids = BTreeSet::new();
        let mut matches = repos
            .flat_map(|repo| repo.list(None, None))
            .filter(|ticket| ids.insert(ticket.id.as_str()))
            .filter(|ticket| ticket.id != id && ticket.status() != Status::Closed)
            .filter(|ticket| {
                ticket.id.to_lowercase().contains(&query)
                    || ticket.title.to_lowercase().contains(&query)
            })
            .take(5)
            .peekable();
        let mut choices = div().flex().flex_col().gap_1().child(search.clone());
        if query.is_empty() {
            choices = choices.child(
                button(t, "pause-until-manual", "I resume it")
                    .on_click(cx.listener(|s, _, w, cx| s.choose_pause_until(None, w, cx))),
            );
        }
        if matches.peek().is_none() {
            return Some(choices.child("No matching open tickets or epics."));
        }
        Some(choices.children(matches.map(|ticket| {
            let selected = (ticket.id.clone(), format_target(ticket));
            kit::secondary(
                t,
                SharedString::from(format!("pause-target-{}", ticket.id)),
                selected.1.clone(),
                kit::State::Rest,
            )
            .map(crate::hit!(format!("Pause until {}", ticket.id)))
            .on_click(
                cx.listener(move |s, _, w, cx| s.choose_pause_until(Some(selected.clone()), w, cx)),
            )
        })))
    }
}

fn pause_prompt(in_triage: bool, ticket: &Ticket) -> (&'static str, String) {
    if in_triage {
        ("Pause", format!("Pause {}?", ticket.title))
    } else if ticket.ticket_type == TicketType::Epic {
        ("Pause epic", "Pause this epic?".into())
    } else {
        ("Pause ticket", "Pause this ticket?".into())
    }
}

fn until_option(in_triage: bool, title: Option<&str>) -> String {
    match (in_triage, title) {
        (true, Some(title)) => format!("Until {title} is done"),
        (true, None) => "Until you resume".into(),
        (false, Some(title)) => title.into(),
        (false, None) => "I resume it".into(),
    }
}

fn triage_receipt(ticket: &Ticket, paused: bool, inline_child: bool, t: Theme) -> Div {
    let message = if paused { "Paused" } else { "Resumed" };
    div()
        .flex()
        .justify_between()
        .items_center()
        .px_2()
        .py_1()
        .bg(rgb(t.wash(t.accent, 9)))
        .when(inline_child, |d| {
            d.rounded_md()
                .border_1()
                .border_color(rgb(t.accent))
                .px_3()
                .py_2()
        })
        .child(format!("{message} {}.", ticket.title))
}

fn paused_effect(epic: bool, running: usize, timed: bool) -> &'static str {
    match (epic, running, timed) {
        (true, 0, _) => "No new builds can start, even for tickets added later.",
        (true, 1, _) => {
            "No new builds can start, even for tickets added later. The running build will finish."
        }
        (true, _, _) => {
            "No new builds can start, even for tickets added later. Running builds will finish."
        }
        (false, 1.., _) => "The build will finish. Your approval stays.",
        (false, 0, true) => "This ticket can start then without another approval.",
        (false, 0, false) => "This ticket won’t start. Your approval stays.",
    }
}

fn settled(title: &'static str, detail: String, effect: &'static str) -> Div {
    div()
        .flex()
        .flex_wrap()
        .justify_between()
        .items_start()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(heading(title.into()).map(crate::hit!(title)))
                .child(detail)
                .when(!effect.is_empty(), |d| d.child(effect)),
        )
}
