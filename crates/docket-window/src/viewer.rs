docket_fsm::machine! {
 states { Closed, Fit, Zoomed }
 events { Open, Next, Previous, Enlarge, Reduce, Reset, Pan, Close }
 effects { Load, Forward, Backward, Grow, Shrink, Center, Move, Dismiss }
 refusals { Unavailable }
 transitions {
 Closed + Open => Fit / [Load];
 Fit | Zoomed + Next => Fit / [Forward];
 Fit | Zoomed + Previous => Fit / [Backward];
 Fit | Zoomed + Enlarge => Zoomed / [Grow];
 Zoomed + Reduce => Zoomed / [Shrink];
 Fit | Zoomed + Reset => Fit / [Center];
 Zoomed + Pan => Zoomed / [Move];
 Fit | Zoomed + Close => Closed / [Dismiss];
 }
 refuse {
 Fit | Zoomed + Open => Unavailable;
 Closed + Next => Unavailable;
 Closed + Previous => Unavailable;
 Closed + Enlarge => Unavailable;
 Closed + Reduce => Unavailable;
 Closed + Reset => Unavailable;
 Closed | Fit + Pan => Unavailable;
 Closed + Close => Unavailable;
 Fit + Reduce => Unavailable;
 }
}
mod compare;
use crate::{Shell, paired, theme::Theme};
use gpui::{Div, MouseButton, Pixels, Point, Window, div, img, point, prelude::*, px, rgb};
use std::{path::PathBuf, sync::Arc};

