use super::{Shell, Theme, row, stack};
use crate::kit;
use docket_core::model_defaults::{
    AUTOMATIC, Catalog, Kind, Model, Resolution, Status, Store,
    editor::{Action, Editor, Effect, State},
};
use gpui::{
    Div, FocusHandle, KeyDownEvent, Role, ScrollHandle, Stateful, Task, Window, div, prelude::*,
    px, rgb,
};
use std::io;

pub(crate) struct Page {
    load: Load,
    focus: Focus,
    menu: Option<Menu>,
    last_choice: Option<Kind>,
    error: Option<String>,
    task: Option<Task<()>>,
}

enum Load {
    Reading,
    Ready(Box<Editor>),
    Failed(String),
}

struct Focus {
    root: FocusHandle,
    back: FocusHandle,
    choices: [FocusHandle; 3],
    discard: FocusHandle,
    save: FocusHandle,
}

struct Menu {
    kind: Kind,
    active: usize,
    scroll: ScrollHandle,
}

impl Focus {
    fn new(cx: &mut Context<Shell>) -> Self {
        Self {
            root: cx.focus_handle(),
            back: cx.focus_handle().tab_stop(true),
            choices: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            discard: cx.focus_handle().tab_stop(true),
            save: cx.focus_handle().tab_stop(true),
        }
    }

    fn choice(&self, kind: Kind) -> &FocusHandle {
        let [builds, coordinators, chats] = &self.choices;
        match kind {
            Kind::Builds => builds,
            Kind::Coordinators => coordinators,
            Kind::Chats => chats,
        }
    }
}

