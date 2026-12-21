//! Review one validated store snapshot. Each fetch gets a fresh identity, even
//! when a card is reopened with the same URLs. Only the original slot can settle.
use super::{Kind, Question, Response, Shell, answered, waiting};
use gpui::prelude::*;
mod view;
use crate::{paired::Entry, pulls::images, viewer::Viewer};
use gpui::RenderImage;
use std::{path::Path, sync::Arc};

docket_fsm::machine! {
    states { Idle, Loading, Loaded, Failed }
    events { Request, Success, Failure }
    effects { Fetch }
    refusals { Busy, Complete, Stale }
    transitions {
        Idle | Failed + Request => Loading / [Fetch];
        Loading + Success => Loaded;
        Loading + Failure => Failed;
    }
    refuse {
        Loading + Request => Busy;
        Loaded + Request => Complete;
        Idle | Loaded | Failed + Success => Stale;
        Idle | Loaded | Failed + Failure => Stale;
    }
}

type Image = Arc<RenderImage>;
type ResultImage = Result<Image, &'static str>;

#[derive(Clone)]
struct Picture {
    source: Option<crate::machines::Source>,
    option: String,
    change: String,
    // Position in the proposal, before filtering failed loads (Before, After for a pair).
    position: usize,
    shared: bool,
    url: String,
    state: State,
    pending: Option<Arc<str>>,
    visible: images::Visibility,
    task: Option<Arc<gpui::Task<()>>>,
    result: Option<ResultImage>,
}

struct Fetch(Arc<str>);
#[cfg(test)]
impl Fetch {
    fn run(self, cache: &Path, path: Option<&std::ffi::OsStr>) -> (Self, ResultImage) {
        let result = images::load(cache, &self.0, path);
        (self, result)
    }
}

#[derive(Clone)]
pub(crate) struct Review {
    enabled: bool,
    card: Question,
    local_root: Option<std::path::PathBuf>,
    pictures: Vec<Picture>,
    grid: bool,
    first_column: usize,
    desk_pick: Option<String>,
    clicked: bool,
}

