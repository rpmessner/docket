use crate::theme::Theme;
use docket_platform::Shortcut;
use gpui::{
    App, Bounds, ElementInputHandler, Entity, EntityInputHandler, FocusHandle, KeyDownEvent,
    MouseButton, Pixels, Point, StyledText, TextLayout, UTF16Selection, Window, WindowId, canvas,
    div, prelude::*, px, rgb, size,
};
use std::{collections::HashMap, ops::Range};

type Spot = (Bounds<Pixels>, Entity<Editor>);

#[derive(Default)]
struct EditorSpots(HashMap<WindowId, Vec<Spot>>);
impl gpui::Global for EditorSpots {}

pub(crate) fn clear_spots(window: &Window, cx: &mut App) {
    if cx.has_global::<EditorSpots>()
        && let Some(list) = cx
            .global_mut::<EditorSpots>()
            .0
            .get_mut(&window.window_handle().window_id())
    {
        list.clear();
    }
}

pub(crate) fn spot_at(window: &Window, point: Point<Pixels>, cx: &App) -> Option<Entity<Editor>> {
    cx.try_global::<EditorSpots>()?
        .0
        .get(&window.window_handle().window_id())?
        .iter()
        .rev()
        .find(|(b, _)| b.contains(&point))
        .map(|(_, e)| e.clone())
}

pub(crate) fn has_spot(window: &Window, editor: &Entity<Editor>, cx: &App) -> bool {
    cx.try_global::<EditorSpots>()
        .and_then(|s| s.0.get(&window.window_handle().window_id()))
        .is_some_and(|list| list.iter().any(|(_, e)| e == editor))
}

#[cfg(test)]
pub(crate) fn spot_bounds(
    window: &Window,
    editor: &Entity<Editor>,
    cx: &App,
) -> Option<Bounds<Pixels>> {
    cx.try_global::<EditorSpots>()?
        .0
        .get(&window.window_handle().window_id())?
        .iter()
        .find(|(_, e)| e == editor)
        .map(|(b, _)| *b)
}

#[cfg(test)]
pub(crate) fn first_spot(window: &Window, cx: &App) -> Option<Entity<Editor>> {
    cx.try_global::<EditorSpots>()?
        .0
        .get(&window.window_handle().window_id())?
        .first()
        .map(|(_, e)| e.clone())
}

pub(crate) fn focused_spot(window: &Window, cx: &App) -> Option<(Bounds<Pixels>, Entity<Editor>)> {
    cx.try_global::<EditorSpots>()?
        .0
        .get(&window.window_handle().window_id())?
        .iter()
        .find(|(_, e)| e.read(cx).focus.is_focused(window))
        .cloned()
}

#[derive(Clone, Default)]
pub(crate) struct EditorSnapshot {
    pub(crate) text: String,
    pub(crate) selection: Range<usize>,
    pub(crate) focused: bool,
}

