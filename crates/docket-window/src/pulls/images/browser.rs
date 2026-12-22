//! The PR picture browser keeps metadata for every pair but decoded images only for the visible rows or the open comparison.
mod list;

use super::{Failure, PRELOAD, Shell, Visibility, pr_blocks, screenshot_urls_for};
use crate::{paired, theme::Theme, viewer::Viewer};
use docket_core::design_review::Review;
use gpui::{FocusHandle, RenderImage, UniformListScrollHandle, Window, prelude::*};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone)]
struct ChangeRow {
    name: String,
    before: Option<String>,
    after: String,
}

impl ChangeRow {
    fn urls(&self) -> impl Iterator<Item = &String> {
        self.before.iter().chain([&self.after])
    }
}

fn change_rows(review: &Review) -> impl Iterator<Item = ChangeRow> + '_ {
    review
        .changes
        .iter()
        .filter(|_| review.gaps.is_empty())
        .flat_map(|change| {
            let mut captures = review
                .images
                .iter()
                .filter(|c| c.key == change.key)
                .peekable();
            std::iter::from_fn(move || {
                let before = if captures.peek().is_some_and(|c| c.side == "Before") {
                    captures.next().map(|c| c.url.clone())
                } else {
                    None
                };
                let after = captures.next().filter(|c| c.side == "After")?;
                Some(ChangeRow {
                    name: change
                        .description
                        .clone()
                        .unwrap_or_else(|| change.key.clone()),
                    before,
                    after: after.url.clone(),
                })
            })
        })
}

pub(in crate::pulls) fn label(pull: &super::super::Pull) -> Option<String> {
    let count = change_rows(&pull.review).count();
    (count > 0).then(|| {
        format!(
            "View {count} {}",
            if count == 1 { "change" } else { "changes" }
        )
    })
}

#[cfg(test)]
mod rows_tests;

docket_fsm::machine! {
    states { Idle, Loading, Ready, Retryable, Unavailable }
    events { Demand, Retry, Loaded, Transient, Permanent }
    effects { Fetch }
    refusals { Inapplicable }
    transitions {
        Idle + Demand => Loading / [Fetch];
        Retryable + Retry => Loading / [Fetch];
        Loading + Loaded => Ready / [];
        Loading + Transient => Retryable / [];
        Loading + Permanent => Unavailable / [];
    }
    refuse {
        Loading | Ready | Retryable | Unavailable + Demand => Inapplicable;
        Idle | Loading | Ready | Unavailable + Retry => Inapplicable;
        Idle | Ready | Retryable | Unavailable + Loaded => Inapplicable;
        Idle | Ready | Retryable | Unavailable + Transient => Inapplicable;
        Idle | Ready | Retryable | Unavailable + Permanent => Inapplicable;
    }
}

#[derive(Clone)]
enum Slot {
    Loading {
        _task: Arc<gpui::Task<()>>,
        attempt: Arc<()>,
    },
    Ready(Arc<RenderImage>),
    Failed(Failure),
}

impl Slot {
    fn state(&self) -> State {
        match self {
            Self::Loading { .. } => State::Loading,
            Self::Ready(_) => State::Ready,
            Self::Failed(Failure::Download(_) | Failure::LocalMissing(_)) => State::Retryable,
            Self::Failed(_) => State::Unavailable,
        }
    }
}

#[derive(Clone)]
pub(in crate::pulls) struct Browser {
    card: super::Card,
    body: Arc<str>,
    id: Arc<()>,
    local_root: Option<PathBuf>,
    rows: Arc<[ChangeRow]>,
    slots: BTreeMap<String, Slot>,
    wanted: BTreeSet<String>,
    visible: Range<usize>,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
    return_focus: Option<FocusHandle>,
    row_focus: Option<(usize, FocusHandle)>,
    restore_row: Option<FocusHandle>,
    finder: Option<gpui::Entity<crate::editor::Editor>>,
}