impl Review {
    fn new(card: &Question) -> Result<Self, &'static str> {
        let h = &card.header;
        if h.kind != Kind::Design {
            return Err("Not a design question");
        }
        let mapping = h.design_options.as_ref().ok_or("Missing proposal")?;
        let mut pictures = Vec::new();
        for option in &h.options {
            for (change, urls) in mapping.filed(option).ok_or("Missing option")? {
                if urls.is_empty() {
                    return Err("Missing change images");
                }
                for (position, url) in urls.into_iter().enumerate() {
                    if pictures.len() >= docket_core::evidence::PICTURE_LIMIT {
                        return Err("Too many proposal images");
                    }
                    if card.evidence.get(pictures.len()).map(String::as_str) != Some(url) {
                        return Err("Proposal images do not match evidence");
                    }
                    pictures.push(Picture {
                        source: None,
                        option: option.clone(),
                        change: change.into(),
                        position,
                        shared: mapping.shared_before(change) == Some(url),
                        url: url.to_owned(),
                        state: State::Idle,
                        pending: None,
                        visible: images::Visibility::default(),
                        task: None,
                        result: None,
                    });
                }
            }
        }
        if pictures.is_empty() {
            return Err("Missing proposal images");
        }
        Ok(Self {
            enabled: true,
            card: card.clone(),
            local_root: None,
            grid: mapping.named_sides(),
            first_column: 0,
            desk_pick: None,
            pictures,
            clicked: false,
        })
    }

    pub(crate) fn remote(
        card: &Question,
        gallery: &crate::machines::Gallery,
        enabled: bool,
    ) -> Option<Self> {
        let Ok(mut review) = Self::new(card) else {
            return None;
        };
        review.enabled = enabled;
        review.first_column = gallery.first;
        for p in &mut review.pictures {
            p.source = Some(Arc::clone(&gallery.source));
        }
        for job in review.request() {
            if let Some(result) = gallery.loaded.get(job.0.as_ref()) {
                review.finish((job, result.clone()));
            }
        }
        Some(review)
    }

    fn desk_option(&self) -> Option<&str> {
        self.desk_pick
            .as_deref()
            .or_else(|| {
                self.card
                    .header
                    .recommendation
                    .as_deref()
                    .filter(|option| self.card.header.options.iter().any(|item| item == option))
            })
            .or_else(|| self.card.header.options.first().map(String::as_str))
    }

    fn source(&self) -> Option<crate::machines::Source> {
        self.pictures.first()?.source.clone()
    }

    fn request(&mut self) -> Vec<Fetch> {
        self.pictures
            .iter_mut()
            .filter_map(|p| {
                let Ok(next) = step(p.state, Event::Request) else {
                    return None;
                };
                p.state = next.to;
                if next.effects.contains(&Effect::Fetch) {
                    p.result = None;
                    let token: Arc<str> = p.url.as_str().into();
                    p.pending = Some(Arc::clone(&token));
                    return Some(Fetch(token));
                }
                None
            })
            .collect()
    }

    fn finish(&mut self, (job, result): (Fetch, ResultImage)) -> bool {
        let Some(p) = self
            .pictures
            .iter_mut()
            .find(|p| p.pending.as_ref().is_some_and(|t| Arc::ptr_eq(t, &job.0)))
        else {
            return false;
        };
        let event = if result.is_ok() {
            Event::Success
        } else {
            Event::Failure
        };
        let Ok(next) = step(p.state, event) else {
            return false;
        };
        p.state = next.to;
        p.pending = None;
        p.result = Some(result);
        true
    }

    pub(crate) fn can_pick(&self, card: &Question, option: &str) -> bool {
        self.enabled
            && card == &self.card
            && waiting(card)
            && card.header.options.iter().any(|key| key == option)
            && (!self.pictures.iter().any(|p| p.option == option)
                || self.pictures.iter().all(|p| p.state == State::Loaded))
    }

    fn viewer(&self, option: &str, start: Option<&str>) -> Result<Viewer, String> {
        let mut available = Vec::new();
        let mut entries = Vec::new();
        if let Some(changes) = self
            .card
            .header
            .design_options
            .as_ref()
            .and_then(|map| map.changes(option))
        {
            for (name, images) in changes {
                for url in &images {
                    if let Some(p) = self.pictures.iter().find(|p| p.url == *url)
                        && let Some(Ok(image)) = &p.result
                    {
                        available.push((p.url.clone(), Arc::clone(image)));
                    }
                }
                if let [after] = images.as_slice()
                    && self.grid
                {
                    entries.push(Entry::Pair {
                        before: None,
                        after: (*after).to_owned(),
                        caption: name.to_owned(),
                    });
                } else if let [before, after] = images.as_slice() {
                    entries.push(Entry::Pair {
                        before: Some((*before).to_owned()),
                        after: (*after).to_owned(),
                        caption: name.to_owned(),
                    });
                } else {
                    entries.extend(images.into_iter().map(str::to_owned).map(Entry::Single));
                }
            }
        }
        let url = start
            .or_else(|| {
                available
                    .iter()
                    .find(|(url, _)| {
                        !self.grid || self.pictures.iter().any(|p| !p.shared && p.url == *url)
                    })
                    .map(|(url, _)| url.as_str())
            })
            .ok_or("No preview available")?
            .to_owned();
        let mut viewer =
            Viewer::screenshots_with_root(available, &url, entries, self.local_root.clone())?;
        if self.grid {
            viewer.grid_option = Some(option.to_owned());
        }
        Ok(viewer)
    }
}

impl Shell {
    pub(super) fn superseded_by(&self, id: &str) -> Option<&str> {
        self.questions()
            .iter()
            .find(|q| q.header.supersedes.as_deref() == Some(id))
            .map(|q| q.header.id.as_str())
    }

    pub(super) fn check_design(&self, q: &Question, response: &Response) -> Result<(), String> {
        if self.superseded_by(&q.header.id).is_some() {
            return Err("A newer proposal replaced this design.".into());
        }
        if let Response::Pick(options) = response {
            let [one] = options.as_slice() else {
                return Err("Choose one option.".into());
            };
            let empty = q
                .header
                .design_options
                .as_ref()
                .and_then(|m| m.changes(one))
                .is_some_and(|mut changes| changes.next().is_none());
            if !empty
                && !self
                    .inbox
                    .design
                    .as_ref()
                    .is_some_and(|r| r.can_pick(q, one))
            {
                return Err("Wait for all proposal images to load.".into());
            }
        }
        Ok(())
    }

    fn expanded(&self, id: &str) -> bool {
        if self.desk.answers == answered::State::Detail {
            self.desk.question.as_deref() == Some(id)
        } else {
            self.desk
                .engaged
                .as_deref()
                .or(self.desk.question.as_deref())
                == Some(id)
        }
    }

