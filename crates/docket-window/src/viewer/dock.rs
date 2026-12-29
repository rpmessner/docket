use super::{Event, Gallery, Shell, Theme, Viewer};
use crate::{
    kit::{self, State},
    theme::Icon,
};
use gpui::{Div, ElementId, Role, Stateful, Toggled, div, prelude::*, px, rgb};

// Viewer arrows navigate the gallery even with focus on a segment. Use the
// Rail face without choice's left/right focus traversal.
pub(crate) fn segment(
    t: Theme,
    id: impl Into<ElementId>,
    label: String,
    on: bool,
) -> Stateful<Div> {
    kit::control(t, id, label, kit::Kind::Sort, t.accent, on.into())
        .role(Role::RadioButton)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .max_w_full()
        .min_w_0()
        .truncate()
}
impl Viewer {
    pub(super) fn pair_reason(&self) -> Option<&'static str> {
        if !matches!(
            self.gallery,
            Gallery::Screenshots { .. } | Gallery::Stream(_)
        ) {
            None
        } else if self.changes.is_empty() {
            Some("No complete Before / After rows. Showing single pictures.")
        } else if self.after_only() {
            Some("After only · No Before for this change.")
        } else {
            None
        }
    }
    pub(super) fn external_button(
        &self,
        index: usize,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Option<kit::Tool> {
        let name = match self.gallery {
            Gallery::Defect(_) => return None,
            Gallery::Files(..)
            | Gallery::Screenshots {
                local_root: Some(_),
                ..
            }
            | Gallery::Stream(Some(_)) => "Open in image viewer",
            Gallery::Screenshots {
                local_root: None, ..
            }
            | Gallery::Stream(None) => "Open in browser",
        };
        Some(kit::icon_button(
            t,
            ("original", index),
            name,
            Icon::ExternalLink,
            32.,
            State::Rest,
            cx.listener(move |s, _, _, cx| {
                let Some(v) = &mut s.viewer else { return };
                let Some(path) = v.paths.get(index) else {
                    return;
                };
                let target = match &v.gallery {
                    Gallery::Defect(_) => return,
                    Gallery::Files(root, _)
                    | Gallery::Screenshots {
                        local_root: Some(root),
                        ..
                    }
                    | Gallery::Stream(Some(root)) => crate::evidence::desktop_image(root, path),
                    Gallery::Screenshots {
                        local_root: None, ..
                    }
                    | Gallery::Stream(None) => Ok(path.into()),
                };
                match target {
                    Ok(path) => {
                        s.evidence.external(path);
                        s.evidence.launch(cx);
                    }
                    Err(error) => v.error = Some(error),
                }
                cx.notify();
            }),
        ))
    }
    fn page(&self, comparisons: bool, name: Option<String>) -> Option<(usize, usize, String)> {
        if !comparisons {
            let path = self.path()?;
            let caption = match name {
                Some(name) if self.is_local() && !name.is_empty() && name != path => {
                    format!("{name} · {path}")
                }
                Some(name) => name,
                None => path.to_owned(),
            };
            return Some((self.index, self.paths.len(), caption));
        }
        let (i, c) = self.current()?;
        let mut caption = if c.after.is_none() {
            "No matching picture. Showing this image alone.".into()
        } else if let Some(name) = name {
            name
        } else if c.after == Some(c.first) {
            if c.caption.is_empty() {
                "New".into()
            } else {
                format!("New · {}", c.caption)
            }
        } else {
            c.caption.clone()
        };
        if self.is_local()
            && let Some(path) = c
                .after
                .and_then(|idx| self.paths.get(idx))
                .or_else(|| self.paths.get(c.first))
            && !caption.contains(path.as_str())
        {
            caption = if caption.is_empty() {
                path.clone()
            } else {
                format!("{caption} · {path}")
            };
        }
        Some((i, self.changes.len(), caption))
    }
    fn tools(&self, count: String, comparisons: bool, t: Theme, cx: &Context<Shell>) -> Div {
        let tool = |name: &'static str, icon, event| {
            let state = if (event == Event::Reduce && self.zoom == 1)
                || (event == Event::Enlarge && self.zoom == 8)
            {
                State::Disabled
            } else {
                State::from(event == Event::Reset && self.zoom == 1)
            };
            let button = kit::icon_button(
                t,
                name,
                name,
                icon,
                32.,
                state,
                cx.listener(move |s, _, w, cx| s.viewer_input(event, w, cx)),
            );
            div()
                .flex_none()
                .id(gpui::SharedString::from(format!("viewer-{name}")))
                .when(state == State::Disabled, |d| {
                    d.tooltip(move |_, cx| {
                        cx.new(|_| crate::connection::Tip(name.into(), t)).into()
                    })
                })
                .child(button)
        };
        let row = || div().flex().flex_none().items_center().gap_1();
        let pages = row()
            .when(self.comparison.is_none(), |d| {
                d.child(tool("Previous", Icon::Left, Event::Previous))
            })
            .child(
                div()
                    .map(crate::hit!(count.clone()))
                    .px_1()
                    .text_color(rgb(t.foreground))
                    .child(count),
            )
            .when(self.comparison.is_none(), |d| {
                d.child(tool("Next", Icon::Right, Event::Next))
            });
        let zoom = row()
            .child(tool("Zoom out", Icon::Minus, Event::Reduce))
            .child(tool("Fit", Icon::Scan, Event::Reset))
            .child(tool("Zoom in", Icon::Plus, Event::Enlarge));
        let end = row()
            .when(!comparisons, |d| {
                d.children(self.external_button(self.index, t, cx))
            })
            .child(tool("Close", Icon::Error, Event::Close));
        row()
            .max_w_full()
            .justify_center()
            .gap_3()
            .flex_wrap()
            .child(pages)
            .child(
                row()
                    .gap_3()
                    .child(zoom)
                    .child(div().w(px(1.)).h(px(20.)).bg(rgb(t.border)))
                    .child(end),
            )
    }
}
impl Shell {
    pub(super) fn viewer_dock(
        &self,
        v: &Viewer,
        comparisons: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let (options, name) = self.design_toolbar(v.path()?, t, cx).unzip();
        let (index, total, caption) = v.page(comparisons, name)?;
        let (index, total) = v.comparison.unwrap_or((index, total));
        let count = format!("{} of {total}", index.saturating_add(1));
        let controls = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_wrap()
            .w_full()
            .gap_3()
            .children(self.mode_switch(v, t, cx))
            .when(comparisons && v.comparison.is_none(), |d| {
                d.children(Self::side_switch(v, t, cx))
            })
            .child(v.tools(count, comparisons, t, cx));
        Some(
            div()
                .map(crate::hit!("viewer dock"))
                .flex()
                .flex_col()
                .flex_none()
                .items_center()
                .rounded(px(10.))
                .mx_3()
                .mb_2()
                .border_1()
                .border_color(rgb(t.border))
                .bg(rgb(t.chrome))
                .text_size(px(13.))
                .gap_2()
                .p_2()
                .children(options)
                .when(!caption.is_empty(), |d| {
                    if v.is_local() {
                        d.child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_wrap()
                                .gap_2()
                                .max_w_full()
                                .child(crate::local_evidence_pill(t))
                                .child(
                                    div()
                                        .map(crate::hit!("viewer caption"))
                                        .min_w_0()
                                        .truncate()
                                        .text_color(rgb(t.muted))
                                        .child(caption),
                                ),
                        )
                    } else {
                        d.child(
                            div()
                                .map(crate::hit!("viewer caption"))
                                .w_full()
                                .truncate()
                                .text_center()
                                .text_color(rgb(t.muted))
                                .child(caption),
                        )
                    }
                })
                .child(controls)
                .when_some(v.pair_reason(), |d, reason| {
                    d.child(
                        div()
                            .max_w_full()
                            .text_center()
                            .text_xs()
                            .text_color(rgb(t.muted))
                            .map(crate::hit!(reason))
                            .when(v.after_only(), |line| line.map(crate::hit!("After only")))
                            .child(reason),
                    )
                }),
        )
    }
}
