pub(crate) mod messages;
pub(crate) mod model_defaults;
pub(crate) mod needs_you;
pub(crate) mod panes;
mod picker;
pub(super) use picker::Picker;
pub(super) use picker::Screen as SettingsScreen;
pub(super) use picker::ticket_rule_words;
pub(crate) mod requests;
mod strip;
use crate::{Event, Shell, State, model, theme::Theme};
use gpui::{Div, Window, div, prelude::*, px, rgb};
pub(super) use strip::Strip;

pub(crate) fn custom_step_limit(seconds: u32) -> String {
    if seconds > 0 && seconds.is_multiple_of(60) {
        format!("{} min", seconds / 60)
    } else {
        format!("{seconds} s")
    }
}

#[derive(Clone, Copy)]
pub(crate) struct WindowOps {
    pub(crate) close: fn(&mut Window),
    pub(crate) quit: fn(&gpui::App),
    pub(crate) hide: fn(&gpui::App),
    pub(crate) minimize: fn(&Window),
}

impl gpui::Global for WindowOps {}

impl Default for WindowOps {
    fn default() -> Self {
        Self {
            close: Window::remove_window,
            quit: gpui::App::quit,
            hide: gpui::App::hide,
            minimize: Window::minimize_window,
        }
    }
}

impl WindowOps {
    fn current(cx: &gpui::App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }
}

fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn stack() -> Div {
    div().flex().flex_col().gap_2()
}

fn count_label(count: usize) -> Option<String> {
    match count {
        0 => None,
        1..=9 => Some(count.to_string()),
        _ => Some("9+".into()),
    }
}

pub(crate) fn elapsed_label(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds}s")
    } else {
        format!("{} min", seconds / 60)
    }
}
impl Theme {
    pub(crate) fn dot(self, label: String) -> Div {
        self.pill(self.needs_you).px(px(5.)).child(label)
    }
    pub(super) fn button(
        self,
        id: impl Into<gpui::ElementId>,
        label: String,
        active: bool,
    ) -> gpui::Stateful<Div> {
        let btn = if active {
            crate::kit::primary(self, id, label, crate::kit::State::Rest)
        } else {
            crate::kit::secondary(self, id, label, crate::kit::State::Rest)
        };
        btn.tab_stop(false)
    }
}

impl Shell {
    pub(super) fn observe_dock_badge(
        cx: &mut Context<Self>,
        mut update: impl FnMut(usize) + 'static,
    ) {
        let mut last = None;
        // Observe model notifications rather than paints, including while inactive.
        cx.observe_self(move |shell, _| {
            let count = shell
                .all_counts()
                .into_iter()
                .fold(0, usize::saturating_add);
            if last != Some(count) {
                last = Some(count);
                update(count);
            }
        })
        .detach();
    }