    pub(super) fn prepare_design(&mut self, cx: &Context<Self>) {
        if self.inbox.snapshot {
            return;
        }
        if self
            .inbox
            .design
            .as_ref()
            .is_some_and(|r| self.question(&r.card.header.id) != Some(&r.card))
        {
            self.inbox.design = None;
        }
        // A resting-card request takes priority over a different expanded card.
        // Do not replace its slots while the slideshow is loading or open.
        if self.desk.answers == answered::State::List
            || self.viewer.is_some()
            || self
                .inbox
                .design
                .as_ref()
                .is_some_and(|r| r.clicked && r.pictures.iter().any(|p| p.state == State::Loading))
        {
            return;
        }
        let Some(q) = self.questions().iter().find(|q| {
            q.header.kind == Kind::Design
                && self.expanded(&q.header.id)
                && !self.inbox.exiting(&q.header.id)
        }) else {
            return;
        };
        if self.inbox.design.as_ref().is_none_or(|r| &r.card != q) {
            let id = q.header.id.clone();
            self.load_design(&id, false, None, cx);
        }
    }

    fn load_design(&mut self, id: &str, show: bool, retry: Option<&str>, cx: &Context<Self>) {
        let Some(root) = self.inbox_root().map(Path::to_owned) else {
            return;
        };
        let Some(q) = self.question(id) else { return };
        if show
            && self.inbox.design.as_ref().is_some_and(|r| {
                &r.card == q && r.pictures.iter().any(|p| p.state == State::Loaded)
            })
        {
            self.show_design(None);
            return;
        }
        let local_root = self.evidence_source(&root).is_local().then(|| root.clone());
        if self.inbox.design.as_ref().is_none_or(|r| &r.card != q) {
            match Review::new(q) {
                Ok(mut review) => {
                    review.local_root.clone_from(&local_root);
                    self.inbox.design = Some(review);
                }
                Err(reason) => {
                    self.inbox.error = Some((id.into(), reason.into()));
                    return;
                }
            }
        }
        let loader = self.picture_loader_for(local_root);
        let Some(review) = &mut self.inbox.design else {
            return;
        };
        let mut jobs = review.request();
        jobs.sort_by_key(|job| retry != Some(job.0.as_ref()));
        if jobs.is_empty() {
            if show {
                self.show_design(None);
            }
            return;
        }
        review.clicked = show;
        for job in jobs {
            let loader = Arc::clone(&loader);
            let Some(slot) = review
                .pictures
                .iter_mut()
                .find(|p| p.pending.as_ref().is_some_and(|t| Arc::ptr_eq(t, &job.0)))
            else {
                continue;
            };
            let flag = Arc::clone(&slot.visible);
            let clicked = show || retry == Some(job.0.as_ref());
            let root = root.clone();
            let task = cx.spawn(async move |this, cx| {
                let result = loader
                    .picture(&job.0, flag, clicked, cx.background_executor().clone())
                    .await;
                drop(this.update(cx, |s, cx| {
                    let active = s.inbox_root() == Some(root.as_path());
                    let Some((inbox, _)) = s.question_view_mut(&root) else {
                        return;
                    };
                    let Some(r) = &mut inbox.design else {
                        return;
                    };
                    if !r.finish((job, result)) {
                        return;
                    }
                    if show
                        && active
                        && !r.pictures.iter().any(|p| p.state == State::Loading)
                        && s.viewer.is_none()
                        && s.questions_visible()
                        && s.desk.answers != answered::State::List
                    {
                        s.show_design(None);
                    }
                    cx.notify();
                }));
            });
            slot.task = Some(Arc::new(task));
        }
    }

    fn show_design(&mut self, url: Option<&str>) {
        if self.machines.selected.is_some() {
            if let Some(review) = self.machines.viewing_design() {
                self.show_review(&review, url);
            }
            return;
        }
        let Some(r) = self.inbox.design.clone() else {
            return;
        };
        if self.question(&r.card.header.id) == Some(&r.card) {
            self.show_review(&r, url);
        }
    }

    pub(crate) fn show_review(&mut self, r: &Review, url: Option<&str>) {
        let id = &r.card.header.id;
        let desk_choice = self
            .desk_question_reader(id)
            .then(|| r.desk_option())
            .flatten();
        let mut candidates = r
            .pictures
            .iter()
            .filter(|p| p.state == State::Loaded && url.map_or(!p.shared, |u| u == p.url));
        let picked = desk_choice.and_then(|choice| candidates.clone().find(|p| p.option == choice));
        if let Some(p) = picked.or_else(|| candidates.next())
            && let Ok(viewer) = r.viewer(
                if p.shared {
                    self.viewer
                        .as_ref()
                        .and_then(|v| v.grid_option.as_deref())
                        .unwrap_or(&p.option)
                } else {
                    &p.option
                },
                url,
            )
        {
            self.desk.image_question = Some(id.clone());
            self.viewer = Some(viewer);
        }
    }
}

#[cfg(test)]
mod tests;