impl Shell {
    pub(super) fn open_model_defaults(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picker.dismiss();
        let focus = Focus::new(cx);
        focus.back.focus(window, cx);
        let task = cx.spawn(async move |this, cx| {
            let load = cx
                .background_spawn(async {
                    match Store::open().and_then(|store| store.read()) {
                        Ok(saved) => Load::Ready(Box::new(Editor::new(saved, Catalog::discover()))),
                        Err(error) => Load::Failed(error.to_string()),
                    }
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                if let Some(page) = &mut shell.model_defaults {
                    page.load = load;
                    cx.notify();
                }
            }));
        });
        self.model_defaults = Some(Page {
            load: Load::Reading,
            focus,
            menu: None,
            last_choice: None,
            error: None,
            task: Some(task),
        });
        cx.notify();
    }

    fn model_defaults_action(
        &mut self,
        event: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = &mut self.model_defaults else {
            return;
        };
        page.menu = None;
        let Load::Ready(editor) = &mut page.load else {
            if matches!(event, Action::Back) {
                self.close_model_defaults(window, cx);
            }
            return;
        };
        for effect in editor.action(event) {
            match effect {
                Effect::Exit => {
                    self.close_model_defaults(window, cx);
                    return;
                }
                Effect::FocusDiscard => page.focus.discard.focus(window, cx),
                Effect::RestoreDraft | Effect::Keep => {
                    page.error = None;
                    page.last_choice
                        .map_or(&page.focus.back, |kind| page.focus.choice(kind))
                        .focus(window, cx);
                }
                Effect::Write => {
                    let (saved, draft, catalog) = (
                        editor.saved().clone(),
                        editor.draft().clone(),
                        editor.catalog().clone(),
                    );
                    page.focus.root.focus(window, cx);
                    page.task = Some(cx.spawn_in(window, async move |this, cx| {
                        let result = cx
                            .background_spawn(async move {
                                Store::open()?.save(&saved, &draft, &catalog)
                            })
                            .await;
                        drop(this.update_in(cx, |shell, window, cx| {
                            let event = if let Err(error) = result {
                                if let Some(page) = &mut shell.model_defaults {
                                    page.error = Some(save_error(&error));
                                    page.focus.save.focus(window, cx);
                                }
                                Action::Rejected
                            } else {
                                Action::Committed
                            };
                            shell.model_defaults_action(event, window, cx);
                        }));
                    }));
                }
                Effect::Edit => (),
            }
        }
        cx.notify();
    }

    fn close_model_defaults(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model_defaults = None;
        self.open_picker(Vec::new(), window, cx);
    }

    fn toggle_model_picker(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        let Some(page) = &mut self.model_defaults else {
            return;
        };
        let Load::Ready(editor) = &page.load else {
            return;
        };
        if editor.phase() == State::Saving {
            return;
        }
        page.focus.choice(kind).focus(window, cx);
        let options = editor.catalog().options(kind);
        page.menu =
            if page.menu.as_ref().is_none_or(|menu| menu.kind != kind) && !options.is_empty() {
                let active = options
                    .iter()
                    .position(|model| model.id == editor.draft().get(kind))
                    .unwrap_or_default();
                let scroll = ScrollHandle::new();
                scroll.scroll_to_item(menu_row(kind, &options, active));
                Some(Menu {
                    kind,
                    active,
                    scroll,
                })
            } else {
                None
            };
        cx.notify();
    }

    fn choose_default(
        &mut self,
        kind: Kind,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = &mut self.model_defaults else {
            return;
        };
        let Load::Ready(editor) = &mut page.load else {
            return;
        };
        editor.choose(kind, id);
        page.last_choice = Some(kind);
        page.menu = None;
        page.focus.choice(kind).focus(window, cx);
        cx.notify();
    }

    fn model_defaults_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = &mut self.model_defaults else {
            return;
        };
        let key = event.keystroke.key.as_str();
        if key == "tab" {
            page.tab(event.keystroke.modifiers.shift, window, cx);
        } else if let Some(menu) = &mut page.menu
            && let Load::Ready(editor) = &page.load
        {
            let options = editor.catalog().options(menu.kind);
            match key {
                "escape" => page.menu = None,
                "up" | "down" => {
                    menu.active = if key == "up" {
                        menu.active.saturating_sub(1)
                    } else {
                        menu.active
                            .saturating_add(1)
                            .min(options.len().saturating_sub(1))
                    };
                    menu.scroll
                        .scroll_to_item(menu_row(menu.kind, &options, menu.active));
                }
                "enter" | "space" => {
                    let kind = menu.kind;
                    if let Some(model) = options.get(menu.active) {
                        self.choose_default(kind, model.id.clone(), window, cx);
                    }
                }
                _ => return,
            }
        } else if key == "escape" {
            self.model_defaults_action(Action::Back, window, cx);
        } else {
            return;
        }
        window.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn model_defaults_page(
        &self,
        page: &Page,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let header = self.top_bar(t, cx);
        let header = if let Some(model) = &self.model {
            self.project_header(header, model, window, cx)
        } else {
            header
        };
        t.well(stack().size_full().gap_0())
            .track_focus(&page.focus.root)
            .capture_key_down(Self::window_key)
            .capture_key_down(cx.listener(Self::model_defaults_key))
            .text_color(rgb(t.foreground))
            .text_size(px(13.))
            // Keep the window bar in place while Back is the route out of this page.
            .child(
                div()
                    .relative()
                    .child(t.frame(header.mx(Theme::inset()), false))
                    .child(div().absolute().inset_0().block_mouse_except_scroll()),
            )
            .child(page.render(t, window, cx))
    }
}

fn save_error(error: &io::Error) -> String {
    if matches!(
        error.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
    ) {
        "Your edit is still here. Make the settings folder writable, then retry.".into()
    } else {
        format!("Your edit is still here. {error}")
    }
}

