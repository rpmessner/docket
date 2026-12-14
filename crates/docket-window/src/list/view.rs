use super::{COLUMNS, Filters, Row, Sort, State, mode};
use crate::{Event, Shell, editor::Editor, theme::Theme};
use gpui::{
    Div, Entity, FocusHandle, KeyDownEvent, Window, div, prelude::*, px, rgb, uniform_list,
};
use std::path::PathBuf;

pub(crate) struct Search {
    root: PathBuf,
    pub(crate) editor: Entity<Editor>,
    pub(crate) focus: FocusHandle,
}
fn label(state: State) -> &'static str {
    match state {
        State::Blocked => "Blocked",
        State::Ready => "Ready",
        State::Building => "Building",
        State::Closed => "Done",
    }
}
fn line() -> Div {
    div().flex().items_center().gap_2().flex_wrap()
}
impl Shell {
    pub(crate) fn board_filter(&mut self, event: mode::Event, cx: &mut Context<Self>) {
        self.edit_filters(|f| {
            let Ok(next) = mode::step(f.board, event);
            f.board = next.to;
        });
        self.scroll.board = gpui::ScrollHandle::default();
        self.handled_release = true;
        self.click(Some(match event {
            mode::Event::Blocked => "Toggle blocked",
            mode::Event::Done => "Toggle Done",
            mode::Event::Clear => "Clear filters",
        }));
        cx.notify();
    }
    pub(crate) fn view_all(&mut self, epic: Option<&str>, state: State, cx: &mut Context<Self>) {
        self.begin_visit();
        self.edit_filters(|f| f.preset(epic, state));
        self.search = None;
        self.list_scroll = gpui::UniformListScrollHandle::default();
        self.navigate(Event::ShowList, cx);
    }
    pub(crate) fn prepare_search(&mut self, t: Theme, w: &mut Window, cx: &mut Context<Self>) {
        let visible = self.finder_visible() && self.screen.list();
        let Some(repo) = self.repo().filter(|_| visible) else {
            self.search = None;
            return;
        };
        if self.search.as_ref().is_some_and(|s| s.root == repo.root) {
            return;
        }
        let root = repo.root.clone();
        if self.search.is_some() {
            self.list_scroll = gpui::UniformListScrollHandle::default();
        }
        let query = self.filters().query;
        let editor = cx.new(|cx| Editor::search(t, query, cx));
        cx.observe(&editor, |s, editor, cx| {
            if s.search.as_ref().is_some_and(|search| {
                search.editor == editor && s.repo().is_some_and(|r| r.root == search.root)
            }) {
                s.search_for(&editor.read(cx).text.clone(), cx);
            }
        })
        .detach();
        let focus = cx.focus_handle();
        focus.focus(w, cx);
        self.search = Some(Search {
            root,
            editor,
            focus,
        });
    }
    fn search_for(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.filters().query == text {
            return;
        }
        self.edit_filters(|f| text.clone_into(&mut f.query));
        self.list_scroll = gpui::UniformListScrollHandle::default();
        self.record(docket_wire::Detail::Search {
            results: self.filters().select(&self.ticket_rows()).len(),
        });
        cx.notify();
    }
    fn list_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(search) = &self.search else { return };
        match e.keystroke.key.as_str() {
            "/" if !search.editor.read(cx).focus.is_focused(w) => {
                search.editor.read(cx).focus.clone().focus(w, cx);
            }
            "escape" => {
                self.search = None;
                self.search_for("", cx);
                cx.notify();
            }
            "enter" => {
                let rows = self.ticket_rows();
                if let Some(row) = self
                    .filters()
                    .select(&rows)
                    .first()
                    .and_then(|i| rows.get(*i))
                {
                    drop(self.transition(Event::Pick, Some(row.id.clone())));
                    cx.notify();
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        w.prevent_default();
    }
    fn change(&mut self, edit: impl FnOnce(&mut Filters), cx: &mut Context<Self>) {
        self.edit_filters(edit);
        self.list_scroll = gpui::UniformListScrollHandle::default();
        self.handled_release = true;
        self.click(Some("List filters"));
        cx.notify();
    }
    fn list_controls(t: Theme, f: &Filters, cx: &Context<Self>) -> Div {
        let mut controls = line().text_xs().child("Status");
        for state in COLUMNS {
            controls = controls.child(t.filter(label(state), f.status.contains(&state)).on_click(
                cx.listener(move |s, _, _, cx| {
                    s.change(
                        |f| {
                            if !f.status.remove(&state) {
                                f.status.insert(state);
                            }
                        },
                        cx,
                    );
                }),
            ));
        }
        controls = controls.child(div().pl_2().child("Sort by"));
        for (name, sort) in [
            ("Priority", Sort::Priority),
            ("Age", Sort::Age),
            ("Last change", Sort::Changed),
        ] {
            controls = controls.child(
                t.filter(name, f.sort == sort)
                    .on_click(cx.listener(move |s, _, _, cx| s.change(|f| f.sort = sort, cx))),
            );
        }
        controls
    }
    pub(crate) fn list_view(&self, t: Theme, cx: &Context<Self>) -> Div {
        let Some(search) = &self.search else {
            return div();
        };
        let rows = self.ticket_rows();
        let filters = self.filters();
        let indices = filters.select(&rows);
        let mut heading =
            line()
                .child("List")
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(t.muted))
                        .child(if indices.len() == 1 {
                            "1 ticket".into()
                        } else {
                            format!("{} tickets", indices.len())
                        }),
                );
        if let Some(epic) = &filters.epic {
            heading = heading.child(
                t.filter("Epic", true)
                    .flex()
                    .child(format!(" · {} ×", epic.id().unwrap_or("No project")))
                    .on_click(cx.listener(|s, _, _, cx| s.change(|f| f.epic = None, cx))),
            );
        }
        if filters.status.len() == 1
            && let Some(state) = filters.status.first()
        {
            heading = heading.child(
                t.filter("Status", true)
                    .flex()
                    .child(format!(" · {} ×", label(*state)))
                    .on_click(
                        cx.listener(|s, _, _, cx| s.change(|f| f.status = COLUMNS.into(), cx)),
                    ),
            );
        }
        let mut view = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .p_4()
            .gap_3()
            .track_focus(&search.focus)
            .on_key_down(cx.listener(Self::list_key))
            .child(
                heading
                    .child(div().flex_1())
                    .child(t.filter("Clear filters", false).on_click(cx.listener(
                        |s, _, _, cx| {
                            s.search = None;
                            s.change(Filters::clear, cx);
                        },
                    ))),
            )
            .child(
                line()
                    .text_sm()
                    .child("Search ID or title  /")
                    .child(div().flex_1().min_w_0().child(search.editor.clone()))
                    .child(div().text_xs().text_color(rgb(t.muted)).child(
                        if self.desk.layout.reading() {
                            "Enter opens first · Esc closes"
                        } else {
                            "Enter opens first · Esc clears"
                        },
                    )),
            )
            .child(Self::list_controls(t, &filters, cx));
        if indices.is_empty() {
            return view.child(div().py_3().child(filters.empty(rows.len())));
        }
        view = view.child(
            uniform_list(
                "tickets",
                indices.len(),
                cx.processor(move |s, range: std::ops::Range<usize>, _, cx| {
                    range
                        .filter_map(|i| Some(s.list_row(i, rows.get(*indices.get(i)?)?, t, cx)))
                        .collect()
                }),
            )
            .track_scroll(&self.list_scroll)
            .flex_1()
            .min_h_0(),
        );
        view
    }
    fn list_row(
        &self,
        index: usize,
        r: &Row,
        t: Theme,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        // Six text cells per virtual row, independent of the visible range.
        let cell = |column, text| {
            crate::selection::Pane::List.list_cell(
                cx,
                index.saturating_mul(6).saturating_add(column),
                text,
            )
        };
        let id = r.id.clone();
        let epic = if r.is_epic {
            "Epic"
        } else {
            r.epic
                .as_deref()
                .and_then(|id| self.repo()?.get(id))
                .map_or("No project", |e| e.title.as_str())
        };
        div()
            .id(gpui::SharedString::from(id.clone()))
            .map(crate::hit!(id.clone()))
            .on_mouse_down(
                gpui::MouseButton::Left,
                crate::selection::Pane::List.padding(cx),
            )
            .flex()
            .items_center()
            .gap_3()
            .w_full()
            .h(px(64.))
            .px_2()
            .border_b_1()
            .border_color(rgb(t.border))
            .cursor_pointer()
            .text_sm()
            .when(self.selected.as_ref() == Some(&id), |d| {
                d.bg(rgb(t.surface))
            })
            .hover(|d| d.bg(rgb(t.surface)).underline())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(cell(0, r.title.clone())))
                    .child(
                        div()
                            .truncate()
                            .text_xs()
                            .text_color(rgb(t.muted))
                            .child(cell(1, format!("{id}  ·  {epic}"))),
                    )
                    .children(self.go_marker(&id, t)),
            )
            .child(
                div()
                    .text_xs()
                    .flex_none()
                    .w(px(72.))
                    .text_color(rgb(t.color(r.state)))
                    .child(cell(
                        2,
                        if self
                            .repo()
                            .and_then(|repo| repo.get(&id))
                            .is_some_and(docket_core::Ticket::is_backlogged)
                        {
                            "Backlog"
                        } else {
                            label(r.state)
                        }
                        .to_owned(),
                    )),
            )
            .child(cell(3, format!("P{}", r.priority)))
            .child(
                div()
                    .flex_none()
                    .w(px(128.))
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(div().child(cell(4, format!("Age {}d", r.age))))
                    .child(div().child(cell(
                        5,
                        if r.changed == 0 {
                            "Changed today".into()
                        } else {
                            format!("Changed {}d ago", r.changed)
                        },
                    ))),
            )
            .on_click(cx.listener(move |s, _, _, cx| s.activate(Event::Pick, Some(id.clone()), cx)))
    }
}
