use super::{Card, Fold, Group, Lane, Lanes, Link, Ticket, TicketState};
use crate::{Event, Shell, kit, model, theme::Theme};
use docket_core::{
    Repository,
    graph::State,
    ticket_state::{Deck, blocked::Category},
};
use gpui::{
    Div, ElementId, FontWeight, KeyDownEvent, SharedString, Stateful, Window, div, prelude::*, px,
    rgb,
};

mod overview;

const WIDE: u32 = 1320;
const THREE: u32 = 870;

impl Shell {
    pub(crate) fn home_view(&self, t: Theme, w: &Window, cx: &Context<Self>) -> Stateful<Div> {
        let scope = &self.home.scope;
        let project = if self.all_projects() {
            None
        } else {
            self.checkout_root().map(model::name)
        };
        let width = if self.split_visible() {
            self.ticket_frame_width()
        } else {
            self.single_width()
        };
        let epic = self.home_epic();
        let filter = self.home.epic.as_ref().filter(|_| epic.is_some());
        let view = View {
            shell: self,
            t,
            width,
            all: self.all_projects() && epic.is_none(),
            filtered: epic.is_some(),
            limit: 5usize.saturating_add(
                usize::try_from(u32::from(w.viewport_size().height).saturating_sub(900) / 74)
                    .into_iter()
                    .next()
                    .unwrap_or_default(),
            ),
        };
        let title = row()
            .items_center()
            .child(
                div()
                    .text_size(px(23.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Home"),
            )
            .child(muted(t, project.unwrap_or_else(|| "All projects".into())).text_sm());
        let mut content = stack().w_full().px(px(18.)).pb(px(18.)).gap(px(13.));
        if epic.is_none() {
            content = content.pt(px(18.)).child(title);
        }
        if let Some(lanes) = &self.home.frame_lanes {
            let readable = scope.is_empty()
                || self
                    .home_status_repos()
                    .any(|repo| scope.contains(&repo.root));
            for (i, problem) in self.home_problems(scope).iter().enumerate() {
                content = content.child(view.notice(i, problem, cx));
            }
            if lanes.has_tickets {
                content = content
                    .children(view.stuck(lanes, w, cx))
                    .child(view.lanes(lanes, w, cx));
            } else if epic.is_some() {
                content = content.child(view.panel().child(view.empty("No tickets yet.")));
            } else if readable {
                content = content.child(view.empty("No tickets yet."));
            }
            if let Some((repo, parent)) = epic {
                content = content.children(view.epic_overview(repo, parent, lanes, cx));
            } else if readable || lanes.has_tickets {
                content = content.child(view.overview(scope, lanes, cx));
            }
        } else {
            content = content
                .child(muted(t, "Reading tickets and builds…"))
                .child(view.skeleton());
        }
        if let Some(((repo, epic), filter)) = epic.zip(filter) {
            stack()
                .id("home-epic")
                .flex_1()
                .min_h_0()
                .gap_0()
                .child(view.epic_header(repo, epic, cx))
                .child(
                    kit::scroll_pane(t, "home-epic-scroll", "Epic tickets", filter.scroll.clone())
                        .on_key_down(kit::tab_key)
                        .child(content),
                )
        } else {
            kit::scroll_pane(t, "home-scroll", "Home", self.home.scroll.clone())
                .on_key_down(kit::tab_key)
                .child(content)
        }
    }
}

struct View<'a> {
    shell: &'a Shell,
    t: Theme,
    all: bool,
    filtered: bool,
    width: u32,
    limit: usize,
}

fn stack() -> Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .gap_3()
        .line_height(px(18.))
}
fn row() -> Div {
    div().flex().min_w_0().gap_3()
}
fn muted(t: Theme, text: impl Into<SharedString>) -> Div {
    div().text_color(rgb(t.muted)).child(text.into())
}