impl Page {
    fn tab(&mut self, reverse: bool, window: &mut Window, cx: &mut Context<Shell>) {
        self.menu = None;
        let mut order = vec![&self.focus.back];
        if let Load::Ready(editor) = &self.load {
            if editor.phase() != State::Saving {
                order.extend(
                    Kind::ALL
                        .into_iter()
                        .filter(|kind| !editor.catalog().options(*kind).is_empty())
                        .map(|kind| self.focus.choice(kind)),
                );
            }
            if matches!(editor.phase(), State::Unsaved | State::Failed) {
                order.extend([&self.focus.discard, &self.focus.save]);
            }
        }
        if reverse {
            order.reverse();
        }
        let next = order
            .iter()
            .position(|handle| handle.is_focused(window))
            .map_or(0, |i| i.saturating_add(1));
        if let Some(focus) = order.get(next).or_else(|| order.first()) {
            focus.focus(window, cx);
        }
    }

    fn render(&self, t: Theme, window: &Window, cx: &Context<Shell>) -> Div {
        let narrow = window.viewport_size().width < px(950.);
        let compact = window.viewport_size().width < px(620.);
        let back = kit::navigation_link(
            t,
            "model-defaults-back",
            "Back".into(),
            kit::LinkArrow::Back,
            kit::State::Rest,
        )
        .track_focus(&self.focus.back)
        .on_click(cx.listener(|shell, _, w, cx| shell.model_defaults_action(Action::Back, w, cx)));
        let title = stack()
            .gap_1()
            .child(
                div()
                    .text_size(px(25.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Model defaults"),
            )
            .child(note(
                t,
                "Applies to new sessions across all projects on this machine.",
            ));
        let body = match &self.load {
            Load::Reading => note(t, "Loading model defaults…"),
            Load::Failed(error) => stack()
                .gap_1()
                .child("Couldn’t read model defaults")
                .child(note(t, error.clone())),
            Load::Ready(editor) => stack()
                .gap(px(16.))
                .child(self.form(editor, t, narrow, compact, cx))
                .child(self.footer(editor.phase(), t, cx)),
        };
        stack().flex_1().min_h_0().child(
            div()
                .id("model-defaults-page")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(
                    stack()
                        .w_full()
                        .max_w(px(900.))
                        .mx_auto()
                        .px(px(if narrow { 18. } else { 24. }))
                        .py(px(14.))
                        .gap(px(16.))
                        .child(row().child(back))
                        .child(title)
                        .child(body),
                ),
        )
    }

    fn form(
        &self,
        editor: &Editor,
        t: Theme,
        narrow: bool,
        compact: bool,
        cx: &Context<Shell>,
    ) -> Div {
        let mut frame = stack()
            .w_full()
            .gap_0()
            .bg(rgb(t.surface))
            .overflow_hidden();
        for kind in Kind::ALL {
            if kind != Kind::Builds {
                frame = frame.child(div().h(px(1.)).bg(rgb(t.border)));
            }
            frame = frame.child(self.model_row(editor, kind, t, narrow, compact, cx));
        }
        t.frame(frame, false)
    }

    fn model_row(
        &self,
        editor: &Editor,
        kind: Kind,
        t: Theme,
        narrow: bool,
        compact: bool,
        cx: &Context<Shell>,
    ) -> Div {
        let (label, description) = words(kind);
        let draft = editor.draft().get(kind);
        let saved = editor.saved().get(kind);
        let shown = Model::named(draft);
        let options = editor.catalog().options(kind);
        let empty = options.is_empty();
        let coordinator_scope = kind == Kind::Coordinators
            && (shown.harness == "Antigravity"
                || options.iter().any(|model| model.harness == "Antigravity"));
        let choice = self.model_button(
            t,
            kind,
            &shown,
            editor.catalog().allows(kind, draft),
            !empty && editor.phase() != State::Saving,
            cx,
        );
        let menu = self
            .menu
            .as_ref()
            .filter(|menu| menu.kind == kind)
            .map(|m| picker_menu(m, options, draft, t, cx));
        let mut details = notices(editor, kind, saved, t);
        if draft != saved {
            details.push(note(t, format!("Saved: {}", Model::named(saved).name)));
        }
        if empty {
            details.push(note(
                t,
                "No models available for this session type on this machine.",
            ));
        }
        row()
            .items_start()
            .gap(px(16.))
            .when(compact, |d| d.flex_col().items_stretch().gap_2())
            .px(px(if narrow { 18. } else { 22. }))
            .py(px(16.))
            .child(
                stack()
                    .when(!compact, |d| d.w(px(if narrow { 220. } else { 275. })))
                    .flex_none()
                    .gap_1()
                    .pt_1()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(label),
                    )
                    .child(note(t, description))
                    .when(coordinator_scope, |column| {
                        column.child(note(t, "Antigravity is for project coordinators only."))
                    }),
            )
            .child(
                stack()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .child(choice)
                    .children(menu)
                    .children(details),
            )
    }

    fn model_button(
        &self,
        t: Theme,
        kind: Kind,
        model: &Model,
        available: bool,
        enabled: bool,
        cx: &Context<Shell>,
    ) -> Stateful<Div> {
        let (label, _) = words(kind);
        let detail = if available {
            model.label.clone()
        } else {
            format!("{} · Saved choice", model.label)
        };
        let field = row()
            .w_full()
            .justify_between()
            .gap_4()
            .min_h(px(48.))
            .px_3()
            .py_1()
            .child(
                stack()
                    .min_w_0()
                    .gap_0()
                    .child(
                        div()
                            .truncate()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child(model.name.clone()),
                    )
                    .child(note(t, detail).truncate()),
            );
        kit::form_dropdown(
            t,
            field,
            kind.key(),
            format!("{label} model, {}", model.name),
            if enabled {
                self.menu
                    .as_ref()
                    .is_some_and(|menu| menu.kind == kind)
                    .into()
            } else {
                kit::State::Disabled
            },
        )
        .map(crate::hit!(format!("{label} model")))
        .when(enabled, |d| {
            d.track_focus(self.focus.choice(kind)).on_click(
                cx.listener(move |shell, _, w, cx| shell.toggle_model_picker(kind, w, cx)),
            )
        })
    }

    fn footer(&self, phase: State, t: Theme, cx: &Context<Shell>) -> Div {
        let editable = matches!(phase, State::Unsaved | State::Failed);
        let (label, button) = match phase {
            State::Saving => ("Save changes", kit::State::Busy("Saving…")),
            State::Failed => ("Retry save", kit::State::Rest),
            State::Unsaved => ("Save changes", kit::State::Rest),
            State::Viewing | State::Saved => ("Save changes", kit::State::Disabled),
        };
        let discard = kit::secondary(
            t,
            "model-default-discard",
            "Discard changes".into(),
            kit::State::Rest,
        )
        .track_focus(&self.focus.discard)
        .on_click(
            cx.listener(|shell, _, w, cx| shell.model_defaults_action(Action::Discard, w, cx)),
        );
        let save =
            kit::primary(t, "model-default-save", label.into(), button).when(editable, |d| {
                d.track_focus(&self.focus.save).on_click(
                    cx.listener(|shell, _, w, cx| shell.model_defaults_action(Action::Save, w, cx)),
                )
            });
        let message = match phase {
            State::Failed => stack()
                .gap_1()
                .child(
                    div()
                        .text_color(rgb(t.colors[2]))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child("Couldn’t save model defaults"),
                )
                .child(note(
                    t,
                    self.error
                        .as_deref()
                        .unwrap_or("Your edit is still here.")
                        .to_owned(),
                )),
            State::Saved => note(t, "Model defaults saved."),
            State::Viewing | State::Unsaved | State::Saving => {
                note(t, "Running sessions keep their current model.")
            }
        };
        row()
            .w_full()
            .flex_wrap()
            .justify_between()
            .gap_3()
            .items_end()
            .child(message)
            .child(
                row()
                    .gap_2()
                    .ml_auto()
                    .when(editable, |d| d.child(discard))
                    .child(save),
            )
    }
}

fn words(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Builds => ("Builds", "Used unless you pick a model for that build."),
        Kind::Coordinators => ("Coordinators", "For project and global coordinators."),
        Kind::Chats => ("Chats", "For owner and issue chats."),
    }
}

