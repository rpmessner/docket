mod choose;

use super::{Event, Shell, State, Theme, row, stack};
use crate::desk::{Event as Pane, State as Layout};
use crate::theme::Icon;
use gpui::{Div, Window, div, prelude::*, rgb};

pub(crate) fn decision_tab(
    t: Theme,
    label: &'static str,
    active: bool,
    count: usize,
) -> gpui::Stateful<Div> {
    tab(t, label, active)
        .flex_none()
        .when_some(super::count_label(count), |button, text| {
            button.child(
                t.dot(text)
                    .map(crate::hit!(format!("{label} badge {count}"))),
            )
        })
}
pub(super) fn tab(t: Theme, label: &'static str, active: bool) -> gpui::Stateful<Div> {
    let slot = div()
        .flex()
        .items_center()
        .gap(gpui::px(7.))
        .whitespace_nowrap()
        .px(gpui::Pixels::from(f64::from(Theme::TAB_PAD)))
        .h(gpui::px(35.))
        .rounded_t(gpui::px(9.))
        .text_size(gpui::px(12.5))
        .text_color(rgb(if active { t.foreground } else { t.muted }));
    if matches!(label, "›" | "‹") {
        let arrow = if label == "›" {
            Icon::Right
        } else {
            Icon::Left
        };
        return slot
            .id(label)
            .map(crate::hit!(label))
            .cursor_pointer()
            .h(gpui::px(28.))
            .px(gpui::px(3.))
            .gap(gpui::px(3.))
            .rounded(gpui::px(7.))
            .when(active, |d| d.bg(rgb(t.border)))
            .hover(|d| d.bg(rgb(t.surface)))
            .child(arrow.draw(11., t.muted));
    }
    crate::kit::page_tab(
        t,
        slot.when(active, |d| {
            d.bg(rgb(t.background))
                .font_weight(gpui::FontWeight::MEDIUM)
        }),
        label,
        active,
    )
    .map(crate::hit!(label))
    .aria_label(label)
    .child(label)
}
pub(crate) fn tab_row(t: Theme) -> Div {
    crate::kit::page_tab_track(t, group(t).pb_0())
}

pub(crate) fn group(t: Theme) -> Div {
    row()
        .flex_none()
        .gap_0()
        .flex_wrap()
        .px_1()
        .py_1()
        .bg(rgb(t.chrome))
}
fn board_tabs(t: Theme, ready: u32, cx: &Context<Shell>) -> [gpui::Stateful<Div>; 3] {
    [
        ("Board", Event::Home),
        ("List", Event::ShowList),
        ("Graph", Event::ShowGraph),
    ]
    .map(|(label, event)| {
        let active = event == Event::Home;
        crate::kit::underline_tab(t, label, active, ready).on_click(cx.listener(
            move |s, _, _, cx| {
                s.dismiss_board_epics(cx);
                if !active {
                    s.navigate(event, cx);
                }
            },
        ))
    })
}