fn control(
    t: Theme,
    id: impl Into<ElementId>,
    label: &str,
    face: Div,
    cx: &Context<Shell>,
    action: impl Fn(&mut Shell, &mut Context<Shell>) + Clone + 'static,
) -> Stateful<Div> {
    let keyboard = action.clone();
    kit::flat_button(t, id, label, face)
        .on_click(cx.listener(move |shell, _, _, cx| action(shell, cx)))
        .on_key_down(cx.listener(move |shell, e: &KeyDownEvent, w, cx| {
            if matches!(e.keystroke.key.as_str(), "enter" | "space")
                && !e.keystroke.modifiers.modified()
            {
                w.prevent_default();
                cx.stop_propagation();
                if !e.is_held {
                    keyboard(shell, cx);
                }
            }
        }))
}

fn link(
    t: Theme,
    id: impl Into<ElementId>,
    label: &str,
    color: u32,
    cx: &Context<Shell>,
    action: impl Fn(&mut Shell, &mut Context<Shell>) + Clone + 'static,
) -> Stateful<Div> {
    control(
        t,
        id,
        label,
        div()
            .text_color(rgb(color))
            .text_size(px(12.))
            .child(label.to_owned()),
        cx,
        action,
    )
    .hover(Styled::underline)
}

fn key(kind: &str, ticket: &Ticket) -> SharedString {
    format!("home:{kind}:{:?}:{}", ticket.root, ticket.id).into()
}

fn tone(t: Theme, state: TicketState) -> u32 {
    match state {
        TicketState::Building => t.color(State::Building),
        TicketState::OnDeck => t.color(State::Ready),
        TicketState::Blocked => t.color(State::Blocked),
        TicketState::Stuck => t.color(State::Stalled),
        TicketState::FinishingUp | TicketState::NeedsApproval | TicketState::Done => t.accent,
    }
}

fn age(seconds: i64) -> String {
    if seconds < 60 {
        format!("{seconds} s")
    } else if seconds < 3600 {
        format!("{} min", seconds / 60)
    } else {
        format!("{} h", seconds / 3600)
    }
}

fn deck_rank(card: &Card) -> Option<String> {
    if let Some(Deck::Queued { place }) = card.deck {
        Some(format!("#{place}"))
    } else {
        None
    }
}

fn fact(card: &Card) -> String {
    let reason = card.reason.as_deref().unwrap_or_default();
    let mut label = match (reason, card.age) {
        ("Approved", Some(seconds)) => format!("Approved {} ago", age(seconds)),
        (_, Some(seconds)) if card.state == TicketState::Building => {
            format!("{reason} · {}", age(seconds))
        }
        ("Waiting for a slot", _) => String::new(),
        _ => reason.into(),
    };
    if let Some(round) = card.round {
        label = format!("{label} · Round {round}");
    }
    if card.conflict {
        label.push_str(" · conflict");
    }
    label
}

pub(crate) fn panel(t: Theme) -> Div {
    stack()
        .flex_1()
        .gap_2()
        .p_3()
        .rounded(px(8.))
        .border_1()
        .border_color(rgb(t.border))
        .bg(rgb(t.background))
}

pub(crate) fn lane_heading(t: Theme, state: TicketState, count: Option<usize>) -> Div {
    let ink = tone(t, state);
    row()
        .map(crate::hit!(format!(
            "Home {} {}",
            state.label(),
            count.unwrap_or_default()
        )))
        .items_center()
        .gap_2()
        .pb_1()
        .child(div().size(px(7.)).rounded_full().bg(rgb(ink)))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(state.label()),
        )
        .children(count.map(|n| {
            t.pill(ink)
                .text_size(px(11.))
                .px(px(6.))
                .child(n.to_string())
        }))
}

