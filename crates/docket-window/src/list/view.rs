use super::{Filters, ORDER, Row, Sort, State, StatusLabel, TicketState, mode};
use crate::{
    Event, Shell,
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

const COLUMN_PANE_MIN: u32 = 720;
const CELLS: usize = 8;

fn list_row_height(wide: bool) -> gpui::Pixels {
    px(if wide { 48. } else { 64. })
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
    approval: Option<String>,
    wide: bool,
    t: Theme,
    index: usize,
    cx: &Context<Shell>,
) -> Div {
    let cell = |column, text| {
        crate::selection::Pane::List.list_cell(
            cx,
            index.saturating_mul(CELLS).saturating_add(column),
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
    let full = format!("{} · {epic}", row.id);
    let meta = ticket_identity(
        cx,
        index.saturating_mul(CELLS).saturating_add(1),
        row.id.len(),
        full,
        t,
    );
    let heading = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(if wide { 2. } else { 1. }))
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
                .child(progress.render(t, &row.id, |label| cell(2, label))),
        );
    }
    let identity = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(6.))
        .children(approval)
        .child(ticket_meta(row, meta, parent, t, cx));
    let status = row.display.status;
    let label = status.label();
    let state = status
        .text(t)
        .map(crate::hit!(format!("List {} {label}", row.id)))
        .child(cell(2, label.to_owned()));
    let reason = div()
        .min_w_0()
        .truncate()
        .text_xs()
        .text_color(rgb(t.foreground))
        .children(row.display.reason.as_ref().map(|reason| {
            div()
                .map(crate::hit!(format!("List {} · {reason}", row.id)))
                .child(cell(3, reason.clone()))
        }));
    let line = div().flex().min_w_0().items_center();
    if wide {
        heading.child(
            line.child(identity.flex_1())
                .child(state.w(px(130.)))
                .child(reason.w(px(190.)).flex_none()),
        )
    } else {
        heading
            .child(identity)
            .child(line.gap_2().child(state).child(reason))
    }
}

fn ticket_meta(
    row: &Row,
    meta: gpui::AnyElement,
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
        .when_some(parent, |line, parent| {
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
    pub(crate) fn open_stalled_list(
        &mut self,
        root: Option<&std::path::Path>,
        cx: &mut Context<Self>,
    ) {
        if let Some(root) = root {
            if self.repo().is_none_or(|repo| repo.root != root) {
                return;
            }
            if self.all_projects() {
                self.choose_project(root.to_owned(), cx);
            }
        }
        self.open_filtered_list(
            |filters| {
                filters.clear();
                filters.status = [TicketState::Stuck].into();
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
            "escape" if !self.desk.layout.reading() => {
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
    fn status_controls(
        t: Theme,
        f: &Filters,
        remote: Option<&[State]>,
        compact: bool,
        cx: &Context<Self>,
    ) -> Div {
        use crate::kit;
        let mut controls = kit::choice_group(t).when(compact, Styled::flex_wrap);
        if let Some(lanes) = remote {
            for (index, &lane) in lanes.iter().enumerate() {
                controls = controls.child(
                    kit::status(
                        t,
                        lane.label(),
                        t.color(lane),
                        f.lane_selected(lane).into(),
                        index == 0,
                        index.saturating_add(1) == lanes.len(),
                    )
                    .when(compact, |button| button.px(px(5.)))
                    .map(crate::hit!(format!("List status {}", lane.label())))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.change(
                            |f| {
                                let selected = f.lane_selected(lane);
                                for state in ORDER
                                    .into_iter()
                                    .filter(|&s| StatusLabel(Some(s)).lane() == lane)
                                {
                                    if selected {
                                        f.status.remove(&state);
                                    } else {
                                        f.status.insert(state);
                                    }
                                }
                            },
                            cx,
                        );
                    })),
                );
            }
        } else {
            for (index, state) in ORDER.into_iter().enumerate() {
                let label = StatusLabel(Some(state));
                let on = f.status.contains(&state);
                let button = kit::control(
                    t,
                    state.label(),
                    state.label().into(),
                    kit::Kind::Status,
                    label.emphasis(t),
                    on.into(),
                )
                .aria_toggled(if on {
                    gpui::Toggled::True
                } else {
                    gpui::Toggled::False
                })
                .when(on, |button| {
                    let ink = label.emphasis(t);
                    let fill = t.wash(ink, 15);
                    button
                        .bg(rgb(fill))
                        .border_color(rgb(fill))
                        .text_color(rgb(ink))
                })
                .child(label.mark(t, 11.).when(!on, |s| s.opacity(0.65)))
                .child(state.label());
                controls = controls.child(
                    kit::arrows(button, index == 0, index.saturating_add(1) == ORDER.len())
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
        }
        controls
    }

    pub(crate) fn list_controls(
        t: Theme,
        f: &Filters,
        remote: Option<&[State]>,
        compact: bool,
        cx: &Context<Self>,
    ) -> Div {
        use crate::kit;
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
                    .child(Self::status_controls(t, f, remote, compact, cx)),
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
                        s.change(|f| f.status = ORDER.into(), cx);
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
                None,
                self.ticket_width() < COLUMN_PANE_MIN,
                cx,
            ));
        if entries.is_empty() {
            return view.child(div().py_3().child(filters.empty(total)));
        }
        let wide = self.ticket_width() >= COLUMN_PANE_MIN;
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
                                        .h(list_row_height(wide))
                                        .flex()
                                        .flex_col()
                                        .justify_end()
                                        .child(Self::section(root, *count, t))
                                        .into_any_element(),
                                    Entry::Ticket(root, row) => {
                                        s.list_row(i, root, row, t, wide, cx).into_any_element()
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
        wide: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        // Keep text cell positions independent of the visible range.
        let cell = |column, text| {
            crate::selection::Pane::List.list_cell(
                cx,
                index.saturating_mul(CELLS).saturating_add(column),
                text,
            )
        };
        let id = r.id.clone();
        let repo = self
            .model
            .as_ref()
            .and_then(|m| m.repos.iter().find(|r| r.root == root)?.readable());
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
            .h(list_row_height(wide))
            .px(px(8.))
            .border_b_1()
            .border_color(gpui::Hsla::from(rgb(t.border)).opacity(0.45))
            .cursor_pointer()
            .text_size(px(13.))
            .when(self.selected.as_ref() == Some(&id), |d| {
                d.bg(rgb(t.surface))
            })
            .hover(|d| d.bg(rgb(t.surface)))
            .child(ticket_text(r, repo, approval, wide, t, index, cx))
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
                    .child(cell(4, format!("P{}", r.priority))),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(98.))
                    .whitespace_nowrap()
                    .flex()
                    .flex_col()
                    .items_end()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(div().child(cell(5, format!("Age {}d", r.age))))
                    .child(div().child(cell(
                        6,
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