impl Shell {
    fn pane_tab(
        &self,
        t: Theme,
        event: Pane,
        label: &'static str,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let decisions = event == Pane::Decisions;
        tab(t, label, self.desk.layout.decisions() == decisions)
            .when(self.desk.layout.decisions() != decisions, |d| {
                d.child(crate::menu::mark(
                    cx,
                    crate::menu::Subject::Pane(label, event),
                ))
            })
            .when(decisions, |b| b.children(self.decision_badge(t)))
            .on_click(cx.listener(move |s, _, _, cx| {
                if s.pane(event).is_ok() {
                    cx.notify();
                }
            }))
    }
    pub(super) fn board_header(&self, t: Theme, cx: &Context<Self>) -> Div {
        let project = if self.all_projects() {
            "All projects".into()
        } else {
            self.checkout_root().map_or_else(
                || "Projects".into(),
                |root| {
                    let name = crate::model::name(root);
                    let mut chars = name.chars();
                    chars
                        .next()
                        .into_iter()
                        .flat_map(char::to_uppercase)
                        .chain(chars)
                        .collect()
                },
            )
        };
        let pending = self
            .board_decision_counts()
            .into_iter()
            .fold(self.delivery_count(), usize::saturating_add);
        let ready = t.color(docket_core::graph::State::Ready);
        let control = crate::home::board_control;
        row()
            .h(gpui::px(38.))
            .px_2()
            .gap_2()
            .flex_none()
            .bg(rgb(t.chrome))
            .child(
                control(t, "board-projects", project, t.foreground, true).on_click(cx.listener(
                    |s, _, w, cx| {
                        s.dismiss_board_epics(cx);
                        s.open_picker(Vec::new(), w, cx);
                    },
                )),
            )
            .children(board_tabs(t, ready, cx))
            .when(self.machine_grouped(), |header| {
                header.child(self.machine_bar(t, cx))
            })
            .child(div().flex_1().min_w_0())
            .children(self.request_control(t, cx))
            .children(self.update_pill(t, cx))
            .children(self.board_pull_notice(t, cx))
            .child(self.board_epic_control(t, cx))
            .child(
                control(
                    t,
                    "board-review",
                    if pending == 0 {
                        "Review desk".into()
                    } else {
                        format!("{pending} needs you")
                    },
                    if pending == 0 { t.foreground } else { ready },
                    false,
                )
                .map(crate::hit!("Open Review desk"))
                .on_click(cx.listener(|s, _, w, cx| {
                    s.dismiss_board_epics(cx);
                    s.cancel_board_move(cx);
                    if let Some(focus) = s.desk_focus.clone() {
                        focus.focus(w, cx);
                    }
                    if s.desk.layout.decisions() {
                        drop(s.pane(Pane::Tickets));
                        cx.notify();
                    } else {
                        s.show_needs_you(w, cx);
                    }
                })),
            )
            .on_key_down(crate::kit::tab_key)
    }

    pub(super) fn board_decision_counts(&self) -> [usize; 4] {
        let mut counts = if self.all_projects() {
            self.all_counts()
        } else {
            self.project_counts(self.repo)
        };
        if let Some(go) = counts.last_mut() {
            *go = 0;
        }
        counts
    }