impl View<'_> {
    fn panel(&self) -> Div {
        panel(self.t)
    }

    fn heading(&self, state: TicketState, count: Option<usize>) -> Div {
        lane_heading(self.t, state, count)
    }

    fn empty(&self, text: &str) -> Div {
        muted(self.t, text.to_owned()).py_2().text_size(px(13.))
    }

    fn notice(&self, i: usize, text: &str, cx: &Context<Shell>) -> Div {
        row()
            .items_center()
            .justify_between()
            .p_3()
            .rounded(px(6.))
            .bg(rgb(self.t.wash(self.t.needs_you, 10)))
            .child(div().min_w_0().child(text.to_owned()))
            .child(
                link(
                    self.t,
                    ("home-retry", i),
                    "Try again",
                    self.t.accent,
                    cx,
                    |shell, cx| {
                        shell.home.retry = true;
                        cx.notify();
                    },
                )
                .flex_none(),
            )
    }

    fn skeleton(&self) -> Div {
        let n = if self.width >= WIDE {
            4
        } else if self.width >= THREE {
            3
        } else {
            1
        };
        row().children((0..n).map(|_| {
            self.panel()
                .children((0..5).map(|_| div().h(px(42.)).rounded(px(4.)).bg(rgb(self.t.surface))))
        }))
    }

    fn epic_header(
        &self,
        repo: &Repository,
        epic: &docket_core::Ticket,
        cx: &Context<Shell>,
    ) -> Div {
        let t = self.t;
        let (closed, total) = repo.epic_counts(&epic.id).unwrap_or_default();
        let back = control(
            t,
            "home-epic-back",
            "Back to Home",
            row()
                .gap_1()
                .items_center()
                .text_color(rgb(t.accent))
                .child("‹ Home"),
            cx,
            Shell::return_home_epic,
        )
        .h(px(30.))
        .text_size(px(16.))
        .hover(Styled::underline);
        let escape = muted(t, "Esc")
            .border_1()
            .border_color(rgb(t.border))
            .rounded(px(4.))
            .px(px(5.))
            .text_size(px(11.));
        let chip = row()
            .items_center()
            .flex_wrap()
            .gap_2()
            .px_2()
            .py_1()
            .rounded(px(5.))
            .border_1()
            .border_color(rgb(t.wash(t.accent, 35)))
            .bg(rgb(t.wash(t.accent, 12)))
            .child(muted(t, "Epic:").text_size(px(12.)))
            .child(
                div()
                    .min_w_0()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(epic.title.clone())
                    .map(crate::hit!(format!("Home filtered to {}", epic.id))),
            )
            .children(
                (total > 0)
                    .then(|| muted(t, format!("· {closed} of {total} closed")).text_size(px(12.))),
            );
        row()
            .flex_none()
            .items_center()
            .flex_wrap()
            .px(px(18.))
            .pt(px(18.))
            .pb(px(13.))
            .child(
                row()
                    .gap_2()
                    .items_center()
                    .flex_none()
                    .child(back)
                    .child(escape),
            )
            .child(chip)
            .children(
                (total > 0)
                    .then(|| self.shell.home_epic_coordinator(repo, epic, t, cx))
                    .flatten(),
            )
    }

    fn folded(&self, fold: &Fold) -> bool {
        let home = &self.shell.home;
        if let Some(epic) = home.epic.as_ref().filter(|_| self.filtered) {
            epic.folds.contains(fold)
        } else {
            home.folds.contains(fold)
        }
    }

    fn toggle(&self, fold: Fold, label: &str, cx: &Context<Shell>) -> Stateful<Div> {
        let filtered = self.filtered;
        link(
            self.t,
            SharedString::from(format!("home-fold:{fold:?}")),
            label,
            self.t.accent,
            cx,
            move |shell, cx| {
                let folds = if filtered {
                    let Some(epic) = &mut shell.home.epic else {
                        return;
                    };
                    &mut epic.folds
                } else {
                    &mut shell.home.folds
                };
                if !folds.remove(&fold) {
                    folds.insert(fold.clone());
                }
                cx.notify();
            },
        )
    }

    fn lanes(&self, lanes: &Lanes, w: &Window, cx: &Context<Shell>) -> Div {
        let (columns, width) = if self.width >= WIDE {
            (4, self.width.saturating_sub(76) / 4)
        } else if self.width >= THREE {
            (3, self.width.saturating_sub(64) / 3)
        } else {
            (1, self.width.saturating_sub(40))
        };
        let free = match lanes.free_slots {
            Some(1) => " 1 slot is free.".to_owned(),
            Some(n) => format!(" {n} slots are free."),
            None => String::new(),
        };
        let blocked_count = lanes.cards(TicketState::Blocked).len();
        let why = match blocked_count {
            0 => "Nothing approved can start.".into(),
            1 => "Nothing approved can start. 1 ticket is blocked.".into(),
            n => format!("Nothing approved can start. {n} tickets are blocked."),
        };
        let (building_empty, finishing_empty) = if columns == 1 {
            ("Nothing building.", "No reviews, tests or merges.")
        } else {
            (
                "Nothing is building.",
                "Nothing is being reviewed, tested or merged.",
            )
        };
        let building = self.lane(
            lanes,
            Lane::Building,
            &format!("{building_empty}{free}"),
            width,
            w,
            cx,
        );
        let finishing = self.lane(lanes, Lane::Finishing, finishing_empty, width, w, cx);
        let mut deck = self.lane(lanes, Lane::Deck, &why, width, w, cx);
        let approvals = lanes
            .cards
            .iter()
            .filter(|c| c.state == TicketState::NeedsApproval)
            .count();
        if approvals > 0 {
            deck = deck.child(div().pt_2().child(link(
                self.t,
                "home-approvals",
                &format!("{approvals} waiting for your approval →"),
                self.t.accent,
                cx,
                |shell, cx| shell.navigate(Event::ShowGo, cx),
            )));
        }
        let blocked = self.blocked(lanes, blocked_count, cx);
        match columns {
            4 => row()
                .items_start()
                .child(building)
                .child(finishing)
                .child(deck)
                .child(blocked),
            3 => row()
                .items_start()
                .child(building)
                .child(finishing)
                .child(stack().flex_1().child(deck).child(blocked)),
            _ => stack()
                .child(building)
                .child(finishing)
                .child(deck)
                .child(blocked),
        }
    }

    fn stuck(&self, page: &Lanes, w: &Window, cx: &Context<Shell>) -> Option<Div> {
        let cards = page.cards(TicketState::Stuck);
        if cards.is_empty() {
            return None;
        }
        let t = self.t;
        let ink = tone(t, TicketState::Stuck);
        let columns = if self.width >= 720 {
            cards.len().min(4)
        } else {
            1
        };
        let width = self
            .width
            .saturating_sub(66)
            .checked_div(u32::try_from(columns).unwrap_or(1))
            .unwrap_or_default();
        Some(
            stack()
                .gap_2()
                .rounded(px(8.))
                .p_3()
                .bg(rgb(t.wash(ink, 9)))
                .border_1()
                .border_color(rgb(t.wash(ink, 36)))
                .child(self.heading(TicketState::Stuck, Some(cards.len())))
                .children(cards.chunks(columns).map(|chunk| {
                    row()
                        .items_stretch()
                        .children(chunk.iter().map(|c| self.card(c, width, w, cx).flex_1()))
                })),
        )
    }

    fn lane(
        &self,
        page: &Lanes,
        lane: Lane,
        empty: &str,
        width: u32,
        w: &Window,
        cx: &Context<Shell>,
    ) -> Div {
        let state = lane.state();
        let project_order = self.deck_uses_project_order(state);
        if lane == Lane::Deck && page.order_pending && !project_order {
            return self
                .panel()
                .child(self.heading(state, None))
                .child(self.empty("Working out the order…"));
        }
        let cards = if project_order {
            page.deck_by_project(&self.shell.home.scope)
        } else {
            page.cards(state)
        };
        let count = cards.len();
        let heading = self.heading(state, Some(count));
        if count == 0 && lane != Lane::Deck && self.width < THREE {
            return self
                .panel()
                .py_1()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_3()
                .child(heading.pb_0())
                .child(muted(self.t, empty.to_owned()).text_size(px(13.)));
        }
        let panel = self.panel().child(heading).when(project_order, |panel| {
            panel.child(
                muted(
                    self.t,
                    "Approved tickets by project. Start order waits for Herdr.",
                )
                .text_size(px(12.)),
            )
        });
        if count == 0 {
            return panel.child(self.empty(if project_order {
                "No approved tickets to show."
            } else {
                empty
            }));
        }
        let fold = Fold::Lane(lane);
        let expanded = self.folded(&fold);
        let take = if expanded { count } else { self.limit };
        panel
            .child(
                stack()
                    .gap(px(if self.width < THREE { 0. } else { 5. }))
                    .children(
                        cards
                            .into_iter()
                            .take(take)
                            .map(|card| self.card(card, width, w, cx)),
                    ),
            )
            .when(count > self.limit, |d| {
                let label = if expanded {
                    "Show fewer".into()
                } else {
                    format!("Show {} more", count.saturating_sub(self.limit))
                };
                d.child(self.toggle(fold, &label, cx))
            })
    }

    fn deck_uses_project_order(&self, state: TicketState) -> bool {
        state == TicketState::OnDeck && self.width < THREE && self.shell.live.is_none()
    }

    fn metadata(&self, card: &Card, width: u32, w: &Window, cx: &Context<Shell>) -> Div {
        let t = self.t;
        let ticket = &card.ticket;
        let project = ticket.root.as_deref().filter(|_| self.all).map(model::name);
        let rank = if self.deck_uses_project_order(card.state) {
            None
        } else {
            deck_rank(card)
        };
        let mut style = w.text_style();
        style.font_family = crate::theme::ui_font(cx).into();
        let id_width = u32::from(
            w.text_system()
                .shape_line(
                    ticket.id.clone().into(),
                    px(11.5),
                    &[style.to_run(ticket.id.len())],
                    None,
                )
                .width
                .ceil(),
        );
        let reserve = 48u32
            .saturating_add(if self.all { 70 } else { 0 })
            .saturating_add(if rank.is_some() { 45 } else { 0 });
        row()
            .items_center()
            .gap(px(6.))
            .text_size(px(11.5))
            .children(project.map(|name| {
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(t.badge_hue(&name)))
                    .child(name)
            }))
            .when(id_width <= width.saturating_sub(reserve), |r| {
                r.child(
                    muted(t, ticket.id.clone())
                        .flex_none()
                        .whitespace_nowrap()
                        .map(crate::hit!(format!("Home number {}", ticket.id))),
                )
            })
            .children(rank.map(|label| {
                t.pill(t.color(State::Ready))
                    .flex_none()
                    .text_size(px(11.))
                    .px(px(6.))
                    .child(label)
            }))
    }

    fn card(&self, card: &Card, width: u32, w: &Window, cx: &Context<Shell>) -> Stateful<Div> {
        let t = self.t;
        let ticket = &card.ticket;
        let meta = self.metadata(card, width, w, cx);
        let fact = if self.deck_uses_project_order(card.state) {
            String::new()
        } else {
            fact(card)
        };
        let target = ticket.clone();
        let tip = format!("{} · {}", ticket.id, card.title);
        let title = control(
            t,
            key("title", ticket),
            &card.title,
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(14.))
                .truncate()
                .child(card.title.clone()),
            cx,
            move |shell, cx| shell.home_ticket(&target, cx),
        )
        .hover(move |d| d.text_color(rgb(t.accent)))
        .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(tip.clone(), t)).into());
        let terminal = card
            .terminal
            .as_ref()
            .filter(|_| card.state != TicketState::OnDeck)
            .and_then(|local| self.shell.home_build_action(&ticket.id, local, t, cx))
            .or_else(|| {
                if self.shell.open_build.remote(&ticket.id) {
                    self.shell
                        .build_action(&ticket.id, crate::open_build::Placement::Home, t, cx)
                        .map(crate::open_build::Action::into_element)
                } else {
                    None
                }
            });
        let title = row()
            .items_center()
            .gap_2()
            .child(div().min_w_0().flex_1().child(title))
            .child(crate::number::beside_number(&ticket.id, t))
            .children(terminal);
        let base = stack()
            .gap(px(2.))
            .min_h(px(62.))
            .py(px(5.))
            .px(px(9.))
            .line_height(px(16.))
            .border_color(rgb(t.border))
            .id(key("card", ticket))
            .map(crate::hit!(format!("Home card {}", ticket.id)))
            .group("card-number");
        (if self.width < THREE {
            base.border_t_1().child(title).child(meta)
        } else {
            base.rounded(px(5.))
                .border_1()
                .bg(rgb(t.surface))
                .child(meta)
                .child(title)
        })
        .when(!fact.is_empty(), |d| {
            d.child(
                muted(t, fact.clone())
                    .map(crate::hit!(format!("Home fact {} {fact}", ticket.id)))
                    .text_size(px(11.5))
                    .truncate(),
            )
        })
    }

    fn blocked(&self, page: &Lanes, count: usize, cx: &Context<Shell>) -> Div {
        let mut column = self
            .panel()
            .child(self.heading(TicketState::Blocked, Some(count)));
        if page.blocked.is_empty() {
            return column.child(self.empty("Nothing is blocked."));
        }
        for (category, heading) in [
            (Category::WaitingForYou, "Waiting for you"),
            (Category::OtherWork, "Other work"),
            (Category::DatesAndMachines, "Dates and machines"),
            (Category::OtherReasons, "Other reasons"),
        ] {
            let mut groups = page
                .blocked
                .iter()
                .filter(|group| group.category == category)
                .peekable();
            if groups.peek().is_none() {
                continue;
            }
            column = column.child(
                stack()
                    .gap(px(4.))
                    .child(
                        muted(self.t, heading)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(11.5)),
                    )
                    .child(
                        stack()
                            .gap(px(3.))
                            .children(groups.map(|g| self.cause(g, page, cx))),
                    ),
            );
        }
        column
    }

    fn cause(&self, group: &Group, page: &Lanes, cx: &Context<Shell>) -> Div {
        let t = self.t;
        let fold = Fold::Group(group.tickets.clone());
        let expanded = self.folded(&fold);
        let summary = row()
            .items_start()
            .gap_1()
            .justify_between()
            .child(
                div()
                    .min_w_0()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(group.label.clone()),
            )
            .child(
                self.toggle(
                    fold,
                    &format!(
                        "{} {} held",
                        if expanded { "▾" } else { "▸" },
                        group.tickets.len()
                    ),
                    cx,
                )
                .flex_none(),
            );
        let source = group.link.as_ref().map(|target| {
            let (ticket, label) = match target {
                Link::Question(ask) => (ask, "Questions →".into()),
                Link::Step(ask) => (ask, "Steps →".into()),
                Link::Pull(pull) => (pull, "Pull requests →".into()),
                Link::Ticket(ticket) => {
                    let mut label = ticket
                        .root
                        .as_deref()
                        .filter(|root| self.all || Some(*root) != self.shell.checkout_root())
                        .map(model::name)
                        .into_iter()
                        .collect::<Vec<_>>();
                    label.push(ticket.id.clone());
                    label.extend(group.state.map(|state| state.label().to_owned()));
                    (ticket, label.join(" · "))
                }
            };
            let dest = target.clone();
            link(
                t,
                key("cause", ticket),
                &label,
                group.state.map_or(t.accent, |state| tone(t, state)),
                cx,
                move |shell, cx| shell.home_link(&dest, cx),
            )
        });
        stack()
            .gap_0()
            .px_2()
            .py(px(4.))
            .rounded(px(5.))
            .bg(rgb(t.surface))
            .child(summary)
            .children(source)
            .when(expanded, |d| {
                d.children(group.tickets.iter().map(|ticket| {
                    let title = page
                        .cards
                        .iter()
                        .find(|c| c.ticket == *ticket)
                        .map_or(ticket.id.as_str(), |c| c.title.as_str());
                    let label = ticket.root.as_deref().filter(|_| self.all).map_or_else(
                        || title.to_owned(),
                        |root| format!("{} · {title}", model::name(root)),
                    );
                    let target = ticket.clone();
                    div()
                        .map(crate::hit!(format!("Home held ticket {}", ticket.id)))
                        .ml_1()
                        .pl_2()
                        .py_1()
                        .border_l_1()
                        .border_color(rgb(t.border))
                        .child(link(
                            t,
                            key("affected", ticket),
                            &label,
                            t.foreground,
                            cx,
                            move |shell, cx| shell.home_ticket(&target, cx),
                        ))
                }))
            })
    }
}
