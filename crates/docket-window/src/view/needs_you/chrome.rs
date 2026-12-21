//! Navigation and layout around the native decision readers.
use super::{Filter, Kind, Shell, Theme, control, kit, row, stack};
use gpui::{Div, FocusHandle, KeyDownEvent, Window, div, prelude::*, px, rgb};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Menu {
    Queue,
    Order,
}

docket_fsm::machine! {
    states { Closed, Queue, Order }
    events { ToggleQueue, ToggleOrder, Close }
    effects { }
    refusals { }
    transitions {
        Closed | Order + ToggleQueue => Queue;
        Closed | Queue + ToggleOrder => Order;
        Queue + ToggleQueue => Closed;
        Order + ToggleOrder => Closed;
        Closed | Queue | Order + Close => Closed;
    }
    refuse { }
}

#[derive(Clone)]
pub(super) struct Popup {
    state: State,
    trigger: Option<FocusHandle>,
}
impl Default for Popup {
    fn default() -> Self {
        Self {
            state: State::Closed,
            trigger: None,
        }
    }
}
impl Popup {
    fn open(&self, menu: Menu) -> bool {
        self.state
            == match menu {
                Menu::Queue => State::Queue,
                Menu::Order => State::Order,
            }
    }
    fn change(&mut self, event: Event) {
        let Ok(next) = step(self.state, event);
        self.state = next.to;
    }
    fn toggle(&mut self, menu: Menu, trigger: Option<FocusHandle>) {
        self.change(match menu {
            Menu::Queue => Event::ToggleQueue,
            Menu::Order => Event::ToggleOrder,
        });
        self.trigger = (self.state != State::Closed).then_some(trigger).flatten();
    }
    pub(super) fn close(&mut self) -> Option<FocusHandle> {
        self.change(Event::Close);
        self.trigger.take()
    }
}

pub(super) fn activate(
    button: gpui::Stateful<Div>,
    cx: &Context<Shell>,
    run: impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + Clone + 'static,
) -> gpui::Stateful<Div> {
    let click = run.clone();
    button
        .on_click(cx.listener(move |s, _, w, cx| click(s, w, cx)))
        .on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
            if !e.is_held && matches!(e.keystroke.key.as_str(), "enter" | "space") {
                cx.stop_propagation();
                run(s, w, cx);
            }
        }))
}

impl Shell {
    pub(crate) fn review_desk_wide(&self) -> bool {
        // 322 px queue, separator, and enough reader width to wrap controls.
        self.decision_width() >= 760
    }

    pub(crate) fn review_action_rail(actions: Div, t: Theme) -> Div {
        div()
            .flex_none()
            .w_full()
            .px_4()
            .py_2()
            .bg(rgb(t.chrome))
            .border_t_1()
            .border_color(rgb(t.border))
            .child(actions)
            .map(crate::hit!("review desk actions"))
    }

    pub(crate) fn review_desk_pair(queue: Div, reader: Div, t: Theme) -> Div {
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(
                queue
                    .w(px(322.))
                    .flex_none()
                    .bg(rgb(t.chrome))
                    .border_r_1()
                    .border_color(rgb(t.border))
                    .map(crate::hit!("review desk queue")),
            )
            .child(
                stack()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .child(reader.min_w_0())
                    .map(crate::hit!("review desk reader")),
            )
    }

