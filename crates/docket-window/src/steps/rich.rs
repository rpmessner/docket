use super::{OwnerStep, Shell, State, StepText, Theme};
use docket_core::steps::{Context as Notes, Details};
use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, rgb, rgba};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Default)]
pub(super) struct Images {
    loaded: BTreeMap<String, Result<Arc<gpui::RenderImage>, &'static str>>,
    task: Option<gpui::Task<()>>,
}
impl Images {
    pub(super) fn snapshot(&self) -> Self {
        Self {
            loaded: self.loaded.clone(),
            task: None,
        }
    }
}
fn row() -> Div {
    div().flex().items_center().gap_2().min_w_0()
}
fn column() -> Div {
    div().flex().flex_col().flex_none().gap_1().min_w_0()
}
fn badge(value: String, color: u32) -> Div {
    div()
        .rounded(px(5.))
        .px_2()
        .py(px(2.))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(color))
        .bg(rgba((color << 8) | 0x26))
        .child(value)
}
fn count(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}
fn summary(details: &Details) -> String {
    let commands = details.actions.iter().filter(|a| a.run.is_some()).count();
    let warnings = details
        .actions
        .iter()
        .fold(details.context.warnings.len(), |sum, a| {
            sum.saturating_add(a.context.warnings.len())
        });
    [(commands, "command"), (warnings, "warning")]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, name)| count(n, name))
        .collect::<Vec<_>>()
        .join("  ·  ")
}
impl Shell {
    // Use the pull image cache and decoder, but keep the open pull's slideshow independent.
    pub(crate) fn prepare_step_images(&mut self, cx: &Context<Self>) {
        let urls: Vec<_> = self
            .owner_rows(self.repo)
            .iter()
            .filter(|r| {
                r.state == State::Open
                    && (self.steps.opened.contains(&r.id)
                        || r.details.as_ref().is_some_and(|d| d.actions.is_empty()))
            })
            .filter_map(|r| r.details.as_ref())
            .flat_map(Details::images)
            .cloned()
            .collect();
        let images = &mut self.steps.images;
        images.loaded.retain(|key, _| urls.contains(key));
        if images.task.is_some() {
            return;
        }
        let Some(url) = urls
            .into_iter()
            .find(|url| !images.loaded.contains_key(url))
        else {
            return;
        };
        let dir = self.journal.as_ref().map(|j| j.0.join("pull-images"));
        let path = self.pulls.path.clone();
        images.task = Some(cx.spawn(async move |this, cx| {
            let (key, loaded) = cx
                .background_spawn(async move {
                    let loaded = dir
                        .ok_or("No state directory")
                        .and_then(|dir| crate::pulls::load_image(&dir, &url, path.as_deref()));
                    (url, loaded)
                })
                .await;
            drop(this.update(cx, |s, cx| {
                s.steps.images.loaded.insert(key, loaded);
                s.steps.images.task = None;
                cx.notify();
            }));
        }));
    }
    fn picture(
        &self,
        details: &Details,
        url: &str,
        caption: Option<&String>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let caption =
            column().when_some(caption, |d, note| d.child(StepText.plain(cx, note.clone())));
        let tile = row().flex_wrap();
        let key = url.to_owned();
        match self.steps.images.loaded.get(url) {
            None => tile.child(caption).child("Loading image…"),
            Some(Err(_)) => tile
                .child(caption)
                .child(format!(
                    "Cannot load {}.",
                    url.rsplit('/')
                        .next()
                        .unwrap_or("image")
                        .trim_end_matches("?raw=true")
                ))
                .child(
                    t.button(
                        SharedString::from(format!("retry-{url}")),
                        "Retry".into(),
                        false,
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.steps.images.loaded.remove(&key);
                        cx.notify();
                    })),
                ),
            Some(Ok(image)) => {
                let urls: Vec<_> = details.images().cloned().collect();
                let n = (1..)
                    .zip(&urls)
                    .find_map(|(n, u)| (u == url).then_some(n))
                    .unwrap_or(1);
                tile.child(
                    row()
                        .id(SharedString::from(format!("picture-{url}")))
                        .map(crate::hit!("View image"))
                        .map(crate::hit!(format!("View image {n}")))
                        .cursor_pointer()
                        .flex_wrap()
                        .child(
                            gpui::img(Arc::clone(image))
                                .w(px(144.))
                                .h(px(68.))
                                .rounded_md()
                                .object_fit(gpui::ObjectFit::Contain),
                        )
                        .child(
                            caption.child(
                                div()
                                    .text_color(rgb(t.accent))
                                    .child(format!("View image  ·  {n} of {}", urls.len())),
                            ),
                        )
                        .on_click(cx.listener(move |s, _, _, cx| {
                            let loaded = urls
                                .iter()
                                .filter_map(|name| {
                                    let Ok(picture) = s.steps.images.loaded.get(name)? else {
                                        return None;
                                    };
                                    Some((name.clone(), Arc::clone(picture)))
                                })
                                .collect();
                            let entries = urls
                                .iter()
                                .cloned()
                                .map(crate::paired::Entry::Single)
                                .collect();
                            if let Ok(viewer) =
                                crate::viewer::Viewer::screenshots(loaded, &key, entries)
                            {
                                s.desk.image_question = None;
                                s.viewer = Some(viewer);
                                cx.notify();
                            }
                        })),
                )
            }
        }
    }
    fn annotate(
        &self,
        mut body: Div,
        details: &Details,
        notes: &Notes,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let paired = notes.images.len().min(notes.notes.len());
        for note in notes.notes.iter().skip(paired) {
            body = body.child(
                div()
                    .text_color(rgb(t.muted))
                    .child(StepText.plain(cx, note.clone())),
            );
        }
        body = Self::warnings(body, notes, t, cx);
        for (i, url) in notes.images.iter().enumerate() {
            body = body.child(self.picture(details, url, notes.notes.get(i), t, cx));
        }
        body
    }
    fn warnings(body: Div, notes: &Notes, t: Theme, cx: &Context<Self>) -> Div {
        body.children(notes.warnings.iter().map(|warning| {
            div()
                .text_color(rgb(t.colors[0]))
                .child(StepText.plain(cx, format!("Warning: {warning}")))
        }))
    }
    pub(super) fn rich_heading(
        &self,
        r: &OwnerStep,
        details: &Details,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        row()
            .items_start()
            .when_some(details.machine.as_ref(), |d, name| {
                d.child(badge(format!("On {name}"), t.foreground).max_w(gpui::relative(0.4)))
            })
            .child({
                let heading = div()
                    .min_w_0()
                    .flex_1()
                    .font_weight(FontWeight::MEDIUM)
                    .child(StepText.plain(cx, r.instruction.clone()));
                if self.steps.opened.contains(&r.id) {
                    self.disclosure(
                        r,
                        heading.map(crate::hit!(format!("Hide actions {}", r.id))),
                        cx,
                    )
                    .into_any_element()
                } else {
                    heading.into_any_element()
                }
            })
    }
    fn disclosure(&self, r: &OwnerStep, button: Div, cx: &Context<Self>) -> gpui::Stateful<Div> {
        let id = r.id.clone();
        let open = self.steps.opened.contains(&id);
        crate::kit::disclosure(
            button,
            SharedString::from(format!("expand-{id}")),
            if open { "Hide actions" } else { "Show actions" },
            open,
        )
        .on_click(cx.listener(move |s, event, _, cx| {
            if s.selection.is_click(event) {
                if !s.steps.opened.remove(&id) {
                    s.steps.opened.insert(id.clone());
                }
                cx.notify();
            }
        }))
    }
    pub(super) fn rich_step(
        &self,
        r: &OwnerStep,
        details: &Details,
        heading: Div,
        links: Option<Div>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let card = column()
            .mt_3()
            .p_3()
            .rounded(px(11.))
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.surface))
            .gap_2()
            .text_size(px(13.));
        let mut header = column().gap_2().child(heading);
        if details.actions.is_empty() {
            header = self.annotate(header.children(links), details, &details.context, t, cx);
        } else {
            let open = self.steps.opened.contains(&r.id);
            let status = row()
                .map(crate::hit!(format!("Action count {}", r.id)))
                .flex_wrap()
                .child(badge(count(details.actions.len(), "action"), t.colors[0]));
            if !open {
                let header = header.child(
                    status
                        .child(
                            div()
                                .flex_1()
                                .text_color(rgb(t.muted))
                                .child(summary(details)),
                        )
                        .child(
                            self.disclosure(
                                r,
                                div()
                                    .text_color(rgb(t.accent))
                                    .map(crate::hit!(format!("Show actions {}", r.id)))
                                    .child("Show actions  ›"),
                                cx,
                            ),
                        ),
                );
                return card.child(self.step_heading(r, header, t, cx));
            }
            if let [note] = details.context.notes.as_slice()
                && details.context.images.is_empty()
            {
                header = header.child(
                    status
                        .child(
                            div()
                                .text_color(rgb(t.muted))
                                .child(StepText.plain(cx, note.clone())),
                        )
                        .children(links),
                );
                header = Self::warnings(header, &details.context, t, cx);
            } else {
                header = self.annotate(
                    header.child(status.children(links)),
                    details,
                    &details.context,
                    t,
                    cx,
                );
            }
        }
        let mut body = card.child(self.step_heading(r, header, t, cx));
        for (n, a) in (1..).zip(&details.actions) {
            let title = div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(StepText.plain(cx, format!("{n}.  {}", a.action)));
            let mut group = self.annotate(column().mt_1().child(title), details, &a.context, t, cx);
            if let Some(cmd) = &a.run {
                group = group.child(self.copy_block(&format!("{}-{n}", r.id), cmd, true, t, cx));
            }
            body = body.child(
                group.child(
                    row()
                        .items_start()
                        .child(div().text_color(rgb(t.colors[1])).child("Expect"))
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .child(StepText.plain(cx, a.expect.clone())),
                        ),
                ),
            );
        }
        if let Some(report) = &details.report {
            body = body.child(StepText.plain(cx, report.clone()));
        }
        body = body.child(Self::next_action(r, StepText, t, cx));
        if let Some(error) = self.steps.errors.get(&r.id) {
            body = body.child(error.clone());
        }
        self.step_actions(r, body, t, cx)
    }
}