#[derive(Clone)]
enum Gallery {
    Files(PathBuf, Arc<gpui::Image>),
    Screenshots(Vec<Arc<gpui::RenderImage>>),
}
#[derive(Clone)]
pub(super) struct Viewer {
    gallery: Gallery,
    paths: Vec<String>,
    changes: Vec<paired::Change>,
    pub(crate) grid_option: Option<String>,
    index: usize,
    zoom: u8,
    pan: Point<Pixels>,
    drag: Option<Point<Pixels>>,
    error: Option<String>,
}
fn motion(current: Pixels, previous: Pixels) -> Pixels {
    let coordinate = |p: Pixels| i32::try_from(u32::from(p)).unwrap_or(i32::MAX);
    Pixels::from(f64::from(
        coordinate(current).saturating_sub(coordinate(previous)),
    ))
}
impl Viewer {
    pub(super) fn open(root: PathBuf, paths: Vec<String>, index: usize) -> Result<Self, String> {
        let image = crate::evidence::image(&root, paths.get(index).ok_or("Missing image.")?)?;
        Self::start(Gallery::Files(root, image), paths, index)
    }
    pub(super) fn screenshots(
        images: Vec<(String, Arc<gpui::RenderImage>)>,
        url: &str,
        entries: Vec<paired::Entry>,
    ) -> Result<Self, String> {
        let index = images
            .iter()
            .position(|(name, _)| name == url)
            .ok_or("Missing screenshot.")?;
        let (paths, pictures) = images.into_iter().unzip();
        let mut viewer = Self::start(Gallery::Screenshots(pictures), paths, index)?;
        viewer.changes = paired::loaded(&viewer.paths, entries);
        Ok(viewer)
    }
    fn start(gallery: Gallery, paths: Vec<String>, index: usize) -> Result<Self, String> {
        let next = step(State::Closed, Event::Open).map_err(|e| format!("{e:?}"))?;
        if !next.effects.contains(&Effect::Load) {
            return Err("Cannot open viewer.".into());
        }
        Ok(Self {
            gallery,
            paths,
            changes: Vec::new(),
            grid_option: None,
            index,
            zoom: 1,
            pan: Point::default(),
            drag: None,
            error: None,
        })
    }
    pub(super) fn path(&self) -> Option<&str> {
        self.paths.get(self.index).map(String::as_str)
    }
    fn reset(&mut self) {
        self.zoom = 1;
        self.drag = None;
        self.pan = Point::default();
    }
    fn change(&mut self, index: usize) -> Result<(), String> {
        let name = self.paths.get(index).ok_or("Missing image.")?;
        if let Gallery::Files(root, image) = &mut self.gallery {
            *image = crate::evidence::image(root, name)?;
        }
        self.index = index;
        self.reset();
        Ok(())
    }
}
impl Shell {
    pub(super) fn decision_image(&self) -> bool {
        self.desk.image_question.is_some()
            || self
                .viewer
                .as_ref()
                .is_some_and(|v| matches!(v.gallery, Gallery::Screenshots(_)))
    }
    pub(super) fn viewer_event(
        &mut self,
        event: Event,
        position: Option<Point<Pixels>>,
    ) -> Result<(), String> {
        let Some(v) = &mut self.viewer else {
            return Err("No image is open.".into());
        };
        let state = if v.zoom == 1 {
            State::Fit
        } else {
            State::Zoomed
        };
        let event = if event == Event::Reduce && v.zoom <= 2 {
            Event::Reset
        } else {
            event
        };
        let next = step(state, event).map_err(|e| format!("{e:?}"))?;
        v.error = None;
        for effect in next.effects {
            match effect {
                Effect::Forward | Effect::Backward => {
                    let index = v.destination(self.screenshot_mode, *effect == Effect::Forward);
                    if let Err(e) = v.change(index) {
                        v.error = Some(e.clone());
                        return Err(e);
                    }
                }
                Effect::Dismiss => {
                    self.viewer = None;
                    self.desk.image_question = None;
                    return Ok(());
                }
                Effect::Grow => v.zoom = v.zoom.saturating_add(1).min(8),
                Effect::Shrink => {
                    v.zoom = v.zoom.saturating_sub(1);
                    v.pan = Point::default();
                }
                Effect::Center => v.reset(),
                Effect::Move => {
                    if let Some(p) = position
                        && let Some(last) = v.drag.replace(p)
                    {
                        v.pan = point(
                            [v.pan.x, motion(p.x, last.x)].into_iter().sum(),
                            [v.pan.y, motion(p.y, last.y)].into_iter().sum(),
                        );
                    }
                }
                Effect::Load => return Err("Already open.".into()),
            }
        }
        Ok(())
    }
    fn viewer_input(&mut self, event: Event, cx: &mut Context<Self>) {
        drop(self.viewer_event(event, None));
        cx.stop_propagation();
        cx.notify();
    }
    fn viewer_toolbar(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let v = self.viewer.as_ref()?;
        let button = |id: &'static str, label: &str, event| {
            t.compact_button(id, label.into(), false)
                .flex_none()
                .on_click(cx.listener(move |s, _, _, cx| s.viewer_input(event, cx)))
        };
        let path = v.path()?;
        let (options, name) = self.design_toolbar(path, t, cx).unzip();
        if self.showing_pairs() || v.grid_option.is_some() && !v.changes.is_empty() {
            return self.change_toolbar(v, options, t, cx);
        }
        let caption = format!(
            "{} of {}   ·   {}",
            v.index.saturating_add(1),
            v.paths.len(),
            name.as_deref().unwrap_or(path)
        );
        let narrow = self.size.width < px(860.) || self.split_visible();
        // Narrow: the mode switch shares the caption line, so the controls keep one row.
        let switch = self.mode_switch(v, t, cx);
        let (above, inline) = if narrow {
            (switch, None)
        } else {
            (None, switch)
        };
        let bar = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_2()
            .p_2()
            .bg(rgb(t.chrome))
            .text_size(px(11.5))
            .text_color(rgb(t.muted))
            .children(options)
            .when(narrow, |bar| {
                let text = div().flex_1().min_w_0().px_2().py_1();
                let line = div().w_full().flex().items_center().gap_1();
                bar.gap_1()
                    .child(line.child(text.child(caption.clone())).children(above))
            })
            .children(inline)
            .child(button(
                "prev-image",
                if narrow { "←" } else { "Previous" },
                Event::Previous,
            ))
            .child(button(
                "next-image",
                if narrow { "→" } else { "Next" },
                Event::Next,
            ))
            .when(!narrow, |bar| {
                bar.child(div().flex_1().min_w_0().truncate().child(caption))
            })
            .child(button("smaller", "−", Event::Reduce))
            .child(button("fit", "Fit", Event::Reset))
            .child(button("larger", "+", Event::Enlarge))
            .child(
                t.compact_button(
                    "external",
                    match v.gallery {
                        Gallery::Files(..) => "Open in image viewer",
                        Gallery::Screenshots(_) => "Open in browser",
                    }
                    .into(),
                    false,
                )
                .on_click(cx.listener(|s, _, _, cx| {
                    if let Some(viewer) = &s.viewer
                        && let Some(path) = viewer.path()
                    {
                        let target = match &viewer.gallery {
                            Gallery::Files(root, _) => crate::evidence::desktop_image(root, path),
                            Gallery::Screenshots(_) => Ok(PathBuf::from(path)),
                        };
                        match target {
                            Ok(path) => s.evidence.external(path),
                            Err(e) => {
                                if let Some(v) = &mut s.viewer {
                                    v.error = Some(e);
                                }
                            }
                        }
                    }
                    s.evidence.launch(cx);
                    cx.notify();
                })),
            )
            .child(button("dismiss", "Close", Event::Close));
        Some(bar)
    }
    fn image_area(
        v: &Viewer,
        index: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let bounds = gpui::ScrollHandle::default();
        let (picture, dimensions) = match &v.gallery {
            Gallery::Files(_, image) => (
                img(Arc::clone(image)),
                Arc::clone(image)
                    .use_render_image(w, cx)
                    .map(|image| image.size(0)),
            ),
            Gallery::Screenshots(images) => {
                let Some(image) = images.get(index) else {
                    return div().id("missing").child("Missing screenshot.");
                };
                (img(Arc::clone(image)), Some(image.size(0)))
            }
        };
        let scale = gpui::relative(f32::from(v.zoom));
        let picture = picture
            .flex_none()
            .w(scale)
            .h(scale)
            .relative()
            .left(v.pan.x)
            .top(v.pan.y)
            .with_fallback(|| div().child("Cannot display this image.").into_any_element());
        div()
            .id(("viewer-image", index))
            .track_scroll(&bounds)
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .on_scroll(cx.listener(|s, e: &gpui::ScrollEvent, _, cx| {
                let dy = e.delta.pixel_delta(px(20.)).y;
                if dy != px(0.) {
                    s.viewer_input(
                        if dy > px(0.) {
                            Event::Enlarge
                        } else {
                            Event::Reduce
                        },
                        cx,
                    );
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if let Some(size) = dimensions
                        && let Some(area) = bounds.bounds_for_item(0)
                        && !gpui::ObjectFit::Contain
                            .get_bounds(area, size)
                            .contains(&e.position)
                    {
                        s.viewer_input(Event::Close, cx);
                        return;
                    }
                    if let Some(v) = &mut s.viewer
                        && v.zoom > 1
                    {
                        v.drag = Some(e.position);
                    }
                }),
            )
            .on_mouse_move(cx.listener(|s, e: &gpui::MouseMoveEvent, _, cx| {
                if e.pressed_button == Some(MouseButton::Left)
                    && s.viewer.as_ref().is_some_and(|v| v.drag.is_some())
                {
                    drop(s.viewer_event(Event::Pan, Some(e.position)));
                    cx.notify();
                }
            }))
            .child(picture)
    }
    pub(super) fn modal(&self, t: Theme, w: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let v = self.viewer.as_ref()?;
        // Focus once on open, not on every redraw of the other pane's editor.
        let focus = w
            .use_state(cx, |window, cx| {
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                focus
            })
            .read(cx)
            .clone();
        let bar = self.viewer_toolbar(t, cx)?;
        let comparisons = self.showing_pairs() || v.grid_option.is_some() && !v.changes.is_empty();
        let canvas = if comparisons {
            self.change_canvas(v, t, w, cx)?.into_any_element()
        } else {
            Self::image_area(v, v.index, w, cx).into_any_element()
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .flex_col()
                .bg(rgb(t.background))
                .track_focus(&focus)
                .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
                    let event = match e.keystroke.key.as_str() {
                        "escape" => Event::Close,
                        "left" if !e.keystroke.modifiers.alt => Event::Previous,
                        "right" if !e.keystroke.modifiers.alt => Event::Next,
                        "+" | "=" => Event::Enlarge,
                        "-" => Event::Reduce,
                        _ => return,
                    };
                    s.viewer_input(event, cx);
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|s, _, _, _| {
                        if let Some(v) = &mut s.viewer {
                            v.drag = None;
                        }
                    }),
                )
                .child(bar)
                .when_some(v.error.clone(), |d, error| {
                    d.child(div().px_2().text_color(rgb(t.colors[2])).child(error))
                })
                .when(
                    matches!(v.gallery, Gallery::Screenshots(_)) && v.changes.is_empty(),
                    |bar| {
                        let reason = "No complete Before / After rows. Showing single screenshots.";
                        bar.child(div().px_3().map(crate::hit!(reason)).child(reason))
                    },
                )
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .when(comparisons, Styled::p_3)
                        .when(!comparisons, Styled::p_6)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|s, _, _, cx| s.viewer_input(Event::Close, cx)),
                        )
                        .child(canvas),
                )
                .when(comparisons, |modal| {
                    modal.child(
                        div()
                            .flex()
                            .justify_between()
                            .px_3()
                            .pb_2()
                            .text_sm()
                            .child("← →   Previous / next change")
                            .child("Esc   Close"),
                    )
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_images_resets_zoom_and_close_disables_controls() {
        for row in TABLE {
            for &from in row.from {
                let result = step(from, row.event);
                if from == State::Closed {
                    assert_eq!(result.is_ok(), row.event == Event::Open);
                } else if matches!(row.event, Event::Next | Event::Previous) {
                    assert_eq!(result.expect("image").to, State::Fit);
                } else if row.event == Event::Close {
                    assert_eq!(result.expect("close").to, State::Closed);
                } else if row.event == Event::Pan {
                    assert_eq!(result.is_ok(), from == State::Zoomed);
                }
            }
        }
    }
}