    pub(in crate::view) fn review_desk_unselected(&self, t: Theme, cx: &Context<Self>) -> Div {
        let empty = self.desk.needs_you.filter == Filter::Open
            && self.desk.needs_you.kind.is_none()
            && super::rows::entries(self).is_empty()
            && self.ledger_health(t).is_empty();
        let body = stack()
            .flex_1()
            .items_center()
            .justify_center()
            .p_4()
            .text_color(rgb(t.muted));
        if empty {
            body.child(super::Icon::Check.draw(24., t.colors[1]))
                .child(
                    div()
                        .text_xl()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(t.foreground))
                        .child("Nothing is waiting on you."),
                )
                .child("Find earlier decisions or set-aside questions in History.")
                .child(activate(
                    kit::secondary(t, "empty-history", "Open History".into(), kit::State::Rest),
                    cx,
                    |s, w, cx| s.review_desk_history(Filter::Answered, w, cx),
                ))
        } else {
            body.child("Select an item from the queue.")
        }
    }

    pub(in crate::view) fn review_desk_header(&self, t: Theme, cx: &Context<Self>) -> Div {
        let panel = &self.desk.needs_you;
        let history = panel.filter != Filter::Open && !self.desk.results;
        let [questions, steps, pulls, go] = if self.all_projects() {
            self.all_counts()
        } else {
            self.project_counts(self.repo)
        };
        let total = [questions, steps, pulls, go]
            .into_iter()
            .fold(0usize, usize::saturating_add);
        let unread = self.unread_messages();
        let title = super::super::panes::tab(t, "Review desk", !self.desk.results)
            .focusable()
            .tab_stop(true)
            .focus_visible(|d| kit::ring(d, t))
            .map(crate::hit!("Needs you"))
            .map(crate::hit!(format!("tab Needs you {total}")))
            .children(super::super::count_label(total).map(|text| {
                t.dot(text)
                    .map(crate::hit!(format!("Needs you badge {total}")))
            }))
            .when(unread != 0, |d| {
                d.child(Theme::spot(t.needs_you).map(crate::hit!("Needs you unread")))
            });
        if panel.state == super::State::Queue && !history && !self.desk.results {
            let switcher =
                self.queue_switcher([questions, steps, pulls, go], (total, unread), true, t, cx);
            return self.inspect_header(title, switcher, t, cx);
        }
        let mut controls = row().flex_wrap().justify_end();
        if let Some(n) = self.results_tab() {
            controls = controls.child(activate(
                super::super::panes::decision_tab(t, "Results", self.desk.results, n)
                    .map(crate::hit!(format!("tab Results {n}"))),
                cx,
                |s, _, cx| s.show_results(cx),
            ));
        }
        if history {
            controls = controls.child(activate(
                kit::secondary(t, "desk-open", "Open decisions".into(), kit::State::Rest)
                    .map(crate::hit!("Open")),
                cx,
                |s, w, cx| s.open_decision_list(s.desk.needs_you.open_kind, w, cx),
            ));
        } else if !self.desk.results {
            controls = controls.child(self.queue_switcher(
                [questions, steps, pulls, go],
                (total, unread),
                false,
                t,
                cx,
            ));
        }
        if !self.desk.results {
            controls = controls.child(activate(
                kit::secondary(t, "desk-history", "History".into(), history.into()),
                cx,
                |s, w, cx| s.review_desk_history(Filter::Answered, w, cx),
            ));
        }
        stack()
            .gap_0()
            .flex_none()
            .bg(rgb(t.chrome))
            .tab_group()
            .tab_index(1)
            .tab_stop(false)
            .map(crate::hit!("Decision strip"))
            .on_key_down(kit::tab_key)
            .child(
                row()
                    .px_2()
                    .py_2()
                    .when(self.desk.results, |row| row.py_1().pb_0().justify_start())
                    .flex_wrap()
                    .when(!self.desk.results, Styled::justify_between)
                    .child(activate(title, cx, |s, w, cx| {
                        s.open_decision_list(s.desk.needs_you.open_kind, w, cx);
                    }))
                    .child(controls),
            )
            .when(history, |bar| {
                bar.child(
                    row()
                        .px_2()
                        .pb_2()
                        .gap_1()
                        .flex_wrap()
                        .children(Filter::HISTORY.map(|filter| {
                            activate(
                                control(t, filter.label(), panel.filter == filter),
                                cx,
                                move |s, w, cx| s.review_desk_history(filter, w, cx),
                            )
                        })),
                )
            })
            .border_b_1()
            .border_color(rgb(t.border))
    }

    fn inspect_header(
        &self,
        title: gpui::Stateful<Div>,
        switcher: Div,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        super::super::panes::tab_row(t)
            .map(crate::hit!("Decision strip"))
            .tab_group()
            .tab_index(1)
            .tab_stop(false)
            .on_key_down(kit::tab_key)
            .flex_nowrap()
            .child(activate(title.px_2(), cx, |s, w, cx| {
                s.open_decision_list(s.desk.needs_you.open_kind, w, cx);
            }))
            .when_some(
                self.results_tab().filter(|_| self.decision_width() >= 350),
                |bar, n| {
                    bar.child(activate(
                        super::super::panes::decision_tab(t, "Results", false, n)
                            .px_2()
                            .map(crate::hit!(format!("tab Results {n}"))),
                        cx,
                        |s, _, cx| s.show_results(cx),
                    ))
                },
            )
            .child(div().flex_1())
            .child(switcher)
            .child(activate(control(t, "History", false), cx, |s, w, cx| {
                s.review_desk_history(Filter::Answered, w, cx);
            }))
    }

    fn desk_pulls_incomplete(&self) -> bool {
        self.model.as_ref().is_some_and(|model| {
            self.ledger_checkouts().any(|(_, repo)| {
                model
                    .remotes
                    .get(&repo.root)
                    .is_some_and(|remote| remote.repo().is_some())
                    && (!self.pulls.settled(&repo.root)
                        || self.pulls.ledger_pull_error(&repo.root).is_some())
            })
        })
    }

    fn queue_switcher(
        &self,
        [questions, steps, pulls, go]: [usize; 4],
        (total, unread): (usize, usize),
        compact: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let active = self.desk.needs_you.kind;
        let choices = [
            (None, total),
            (Some(Kind::Question), questions),
            (Some(Kind::Pull), pulls),
            (Some(Kind::Step), steps),
            (Some(Kind::Go), go),
            (Some(Kind::Mail), unread),
        ];
        let pulls_incomplete = self.desk_pulls_incomplete();
        let caption = |kind: Option<Kind>, n| {
            let name = kind.map_or("All decisions", Kind::label);
            if kind == Some(Kind::Mail) {
                format!("{name} · {n} unread")
            } else if pulls_incomplete && matches!(kind, None | Some(Kind::Pull)) {
                if n == 0 {
                    name.to_owned()
                } else {
                    format!("{name} · {n} known")
                }
            } else {
                format!("{name} · {n}")
            }
        };
        let trigger = if compact {
            "Queues".into()
        } else {
            choices
                .iter()
                .find(|(kind, _)| *kind == active)
                .map_or_else(|| caption(None, total), |&(kind, n)| caption(kind, n))
        };
        let items = stack()
            .gap_1()
            .p_1()
            .child(
                div()
                    .px_2()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child("Switch queue"),
            )
            .children(choices.map(|(kind, n)| {
                let name = kind.map_or("All decisions", Kind::label);
                activate(
                    kit::control(
                        t,
                        name,
                        caption(kind, n),
                        kit::Kind::Sort,
                        t.accent,
                        (active == kind).into(),
                    )
                    .w_full()
                    .h(px(32.))
                    .justify_start()
                    .aria_selected(active == kind)
                    .map(crate::hit!(format!("desk queue {name}"))),
                    cx,
                    move |s, w, cx| s.open_decision_list(kind, w, cx),
                )
            }));
        self.review_desk_menu(Menu::Queue, trigger, items, t, cx)
    }

    fn open_decision_list(&mut self, kind: Option<Kind>, w: &mut Window, cx: &mut Context<Self>) {
        self.begin_visit();
        let panel = &mut self.desk.needs_you;
        let trigger = panel.menu.close();
        panel.select(Filter::Open, kind, kind.is_none() && panel.open_by_age);
        self.show_needs_you(w, cx);
        if let Some(trigger) = trigger {
            trigger.focus(w, cx);
        }
    }

    fn review_desk_history(&mut self, filter: Filter, w: &mut Window, cx: &mut Context<Self>) {
        self.begin_visit();
        let panel = &mut self.desk.needs_you;
        let kind = (filter == Filter::SetAside).then_some(Kind::Question);
        panel.select(filter, kind, false);
        if filter == Filter::Answered {
            self.show_answers(cx);
            if let Some(focus) = &self.desk_focus {
                focus.focus(w, cx);
            }
        } else {
            self.show_needs_you(w, cx);
        }
    }

    fn review_desk_menu(
        &self,
        menu: Menu,
        label: String,
        items: Div,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let open = self.desk.needs_you.menu.open(menu);
        let id = match menu {
            Menu::Queue => "Switch queue",
            Menu::Order => "Queue order",
        };
        let trigger = activate(
            kit::control(t, id, label, kit::Kind::Menu, t.accent, open.into()).map(crate::hit!(id)),
            cx,
            move |s, w, cx| {
                s.desk.needs_you.menu.toggle(menu, w.focused(cx));
                cx.notify();
            },
        );
        div()
            .relative()
            .flex_none()
            .on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" && s.desk.needs_you.menu.open(menu) {
                    if let Some(trigger) = s.desk.needs_you.menu.close() {
                        trigger.focus(w, cx);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(trigger)
            .when(open, |anchor| {
                anchor.child(gpui::deferred(
                    div()
                        .absolute()
                        .right_0()
                        .top_0()
                        .pt(px(32.))
                        .w(px(if menu == Menu::Queue { 217. } else { 116. }))
                        .on_mouse_down_out(cx.listener(move |s, _, _, cx| {
                            if s.desk.needs_you.menu.open(menu) {
                                drop(s.desk.needs_you.menu.close());
                                cx.notify();
                            }
                        }))
                        .child(
                            items
                                .occlude()
                                .bg(rgb(t.chrome))
                                .rounded_md()
                                .shadow_lg()
                                .border_1()
                                .border_color(rgb(t.control_border())),
                        ),
                ))
            })
    }

    pub(super) fn review_desk_queue_tools(&self, t: Theme, cx: &Context<Self>) -> Div {
        let panel = &self.desk.needs_you;
        let mut tools = row()
            .px_3()
            .py_2()
            .gap_1()
            .flex_none()
            .flex_wrap()
            .justify_between()
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_sm()
                    .child(panel.queue_label()),
            );
        if panel.filter == Filter::Open && panel.kind.is_none() {
            let items = stack()
                .gap_1()
                .p_1()
                .children(
                    [(false, "By kind"), (true, "By age")].map(|(by_age, label)| {
                        activate(
                            control(t, label, panel.by_age == by_age).w_full(),
                            cx,
                            move |s, w, cx| {
                                let panel = &mut s.desk.needs_you;
                                let trigger = panel.menu.close();
                                panel.select(panel.filter, panel.kind, by_age);
                                if let Some(trigger) = trigger {
                                    trigger.focus(w, cx);
                                }
                                cx.notify();
                            },
                        )
                    }),
                );
            let label = if panel.by_age { "By age" } else { "By kind" };
            tools = tools.child(self.review_desk_menu(Menu::Order, label.into(), items, t, cx));
        }
        tools
            .children(self.ledger_options(t, cx))
            .when(
                panel.filter == Filter::Open && panel.kind == Some(Kind::Pull),
                |row| row.child(self.desk_pull_refresh(t, cx)),
            )
            .when(
                panel.filter == Filter::Open && panel.kind == Some(Kind::Go),
                |row| row.children(self.desk_ready_go(t, cx)),
            )
    }
}