pub(crate) struct Editor {
    pub(super) focus: FocusHandle,
    mode: Mode,
    pub text: String,
    selection: Range<usize>,
    marked: Option<Range<usize>>,
    layout: Option<TextLayout>,
    theme: Theme,
    background: Background,
    snapshot_focused: bool,
    hint: Option<SearchHint>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Multiline,
    Search,
    Reason,
    PullReason,
    SettingsField(&'static str),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SearchHint {
    placeholder: &'static str,
    shortcut: &'static str,
}
enum Background {
    Plain,
    Well,
}
fn byte(text: &str, utf16: usize) -> usize {
    let mut units = 0usize;
    for (i, c) in text.char_indices() {
        if units >= utf16 {
            return i;
        }
        units = units.saturating_add(c.len_utf16());
    }
    text.len()
}
impl Editor {
    pub(super) fn new(theme: Theme, cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            mode: Mode::Multiline,
            text: String::new(),
            selection: 0..0,
            marked: None,
            layout: None,
            theme,
            background: Background::Plain,
            snapshot_focused: false,
            hint: None,
        }
    }
    pub(crate) fn snapshot(&self, window: &Window) -> EditorSnapshot {
        EditorSnapshot {
            text: self.text.clone(),
            selection: self.selection.clone(),
            focused: self.focus.is_focused(window) || self.snapshot_focused,
        }
    }
    pub(crate) fn restored(theme: Theme, snapshot: EditorSnapshot, cx: &mut Context<Self>) -> Self {
        let end = snapshot.text.len();
        let start = snapshot.selection.start.min(end);
        let sel_end = snapshot.selection.end.min(end).max(start);
        Self {
            text: snapshot.text,
            selection: start..sel_end,
            snapshot_focused: snapshot.focused,
            ..Self::new(theme, cx)
        }
    }
    pub(crate) fn has_selection(&self) -> bool {
        !self.selection.is_empty()
    }
    pub(crate) fn has_text(&self) -> bool {
        !self.text.is_empty()
    }
    pub(crate) fn select_all(&mut self, cx: &mut Context<Self>) {
        self.selection = 0..self.text.len();
        cx.notify();
    }
    pub(crate) fn copy_selection(&self, cx: &App) -> bool {
        if let Some(s) = self
            .text
            .get(self.selection.clone())
            .filter(|s| !s.is_empty())
        {
            docket_platform::copy_text(cx, s);
            true
        } else {
            false
        }
    }
    pub(crate) fn cut_selection(&mut self, cx: &mut Context<Self>) {
        if self.copy_selection(cx) {
            self.insert(None, "", cx);
        }
    }
    pub(crate) fn paste_clipboard(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = docket_platform::paste_item(cx)
            .and_then(|item| item.text())
            .filter(|s| !s.is_empty())
        {
            self.insert(None, &text, cx);
        }
    }
    pub(super) fn draft(theme: Theme, text: String, cx: &mut Context<Self>) -> Self {
        Self {
            selection: text.len()..text.len(),
            text,
            ..Self::new(theme, cx)
        }
    }
    pub(super) fn search(theme: Theme, text: String, cx: &mut Context<Self>) -> Self {
        Self {
            mode: Mode::Search,
            selection: text.len()..text.len(),
            text,
            ..Self::new(theme, cx)
        }
    }
    pub(super) fn search_hinted(
        theme: Theme,
        text: String,
        placeholder: &'static str,
        shortcut: &'static str,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            hint: Some(SearchHint {
                placeholder,
                shortcut,
            }),
            ..Self::search(theme, text, cx)
        }
    }
    pub(super) fn machine(theme: Theme, text: String, cx: &mut Context<Self>) -> Self {
        Self {
            background: Background::Well,
            ..Self::search(theme, text, cx)
        }
    }
    fn palette(&self, appearance: Option<docket_platform::Appearance>) -> Theme {
        let mut theme = self.theme.for_appearance(appearance);
        if matches!(self.background, Background::Well) {
            theme.background = theme.well;
        }
        theme
    }
    pub(super) fn reason(theme: Theme, cx: &mut Context<Self>) -> Self {
        Self::reason_draft(theme, String::new(), cx)
    }
    pub(super) fn reason_draft(theme: Theme, text: String, cx: &mut Context<Self>) -> Self {
        Self {
            mode: Mode::Reason,
            ..Self::search(theme, text, cx)
        }
    }
    pub(super) fn pull_reason(theme: Theme, cx: &mut Context<Self>) -> Self {
        let mut editor = Self::reason(theme, cx);
        editor.focus = editor.focus.tab_stop(true);
        editor.mode = Mode::PullReason;
        editor
    }
    pub(super) fn settings_field(
        theme: Theme,
        text: String,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut editor = Self::search(theme, text, cx);
        editor.mode = Mode::SettingsField(label);
        editor.focus = editor.focus.tab_stop(true);
        editor
    }
    fn bytes(&self, r: Range<usize>) -> Range<usize> {
        byte(&self.text, r.start)..byte(&self.text, r.end)
    }
    fn units(&self, i: usize) -> usize {
        self.text
            .get(..i)
            .unwrap_or_default()
            .encode_utf16()
            .count()
    }
    fn utf16(&self, r: &Range<usize>) -> Range<usize> {
        self.units(r.start)..self.units(r.end)
    }
    fn insert(&mut self, r: Option<Range<usize>>, text: &str, cx: &mut Context<Self>) -> usize {
        let range = r
            .map(|r| self.bytes(r))
            .or_else(|| self.marked.take())
            .unwrap_or_else(|| self.selection.clone());
        let start = range.start;
        if self.text.get(range.clone()).is_some() {
            if matches!(self.mode, Mode::Reason | Mode::PullReason) && text.contains(['\r', '\n']) {
                self.text
                    .replace_range(range, &text.replace(['\r', '\n'], " "));
            } else {
                self.text.replace_range(range, text);
            }
            let end = start.saturating_add(text.len());
            self.selection = end..end;
            self.marked = None;
            cx.notify();
        }
        start
    }
    fn paint_search_hints(
        &self,
        d: gpui::Div,
        t: Theme,
        focused: bool,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let Some(hint) = self.hint.filter(|_| self.text.is_empty()) else {
            return d;
        };
        d.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_between()
                .px_2()
                .gap_2()
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(rgb(t.muted))
                        .map(crate::hit!(format!(
                            "Search placeholder {}",
                            hint.placeholder
                        )))
                        .child(hint.placeholder),
                )
                .when(!focused, |row| {
                    row.child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(20.))
                            .min_w(px(20.))
                            .px(px(5.))
                            .rounded(px(4.))
                            .border_1()
                            .border_color(rgb(t.control_border()))
                            .bg(rgb(t.surface))
                            .text_size(px(11.))
                            .font_family(crate::theme::mono(cx))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(rgb(t.muted))
                            .map(crate::hit!(format!("Search shortcut {}", hint.shortcut)))
                            .child(hint.shortcut),
                    )
                }),
        )
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        if self.mode == Mode::PullReason && k.key == "enter" && self.marked.is_none() {
            cx.stop_propagation();
            w.prevent_default();
            return;
        }
        if self.marked.is_some() {
            return;
        }
        let prev = self
            .text
            .get(..self.selection.start)
            .and_then(|s| s.char_indices().next_back())
            .map_or(0, |(i, _)| i);
        let next = self
            .text
            .get(self.selection.end..)
            .and_then(|s| s.chars().next())
            .map_or(self.text.len(), |c| {
                self.selection.end.saturating_add(c.len_utf8())
            });
        match (docket_platform::shortcut(cx, k), k.key.as_str()) {
            (Some(Shortcut::SelectAll), _) => self.select_all(cx),
            (Some(Shortcut::Paste), _) => {
                if let Some(item) = docket_platform::paste_item(cx) {
                    self.paste(item, w, cx);
                }
            }
            (Some(Shortcut::Copy), _) => {
                self.copy_selection(cx);
            }
            (Some(Shortcut::Cut), _) => {
                self.cut_selection(cx);
            }
            (_, "enter") if self.mode == Mode::Multiline => {
                self.insert(None, "\n", cx);
            }
            (_, "backspace" | "delete") => {
                if self.selection.is_empty() {
                    if k.key == "delete" {
                        self.selection.end = next;
                    } else {
                        self.selection.start = prev;
                    }
                }
                self.insert(None, "", cx);
            }
            (_, "left") => self.selection = prev..prev,
            (_, "right") => self.selection = next..next,
            (_, "home") => self.selection = 0..0,
            (_, "end") => self.selection = self.text.len()..self.text.len(),
            _ => return,
        }
        cx.stop_propagation();
        w.prevent_default();
        cx.notify();
    }
}
impl EntityInputHandler for Editor {
    fn text_for_range(
        &mut self,
        r: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let r = self.bytes(r);
        *adjusted = Some(self.utf16(&r));
        self.text.get(r).map(str::to_owned)
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.utf16(&self.selection),
            reversed: false,
        })
    }
    fn set_selected_text_range(&mut self, r: Range<usize>, _: &mut Window, cx: &mut Context<Self>) {
        self.selection = self.bytes(r);
        cx.notify();
    }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.text.encode_utf16().count())
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.as_ref().map(|r| self.utf16(r))
    }
    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        cx.notify();
    }
    fn replace_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.insert(r, text, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = self.insert(r, text, cx);
        self.marked = Some(start..self.selection.end);
        if let Some(s) = selected {
            self.selection =
                start.saturating_add(byte(text, s.start))..start.saturating_add(byte(text, s.end));
        }
    }
    fn bounds_for_range(
        &mut self,
        r: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.layout.as_ref()?;
        Some(Bounds::new(
            layout.position_for_index(byte(&self.text, r.start))?,
            size(px(1.), layout.line_height()),
        ))
    }
    fn character_index_for_point(
        &mut self,
        p: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(
            self.units(
                self.layout
                    .as_ref()?
                    .index_for_position(p)
                    .unwrap_or_else(std::convert::identity),
            ),
        )
    }
}
fn style_pull_reason(field: gpui::Div, t: Theme, focused: bool, empty: bool) -> gpui::Div {
    field
        .flex()
        .items_center()
        .h(px(32.))
        .px_2()
        .py_0()
        .bg(rgb(t.chrome))
        .border_color(rgb(if focused { t.accent } else { t.muted }))
        .text_size(px(13.))
        .whitespace_nowrap()
        .when(empty, |d| {
            d.child(
                div()
                    .absolute()
                    .left_2()
                    .right_2()
                    .truncate()
                    .text_color(rgb(t.muted))
                    .child("e.g. Recheck at narrow widths"),
            )
        })
}

