//! Controls for one focused epic. The map has its own filter bar.
use super::*;
use crate::{
    connection::Tip,
    kit::{self, Kind, State},
    theme::Icon,
};
mod jump;

pub(super) use jump::Jump;

fn counts(t: Theme, d: &Diagram, shell: &Shell) -> Div {
    let mut chips = div()
        .flex()
        .min_w_0()
        .flex_wrap()
        .items_center()
        .gap_2()
        .text_xs();
    let mut tally = std::collections::BTreeMap::<_, usize>::new();
    for card in &d.cards {
        let count = tally.entry(shell.graph_status(card).status).or_default();
        *count = count.saturating_add(1);
    }
    let saved = shell.saved_columns_view();
    for (state, label) in status_order(saved) {
        let count = tally.get(&state).copied().unwrap_or_default();
        if !saved && count == 0 && state.0.is_none() {
            continue;
        }
        let text = format!("{label} {}", Theme::count_bracket(count));
        let chip = if count > 0 {
            t.pill(state.emphasis(t))
        } else {
            div().flex().items_center().text_color(rgb(t.muted))
        };
        let chip = chip
            .text_xs()
            .px_1()
            .gap(px(4.))
            .id(label)
            .aria_label(text.clone())
            .child(
                state
                    .mark(t, 11.)
                    .when(count == 0, |mark| mark.opacity(0.65)),
            )
            .child(count.to_string())
            .map(crate::hit!(format!("Graph count {label}")))
            .map(crate::hit!(format!("Graph count {text}")));
        chips = chips.child(chip.tooltip(move |_, cx| cx.new(|_| Tip(text.clone(), t)).into()));
    }
    chips
}

// Shape in the actual flex slot. Break on a word unless even the first
// word (often a ticket number) is wider than the space available.
fn heading(text: String, copy: Option<gpui::FocusHandle>) -> impl IntoElement {
    canvas(
        move |bounds, w, cx| {
            let style = w.text_style();
            let shape = |s: &str| {
                w.text_system().shape_line(
                    s.to_owned().into(),
                    style.font_size.to_pixels(w.rem_size()),
                    &[style.to_run(s.len())],
                    None,
                )
            };
            let line = shape(&text);
            let reveal = copy
                .is_some_and(|f| f.contains_focused(w, cx) || bounds.contains(&w.mouse_position()));
            let width = if reveal {
                pixels(i64::from(u32::from(bounds.size.width).saturating_sub(24)))
            } else {
                bounds.size.width
            };
            let title = if line.width <= width {
                text
            } else {
                let budget = u32::from(width).saturating_sub(u32::from(shape("…").width.ceil()));
                let end = line
                    .index_for_x(pixels(i64::from(budget)))
                    .unwrap_or_default();
                let prefix = text.get(..end).unwrap_or_default();
                let words = if text
                    .get(end..)
                    .is_some_and(|s| s.starts_with(char::is_whitespace))
                {
                    prefix
                } else {
                    prefix
                        .rsplit_once(char::is_whitespace)
                        .map_or(prefix, |(words, _)| words)
                };
                format!("{}…", words.trim_end())
            };
            #[cfg(test)]
            debug_assert!(
                shape(&title).width <= width || width < shape("…").width,
                "{title} {width:?}"
            );
            let mut element = div()
                .w(width)
                .truncate()
                .map(crate::hit!(format!("Graph text {title}")))
                .child(title)
                .into_any_element();
            element.prepaint_as_root(
                bounds.origin,
                bounds.size.map(gpui::AvailableSpace::Definite),
                w,
                cx,
            );
            element
        },
        |_, mut element, w, cx| element.paint(w, cx),
    )
    .flex_1()
    .min_w_0()
    .h(px(20.))
}

#[derive(IntoElement)]
struct Title {
    text: String,
    copy: Option<String>,
    theme: Theme,
}

