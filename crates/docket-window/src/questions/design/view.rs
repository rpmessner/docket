use super::{Picture, Review, State};
mod grid;
use crate::{Shell, theme::Theme};
use docket_core::question::Question;
use docket_wire::Response;
use gpui::{Div, MouseButton, ObjectFit, div, img, prelude::*, px, rgb};
use std::sync::Arc;

fn image_label(count: usize, failed: usize) -> String {
    if failed == count {
        "Retry images".into()
    } else if failed > 0 {
        format!("View {} of {count} images", count.saturating_sub(failed))
    } else if count == 1 {
        "View 1 image".into()
    } else {
        format!("View {count} images")
    }
}

fn row() -> Div {
    div().flex().items_center().gap_2().min_w_0()
}
fn stack() -> Div {
    div().flex().flex_col().gap_1().min_w_0()
}

impl Picture {
    fn file(&self) -> &str {
        self.url
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .trim_end_matches("?raw=true")
    }
    fn labelled(&self, label: &str) -> bool {
        self.file()
            .rsplit_once('.')
            .is_some_and(|(stem, _)| stem.rsplit(['-', '_']).next() == Some(label))
    }

    fn tile_frame(tight: bool) -> Div {
        div()
            .flex_1()
            .min_w_0()
            .h(px(if tight { 40. } else { 50. }))
            .rounded(px(7.))
            .overflow_hidden()
    }

    fn preview_click(
        &self,
        cx: &Context<Shell>,
    ) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
        let url = self.url.clone();
        let source = self.source.clone();
        cx.listener(move |s, _, _, cx| {
            if let Some(source) = &source {
                s.open_far_image(source, Some(&url));
            } else {
                s.show_design(Some(&url));
            }
            cx.notify();
        })
    }

    fn tile(&self, index: usize, tight: bool, t: Theme, cx: &Context<Shell>) -> Div {
        let tile = Self::tile_frame(tight).bg(rgb(t.well));
        match &self.result {
            Some(Ok(image)) => tile.child(
                div()
                    .id(("preview", index))
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(t.wash(t.accent, 15))))
                    .map(crate::hit!(format!("{}/{}", self.change, self.file())))
                    .child(
                        img(Arc::clone(image))
                            .w_full()
                            .h(px(if tight { 38. } else { 48. }))
                            .max_h(px(if tight { 38. } else { 48. }))
                            .object_fit(ObjectFit::Contain),
                    )
                    .on_click(self.preview_click(cx)),
            ),
            Some(Err(_)) => tile
                .p_1()
                .text_xs()
                .map(crate::hit!("Image unavailable"))
                .bg(rgb(t.wash(t.colors[2], 9)))
                .text_color(rgb(t.colors[2]))
                .child("Image unavailable"),
            None => tile
                .relative()
                .child(super::images::prioritize(Arc::clone(&self.visible)))
                .p_1()
                .text_xs()
                .text_color(rgb(t.colors[0]))
                .map(crate::hit!("Loading proposal"))
                .child("Loading proposal"),
        }
    }
}

impl Shell {
    pub(in crate::questions) fn design_card(
        &self,
        q: &Question,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Div, usize, bool) {
        let id = &q.header.id;
        let expanded = self.expanded(id);
        let cached = self.inbox.design.as_ref().filter(|r| &r.card == q);
        let initial;
        let review = match cached {
            Some(review) => review,
            None => match Review::new(q) {
                Ok(review) => {
                    initial = review;
                    &initial
                }
                Err(reason) => {
                    return (
                        stack()
                            .text_color(rgb(t.colors[2]))
                            .child(format!("Cannot review design: {reason}.")),
                        q.evidence.len(),
                        true,
                    );
                }
            },
        };
        (
            self.review_body(review, expanded, t, cx),
            review.pictures.len(),
            expanded,
        )
    }