impl Render for Editor {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.palette(docket_platform::THEME_SOURCE.appearance(w.appearance()));
        let focus = self.focus.clone();
        let entity = cx.entity();
        let mut text = StyledText::new(format!("{} ", self.text));
        if !self.selection.is_empty() {
            text = text.with_highlights([(
                self.selection.clone(),
                gpui::HighlightStyle {
                    background_color: Some(rgb(t.border).into()),
                    ..Default::default()
                },
            )]);
        }
        let layout = text.layout().clone();
        let caret = self.selection.end;
        let focused = focus.is_focused(w) || self.snapshot_focused;
        let field = div()
            .relative()
            .track_focus(&focus)
            .on_key_down(cx.listener(Self::key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &gpui::MouseDownEvent, w, cx| {
                    s.focus.focus(w, cx);
                    if let Some(layout) = &s.layout {
                        let i = layout
                            .index_for_position(e.position)
                            .unwrap_or_else(std::convert::identity)
                            .min(s.text.len());
                        s.selection = i..i;
                    }
                    cx.notify();
                }),
            )
            .w_full()
            .map(crate::hit!("editor field"))
            .when(self.mode == Mode::Multiline, |d| d.min_h(px(52.)))
            .when(self.mode != Mode::Multiline, |d| {
                d.max_h(px(80.)).overflow_hidden()
            })
            .p_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(if focused {
                t.accent
            } else {
                t.control_border()
            }))
            .bg(rgb(t.background))
            .when(matches!(self.mode, Mode::SettingsField(_)), |d| {
                d.px_2().py_1().rounded_sm().border_0()
            })
            .cursor_text()
            .when(self.mode == Mode::PullReason, |d| {
                style_pull_reason(d, t, focused, self.text.is_empty())
            })
            .child(text);
        let field = self.paint_search_hints(field, t, focused, cx).child(
            canvas(
                |_, _, _| (),
                move |bounds, (), w, cx| {
                    let visible = bounds.intersect(&w.content_mask().bounds);
                    if !visible.is_empty() {
                        cx.default_global::<EditorSpots>()
                            .0
                            .entry(w.window_handle().window_id())
                            .or_default()
                            .push((visible, entity.clone()));
                    }
                    w.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
                    if focused && let Some(p) = layout.position_for_index(caret) {
                        w.paint_quad(gpui::fill(
                            Bounds::new(p, size(px(1.), layout.line_height())),
                            rgb(t.accent),
                        ));
                    }
                    entity.update(cx, |s, _| s.layout = Some(layout));
                },
            )
            .absolute()
            .inset_0(),
        );
        match self.mode {
            Mode::PullReason => field
                .id("pull-reason-field")
                .role(gpui::Role::TextInput)
                .aria_label("Reason (optional)")
                .into_any_element(),
            Mode::SettingsField(label) => field
                .id(&self.focus)
                .role(gpui::Role::TextInput)
                .aria_label(label)
                .map(crate::hit!(format!("Custom step field {label}")))
                .into_any_element(),
            Mode::Multiline | Mode::Search | Mode::Reason => field.into_any_element(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn appearance_preserves_machine_wells_and_plain_search_backgrounds() {
        use docket_platform::Appearance::{Dark, Light};
        let mut app = gpui::HeadlessAppContext::new(docket_platform::headless_text_system());
        let file = Theme::parse("background='#152030'\ndarker_background='#101420'");
        let machine = app.new(|cx| Editor::machine(file, String::new(), cx));
        let search = app.new(|cx| Editor::search(file, String::new(), cx));
        app.update(|cx| {
            for appearance in [None, Some(Light), Some(Dark)] {
                let t = file.resolve(appearance);
                assert_ne!(t.well, t.background);
                assert_eq!(machine.read(cx).palette(appearance).background, t.well);
                assert_eq!(search.read(cx).palette(appearance).background, t.background);
            }
            assert_eq!(search.read(cx).hint, None);
        });
    }

    #[test]
    fn native_input_replaces_unicode_and_wraps_lines() {
        let mut app = gpui::HeadlessAppContext::new(docket_platform::headless_text_system());
        let input = app.new(|cx| Editor::new(Theme::default(), cx));
        let handle = app
            .open_window(size(px(260.), px(220.)), |_, _| input.clone())
            .expect("window");
        app.update_window(handle.into(), |_, w, cx| {
            input.update(cx, |s, cx| {
                s.focus.focus(w, cx);
                s.replace_text_in_range(None, "Hi 🌳", w, cx);
                assert_eq!(
                    s.selected_text_range(false, w, cx)
                        .expect("selection")
                        .range,
                    5..5
                );
                s.replace_text_in_range(Some(3..5), "Alex\nsecond line", w, cx);
                assert_eq!(s.text, "Hi Alex\nsecond line");
            });
            w.draw(cx).clear(cx);
            let layout = input.read(cx).layout.as_ref().expect("layout");
            assert!(
                layout.position_for_index(9).expect("second").y
                    > layout.position_for_index(0).expect("first").y
            );
        })
        .expect("draw");
    }
}