    pub(crate) fn section(root: &std::path::Path, count: usize, t: Theme) -> Div {
        let name = model::name(root);
        div()
            .w_full()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .py_2()
            .bg(rgb(t.surface))
            .border_b_1()
            .border_color(rgb(t.border))
            .map(crate::hit!(format!("Section {name}")))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(name),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(t.muted))
                    .child(Theme::count_bracket(count)),
            )
    }
    fn body(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut body = div().flex().flex_1().min_h_0();
        if self.screen.list() {
            body = body.child(self.list_view(t, cx));
        } else if self.screen.graph() {
            body = body.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .child(self.graph.render(t, self, cx)),
            );
        }
        body
    }
    fn open_repo_badge(&mut self, index: usize, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let [questions, steps, pulls, _] = self.project_counts(index);
        // Keep approval two clicks away even when other queues have work.
        let event = if pulls > 0 {
            Event::ShowPulls
        } else if questions == 0 && steps > 0 {
            Event::ShowSteps
        } else {
            Event::ShowQuestions
        };
        if self.repo != index || self.all_projects() {
            self.change_repo(index);
            self.navigate(Event::Switch, cx);
        }
        if self.decision_image() {
            drop(self.viewer_event(crate::viewer::Event::Close, None));
        }
        if event == Event::ShowPulls {
            self.begin_visit();
            self.desk.pull = None;
        }
        if pulls == 0 && questions == 0 && steps == 0 && self.project_review_count(index) > 0 {
            self.show_results(cx);
        } else {
            self.navigate(event, cx);
        }
    }

    fn repo_button(
        &self,
        t: Theme,
        index: usize,
        repo: &model::Checkout,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let label = model::name(&repo.root);
        let active = index == self.repo && !self.all_projects();
        let n = self.needs_you(index);
        let stalled = repo
            .readable()
            .and_then(|repo| self.project_grant_lapses(repo))
            .is_some();
        let name = if stalled {
            format!("{label} · Stalled")
        } else {
            label.clone()
        };
        let warning = self.window_warning(&repo.root);
        let mut tip = self
            .connection_text(&repo.root)
            .map_or_else(|| name.clone(), |text| format!("{name}\n{text}"));
        if let Some(message) = &warning
            && !tip.contains(message)
        {
            tip.push_str("\n\n");
            tip.push_str(message);
        }
        let text = gpui::StyledText::new(label.clone());
        let cell = div()
            .min_w_0()
            .truncate()
            .map(crate::hit!(format!("project text {label}")));
        #[cfg(test)]
        let cell = cell
            .relative()
            .when(
                self.model.as_ref().is_some_and(|m| m.repos.len() <= 5),
                |d| d.map(crate::hit!(label.clone())),
            )
            .when(active, |d| {
                d.child(crate::input_tests::text_target(
                    "selected project",
                    text.layout().clone(),
                ))
            });
        let compact = self.compact_bar();
        let button = crate::kit::rail_tab(t, ("repo", index), name, active, true, compact)
            .when_some(
                self.picker.project_focus.as_ref().filter(|_| active),
                InteractiveElement::track_focus,
            )
            .max_w(self.repo_tab_max_w(n > 0))
            .child(t.mark(&label).map(crate::hit!(format!(
                "project mark {label} {}",
                Theme::monogram(&label)
            ))))
            .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(tip.clone(), t)).into())
            .relative()
            .map(crate::hit!(format!("repo frame {label}")))
            .map(crate::hit!(label.clone()))
            .child(cell.child(text))
            .when(stalled, |button| {
                button.child(
                    t.state_mark_sized(docket_core::graph::State::Stalled, 13.)
                        .map(crate::hit!(format!("project stalled {label}"))),
                )
            })
            .when(!repo.lists_pulls() || warning.is_some(), |button| {
                button.child(
                    div()
                        .relative()
                        .map(crate::hit!(format!("warning {}", model::name(&repo.root))))
                        .flex_none()
                        .px_0p5()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(t.needs_you))
                        .child("!"),
                )
            });
        let button = button.when_some(count_label(n), |b, count| {
            let dot = t
                .dot(count)
                .map(crate::hit!(format!("repo {index} needs you {n}")))
                .map(crate::hit!(format!(
                    "needs you {}",
                    model::name(&repo.root)
                )));
            b.child(Self::needs_you_button(dot, index, n, t, cx))
        });
        button
            .child(crate::menu::mark(
                cx,
                crate::menu::Subject::Project(repo.root.clone()),
            ))
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.flush_wheel();
                shell.change_repo(index);
                shell.navigate(Event::Switch, cx);
            }))
    }

    fn reader_keys(&self, root: Div, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let reading = self.desk.layout.reading();
        // Restore List navigation on return, not on every redraw while tabbing in the reader.
        if let Some(search) = &self.search {
            let was_reading = w
                .use_keyed_state("list-reader", cx, |_, _| false)
                .update(cx, |previous, _| std::mem::replace(previous, reading));
            if was_reading != reading
                && !search.focus.contains_focused(w, cx)
                && !self.divider_focus.as_ref().is_some_and(|h| h.is_focused(w))
            {
                search.focus.focus(w, cx);
            }
        }
        if !reading || (self.viewer.is_some() && !self.decision_image()) {
            return root;
        }
        if self.search.is_none() {
            // Reclaim focus when the document header (and its focused button) disappears.
            let key = if self.screen.document() {
                "document-focus"
            } else {
                "ticket-focus"
            };
            let focus = self.desk_focus.clone();
            w.use_keyed_state(key, cx, |window, cx| {
                if let Some(focus) = focus {
                    focus.focus(window, cx);
                }
            });
        }
        root.on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, window, cx| {
            if s.composer_focused(window, cx) {
                return;
            }
            if e.keystroke.key == "escape" && !s.divider.dragging() {
                cx.stop_propagation();
                window.prevent_default();
                s.navigate(Event::Close, cx);
            } else if e.keystroke.key == "tab" {
                if e.keystroke.modifiers.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
                cx.stop_propagation();
            }
        }))
    }
}
fn code_header(link: &docket_core::CodeLink, t: Theme) -> Div {
    let path = &link.configured;
    let header = row().flex_wrap().text_sm().px_3().py_1();
    let label = |s| div().text_color(rgb(t.muted)).child(s);
    if let Err(reason) = link.checkout {
        let (message, hint) = if reason == docket_core::LinkError::Unreadable {
            (
                format!("Can’t read code repo: {path}"),
                "Check folder permissions.",
            )
        } else {
            (
                format!("Code repo not found: {path}"),
                "Check the path in docket.toml.",
            )
        };
        return header
            .map(crate::hit!(message.clone()))
            .child(div().text_color(rgb(t.needs_you)).child(message))
            .child(label(hint));
    }
    header
        .map(crate::hit!(format!(
            "Code repo {path} · Work branch {}",
            link.branch
        )))
        .child(label("Code repo"))
        .child(path.clone())
        .child(label("·"))
        .child(label("Work branch"))
        .child(link.branch.clone())
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui_font = crate::theme::font(cx);
        let start = std::time::Instant::now();
        self.popup.frame(window, cx);
        if self.size != window.viewport_size() {
            self.popup.dismiss();
            let was_compact = self.compact_bar();
            self.size = window.viewport_size();
            if self.compact_bar() != was_compact {
                self.picker.sidebar_resized();
            }
            self.record(docket_wire::Detail::Resize {
                size: self.state().size,
            });
        }
        self.resize_desk();
        self.scale = window.scale_factor();
        self.appearance = docket_platform::THEME_SOURCE.appearance(window.appearance());
        self.picker.prepare_tabs(cx);
        self.prepare_request_menu(window, cx);
        self.sync_update_saving(cx);
        let t = self
            .model
            .as_ref()
            .map_or_else(Theme::default, |m| m.theme)
            .for_window(window);
        if self.ticket_header_visible() {
            self.picker.wrapped = false;
        } else {
            self.fit_top_bar(t, window, cx);
        }
        if let Some(page) = &self.model_defaults {
            return self
                .model_defaults_page(page, t, window, cx)
                .font_family(ui_font);
        }
        self.selection.frame(t.border);
        self.dismiss_stale_picture_browser(cx);
        window.set_window_title("docket");
        self.local_desk_page(t, start, window, cx)
            .font_family(ui_font)
    }
}
impl Shell {
    fn ticket_header_visible(&self) -> bool {
        self.settings.is_none()
    }