impl Shell {
    pub(super) fn browse_pull_pictures(
        &mut self,
        root: &Path,
        url: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(pull) = self.resting_pull(root, url) else {
            return false;
        };
        let rows: Arc<[ChangeRow]> = change_rows(&pull.review).collect();
        if rows.is_empty() && pull.screenshots <= PRELOAD {
            return false;
        }
        let body = Arc::clone(&pull.body);
        let card = super::Card::new(root, pull);
        let source = self.evidence_source(root);
        let local_root = source.is_local().then(|| root.to_owned());
        let focus = cx.focus_handle();
        let return_focus = w.focused(cx);
        if rows.is_empty() {
            let paths = screenshot_urls_for(&pr_blocks(&body), source);
            match Viewer::stream(paths, paired::entries(&body), local_root.clone(), None) {
                Ok(viewer) => self.viewer = Some(viewer),
                Err(error) => {
                    self.evidence.error = Some(error);
                    cx.notify();
                    return true;
                }
            }
        } else {
            focus.focus(w, cx);
        }
        self.pulls.picture_browser = Some(Browser {
            card,
            body,
            id: Arc::new(()),
            local_root,
            rows,
            slots: BTreeMap::new(),
            wanted: BTreeSet::new(),
            visible: 0..0,
            scroll: UniformListScrollHandle::default(),
            focus,
            return_focus,
            row_focus: None,
            restore_row: None,
            finder: None,
        });
        cx.notify();
        true
    }

    fn browser_current(&self, id: &Arc<()>) -> bool {
        self.pulls.picture_browser.as_ref().is_some_and(|browser| {
            self.machines.selected.is_none()
                && Arc::ptr_eq(id, &browser.id)
                && self
                    .resting_pull(&browser.card.root, &browser.card.url)
                    .is_some_and(|p| p.head_ref_oid == browser.card.head && p.body == browser.body)
        })
    }

    pub(crate) fn dismiss_stale_picture_browser(&mut self, cx: &mut Context<Self>) {
        if let Some(browser) = &self.pulls.picture_browser
            && !self.browser_current(&browser.id)
        {
            self.discard_picture_browser(cx);
            if self.viewer.as_ref().is_some_and(Viewer::is_stream) {
                self.viewer = None;
            }
        }
    }

    pub(crate) fn pull_picture_browser_open(&self) -> bool {
        self.pulls.picture_browser.is_some()
    }

    pub(crate) fn close_pull_picture_browser(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(focus) = self
            .pulls
            .picture_browser
            .as_ref()
            .and_then(|b| b.return_focus.clone())
        {
            focus.focus(w, cx);
        }
        self.discard_picture_browser(cx);
        cx.notify();
    }

    fn discard_picture_browser(&mut self, cx: &mut Context<Self>) {
        if let Some(browser) = self.pulls.picture_browser.take() {
            for slot in browser.slots.into_values() {
                if let Slot::Ready(image) = slot {
                    cx.drop_image(image, None);
                }
            }
        }
    }

    pub(crate) fn return_to_pull_pictures(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(browser) = self.pulls.picture_browser.as_mut() else {
            return;
        };
        if browser.rows.is_empty() {
            self.close_pull_picture_browser(w, cx);
        } else if let Some((_, focus)) = &browser.row_focus {
            browser.restore_row = Some(focus.clone());
        } else {
            browser.focus.focus(w, cx);
        }
    }

    fn want_pictures(
        &mut self,
        id: &Arc<()>,
        wanted: BTreeSet<String>,
        range: Option<Range<usize>>,
        cx: &mut Context<Self>,
    ) {
        if !self.browser_current(id) || self.viewer.is_some() == range.is_some() {
            return;
        }
        let Some(browser) = &mut self.pulls.picture_browser else {
            return;
        };
        if browser.wanted == wanted && range.as_ref().is_none_or(|r| *r == browser.visible) {
            return;
        }
        if let Some(range) = range {
            browser.visible = range;
        }
        browser.slots.retain(|url, slot| {
            if wanted.contains(url) || matches!(slot, Slot::Failed(_)) {
                return true;
            }
            if let Slot::Ready(image) = slot {
                cx.drop_image(Arc::clone(image), None);
            }
            false
        });
        browser.wanted = wanted;
        let demand: Vec<_> = browser
            .wanted
            .iter()
            .filter(|url| !browser.slots.contains_key(*url))
            .cloned()
            .collect();
        for url in demand {
            self.fetch_browser_slot(id, url, Event::Demand, cx);
        }
        cx.notify();
    }