    fn decision_badge(&self, t: Theme) -> Option<Div> {
        let n = if self.all_projects() {
            self.all_needs_you()
        } else {
            self.needs_you(self.repo)
        };
        super::count_label(n)
            .map(|label| t.dot(label).map(crate::hit!(format!("decision total {n}"))))
    }
    pub(crate) fn decisions_toggle(&self, t: Theme, cx: &Context<Self>) -> crate::kit::Tool {
        let far = self.machines.selected.is_some();
        let hidden = if far {
            !self.split_visible()
        } else {
            self.desk.layout == Layout::Focused
        };
        let (name, icon, badge) = if hidden {
            (
                "Show decisions",
                Icon::PanelRightOpen,
                if far {
                    self.machines.decision_badge(t)
                } else {
                    self.decision_badge(t)
                },
            )
        } else {
            ("Hide decisions", Icon::PanelRightClose, None)
        };
        crate::kit::icon_button(
            t,
            "focus",
            name,
            icon,
            // Keep the old text button's hit area, including its widest (9+) badge.
            152.,
            (!hidden).into(),
            cx.listener(|s, _, _, cx| {
                if s.machines.selected.is_some() {
                    s.toggle_far_decisions();
                } else {
                    drop(s.pane(Pane::Focus));
                }
                cx.notify();
            }),
        )
        .trailing(20., badge)
        .tip_below()
    }
    fn ticket_tabs(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut tabs = tab_row(t);
        for (label, event, active) in [
            (
                if self.saved_columns_view() {
                    "Board"
                } else {
                    "Home"
                },
                Event::Home,
                self.home_finder(),
            ),
            ("List", Event::ShowList, self.screen.list()),
            ("Graph", Event::ShowGraph, self.screen.graph()),
            ("Triage", Event::ShowTriage, self.screen.triage()),
            ("Backlog", Event::ShowBacklog, self.screen.backlog()),
        ] {
            if self.saved_columns_view() && matches!(event, Event::ShowBacklog | Event::ShowTriage)
            {
                continue;
            }
            tabs = tabs.child(
                tab(t, label, active && !self.desk.step_preview.is_open())
                    .when(self.split_visible() && self.ticket_width() < 600, |tab| {
                        tab.px(gpui::Pixels::from(f64::from(Theme::SNUG_TAB_PAD)))
                    })
                    .when(!active || self.desk.step_preview.is_open(), |d| {
                        d.child(crate::menu::mark(
                            cx,
                            crate::menu::Subject::Tab(label, Some(event)),
                        ))
                    })
                    .when(event == Event::ShowBacklog, |b| {
                        let parked = self
                            .ticket_repos()
                            .iter()
                            .map(|r| r.backlog().len())
                            .fold(0, usize::saturating_add);
                        b.map(crate::hit!("Backlog tab")).when(parked > 0, |b| {
                            b.child(
                                div()
                                    .map(crate::hit!(format!("Backlog count {parked}")))
                                    .text_color(rgb(t.muted))
                                    .child(format!("({parked})")),
                            )
                        })
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if event == Event::Home && s.home_epic().is_some() {
                            s.home_epic_tab(cx);
                        } else {
                            s.navigate(event, cx);
                        }
                    })),
            );
        }
        if !self.desk.layout.narrow() {
            tabs = tabs
                .child(div().flex_1())
                .child(self.decisions_toggle(t, cx));
        }
        tabs.on_key_down(crate::kit::tab_key)
    }
    pub(super) fn decision_items(&self) -> Vec<super::strip::Item> {
        let far = self.machines.decision_data();
        let watched = far.is_none() && self.watched();
        let answered = far.is_none()
            && !self.desk.results
            && self.desk.answers != crate::answered::State::Waiting
            && matches!(self.desk.decision, State::Questions | State::Evidence);
        let [questions, steps, pulls, approvals] = if let Some((_, counts)) = far {
            counts
        } else if self.all_projects() {
            self.all_counts()
        } else {
            self.project_counts(self.repo)
        };
        let mut items: Vec<_> = [
            (
                "Inbox",
                Event::ShowQuestions,
                far.is_none() && self.desk.mail.active,
                if far.is_some() {
                    0
                } else {
                    self.unread_messages()
                },
            ),
            (
                "Questions",
                Event::ShowQuestions,
                !self.desk.mail.active
                    && !self.desk.results
                    && !answered
                    && matches!(self.desk.decision, State::Questions | State::Evidence),
                questions,
            ),
            (
                "Your steps",
                Event::ShowSteps,
                self.desk.decision == State::Steps,
                steps,
            ),
            (
                "Pull requests",
                Event::ShowPulls,
                self.desk.decision.pulls(),
                pulls,
            ),
            (
                "Work approvals",
                Event::ShowGo,
                self.desk.decision == State::Go,
                approvals,
            ),
        ]
        .into_iter()
        .filter(|(_, event, ..)| !watched || *event == Event::ShowPulls)
        .map(|(label, event, active, count)| super::strip::Item {
            label,
            event: Some(event),
            active: far.map_or(active, |(selected, _)| {
                label != "Inbox" && selected == event
            }),
            count,
            unread: false,
        })
        .collect();
        if far.is_none()
            && let Some(count) = self.results_tab()
        {
            items.insert(
                items.len().min(2),
                super::strip::Item {
                    label: "Results",
                    event: Some(Event::ShowQuestions),
                    active: self.desk.results && self.desk.decision == State::Questions,
                    count,
                    unread: false,
                },
            );
        }
        if !watched {
            items.push(super::strip::Item {
                label: "Answered",
                event: None,
                active: answered,
                count: if far.is_some() {
                    0
                } else {
                    self.legacy_answered_count()
                },
                unread: false,
            });
        }
        items
    }
    fn legacy_answered_count(&self) -> usize {
        if self.all_projects() {
            self.model
                .iter()
                .flat_map(crate::model::Model::active_projects)
                .filter(|(_, repo)| repo.readable().is_some())
                .map(|(index, _)| self.answers_at(index))
                .fold(0, usize::saturating_add)
        } else {
            self.answered_count()
        }
    }
    fn combined_body(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        if let Some(tab) = self.chooser_tab() {
            return Some(self.choose_pane(tab, t, cx));
        }
        let body = stack().flex_1().min_h_0();
        if self.desk.decision == State::Pulls {
            return Some(
                body.child(crate::scroll_cue::wrap(
                    div()
                        .id("combined-pulls")
                        .on_key_down(crate::kit::tab_key)
                        .track_scroll(&self.scroll.pulls)
                        .min_h_0()
                        .flex_1()
                        .overflow_y_scroll()
                        .child(self.combined_pulls(t, cx)),
                    &self.scroll.pulls,
                    t.background,
                    t,
                )),
            );
        }
        if self.desk.decision == State::Questions {
            return Some(
                body.child(
                    Self::scroll_pane(
                        "combined-questions",
                        &self.scroll.questions,
                        self.question_cards(t, cx),
                        t,
                    )
                    .map(crate::hit!("questions viewport")),
                ),
            );
        }
        None
    }
    fn pull_toolbar(&self, t: Theme, cx: &Context<Self>) -> Div {
        row().justify_between().child(self.pull_link(t, cx)).when(
            !self.local_ledger() || !self.desk.needs_you.reading(),
            |bar| {
                bar.child(crate::kit::icon_button(
                    t,
                    "close-pull",
                    "Close",
                    Icon::Error,
                    66.,
                    crate::kit::State::Rest,
                    cx.listener(|s, _, _, cx| {
                        if s.decision_transition(Event::Close, None).is_ok() {
                            cx.notify();
                        }
                    }),
                ))
            },
        )
    }
    pub(super) fn scroll_pane(
        id: &'static str,
        handle: &gpui::ScrollHandle,
        body: impl IntoElement,
        t: Theme,
    ) -> Div {
        crate::scroll_cue::wrap(
            div()
                .id(id)
                .track_scroll(handle)
                .min_h_0()
                .flex_1()
                .overflow_y_scroll()
                .child(body),
            handle,
            t.background,
            t,
        )
    }
    fn decision_body(&self, t: Theme, cx: &Context<Self>) -> Div {
        if self.review_queue_visible() && !self.desk.results {
            return self.review_desk_queue(t, cx);
        }
        let body = self.decision_content(t, cx);
        if self.local_ledger() && (self.desk.needs_you.reading() || self.desk.results) {
            self.ledger_reader(body, t, cx)
        } else {
            body
        }
    }
    fn decision_content(&self, t: Theme, cx: &Context<Self>) -> Div {
        if let Some(reader) = self.needs_you_detail(t, cx) {
            return reader;
        }
        if self.desk.mail.active {
            return self.message_panel(t, cx);
        }
        if self.desk.results && self.desk.decision == State::Questions {
            return self.results_pane(t, cx);
        }
        if self.all_projects()
            && let Some(body) = self.combined_body(t, cx)
        {
            return body;
        }
        let body = stack()
            .flex_1()
            .min_h_0()
            .when(self.rail_decision(), |pane| {
                pane.on_key_down(crate::kit::tab_key)
            });
        let Some(repo) = self.decision_checkout().filter(|r| r.lists_pulls()) else {
            return body
                .children(self.outage_heading(t, cx))
                .children(self.outage(t));
        };
        if self.desk.decision == State::Go
            && let Some(repo) = repo.readable()
        {
            return self.go_panel(repo, t, cx);
        }
        if self.desk.decision == State::PullReading {
            return body.child(self.pull_reader(repo, t, cx));
        }
        if self.desk.decision == State::Pulls {
            return body.child(Self::scroll_pane(
                "pull-list",
                &self.scroll.pulls,
                self.pull_cards(repo, t, cx),
                t,
            ));
        }
        if self.desk.decision == State::Evidence {
            return body
                .p_3()
                .child(
                    row().child(
                        crate::kit::navigation_link(
                            t,
                            "question-back",
                            "Back to question".into(),
                            crate::kit::LinkArrow::Back,
                            crate::kit::State::Rest,
                        )
                        .map(crate::hit!("Back to question"))
                        .tab_stop(false)
                        .on_click(cx.listener(|s, _, _, cx| {
                            if s.decision_transition(Event::Back, None).is_ok() {
                                cx.notify();
                            }
                        })),
                    ),
                )
                .child(crate::scroll_cue::wrap(
                    div()
                        .id("preview")
                        .track_scroll(&self.scroll.preview)
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .children(self.preview_view(t, cx)),
                    &self.scroll.preview,
                    t.background,
                    t,
                ));
        }
        if self.desk.decision == State::Steps {
            if self.desk.layout.narrow() && self.desk.step_preview.is_open() {
                return body.child(self.step_document(t, cx));
            }
            return body.child(Self::scroll_pane(
                "steps",
                &self.steps.scroll,
                self.step_list(t, cx),
                t,
            ));
        }
        if self.desk.answers != crate::answered::State::Waiting {
            return self.answered_view(t, cx);
        }
        body.child(
            Self::scroll_pane(
                "questions",
                &self.scroll.questions,
                self.question_cards(t, cx),
                t,
            )
            .map(crate::hit!("questions viewport")),
        )
    }
    fn pull_reader(&self, repo: &crate::model::Checkout, t: Theme, cx: &Context<Self>) -> Div {
        let rail = self.local_ledger() && self.desk.needs_you.reading();
        let (description, actions) = self.pull_description(repo, rail, t, cx);
        stack()
            .min_h_0()
            .flex_1()
            .gap_0()
            .child(
                stack()
                    .min_h_0()
                    .flex_1()
                    .p_3()
                    .child(self.pull_toolbar(t, cx))
                    .child(Self::scroll_pane(
                        "pull-card",
                        &self.scroll.pull_card,
                        description,
                        t,
                    )),
            )
            .children(actions.map(|actions| Self::review_action_rail(actions, t)))
    }
    pub(super) fn outage(&self, t: Theme) -> Option<Div> {
        if self.all_projects()
            && self
                .model
                .as_ref()
                .is_some_and(|m| !m.parked.is_empty() && m.active_projects().next().is_none())
        {
            return Some(
                div()
                    .p_4()
                    .child("All projects are parked. Bring one back in the project picker."),
            );
        }
        let repo = self.model.as_ref()?.repos.get(self.repo)?;
        Some(
            stack()
                .p_4()
                .child(div().text_color(rgb(t.colors[2])).child(repo.message()?)),
        )
    }
    pub(crate) fn frame_base(&self, t: Theme) -> Div {
        stack()
            .gap_0()
            .flex_1()
            .min_h_0()
            .my(Theme::inset())
            .when(!self.split_visible(), |d| {
                t.frame(d.mx(Theme::inset()), true)
                    .overflow_hidden()
                    .bg(rgb(t.background))
            })
    }
    pub(crate) fn pane_row() -> Div {
        div().relative().flex().flex_1().min_h_0().gap(Theme::gap())
    }
    pub(crate) fn pane_frame(&self, t: Theme, active: bool, left: bool) -> Div {
        let pane = stack().gap_0().relative().min_w_0().overflow_hidden();
        if !self.split_visible() {
            return pane.flex_1();
        }
        let pane = t.frame(pane, active).bg(rgb(t.background));
        if left {
            pane.ml(Theme::inset())
                .w(gpui::Pixels::from(f64::from(self.ticket_frame_width())))
                .flex_none()
        } else {
            pane.flex_1().mr(Theme::inset())
        }
    }
    fn desk_frame(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut desk = self.frame_base(t);
        if self.desk.layout.narrow() && !self.watched() {
            desk = desk.child(
                group(t)
                    .child(self.pane_tab(t, Pane::Tickets, "Tickets", cx))
                    .child(self.pane_tab(t, Pane::Decisions, "Decisions", cx)),
            );
        }
        desk
    }
    fn board_panes(&mut self, t: Theme, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut board = Self::pane_row()
            .mx(gpui::px(6.))
            .mt(gpui::px(6.))
            .overflow_hidden()
            .child(self.board_view(t, cx));
        let reading = self.desk.layout.reading();
        if self.desk.layout.decisions() || reading {
            let mut desk = stack()
                .gap_0()
                .absolute()
                .top_0()
                .right_0()
                .bottom_0()
                .w(gpui::px(640.))
                .max_w_full()
                .rounded(gpui::px(8.))
                .overflow_hidden()
                .border_1()
                .border_color(rgb(t.border))
                .bg(rgb(t.background))
                .shadow_lg();
            if reading {
                desk = desk.children(self.repo().map(|repo| self.ticket_reading(t, repo, cx)));
            } else {
                let close = cx.listener(|s: &mut Self, _, _, cx| {
                    drop(s.pane(Pane::Tickets));
                    cx.notify();
                });
                desk = desk
                    .map(crate::hit!("Review desk overlay"))
                    .child(
                        row().p_1().justify_end().bg(rgb(t.chrome)).child(
                            t.button("close-board-desk", "Close".into(), false)
                                .tab_stop(true)
                                .on_click(close),
                        ),
                    )
                    .child(self.decision_tabs(t, w, cx))
                    .child(if self.desk.step_preview.is_open() {
                        self.step_document(t, cx)
                    } else {
                        self.decision_body(t, cx)
                    });
            }
            let desk = desk.children(
                self.modal(t, w, cx)
                    .or_else(|| self.pull_change_list(t, w, cx)),
            );
            board = board.child(
                div()
                    .id("board-desk-overlay")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .bg(gpui::rgba(0x0000_0044))
                    .child(desk),
            );
        }
        board
    }

    pub(super) fn panes(&mut self, t: Theme, w: &mut Window, cx: &mut Context<Self>) -> Div {
        if self.desk.decision == State::Steps && self.decisions_visible() {
            self.prepare_step_images(cx);
        }
        self.prepare_pull_order(w, cx);
        self.prepare_triage_page(cx);
        self.prepare_defect_pictures(cx);
        if self.board_page() {
            return self.board_panes(t, w, cx);
        }
        let desk = self.desk_frame(t, cx);
        let layout = self.desk.layout;
        let right_active = layout.decisions() || layout.reading();
        // Keep the absolute divider's origin at the viewport edge.
        let mut panes = Self::pane_row();
        let image_visible = if self.decision_image() {
            self.decisions_visible()
        } else {
            layout.reading()
        };
        let mut modal = if image_visible {
            self.modal(t, w, cx)
                .or_else(|| self.pull_change_list(t, w, cx))
        } else {
            None
        };
        let wide_pair =
            self.split_visible() && (self.showing_pairs() || self.pull_picture_browser_open());
        let bookends = layout.reading() && self.repo().is_some();
        if self.tickets_visible() {
            let mut left = self
                .pane_frame(t, !right_active, true)
                .when(!(bookends && layout.narrow()), |pane| {
                    pane.child(self.ticket_tabs(t, cx))
                });
            if self.home_finder() && self.finder_visible() && !self.desk.step_preview.is_open() {
                left = left.child(self.home_view(t, w, cx));
            } else if let Some(repo) = self.repo().or_else(|| {
                self.ticket_repos()
                    .first()
                    .copied()
                    .filter(|_| self.finder_visible())
            }) {
                left = left.child(
                    if self.decisions_visible()
                        && self.desk.decision == State::Steps
                        && self.desk.step_preview.is_open()
                    {
                        self.step_document(t, cx)
                    } else if self.finder_visible() {
                        self.body(t, cx)
                    } else {
                        self.ticket_reading(t, repo, cx)
                    },
                );
            } else if self.screen.triage() {
                left = left.child(self.triage_view(t, cx));
            } else {
                left = left.children(self.outage(t));
            }
            if layout.narrow() {
                left = left.children(modal.take());
            }
            panes = panes.child(left);
        }
        if layout.split() || layout.decisions() {
            let right = self
                .pane_frame(t, right_active, false)
                .when(!bookends, |pane| pane.child(self.decision_tabs(t, w, cx)))
                .map(|right| {
                    if layout.reading()
                        && let Some(repo) = self.repo()
                    {
                        right.child(self.ticket_reading(t, repo, cx))
                    } else {
                        right.child(self.decision_body(t, cx))
                    }
                })
                .when(!wide_pair, |pane| pane.children(modal.take()));
            panes = panes.child(right);
        }
        if self.split_visible() {
            panes = panes.child(self.divider_view(t, cx));
        }
        desk.child(panes.children(modal))
    }
}
