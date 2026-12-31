use super::{Shell, Theme, model, row, stack};
use crate::{kit, theme::Icon};
use docket_core::onboarding::{self, Request};
use gpui::{
    Bounds, Div, FocusHandle, KeyDownEvent, Pixels, Role, ScrollHandle, Window, canvas, div,
    prelude::*, px, rgb,
};

docket_fsm::machine! {
    states { Closed, Open }
    events { Toggle, Dismiss }
    effects { ResetRows }
    refusals { AlreadyClosed }
    transitions {
        Closed + Toggle => Open / [ResetRows];
        Open + Toggle => Closed;
        Open + Dismiss => Closed;
    }
    refuse { Closed + Dismiss => AlreadyClosed; }
}

pub(crate) struct RequestMenu {
    state: State,
    focus: Option<FocusHandle>,
    trigger_bounds: Option<Bounds<Pixels>>,
    active: Option<usize>,
    scroll: ScrollHandle,
    snapshot: bool,
}

impl Default for RequestMenu {
    fn default() -> Self {
        Self {
            state: State::Closed,
            focus: None,
            trigger_bounds: None,
            active: None,
            scroll: ScrollHandle::new(),
            snapshot: false,
        }
    }
}

impl RequestMenu {
    fn change(&mut self, event: Event) {
        if let Ok(next) = step(self.state, event) {
            self.state = next.to;
            for Effect::ResetRows in next.effects {
                self.active = None;
                self.scroll = ScrollHandle::new();
            }
        }
    }

    pub(crate) fn snapshot(&self) -> Self {
        let scroll = ScrollHandle::new();
        scroll.set_offset(self.scroll.offset());
        Self {
            state: self.state,
            focus: None,
            trigger_bounds: None,
            active: self.active,
            scroll,
            snapshot: true,
        }
    }
}

pub(super) fn request_trigger(t: Theme, count: usize, open: bool) -> gpui::Stateful<Div> {
    request_button(t, count, open, false)
}

fn request_button(t: Theme, count: usize, open: bool, compact: bool) -> gpui::Stateful<Div> {
    let noun = if count == 1 { "request" } else { "requests" };
    let label = format!("{count} repo {noun}");
    kit::dropdown(
        t,
        "repo-requests",
        compact.then_some("+"),
        if compact {
            count.to_string()
        } else {
            label.clone()
        },
        open.into(),
    )
    .map(crate::hit!(label.clone()))
    .when(compact, |button| {
        button
            .px_1()
            .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(label.clone(), t)).into())
    })
    .aria_label(format!("{count} repo {noun}"))
    .flex_none()
}

pub(super) fn top_bar_divider(t: Theme) -> Div {
    div()
        .relative()
        .flex_none()
        .w(px(1.))
        .h(px(20.))
        .mx(px(6.))
        .bg(rgb(t.border))
        .map(crate::hit!("request divider"))
}

impl Shell {
    pub(super) fn local_requests(&self) -> &[Request] {
        self.model
            .as_ref()
            .map_or(&[], |model| model.requests.as_slice())
    }

    pub(super) fn prepare_request_menu(&mut self, w: &Window, cx: &mut Context<Self>) {
        if self.request_menu.snapshot {
            return;
        }
        if self.local_requests().is_empty() {
            self.request_menu.change(Event::Dismiss);
            return;
        }
        let focus = self
            .request_menu
            .focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        if !focus.is_focused(w) {
            self.request_menu.change(Event::Dismiss);
        }
    }