impl RenderOnce for Title {
    fn render(self, w: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let Self {
            text,
            copy,
            theme: t,
        } = self;
        let focus = w
            .use_keyed_state("graph-heading", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        div()
            .id("graph-title")
            .map(crate::hit!("Graph title"))
            .group("card-number")
            .flex()
            .items_center()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .text_size(px(12.5))
            .font_weight(gpui::FontWeight::MEDIUM)
            .track_focus(&focus)
            .child(heading(text.clone(), copy.as_ref().map(|_| focus)))
            .when_some(copy, |row, id| {
                row.child(
                    div()
                        .absolute()
                        .right_0()
                        .child(crate::number::breadcrumb_copy(&id, t)),
                )
            })
            .tooltip(move |_, cx| cx.new(|_| Tip(text.clone(), t)).into())
    }
}

impl Viewport {
    fn tool(
        &self,
        t: Theme,
        event: Nav,
        label: &'static str,
        icon: Icon,
        width: f32,
        cx: &Context<Shell>,
    ) -> impl IntoElement + use<> {
        let enabled = self.tool_enabled(event);
        let state = if enabled {
            State::Rest
        } else {
            State::Disabled
        };
        div()
            .id(label)
            .flex_none()
            .when(!enabled, |d| {
                d.tooltip(move |_, cx| cx.new(|_| Tip(label.into(), t)).into())
            })
            .child(kit::icon_button(
                t,
                label,
                label,
                icon,
                width,
                state,
                cx.listener(move |s, _, w, cx| {
                    s.navigate(event, cx);
                    // A disabled Rail tool leaves the tab order. Keep graph shortcuts live.
                    if !s.graph.tool_enabled(event)
                        && let Some(root) = &s.graph.root_focus
                    {
                        root.focus(w, cx);
                    }
                }),
            ))
    }

    fn tool_enabled(&self, event: Nav) -> bool {
        self.available(event, None)
            && (event != Nav::ZoomIn || self.camera().percent < Camera::MAX)
            && (event != Nav::ZoomOut || self.camera().percent > Camera::MIN)
    }

    pub(crate) fn zoom_controls(&self, t: Theme, cx: &Context<Shell>) -> Option<Div> {
        if !self.tool_enabled(Nav::Reset) {
            return None;
        }
        let fit = kit::secondary(t, "reset-graph", "Fit".into(), State::Rest)
            .w(px(38.))
            .px_1()
            .tooltip(move |_, cx| cx.new(|_| Tip("Fit".into(), t)).into())
            .on_click(cx.listener(|s, _, _, cx| s.navigate(Nav::Reset, cx)));
        let zoom_percent = format!("{}%", self.camera().percent);
        Some(
            kit::group(t)
                .flex_none()
                .map(crate::hit!("Graph zoom"))
                .child(self.tool(t, Nav::ZoomOut, "Zoom out", Icon::ZoomOut, 32., cx))
                .child(
                    div()
                        .flex_none()
                        .w(px(37.))
                        .text_center()
                        .text_xs()
                        .text_color(rgb(t.foreground))
                        .map(crate::hit!(zoom_percent.clone()))
                        .child(zoom_percent),
                )
                .child(self.tool(t, Nav::ZoomIn, "Zoom in", Icon::ZoomIn, 32., cx))
                .child(fit),
        )
    }

    pub(super) fn focus_bar(
        &self,
        t: Theme,
        d: &Diagram,
        shell: &Shell,
        cx: &Context<Shell>,
    ) -> Div {
        let width = shell.ticket_width();
        let map = kit::control(
            t,
            "epic-map-return",
            "Epic map".into(),
            Kind::Link,
            t.accent,
            State::Rest,
        )
        .px_2()
        .tooltip(move |_, cx| cx.new(|_| Tip("Epic map".into(), t)).into())
        .on_click(cx.listener(|s, _, _, cx| {
            drop(s.epic_map(None, None));
            cx.notify();
        }));
        let tight = width < 630;
        let arrow = if tight { 32. } else { 40. };
        let nav = kit::group(t)
            .flex_none()
            .relative()
            .map(crate::hit!("Graph navigation"))
            .child(self.tool(t, Nav::Previous, "Previous epic", Icon::Left, arrow, cx))
            .child(self.trigger(t, d, cx))
            .child(self.tool(t, Nav::Next, "Next epic", Icon::Right, arrow, cx))
            .children(self.menu(t, d, width, shell, cx));
        let selected = d
            .cards
            .iter()
            .find(|c| self.selected.as_ref() == Some(&c.id));
        let title = Title {
            text: selected.map_or_else(|| d.title.clone(), |c| format!("{} · {}", c.id, c.title)),
            copy: selected.is_none().then(|| d.id.clone()),
            theme: t,
        };
        let path = div()
            .flex()
            .items_center()
            .gap_2()
            .flex_1()
            .min_w_0()
            .when(tight, Styled::gap_1)
            .child(map)
            .child(Icon::Right.draw(14., t.muted))
            .child(title);
        let row = || {
            div()
                .flex()
                .items_center()
                .px_4()
                .whitespace_nowrap()
                .when(width < 660, |row| row.px(px(9.)))
        };
        div()
            .flex()
            .flex_col()
            .border_b_1()
            .border_color(rgb(t.border))
            .mb_1()
            .child(row().gap_2().pt(px(6.)).child(path).child(nav))
            .child(
                row()
                    .gap_3()
                    .py(px(6.))
                    .when(tight, Styled::px_2)
                    .child(counts(t, d, shell).map(crate::hit!("Graph counts"))),
            )
    }
}
