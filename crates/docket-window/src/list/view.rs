use super::{Filters, Row, Sort, State, mode};
use crate::{
    Event, Shell,
    display_state::Display,
    editor::Editor,
    menu::{Subject, mark},
    theme::{Icon, Theme},
};
use gpui::{
    Div, Entity, FocusHandle, KeyDownEvent, Window, div, prelude::*, px, rgb, uniform_list,
};
use std::path::PathBuf;

pub(crate) struct Search {
    root: PathBuf,
    pub(crate) editor: Entity<Editor>,
    pub(crate) focus: FocusHandle,
}

fn row_status(repo: Option<&docket_core::Repository>, row: &Row, t: Theme) -> (&'static str, u32) {
    if repo
        .and_then(|r| r.get(&row.id))
        .is_some_and(docket_core::Ticket::is_backlogged)
    {
        ("Backlog", t.muted)
    } else if let Display::Handoff(handoff) = row.display {
        (handoff.label(), t.muted)
    } else {
        (row.state.label(), t.color(row.state))
    }
}

fn ticket_identity(
    cx: &Context<Shell>,
    index: usize,
    id_len: usize,
    full: String,
    t: Theme,
) -> gpui::AnyElement {
    let runs = vec![
        gpui::TextRun {
            len: id_len,
            font: gpui::font(crate::theme::mono(cx)),
            color: rgb(t.accent).into(),
            ..Default::default()
        },
        gpui::TextRun {
            len: full.len().saturating_sub(id_len),
            font: gpui::font(crate::theme::ui_font(cx)),
            color: rgb(t.muted).into(),
            ..Default::default()
        },
    ];
    crate::selection::Pane::List.list_cell_runs(cx, index, full, runs)
}

fn ticket_text(
    row: &Row,
    repo: Option<&docket_core::Repository>,
    waiting: bool,
    approval: Option<String>,
    t: Theme,
    index: usize,
    cx: &Context<Shell>,
) -> Div {
    let cell = |column, text| {
        crate::selection::Pane::List.list_cell(
            cx,
            index.saturating_mul(6).saturating_add(column),
            text,
        )
    };
    let is_epic = row.progress.is_some();
    let parent = row
        .epic
        .as_deref()
        .and_then(|key| repo?.get(key))
        .filter(|_| !is_epic);
    let fallback = if is_epic { "Epic" } else { "No epic" };
    let epic = parent.map_or(fallback, |e| e.title.as_str());
    let reason = (!is_epic && matches!(row.display, Display::Stalled(_) | Display::Unreadable(_)))
        .then(|| row.display.reason())
        .flatten();
    let full = if let Some(reason) = reason.as_deref() {
        format!("{} · {reason}", row.id)
    } else if waiting && !is_epic {
        format!("{} · Waiting on you · {epic}", row.id)
    } else {
        format!("{} · {epic}", row.id)
    };
    let meta = ticket_identity(
        cx,
        index
            .saturating_mul(6)
            .saturating_add(if is_epic { 1 } else { 2 }),
        row.id.len(),
        full,
        t,
    );
    let heading = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().truncate().child(cell(0, row.title.clone())));
    let approval = approval.map(|label| ApprovalSign {
        label,
        theme: t,
        #[cfg(test)]
        id: row.id.clone(),
    });
    if let Some(progress) = row.progress {
        return heading.child(
            div()
                .flex()
                .min_w_0()
                .items_center()
                .gap_2()
                .child(div().min_w_0().truncate().child(meta))
                .children(approval)
                .child(progress.render(t, &row.id, |label| cell(2, label)))
                .when(waiting, |line| {
                    line.child(
                        t.pill(t.needs_you)
                            .gap(px(4.))
                            .child(Theme::spot(t.needs_you))
                            .child("Waiting on you"),
                    )
                }),
        );
    }
    let (status_label, color) = row_status(repo, row, t);
    let mark = if color == t.color(row.state) {
        t.state_mark_sized(row.state, 11.)
    } else {
        Theme::spot(color)
    };
    heading.child(
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .min_w_0()
            .child(
                t.pill(color)
                    .gap(px(4.))
                    .map(crate::hit!(format!("List {} {status_label}", row.id)))
                    .child(mark)
                    .child(cell(1, status_label.to_owned())),
            )
            .children(approval)
            .child(ticket_meta(row, meta, reason.as_deref(), parent, t, cx)),
    )
}