    pub(in crate::questions) fn design_desk(
        &self,
        q: &Question,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Div, usize, Option<gpui::Stateful<Div>>) {
        use crate::kit;
        let id = &q.header.id;
        let initial;
        let review = if let Some(review) = self.inbox.design.as_ref().filter(|r| &r.card == q) {
            review
        } else if let Ok(review) = Review::new(q) {
            initial = review;
            &initial
        } else {
            let (error, count, _) = self.design_card(q, t, cx);
            return (error, count, None);
        };
        let count = review.pictures.len();
        let Some(pick) = review.desk_option() else {
            return (div(), count, None);
        };
        let body = Self::desk_comparisons(review, pick, t, cx);
        let options = q.header.options.iter().enumerate().map(|(n, option)| {
            let selected = option == pick;
            let id = id.clone();
            let key = option.clone();
            let choose = move |s: &mut Shell, cx: &mut Context<Shell>| {
                if s.desk_question_reader(&id)
                    && let Some(r) = &mut s.inbox.design
                    && r.card.header.id == id
                    && r.card.header.options.contains(&key)
                {
                    r.desk_pick = Some(key.clone());
                    cx.notify();
                }
            };
            let click = choose.clone();
            kit::control(
                t,
                ("desk-design-option", n),
                option.clone(),
                kit::Kind::Sort,
                t.accent,
                selected.into(),
            )
            .h(px(34.))
            .w_full()
            .justify_start()
            .aria_selected(selected)
            .on_click(cx.listener(move |s, _, _, cx| click(s, cx)))
            .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                if !e.is_held && matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    choose(s, cx);
                    cx.stop_propagation();
                }
            }))
        });
        (
            body.child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Your pick"),
            )
            .children(options),
            count,
            Some(self.desk_pick_button(review, pick, t, cx)),
        )
    }

    fn desk_pick_button(
        &self,
        review: &Review,
        pick: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        use crate::kit;
        let q = &review.card;
        let ready = review.can_pick(q, pick);
        let confirm = kit::primary(
            t,
            "desk-confirm-pick",
            "Confirm pick".into(),
            if ready {
                kit::State::Rest
            } else {
                kit::State::Disabled
            },
        );
        if !ready {
            return confirm;
        }
        let pick = pick.to_owned();
        let painted = q.clone();
        let action = self.reply_to(&q.header.id);
        let submit = move |s: &mut Shell, cx: &mut Context<Shell>| {
            if s.desk_question_reader(&painted.header.id)
                && s.question(&painted.header.id) == Some(&painted)
                && s.inbox
                    .design
                    .as_ref()
                    .is_some_and(|r| r.desk_option() == Some(&pick))
            {
                action(s, Response::Pick(vec![pick.clone()]), cx);
            }
        };
        let click = submit.clone();
        confirm
            .on_click(cx.listener(move |s, _, _, cx| click(s, cx)))
            .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                if !e.is_held && matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    submit(s, cx);
                    cx.stop_propagation();
                }
            }))
    }

    fn desk_comparisons(review: &Review, pick: &str, t: Theme, cx: &Context<Self>) -> Div {
        let failed = review
            .pictures
            .iter()
            .filter(|p| p.state == State::Failed)
            .count();
        let q = &review.card;
        let mut body = stack().gap_2().child(Self::review_trigger(
            q.header.id.clone(),
            None,
            review.pictures.len(),
            failed,
            review.local_root.is_some(),
            t,
            cx,
        ));
        if let Some(changes) = q
            .header
            .design_options
            .as_ref()
            .and_then(|map| map.changes(pick))
        {
            for (change, urls) in changes {
                let pictures =
                    row().children(urls.iter().enumerate().filter_map(|(index, url)| {
                        let (n, picture) = review
                            .pictures
                            .iter()
                            .enumerate()
                            .find(|(_, p)| p.url == *url)?;
                        let caption = match (urls.len(), index) {
                            (2, 0) => "Before".into(),
                            (1 | 2, _) => format!("After · {pick}"),
                            _ => format!("Picture {}", index.saturating_add(1)),
                        };
                        Some(
                            stack()
                                .flex_1()
                                .rounded_md()
                                .p_2()
                                .bg(rgb(t.surface))
                                .child(div().text_xs().child(caption))
                                .child(picture.tile(n, false, t, cx)),
                        )
                    }));
                body = body
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(change.to_owned()),
                    )
                    .child(pictures);
            }
        }
        Self::grid_retries(body, review, t, cx)
    }

    fn review_trigger(
        key: String,
        source: Option<crate::machines::Source>,
        count: usize,
        failed: usize,
        local: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let label = if local && failed == 0 {
            if count == 1 {
                "View local image".into()
            } else {
                format!("View {count} local images")
            }
        } else {
            image_label(count, failed)
        };
        let trigger = crate::kit::control(
            t,
            "design-images",
            label,
            crate::kit::Kind::Link,
            t.accent,
            crate::kit::State::Rest,
        )
        .px_2()
        .h(px(28.))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |s, _, _, cx| {
            cx.stop_propagation();
            if let Some(source) = &source {
                if failed == count {
                    s.machines.retry_images(source, None);
                } else {
                    s.open_far_image(source, None);
                }
            } else {
                s.load_design(&key, true, None, cx);
            }
            cx.notify();
        }));
        if local {
            row()
                .flex_wrap()
                .child(trigger)
                .child(crate::local_evidence_pill(t))
        } else {
            row().child(trigger)
        }
    }

    pub(crate) fn review_body(
        &self,
        review: &Review,
        expanded: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let q = &review.card;
        let id = &q.header.id;
        let count = review.pictures.len();
        let mut body = stack().gap_1();
        if review.source().is_none()
            && let Some(next) = self.superseded_by(id)
        {
            body = body.child(
                div()
                    .text_color(rgb(t.needs_you))
                    .map(crate::hit!("Superseded"))
                    .child(format!("Superseded by {next} · Read only")),
            );
        }
        let key = id.clone();
        let source = review.source();
        let loading = review.pictures.iter().any(|p| p.state == State::Loading);
        let failed = review
            .pictures
            .iter()
            .filter(|p| p.state == State::Failed)
            .count();
        let mut header = row().flex_wrap().justify_between();
        if loading {
            header = header
                .text_color(rgb(t.colors[0]))
                .child(format!("Loading proposal · {count} images"));
        } else {
            let local = review.local_root.is_some()
                || (source.is_none()
                    && self
                        .inbox_root()
                        .is_some_and(|r| self.evidence_source(r).is_local()));
            header = header.child(Self::review_trigger(
                key, source, count, failed, local, t, cx,
            ));
        }
        if expanded {
            header = header.child(
                div()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child("Open a preview to enlarge it"),
            );
        } else {
            let key = id.clone();
            header = header.child(
                crate::kit::primary(
                    t,
                    "review-options",
                    "Review options".into(),
                    crate::kit::State::Rest,
                )
                .on_click(cx.listener(move |s, _, _, cx| s.engage_question(key.clone(), cx))),
            );
            let names = q
                .header
                .options
                .iter()
                .filter(|opt| review.pictures.iter().any(|p| &p.option == *opt))
                .cloned()
                .collect::<Vec<_>>();
            body = body.child(div().text_color(rgb(t.foreground)).child(names.join(" / ")));
            if failed > 0 {
                body = body.child(
                    div()
                        .text_color(rgb(t.colors[2]))
                        .child(format!("{failed} unavailable. Open the options to retry.")),
                );
            }
        }
        body = body.child(header);
        if expanded {
            body = body.child(self.design_choices(review, t, cx));
        }
        body
    }

    fn design_choices(&self, review: &Review, t: Theme, cx: &Context<Self>) -> Div {
        if review.grid {
            return self.design_grid(review, t, cx);
        }
        stack().children(
            review
                .card
                .header
                .options
                .iter()
                .enumerate()
                .map(|(i, option)| self.design_option(review, option, i, None, t, cx)),
        )
    }

    fn design_option(
        &self,
        review: &Review,
        option: &str,
        index: usize,
        letter: Option<&str>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let q = &review.card;
        let id = &q.header.id;
        let body = stack().pt_1().border_t_1().border_color(rgb(t.border));
        let pictures: Vec<_> = review
            .pictures
            .iter()
            .enumerate()
            .filter(|(_, p)| p.option == option)
            .collect();
        let compact = review.pictures.iter().any(|p| p.state == State::Failed);
        let mut title = row().flex_wrap().justify_between();
        if !pictures.is_empty() && !review.grid {
            title = title.child(
                div()
                    .max_w_full()
                    .text_color(rgb(t.foreground))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(option.to_owned()),
            );
        }
        let source = review.source();
        if review.can_pick(q, option) && (source.is_some() || self.superseded_by(id).is_none()) {
            let send = self.reply_to(id);
            let painted = q.clone();
            let key = option.to_owned();
            let label = if let Some(letter) = letter {
                format!("Pick {letter}")
            } else if pictures.is_empty() {
                key.clone()
            } else {
                format!("Pick {option}")
            };
            let primary = q.header.recommendation.as_deref() == Some(option);
            title = title.child(
                crate::kit::control(
                    t,
                    ("pick-design", index),
                    label,
                    if primary {
                        crate::kit::Kind::Primary
                    } else {
                        crate::kit::Kind::Secondary
                    },
                    t.accent,
                    crate::kit::State::Rest,
                )
                .px_1()
                .min_h(px(32.))
                .h_auto()
                .max_w_full()
                .whitespace_normal()
                .text_center()
                .when_some(letter, |d, letter| {
                    d.w_full()
                        .whitespace_nowrap()
                        .aria_label(format!("Pick {letter}: {option}"))
                })
                .on_click(cx.listener(move |s, _, _, cx| {
                    if let Some(source) = &source {
                        s.far_pick(source, &key, cx);
                    } else if s.question(&painted.header.id) == Some(&painted) {
                        send(s, Response::Pick(vec![key.clone()]), cx);
                    }
                })),
            );
        }
        if pictures.is_empty() && !super::waiting(q) {
            return div();
        }
        if review.grid {
            return title.justify_center();
        }
        Self::legacy_tiles(body.child(title), id, &pictures, compact, t, cx)
    }

    fn legacy_tiles(
        mut body: Div,
        id: &str,
        pictures: &[(usize, &Picture)],
        compact: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        // The format allows arbitrary screenshots, not just comparisons.
        let paired = pictures.chunks(2).all(|pair| match pair {
            [(_, a), (_, b)] => a.change == b.change && a.labelled("before") && b.labelled("after"),
            _ => false,
        });
        if paired && !pictures.is_empty() {
            let headings = row()
                .text_xs()
                .text_color(rgb(t.muted))
                .child(div().w(px(60.)))
                .child(div().flex_1().child("Before"))
                .child(div().flex_1().child("After"));
            body = body.child(headings);
        }
        for change in pictures.chunk_by(|(_, a), (_, b)| a.change == b.change) {
            let Some((_, first)) = change.first() else {
                continue;
            };
            for pair in change.chunks(2) {
                let mut tiles = row().child(div().w(px(60.)).text_xs().child(first.change.clone()));
                for &(n, p) in pair {
                    tiles = tiles.child(p.tile(n, compact, t, cx));
                }
                body = body.child(tiles);
                for &(n, p) in pair {
                    if let Some(Err(reason)) = p.result {
                        let key = id.to_owned();
                        let url = p.url.clone();
                        let source = p.source.clone();
                        body = body.child(
                            row()
                                .text_xs()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_color(rgb(t.colors[2]))
                                        .child(format!("Cannot load {}. {reason}.", p.file())),
                                )
                                .child(
                                    crate::kit::secondary(
                                        t,
                                        ("retry-image", n),
                                        "Retry".into(),
                                        crate::kit::State::Rest,
                                    )
                                    .flex_none()
                                    .on_click(cx.listener(
                                        move |s, _, _, cx| {
                                            if let Some(source) = &source {
                                                s.machines.retry_images(source, Some(&url));
                                            } else {
                                                s.load_design(&key, false, Some(&url), cx);
                                            }
                                            cx.notify();
                                        },
                                    )),
                                ),
                        );
                    }
                }
            }
        }
        body
    }

    pub(crate) fn design_toolbar(
        &self,
        url: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<(Div, String)> {
        let far;
        let r = if self.machines.selected.is_some() {
            far = self.machines.viewing_design()?;
            &far
        } else {
            self.inbox.design.as_ref()?
        };
        if self.desk.image_question.as_ref() != Some(&r.card.header.id) {
            return None;
        }
        let current = r.pictures.iter().find(|p| p.url == url)?;
        let caption = format!("{} · {}", current.change, current.file());
        if r.grid {
            return Some((self.grid_tabs(r, current, t, cx), caption));
        }
        let mut options = crate::kit::group(t)
            .justify_center()
            .flex_wrap()
            .max_w_full();
        for (n, key) in r.card.header.options.iter().enumerate() {
            let mut loaded = r
                .pictures
                .iter()
                .filter(|p| &p.option == key && p.state == State::Loaded);
            let Some(target) = loaded
                .clone()
                .find(|p| p.change == current.change && p.position == current.position)
                .or_else(|| loaded.next())
            else {
                continue;
            };
            let start = target.url.clone();
            options = options.child(
                crate::viewer::segment(t, ("design-tab", n), key.clone(), key == &current.option)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.show_design(Some(&start));
                        cx.notify();
                    })),
            );
        }
        Some((options, caption))
    }
}