fn note(t: Theme, text: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .text_color(rgb(t.muted))
        .child(text.into())
}

fn menu_row(kind: Kind, models: &[Model], index: usize) -> usize {
    if kind != Kind::Coordinators {
        return index;
    }
    let mut harness = "";
    let headings = models
        .iter()
        .take(index.saturating_add(1))
        .filter(|model| {
            let new_group = harness != model.harness;
            harness = &model.harness;
            new_group
        })
        .count();
    index.saturating_add(headings)
}

fn picker_menu(
    menu: &Menu,
    options: Vec<Model>,
    draft: &str,
    t: Theme,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let kind = menu.kind;
    let grouped = kind == Kind::Coordinators;
    let mut panel = kit::menu_panel(t)
        .id("model-default-options")
        .track_scroll(&menu.scroll)
        .max_h(px(172.))
        .overflow_y_scroll();
    let mut harness = String::new();
    for (i, model) in options.into_iter().enumerate() {
        if grouped && harness != model.harness {
            let title = if model.harness == "Antigravity" {
                "Antigravity (agy)".into()
            } else {
                model.harness.clone()
            };
            panel = panel.child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(t.muted))
                    .map(crate::hit!(&title))
                    .child(title)
                    .mx(px(8.))
                    .when(i != 0, |heading| {
                        heading
                            .mt(px(4.))
                            .border_t_1()
                            .border_color(rgb(t.border))
                            .pt(px(2.))
                    }),
            );
            harness.clone_from(&model.harness);
        }
        let selected = model.id == draft;
        panel = panel.child(
            row()
                .id(("default-option", i))
                .map(crate::hit!(format!(
                    "Choose {} · {}",
                    model.name, model.label
                )))
                .role(Role::Button)
                .cursor_pointer()
                .px_2()
                .py(px(if grouped { 3. } else { 4. }))
                .rounded_md()
                .when(i == menu.active, |d| d.bg(rgb(t.wash(t.accent, 15))))
                .hover(|d| d.bg(rgb(t.wash(t.accent, 15))))
                .child(
                    stack()
                        .gap_0()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().child(model.name))
                        .when(!grouped, |name| name.child(note(t, model.label).truncate())),
                )
                .when(selected, |d| d.child("✓"))
                .on_click(cx.listener(move |shell, _, w, cx| {
                    shell.choose_default(kind, model.id.clone(), w, cx);
                })),
        );
    }
    panel
}