    fn local_desk_page(
        &mut self,
        t: Theme,
        start: std::time::Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        self.prepare_mermaid(t, cx);
        self.prepare_local(start, t, window, cx);
        self.begin_home_frame();
        let board = self.board_page();
        let shared = self.ticket_header_visible();
        self.prepare_epics(shared, t, window, cx);
        let mut header = if shared {
            self.ticket_header(t, window, cx)
        } else {
            self.top_bar(t, cx)
        };
        let mut code = None;
        let mut body = self.screen_body(t, window, cx);
        #[cfg(test)]
        if crate::input_tests::kit::show_sheet() {
            body = crate::input_tests::kit::sheet(t);
        }
        let mut notices = div()
            .id("notices")
            .text_color(rgb(t.needs_you))
            .track_scroll(&self.scroll.notices)
            .max_h(px(120.))
            .overflow_y_scroll();
        if let Some(model) = &self.model {
            notices = notices.children(model.notices.iter().chain(&model.question_notices).map(
                |n| {
                    div()
                        .px_4()
                        .py_2()
                        .child(crate::selection::Pane::Notices.plain(cx, n.clone()))
                },
            ));
            if !shared {
                header = self.project_header(header, model, window, cx);
            }
            if !board
                && !self.all_projects()
                && let Some(repo) = model.repos.get(self.repo)
                && let Some(link) = model.links.get(&repo.root)
            {
                let link = code_header(link, t);
                if shared {
                    code = Some(link);
                } else {
                    header = stack().gap_0().child(header).child(link);
                }
            }
            notices = notices.children(
                model
                    .routing
                    .deprecations()
                    .into_iter()
                    .map(|n| div().map(crate::hit!(n)).px_4().text_sm().child(n)),
            );
        } else {
            body = div()
                .flex_1()
                .children(model::loading(self.started.elapsed()));
        }
        let content = stack()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .gap_0()
            .child(t.frame(header.mx(Theme::inset()), false))
            .children(code)
            .children(self.issue_chat_notice(t))
            .children(self.request_detail(t, cx))
            .child(notices)
            .child(body);
        let frame = self.project_frame(content, t, cx);
        t.well(self.root_keys(window, cx))
            // Bubble last: Graph and the tab strip stop their own pans first.
            .on_scroll(cx.listener(|_, event, _, cx| Self::history_swipe(event, cx)))
            .size_full()
            .gap_0()
            .text_color(rgb(t.foreground))
            .text_size(px(13.))
            .child(frame)
            .child(Self::monitor(cx.entity(), start))
            .children((!shared).then(|| self.project_menu(t, cx)).flatten())
            .children(self.context_menu(t, cx))
    }