    fn fetch_browser_slot(
        &mut self,
        id: &Arc<()>,
        url: String,
        event: Event,
        cx: &mut Context<Self>,
    ) {
        if !self.browser_current(id) {
            return;
        }
        let Some(browser) = self.pulls.picture_browser.as_ref() else {
            return;
        };
        if !browser.wanted.contains(&url) {
            return;
        }
        let state = browser.slots.get(&url).map_or(State::Idle, Slot::state);
        let Ok(action) = step(state, event) else {
            return;
        };
        if !action.effects.contains(&Effect::Fetch) {
            return;
        }
        let loader = self.picture_loader_for(browser.local_root.clone());
        let id = Arc::clone(id);
        let attempt = Arc::new(());
        let active = Arc::clone(&attempt);
        let loading = url.clone();
        let task = cx.spawn(async move |this, cx| {
            let result = loader
                .picture_result(
                    &url,
                    Visibility::default(),
                    true,
                    cx.background_executor().clone(),
                )
                .await;
            drop(this.update(cx, |shell, cx| {
                if !shell.browser_current(&id) {
                    return;
                }
                let Some(browser) = &mut shell.pulls.picture_browser else {
                    return;
                };
                let Some(slot @ Slot::Loading { .. }) = browser.slots.get_mut(&url) else {
                    return;
                };
                if !matches!(slot, Slot::Loading { attempt, .. } if Arc::ptr_eq(attempt, &active)) {
                    return;
                }
                let (event, finished) = match result {
                    Ok(image) => (Event::Loaded, Slot::Ready(image)),
                    Err(error @ (Failure::Download(_) | Failure::LocalMissing(_))) => {
                        (Event::Transient, Slot::Failed(error))
                    }
                    Err(error) => (Event::Permanent, Slot::Failed(error)),
                };
                if step(slot.state(), event).is_ok_and(|next| next.to == finished.state()) {
                    *slot = finished;
                    cx.notify();
                }
            }));
        });
        if let Some(browser) = &mut self.pulls.picture_browser {
            browser.slots.insert(
                loading,
                Slot::Loading {
                    _task: Arc::new(task),
                    attempt,
                },
            );
        }
        cx.notify();
    }

    pub(crate) fn request_stream_pictures(
        &self,
        urls: impl IntoIterator<Item = String>,
        w: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(browser) = self.pulls.picture_browser.as_ref() else {
            return;
        };
        let wanted = urls.into_iter().collect();
        if browser.wanted == wanted {
            return;
        }
        let id = Arc::clone(&browser.id);
        let shell = cx.weak_entity();
        w.defer(cx, move |_, cx| {
            drop(shell.update(cx, |s, cx| s.want_pictures(&id, wanted, None, cx)));
        });
    }

    pub(crate) fn browser_picture(&self, url: &str) -> Option<&Arc<RenderImage>> {
        let Slot::Ready(image) = self.pulls.picture_browser.as_ref()?.slots.get(url)? else {
            return None;
        };
        Some(image)
    }

    pub(crate) fn browser_status(&self, url: &str, t: Theme, cx: &Context<Self>) -> gpui::Div {
        use gpui::{div, rgb};
        let base = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .size_full()
            .px_2()
            .text_sm();
        let Some(browser) = self.pulls.picture_browser.as_ref() else {
            return base;
        };
        match browser.slots.get(url) {
            Some(Slot::Failed(failure)) => {
                let reason = match failure {
                    Failure::Replace(_, reason) => reason.clone(),
                    Failure::LocalMissing(_) => "Missing on this machine.".into(),
                    Failure::Download(message) | Failure::Setup(message) => format!("{message}."),
                };
                let retry = matches!(failure, Failure::Download(_) | Failure::LocalMissing(_));
                let id = Arc::clone(&browser.id);
                let url = url.to_owned();
                base.child(
                    div()
                        .map(crate::hit!("Picture unavailable"))
                        .text_color(rgb(t.needs_you))
                        .child("Picture unavailable"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(t.muted))
                        .max_w_full()
                        .line_clamp(2)
                        .child(reason),
                )
                .when(retry, |d| {
                    d.child(
                        crate::kit::secondary(
                            t,
                            gpui::SharedString::from(format!("retry-slot-{url}")),
                            "Retry".into(),
                            crate::kit::State::Rest,
                        )
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.fetch_browser_slot(&id, url.clone(), Event::Retry, cx);
                        })),
                    )
                })
            }
            Some(Slot::Loading { .. }) => base.text_color(rgb(t.muted)).child("Loading picture…"),
            Some(Slot::Ready(_)) | None => base,
        }
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
}