fn notices(editor: &Editor, kind: Kind, saved: &str, t: Theme) -> Vec<Div> {
    let next = editor.catalog().resolve(kind, saved, false);
    if kind == Kind::Chats && saved == AUTOMATIC {
        let issue = editor.catalog().resolve(kind, saved, true);
        [
            fallback(t, "owner chat", next),
            fallback(t, "issue chat", issue),
        ]
        .into_iter()
        .flatten()
        .collect()
    } else {
        let session = match kind {
            Kind::Builds => "build",
            Kind::Coordinators => "coordinator",
            Kind::Chats => "chat",
        };
        fallback(t, session, next).into_iter().collect()
    }
}

fn fallback(t: Theme, session: &str, next: Resolution) -> Option<Div> {
    let cause = match next.status {
        Status::Available => return None,
        Status::Limited => "Usage limit reached",
        Status::Missing => "Not available on this machine",
    };
    let detail = next.model.map_or_else(
        || format!("No fallback can start the next {session}."),
        |model| {
            format!(
                "Next {session} uses {} ({}) instead.",
                model.name, model.harness
            )
        },
    );
    let (fill, edge, ink) = t.badge_tinted(t.colors[0]);
    Some(
        stack()
            .gap_1()
            .px_3()
            .py_2()
            .rounded_md()
            .border_l_2()
            .border_color(rgb(edge))
            .bg(rgb(fill))
            .child(
                div()
                    .text_color(rgb(ink))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(cause),
            )
            .child(div().child(detail))
            .child(note(t, "Your saved choice stays the same.")),
    )
}