    pub(super) fn request_menu_key(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let count = self.local_requests().len();
        if self.request_menu.state != State::Open
            || count == 0
            || event.keystroke.modifiers.modified()
        {
            return;
        }
        let last = count.saturating_sub(1);
        let current = self.request_menu.active.map(|i| i.min(last));
        match event.keystroke.key.as_str() {
            "escape" => self.request_menu.change(Event::Dismiss),
            "down" | "up" => {
                let next = if event.keystroke.key == "down" {
                    current.map_or(0, |i| i.saturating_add(1).min(last))
                } else {
                    current.map_or(last, |i| i.saturating_sub(1))
                };
                self.request_menu.active = Some(next);
                self.request_menu.scroll.scroll_to_item(next);
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn review_request(&mut self, request: Request) {
        self.request_menu.change(Event::Dismiss);
        self.review = Some(request);
        self.review_error = None;
    }

    pub(super) fn request_control(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        self.request_control_in_header(t, false, cx)
    }

    pub(super) fn request_control_in_header(
        &self,
        t: Theme,
        compact: bool,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let requests = self.local_requests();
        if requests.is_empty() {
            return None;
        }
        let open = self.request_menu.state == State::Open;
        let trigger = request_button(t, requests.len(), open, compact)
            .when_some(
                self.request_menu.focus.as_ref(),
                InteractiveElement::track_focus,
            )
            .on_click(cx.listener(|s, event: &gpui::ClickEvent, w, cx| {
                if let Some(focus) = &s.request_menu.focus {
                    focus.focus(w, cx);
                }
                let request = (event.is_keyboard() && s.request_menu.state == State::Open)
                    .then(|| {
                        s.request_menu
                            .active
                            .and_then(|i| s.local_requests().get(i))
                            .cloned()
                    })
                    .flatten();
                if let Some(request) = request {
                    s.review_request(request);
                } else {
                    s.request_menu.change(Event::Toggle);
                }
                cx.notify();
            }));
        Some(
            row()
                .flex_none()
                .relative()
                .child(trigger)
                .when(open, |anchor| {
                    let shell = cx.entity();
                    let trigger_bounds = canvas(
                        |_, _, _| (),
                        move |bounds, (), _, cx| {
                            shell.update(cx, |s, _| s.request_menu.trigger_bounds = Some(bounds));
                        },
                    )
                    .absolute()
                    .inset_0();
                    anchor.child(trigger_bounds).child(gpui::deferred(
                        self.request_panel(t, requests, cx)
                            .on_mouse_down_out(cx.listener(
                                |s, event: &gpui::MouseDownEvent, _, cx| {
                                    // GPUI invokes on_click on release, after this outside press.
                                    if !s
                                        .request_menu
                                        .trigger_bounds
                                        .is_some_and(|b| b.contains(&event.position))
                                    {
                                        s.request_menu.change(Event::Dismiss);
                                        cx.notify();
                                    }
                                },
                            )),
                    ))
                }),
        )
    }

    fn request_panel(
        &self,
        t: Theme,
        requests: &[Request],
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let active = self.request_menu.active;
        let rows = requests.iter().enumerate().map(|(i, request)| {
            let request = request.clone();
            let label = format!("Review {}", model::name(&request.root));
            kit::menu_row(t, Icon::Plus, label.clone(), active == Some(i), None)
                .id(("review-repo-request", i))
                .role(Role::MenuItem)
                .aria_label(label.clone())
                .when(label.len() > 22, |d| {
                    d.tooltip(move |_, cx| {
                        cx.new(|_| crate::connection::Tip(label.clone(), t)).into()
                    })
                })
                .on_mouse_move(cx.listener(move |s, _, _, cx| {
                    if s.request_menu.active != Some(i) {
                        s.request_menu.active = Some(i);
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.review_request(request.clone());
                    cx.stop_propagation();
                    cx.notify();
                }))
        });
        kit::menu_panel(t)
            .id("repo-requests-panel")
            .role(Role::Menu)
            .aria_label("Repo requests")
            .map(crate::hit!("Repo requests menu"))
            .absolute()
            .right_0()
            .top(px(36.))
            .w(px(156.))
            .max_h(Pixels::from(u32::from(self.size.height).saturating_sub(54)).min(px(332.)))
            .border_color(rgb(t.control_border()))
            .child(
                div()
                    .id("repo-requests-rows")
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.request_menu.scroll)
                    .children(rows),
            )
    }

    pub(super) fn request_detail(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let shown = self.review.as_ref()?;
        let action = |label: &'static str, add: bool| {
            let request = shown.clone();
            t.button(label, label.into(), add)
                .on_click(cx.listener(move |shell, _, _, cx| {
                    let Some(model) = &shell.model else { return };
                    let result = docket_platform::data_dir().and_then(|dir| {
                        onboarding::decide(&dir, &model.config_path, &request, add)
                    });
                    match result {
                        Ok(()) => shell.review = None,
                        Err(e) => {
                            shell.review_error = Some(format!("Could not save the decision: {e}"));
                        }
                    }
                    cx.notify();
                }))
        };
        let close = t
            .button("later", "Not now".into(), false)
            .on_click(cx.listener(|shell, _, _, cx| {
                shell.review = None;
                cx.notify();
            }));
        let summary = format!(
            "Repo request from {}  ·  Prefix: {}  ·  Tickets: {}",
            shown.requester, shown.prefix, shown.tickets
        );
        let path = div()
            .id("request-path")
            .overflow_x_scroll()
            .on_scroll(docket_platform::keep_horizontal_scroll)
            .whitespace_nowrap()
            .text_color(rgb(t.foreground))
            .child(shown.root.display().to_string());
        let explanation =
            "Add saves this path in your config and loads tickets, questions and pull requests.";
        let actions = row()
            .child(action("Add", true))
            .child(action("Decline", false))
            .child(close);
        Some(
            stack()
                .p_4()
                .border_b_1()
                .border_color(rgb(t.border))
                .child(summary)
                .child(path)
                .child(explanation)
                .children(self.review_error.clone())
                .child(actions),
        )
    }
}