    fn project_frame(&self, content: Div, t: Theme, cx: &Context<Self>) -> Div {
        let sidebar_menu = self
            .ticket_header_visible()
            .then(|| self.project_menu(t, cx))
            .flatten();
        stack().flex_1().min_h_0().gap_0().child(
            div()
                .relative()
                .flex()
                .flex_1()
                .min_h_0()
                .children(
                    (self.sidebar_inset() > 0)
                        .then(|| self.project_sidebar(t, cx).ml(Theme::inset())),
                )
                .child(content)
                .children(self.project_sidebar_overlay(t, cx))
                .children(sidebar_menu),
        )
    }

    /// The window's main body: the panes, or a project's settings screen when one is open.
    fn screen_body(&mut self, t: Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        if self.settings.is_some() {
            self.settings_screen(t, window, cx)
        } else {
            self.panes(t, window, cx)
        }
    }

    fn prepare_local(
        &mut self,
        start: std::time::Instant,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prepare();
        self.finish_visit();
        #[cfg(test)]
        if crate::input_tests::kit::show_sheet() {
            self.refresh_pulls(cx);
            return;
        }
        self.prepare_graph(start, window, cx);
        self.prepare_editors(t, window, cx);
        self.prepare_results(t, window, cx);
        self.prepare_search(t, window, cx);
        self.prepare_divider(window, cx);
        self.refresh_pulls(cx);
    }
    fn monitor(this: gpui::Entity<Self>, start: std::time::Instant) -> impl IntoElement {
        gpui::canvas(
            |_, _, _| (),
            move |_, (), window, cx| {
                docket_platform::trace_gestures(window);
                // A drag can finish over an occluding divider or outside the
                // root hitbox. Observe both ends at window scope.
                let pressing = this.clone();
                window.on_mouse_event(move |e: &gpui::MouseDownEvent, phase, w, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        pressing.update(cx, |s, cx| {
                            if s.menu_press(e, w, cx) {
                                return;
                            }
                            if s.revision_press(e, cx) {
                                return;
                            }
                            // The picker and divider can occlude the root hitbox.
                            if let gpui::MouseButton::Navigate(direction) = e.button {
                                cx.stop_propagation();
                                s.travel(direction, cx);
                            } else {
                                s.text_down(e, w, cx);
                            }
                        });
                    }
                });
                this.read(cx).scroll_selection(window, this.downgrade());
                this.read(cx).slow("frame", start);
                this.update(cx, |s, cx| s.validate_menu(window, cx));
                let reclaiming = this.downgrade();
                window.defer(cx, move |window, cx| {
                    drop(reclaiming.update(cx, |s, cx| s.reclaim_focus(window, cx)));
                });
                let releasing = this.clone();
                window.on_mouse_event(move |e: &gpui::MouseUpEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        releasing.update(cx, |s, cx| {
                            if s.text_up(e, cx) {
                                s.handled_release = true;
                            }
                        });
                    }
                });
                let moving = this.clone();
                window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture && !moving.read(cx).divider.dragging()
                    {
                        moving.update(cx, |s, cx| s.text_move(e, cx));
                    }
                });
                window.on_mouse_event(move |e: &gpui::ScrollEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        if this.update(cx, |s, cx| s.menu_scroll(e, cx)) {
                            return;
                        }
                        if this.read(cx).divider.dragging() {
                            cx.stop_propagation();
                        } else {
                            this.update(cx, |shell, cx| shell.scroll_tick(e, cx));
                        }
                    }
                });
            },
        )
        .absolute()
    }
    /// Window shortcuts (Close, Quit, Hide, Minimize) act before key dispatch, so they work
    /// whatever holds focus. GPUI dispatches a key only along the focused element's path; when
    /// the focused handle was not painted in the last frame that path is the window root alone,
    /// and no listener on the shell, `window_key` included, sees the key.
    pub(crate) fn bind_shortcuts(cx: &mut gpui::App) {
        cx.intercept_keystrokes(|e, w, cx| {
            let ops = WindowOps::current(cx);
            match docket_platform::shortcut(cx, &e.keystroke) {
                Some(docket_platform::Shortcut::Close) => (ops.close)(w),
                Some(docket_platform::Shortcut::Quit) => (ops.quit)(cx),
                Some(docket_platform::Shortcut::Hide) => (ops.hide)(cx),
                Some(docket_platform::Shortcut::Minimize) => (ops.minimize)(w),
                _ => return,
            }
            cx.stop_propagation();
            w.prevent_default();
        })
        .detach();
    }

    /// GPUI still hands an intercepted key to the first listener on the focus path; keep it
    /// from reaching the shell's own key handlers.
    pub(crate) fn window_key(e: &gpui::KeyDownEvent, w: &mut Window, cx: &mut gpui::App) {
        if docket_platform::shortcut(cx, &e.keystroke)
            .is_some_and(docket_platform::Shortcut::is_window)
        {
            cx.stop_propagation();
            w.prevent_default();
        }
    }

    /// Reclaim focus onto the shell root when the focused handle was not painted in the
    /// finished frame, so shell key handlers stay on GPUI's focus dispatch path.
    fn reclaim_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.focused(cx).is_some_and(|h| h.is_rendered(window)) {
            return;
        }
        if let Some(focus) = self.desk_focus.as_ref().filter(|h| h.is_rendered(window)) {
            focus.focus(window, cx);
        }
    }

    fn rail_decision(&self) -> bool {
        self.decisions_visible()
            && (self.desk.mail.active
                || matches!(
                    self.desk.decision,
                    State::Steps | State::Pulls | State::PullReading
                ))
    }
    fn root_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let focus = self
            .desk_focus
            .get_or_insert_with(|| cx.focus_handle())
            .clone();
        let root = stack()
            .track_focus(&focus)
            .capture_key_down(Self::window_key)
            .capture_key_down(cx.listener(Self::pull_picture_key));
        if self.picker.open() {
            return root.capture_key_down(cx.listener(Self::picker_key));
        }
        if self.settings.is_some() {
            return root.capture_key_down(cx.listener(Self::settings_key));
        }
        let root = root.capture_key_down(cx.listener(Self::menu_key));
        if self.popup.open() {
            return root;
        }
        let root = root
            .capture_key_down(cx.listener(Self::sidebar_key))
            .capture_key_down(cx.listener(Self::request_menu_key))
            .capture_key_down(cx.listener(Self::revision_key));
        let root = root.capture_key_down(cx.listener(Self::text_key));
        self.reader_keys(root, window, cx)
            .capture_key_down(cx.listener(Self::divider_key))
            .capture_key_down(cx.listener(Self::answer_key))
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                if s.screen.list() && !s.desk.layout.decisions() && e.keystroke.key == "/" {
                    s.list_key(e, w, cx);
                }
                if s.board_page() && e.keystroke.key == "escape" && !e.is_held {
                    if s.cancel_board_move(cx) {
                        cx.stop_propagation();
                        w.prevent_default();
                        return;
                    }
                    if s.desk.layout.decisions() && !s.decision_image() {
                        drop(s.pane(crate::desk::Event::Tickets));
                        cx.stop_propagation();
                        w.prevent_default();
                        cx.notify();
                        return;
                    }
                }
                s.home_epic_escape(e, w, cx);
            }))
            // Split view already forwards the desk's first Tab via divider_key.
            .when(
                !self.split_visible() && self.current() == State::Dashboard,
                |root| {
                    root.on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                        if e.keystroke.key == "tab"
                            && s.desk_focus.as_ref().is_some_and(|h| h.is_focused(w))
                        {
                            if e.keystroke.modifiers.shift {
                                w.focus_prev(cx);
                            } else {
                                w.focus_next(cx);
                            }
                        }
                    }))
                },
            )
            .when(
                !self.split_visible()
                    && self.decisions_visible()
                    && (matches!(
                        self.desk.decision,
                        State::Steps | State::Pulls | State::PullReading
                    ) || self.desk.mail.active
                        || self.chooser_tab().is_some()),
                |root| {
                    root.on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                        if s.desk_focus.as_ref().is_some_and(|h| h.is_focused(w)) {
                            s.decision_tab_key(e, w, cx);
                        }
                    }))
                },
            )
            .on_key_down(cx.listener(Self::history_key))
            .capture_any_mouse_up(cx.listener(|s, e: &gpui::MouseUpEvent, _, cx| {
                if matches!(e.button, gpui::MouseButton::Navigate(_)) || s.divider.dragging() {
                    return;
                }
                s.flush_wheel();
                s.handled_release = false;
                let this = cx.entity();
                cx.defer(move |cx| {
                    let shell = this.read(cx);
                    if !shell.handled_release {
                        shell.click(None);
                    }
                });
            }))
    }
}

impl Shell {
    fn history_swipe(event: &gpui::ScrollEvent, cx: &mut Context<Self>) {
        if event.touch_phase != gpui::TouchPhase::Started {
            return;
        }
        let shell = cx.weak_entity();
        let app = cx.to_async();
        let travel = move |direction| {
            let shell = shell.clone();
            app.spawn(async move |cx| {
                drop(shell.update(cx, |s, cx| s.travel(direction, cx)));
            })
            .detach();
        };
        #[cfg(test)]
        if let Some(page) = cx.try_global::<crate::input_tests::Page>() {
            return travel(page.0);
        }
        docket_platform::track_history_swipe(event, travel);
    }
}

#[cfg(test)]
mod tests {
    use super::count_label;
    #[test]
    fn count_label_hides_zero_and_caps_only_above_nine() {
        assert_eq!(count_label(0), None);
        assert_eq!(count_label(1).as_deref(), Some("1"));
        assert_eq!(count_label(9).as_deref(), Some("9"));
        assert_eq!(count_label(10).as_deref(), Some("9+"));
    }
}