fn ticket_meta(
    row: &Row,
    meta: gpui::AnyElement,
    reason: Option<&str>,
    parent: Option<&docket_core::Ticket>,
    t: Theme,
    cx: &Context<Shell>,
) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_xs()
        .font_family(crate::theme::mono(cx))
        .text_color(rgb(t.muted))
        .child(meta)
        .when_some(reason, |line, reason| {
            let _: &str = reason;
            line.map(crate::hit!(format!("List {} · {reason}", row.id)))
        })
        .when_some(parent.filter(|_| reason.is_none()), |line, parent| {
            crate::number::list_overlay(line, &row.id, parent, t)
        })
}

struct ApprovalTip {
    label: String,
    theme: Theme,
    sign: Entity<gpui::Bounds<gpui::Pixels>>,
}

impl Render for ApprovalTip {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sign = *self.sign.read(cx);
        let tip = cx.new(|_| crate::connection::Tip(self.label.clone(), self.theme));
        let available = u32::from(w.viewport_size().width)
            .saturating_sub(u32::from(sign.right()))
            .saturating_sub(24);
        gpui::anchored()
            .anchor(gpui::Anchor::LeftCenter)
            .position(sign.right_center())
            .offset(gpui::point(px(6.), px(0.)))
            .child(
                div()
                    .max_w(gpui::Pixels::from(f64::from(available)))
                    .child(tip),
            )
    }
}

#[derive(IntoElement)]
struct ApprovalSign {
    label: String,
    theme: Theme,
    #[cfg(test)]
    id: String,
}

impl RenderOnce for ApprovalSign {
    fn render(self, w: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let label = self.label;
        let t = self.theme;
        let bounds = w.use_state(cx, |_, _| gpui::Bounds::default());
        let measured = bounds.clone();
        let sign = div()
            .flex_none()
            .flex()
            .items_center()
            .on_children_prepainted(move |children, _, cx| {
                if let Some(icon) = children.first() {
                    measured.update(cx, |bounds, _| *bounds = *icon);
                }
            })
            .id("approval")
            .role(gpui::Role::Image)
            .aria_label(label.clone())
            .child(Icon::Approved.draw(14., t.color(State::Ready)));
        #[cfg(test)]
        {
            let mut node = gpui::accesskit::Node::new(sign.a11y_role().expect("approval role"));
            sign.write_a11y_info(&mut node);
            assert_eq!(node.label(), Some(label.as_str()));
        }
        sign.map(crate::hit!(format!("List sign {}", self.id)))
            .tooltip(move |_, cx| {
                cx.new(|_| ApprovalTip {
                    label: label.clone(),
                    theme: t,
                    sign: bounds.clone(),
                })
                .into()
            })
    }
}

fn line() -> Div {
    div().flex().items_center().gap_2().flex_wrap()
}
fn approved_legend(t: Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .cursor_default()
        .text_xs()
        .text_color(rgb(t.muted))
        .child(Icon::Approved.draw(13., t.color(State::Ready)))
        .map(crate::hit!("List Approved"))
        .child("= Approved")
}
enum Entry {
    Section(PathBuf, usize),
    Ticket(PathBuf, Row),
}
#[derive(Default)]
struct Results {
    entries: Vec<Entry>,
    total: usize,
    matches: usize,
}
impl Shell {
    fn results(&self) -> Results {
        let mut results = Results::default();
        let filters = self.filters();
        for repo in self.ticket_repos() {
            let rows = self.ticket_rows(repo);
            let indices = filters.select(&rows);
            results.total = results.total.saturating_add(rows.len());
            results.matches = results.matches.saturating_add(indices.len());
            if self.all_projects() && !indices.is_empty() {
                results
                    .entries
                    .push(Entry::Section(repo.root.clone(), indices.len()));
            }
            results.entries.extend(
                indices
                    .into_iter()
                    .filter_map(|i| Some(Entry::Ticket(repo.root.clone(), rows.get(i)?.clone()))),
            );
        }
        results
    }
    pub(crate) fn board_filter(&mut self, event: mode::Event, cx: &mut Context<Self>) {
        let edit = |f: &mut Filters| {
            let Ok(next) = mode::step(f.board, event);
            f.board = next.to;
        };
        if self.machines.selected.is_some() {
            self.machines.edit_ticket_filters(edit);
        } else {
            self.edit_filters(edit);
            self.scroll.board = gpui::ScrollHandle::default();
        }
        self.handled_release = true;
        self.click(Some(match event {
            mode::Event::Blocked => "Toggle blocked",
            mode::Event::Done => "Toggle Done",
            mode::Event::Clear => "Clear filters",
        }));
        cx.notify();
    }
    pub(crate) fn view_standalone(&mut self, cx: &mut Context<Self>) {
        self.open_filtered_list(
            |f| {
                f.preset(None, State::Ready);
                f.status = Filters::default().status;
            },
            cx,
        );
    }
    pub(crate) fn view_all(&mut self, epic: Option<&str>, state: State, cx: &mut Context<Self>) {
        self.open_filtered_list(|f| f.preset(epic, state), cx);
    }
    pub(crate) fn open_stalled_list(&mut self, root: &std::path::Path, cx: &mut Context<Self>) {
        if self.repo().is_none_or(|repo| repo.root != root) {
            return;
        }
        if self.all_projects() {
            self.choose_project(root.to_owned(), cx);
        }
        self.open_filtered_list(
            |filters| {
                filters.clear();
                filters.status = [State::Stalled].into();
            },
            cx,
        );
    }

