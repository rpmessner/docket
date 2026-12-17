use crate::theme::Theme;
use docket_platform::Shortcut;
use gpui::{
    Bounds, ElementInputHandler, EntityInputHandler, FocusHandle, KeyDownEvent, MouseButton,
    Pixels, Point, StyledText, TextLayout, UTF16Selection, Window, canvas, div, prelude::*, px,
    rgb, size,
};
use std::ops::Range;

pub(super) struct Editor {
    pub(super) focus: FocusHandle,
    search: bool,
    reason: bool,
    pub text: String,
    selection: Range<usize>,
    marked: Option<Range<usize>>,
    layout: Option<TextLayout>,
    theme: Theme,
    background: Background,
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
            search: false,
            reason: false,
            text: String::new(),
            selection: 0..0,
            marked: None,
            layout: None,
            theme,
            background: Background::Plain,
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
            search: true,
            selection: text.len()..text.len(),
            text,
            ..Self::new(theme, cx)
        }
    }
    pub(super) fn machine(theme: Theme, text: String, cx: &mut Context<Self>) -> Self {
        Self {
            background: Background::Well,
            ..Self::search(theme, text, cx)
        }
    }
    fn palette(&self, appearance: Option<docket_platform::Appearance>) -> Theme {
        let mut theme = self.theme.resolve(appearance);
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
            reason: true,
            ..Self::search(theme, text, cx)
        }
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
            if self.reason && text.contains(['\r', '\n']) {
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
    fn edit_shortcut(
        &mut self,
        shortcut: Shortcut,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.marked.is_some() {
            return false;
        }
        match shortcut {
            Shortcut::SelectAll => self.selection = 0..self.text.len(),
            Shortcut::Paste => {
                if let Some(item) = docket_platform::paste_item(cx) {
                    self.paste(item, w, cx);
                }
            }
            action @ (Shortcut::Copy | Shortcut::Cut) => {
                if let Some(s) = self
                    .text
                    .get(self.selection.clone())
                    .filter(|s| !s.is_empty())
                {
                    docket_platform::copy_text(cx, s);
                    if action == Shortcut::Cut {
                        self.insert(None, "", cx);
                    }
                }
            }
            Shortcut::History(_)
            | Shortcut::Close
            | Shortcut::Quit
            | Shortcut::Hide
            | Shortcut::Minimize => return false,
        }
        w.prevent_default();
        cx.notify();
        true
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.marked.is_some() {
            return;
        }
        let k = &e.keystroke;
        if let Some(shortcut) = docket_platform::shortcut(cx, k)
            && self.edit_shortcut(shortcut, w, cx)
        {
            cx.stop_propagation();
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
        match k.key.as_str() {
            "enter" if !self.search => {
                self.insert(None, "\n", cx);
            }
            "backspace" | "delete" => {
                if self.selection.is_empty() {
                    if k.key == "delete" {
                        self.selection.end = next;
                    } else {
                        self.selection.start = prev;
                    }
                }
                self.insert(None, "", cx);
            }
            "left" => self.selection = prev..prev,
            "right" => self.selection = next..next,
            "home" => self.selection = 0..0,
            "end" => self.selection = self.text.len()..self.text.len(),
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
        div()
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
            .when(!self.search, |d| d.min_h(px(52.)))
            .when(self.search, |d| d.max_h(px(80.)).overflow_hidden())
            .p_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(if focus.is_focused(w) {
                t.accent
            } else {
                t.border
            }))
            .bg(rgb(t.background))
            .cursor_text()
            .child(text)
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), w, cx| {
                        w.handle_input(
                            &focus,
                            ElementInputHandler::new(bounds, entity.clone()),
                            cx,
                        );
                        if focus.is_focused(w)
                            && let Some(p) = layout.position_for_index(caret)
                        {
                            w.paint_quad(gpui::fill(
                                Bounds::new(p, size(px(1.), layout.line_height())),
                                rgb(t.accent),
                            ));
                        }
                        entity.update(cx, |s, _| s.layout = Some(layout));
                    },
                )
                .absolute()
                .size_full(),
            )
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