    fn open_filtered_list(&mut self, preset: impl FnOnce(&mut Filters), cx: &mut Context<Self>) {
        self.begin_visit();
        self.edit_filters(preset);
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
        if let Some(search) = &self.search
            && search.root == repo.root
        {
            if !self.desk.layout.reading()
                && !self.picker.open()
                && !self.popup.open()
                && self.desk_focus.as_ref().is_some_and(|h| h.is_focused(w))
            {
                search.focus.focus(w, cx);
            }
            return;
        }
        let root = repo.root.clone();
        if self.search.is_some() {
            self.list_scroll = gpui::UniformListScrollHandle::default();
        }
        let query = self.filters().query;
        let editor = cx.new(|cx| Editor::search_hinted(t, query, "Search ID or title", "/", cx));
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
            results: self.results().matches,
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
            "enter" if search.focus.is_focused(w) || search.editor.read(cx).focus.is_focused(w) => {
                if let Some(Entry::Ticket(root, row)) = self
                    .results()
                    .entries
                    .into_iter()
                    .find(|e| matches!(e, Entry::Ticket(..)))
                    && self.target_project(&root)
                {
                    drop(self.transition(Event::Pick, Some(row.id)));
                    cx.notify();
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        w.prevent_default();
    }
    fn change(&mut self, edit: impl FnOnce(&mut Filters), cx: &mut Context<Self>) {
        if self.machines.selected.is_some() {
            self.machines.edit_ticket_filters(edit);
        } else {
            self.edit_filters(edit);
            self.list_scroll = gpui::UniformListScrollHandle::default();
        }
        self.handled_release = true;
        self.click(Some("List filters"));
        cx.notify();
    }
    pub(crate) fn list_controls(
        t: Theme,
        f: &Filters,
        states: &[State],
        compact: bool,
        cx: &Context<Self>,
    ) -> Div {
        use crate::kit;
        let mut controls = kit::choice_group(t);
        for &state in states {
            controls = controls.child(
                kit::status(
                    t,
                    state.label(),
                    t.color(state),
                    f.status.contains(&state).into(),
                    state == State::Blocked,
                    state == State::Closed,
                )
                .when(compact, |button| button.px(px(5.)))
                .map(crate::hit!(format!("List status {}", state.label())))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.change(
                        |f| {
                            if !f.status.remove(&state) {
                                f.status.insert(state);
                            }
                        },
                        cx,
                    );
                })),
            );
        }
        let mut sorting = kit::choice_group(t);
        for (id, name, sort) in [
            ("list-sort-priority", "Priority", Sort::Priority),
            ("list-sort-age", "Age", Sort::Age),
            ("list-sort-changed", "Last change", Sort::Changed),
        ] {
            sorting = sorting.child(
                kit::choice(
                    t,
                    id,
                    name,
                    (f.sort == sort).into(),
                    sort == Sort::Priority,
                    sort == Sort::Changed,
                )
                .on_click(cx.listener(move |s, _, _, cx| s.change(|f| f.sort = sort, cx))),
            );
        }
        line()
            .text_xs()
            .gap_x_4()
            .when(compact, Styled::gap_x_2)
            .child(
                line()
                    .when(compact, Styled::gap_1)
                    .child("Status")
                    .child(controls),
            )
            .child(
                line()
                    .when(compact, Styled::gap_1)
                    .child("Sort by")
                    .child(sorting),
            )
    }
    fn list_heading(t: Theme, filters: &Filters, matches: usize, cx: &Context<Self>) -> Div {
        let mut heading = line().child("List").child(
            div()
                .text_xs()
                .text_color(rgb(t.muted))
                .map(crate::hit!("List count"))
                .child(Theme::count_bracket(matches)),
        );
        heading = heading
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .map(crate::hit!("List Approved separator"))
                    .child("·"),
            )
            .child(approved_legend(t));
        if let Some(epic) = &filters.epic {
            heading = heading.child(
                t.filter("Epic", true)
                    .flex()
                    .child(format!(" · {} ×", epic.id().unwrap_or("No epic")))
                    .on_click(cx.listener(|s, _, _, cx| s.change(|f| f.epic = None, cx))),
            );
        }
        if filters.status.len() == 1
            && let Some(state) = filters.status.first()
        {
            heading = heading.child(
                t.filter("Status", true)
                    .flex()
                    .child(format!(" · {} ×", state.label()))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.change(|f| f.status = State::DISPLAY_ORDER.into(), cx);
                    })),
            );
        }
        heading
    }
    pub(crate) fn list_view(&self, t: Theme, cx: &Context<Self>) -> Div {
        let Some(search) = &self.search else {
            return div();
        };
        let filters = self.filters();
        let Results {
            entries,
            total,
            matches,
        } = self.results();
        let heading = Self::list_heading(t, &filters, matches, cx);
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
            .on_key_down(crate::kit::tab_key)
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
                    .child(div().flex_1().min_w_0().child(search.editor.clone()))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(t.muted))
                            .map(crate::hit!("List search hint"))
                            .child(if self.desk.layout.reading() {
                                "Enter opens first · Esc closes"
                            } else {
                                "Enter opens first · Esc clears"
                            }),
                    ),
            )
            .child(Self::list_controls(
                t,
                &filters,
                &State::DISPLAY_ORDER,
                self.ticket_width() < 650,
                cx,
            ));
        if entries.is_empty() {
            return view.child(div().py_3().child(filters.empty(total)));
        }
        view = view.child(
            crate::scroll_cue::wrap_list(
                uniform_list(
                    "tickets",
                    entries.len(),
                    cx.processor(move |s, range: std::ops::Range<usize>, _, cx| {
                        range
                            .filter_map(|i| {
                                Some(match entries.get(i)? {
                                    Entry::Section(root, count) => div()
                                        .w_full()
                                        .max_w(px(920.))
                                        .h(px(48.))
                                        .flex()
                                        .flex_col()
                                        .justify_end()
                                        .child(Self::section(root, *count, t))
                                        .into_any_element(),
                                    Entry::Ticket(root, row) => {
                                        s.list_row(i, root, row, t, cx).into_any_element()
                                    }
                                })
                            })
                            .collect()
                    }),
                )
                .track_scroll(&self.list_scroll)
                .flex_1()
                .min_h_0(),
                &self.list_scroll,
                t.background,
                t,
            )
            .map(crate::hit!("list viewport")),
        );
        view
    }
    fn list_row(
        &self,
        index: usize,
        root: &std::path::Path,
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
        let repo = self
            .model
            .as_ref()
            .and_then(|m| m.repos.iter().find(|r| r.root == root)?.readable());
        let waiting = repo
            .and_then(|r| r.owner_hold(&id, self.live.as_ref()))
            .is_some();
        let root = root.to_owned();
        let approval = repo
            .and_then(|repo| repo.get(&id))
            .and_then(|ticket| crate::go::wording(ticket).label);
        div()
            .id(gpui::SharedString::from(id.clone()))
            .map(crate::hit!(id.clone()))
            .child(mark(cx, Subject::List(root.clone(), id.clone())))
            .on_mouse_down(
                gpui::MouseButton::Left,
                crate::selection::Pane::List.padding(cx),
            )
            .flex()
            .items_center()
            .gap(px(12.))
            .w_full()
            .max_w(px(920.))
            .h(px(48.))
            .px(px(8.))
            .border_b_1()
            .border_color(gpui::Hsla::from(rgb(t.border)).opacity(0.45))
            .cursor_pointer()
            .text_size(px(13.))
            .when(self.selected.as_ref() == Some(&id), |d| {
                d.bg(rgb(t.surface))
            })
            .hover(|d| d.bg(rgb(t.surface)))
            .child(ticket_text(r, repo, waiting, approval, t, index, cx))
            .child(
                div()
                    .flex_none()
                    .w(px(22.))
                    .text_xs()
                    .text_color(rgb(if r.priority <= 1 {
                        t.foreground
                    } else {
                        t.muted
                    }))
                    .child(cell(3, format!("P{}", r.priority))),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(98.))
                    .flex()
                    .flex_col()
                    .items_end()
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
            .on_click(cx.listener(move |s, _, _, cx| {
                if s.target_project(&root) {
                    s.activate(Event::Pick, Some(id.clone()), cx);
                }
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approved_legend_is_non_interactive_static_text() {
        let t = Theme::default();
        let mut legend = approved_legend(t);
        assert_eq!(legend.style().mouse_cursor, Some(gpui::CursorStyle::Arrow));
        assert_eq!(legend.style().border_color, None);
        assert_eq!(legend.style().background, None);
        assert_eq!(legend.style().text.color, Some(rgb(t.muted).into()));
        assert!(legend.interactivity().element_id.is_none());
        assert!(legend.a11y_role().is_none());
    }
}
