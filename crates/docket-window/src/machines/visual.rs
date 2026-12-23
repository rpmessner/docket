//! Image slots are scoped to one machine session and one reviewed record.
use super::{
    Machines, Session, Shell, State as Connection, Tab,
    decisions::{Click, Reviewed, Target},
};
use crate::{pulls::images, questions::design::Review};
use docket_core::{
    question::Kind,
    remote::{Card, ImageRequest, Pull},
};
use gpui::{RenderImage, prelude::*};
use std::{collections::BTreeMap, sync::Arc};

docket_fsm::machine! {
    states { Idle, Fetching }
    events { Demand, Reply }
    effects { Fetch, Settle }
    refusals { Busy, Stale }
    transitions {
        Idle + Demand => Fetching / [Fetch];
        Fetching + Reply => Idle / [Settle];
    }
    refuse {
        Fetching + Demand => Busy;
        Idle + Reply => Stale;
    }
}

pub(crate) type Source = Arc<ImageRequest>;
type Picture = Result<Arc<RenderImage>, &'static str>;

#[derive(Clone)]
pub(crate) struct Gallery {
    pub(crate) source: Source,
    pub(crate) loaded: BTreeMap<String, Picture>,
    pub(super) visible: images::Visibility,
    urls: Vec<String>,
    pending: Option<Arc<ImageRequest>>,
    card: Option<Card>,
    pub(crate) first: usize,
    body: Option<String>,
}

#[cfg(test)]
mod tests;

fn pull_urls(p: &Pull) -> Vec<String> {
    images::screenshot_urls(&images::pr_blocks(&p.body))
        .into_iter()
        .filter(|url| docket_core::forge::image_endpoint(&p.url, &p.body, url).is_some())
        .collect()
}

impl Gallery {
    // Only cards intersecting the decision pane should start network work.
    pub(crate) fn visibility(&self, cx: &Context<Shell>) -> impl IntoElement + use<> {
        let visible = Arc::clone(&self.visible);
        let entity = cx.weak_entity();
        gpui::canvas(
            move |bounds, window, _| {
                let inside = window.content_mask().bounds.intersects(&bounds);
                if visible.swap(inside, std::sync::atomic::Ordering::Relaxed) != inside {
                    window.on_next_frame(move |_, cx| {
                        if let Some(shell) = entity.upgrade() {
                            shell.update(cx, |_, cx| cx.notify());
                        }
                    });
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full()
    }
    pub(crate) fn description(&self) -> images::Description {
        images::Description::remote(&self.urls, self)
    }
    pub(super) fn contains(&self, url: &String) -> bool {
        self.urls.contains(url)
    }
    pub(super) fn previews(&self, t: crate::theme::Theme, cx: &Context<Shell>) -> gpui::Div {
        self.previews_except(std::iter::empty(), t, cx)
    }
    pub(super) fn previews_except<'a>(
        &self,
        skip: impl Iterator<Item = &'a String>,
        t: crate::theme::Theme,
        cx: &Context<Shell>,
    ) -> gpui::Div {
        let skipped: Vec<_> = skip.collect();
        let description = self.description();
        gpui::div().flex().flex_col().children(
            self.urls
                .iter()
                .filter(|url| !skipped.contains(url))
                .enumerate()
                .map(|(i, url)| {
                    let alt = url
                        .rsplit('/')
                        .next()
                        .unwrap_or("Image")
                        .trim_end_matches("?raw=true");
                    Shell::picture_tile(
                        &description,
                        format!("{}-{}-{i}", self.source.project, self.source.target),
                        url,
                        alt,
                        t,
                        cx,
                        Some(Arc::clone(&self.source)),
                    )
                }),
        )
    }
    pub(crate) fn design(&self, enabled: bool) -> Option<Review> {
        Review::remote(&self.card.as_ref()?.question, self, enabled)
    }
    fn state(&self) -> State {
        if self.pending.is_some() {
            State::Fetching
        } else {
            State::Idle
        }
    }
    fn next(&mut self, requested: Option<&str>) -> Option<Source> {
        if !step(self.state(), Event::Demand)
            .is_ok_and(|change| change.effects.contains(&Effect::Fetch))
        {
            return None;
        }
        let url = self.urls.iter().find(|url| {
            requested.is_none_or(|path| path == *url) && !self.loaded.contains_key(*url)
        })?;
        let mut request = self.source.as_ref().clone();
        request.image.clone_from(url);
        let job = Arc::new(request);
        self.pending = Some(Arc::clone(&job));
        Some(job)
    }
    fn finish(&mut self, job: &Source, result: Picture) {
        if self.pending.as_ref().is_some_and(|p| Arc::ptr_eq(p, job))
            && step(self.state(), Event::Reply)
                .is_ok_and(|change| change.effects.contains(&Effect::Settle))
        {
            self.pending = None;
            self.loaded.insert(job.image.clone(), result);
        }
    }
}

impl Session {
    pub(super) fn gallery(&self, project: &str, id: &str) -> Option<&Gallery> {
        self.galleries
            .iter()
            .find(|g| g.source.project == project && g.source.target == id)
    }
    fn wanted(&self) -> Vec<Gallery> {
        let mut out = Vec::new();
        let Some(data) = &self.data else { return out };
        let page = &self.prefs.page;
        for p in self
            .projects()
            .into_iter()
            .filter(|p| page.project.as_ref().is_none_or(|key| key == &p.key))
        {
            let mut add = |id: &str,
                           version: &str,
                           urls: Vec<String>,
                           card: Option<&Card>,
                           body: Option<&str>| {
                if urls.is_empty() {
                    return;
                }
                let source = ImageRequest {
                    v: 1,
                    read: "detail".into(),
                    store: data.store.clone(),
                    project: p.key.clone(),
                    target: id.into(),
                    version: version.into(),
                    image: String::new(),
                };
                out.push(Gallery {
                    source: Arc::new(source),
                    visible: images::Visibility::default(),
                    urls,
                    loaded: BTreeMap::new(),
                    pending: None,
                    card: card.cloned(),
                    first: 0,
                    body: body.map(str::to_owned),
                });
            };
            let sections = &p.sections;
            match page.tab {
                Tab::Questions => {
                    for card in sections.questions.rows.iter().flatten() {
                        let q = &card.question;
                        let urls = q
                            .evidence
                            .iter()
                            .filter(|u| docket_core::forge::image_repo(u).is_some())
                            .cloned()
                            .collect();
                        add(
                            &q.header.id,
                            &card.version,
                            urls,
                            (q.header.kind == Kind::Design).then_some(card),
                            None,
                        );
                    }
                }
                Tab::Steps if page.project.is_some() => {
                    for step in sections.steps.rows.iter().flatten() {
                        if step.state == docket_core::steps::State::Open
                            && let Some(version) = sections
                                .step_versions
                                .as_ref()
                                .and_then(|v| v.get(&step.id))
                        {
                            let urls = step
                                .details
                                .iter()
                                .flat_map(docket_core::steps::Details::images)
                                .chain(&step.evidence)
                                .filter(|u| docket_core::forge::image_repo(u).is_some())
                                .cloned()
                                .collect();
                            add(&step.id, version, urls, None, None);
                        }
                    }
                }
                Tab::Pulls => {
                    for pull in sections.pulls.rows.iter().flatten() {
                        if let Some(version) = &pull.details.image_version {
                            add(&pull.url, version, pull_urls(pull), None, Some(&pull.body));
                        }
                    }
                }
                Tab::Go if page.project.is_some() => {
                    for (id, version, urls) in work_images(&sections.go) {
                        add(id, version, urls, None, None);
                    }
                }
                Tab::Steps | Tab::Go => (),
            }
        }
        out
    }

    fn sync_galleries(&mut self) {
        let mut wanted = self.wanted();
        for g in &mut wanted {
            if let Some(index) = self
                .galleries
                .iter()
                .position(|old| old.source == g.source && old.urls == g.urls)
            {
                *g = self.galleries.swap_remove(index);
            }
        }
        self.galleries = wanted;
    }
}

fn work_images(
    go: &docket_core::remote::Section<docket_core::remote::Work>,
) -> impl Iterator<Item = (&str, &str, Vec<String>)> {
    go.rows
        .iter()
        .flatten()
        .filter(|row| row.approved_by.is_none())
        .filter_map(|row| {
            let version = row.image_version.as_deref()?;
            let urls = docket_core::ticket_pictures::references(row.ticket()?)
                .into_iter()
                .map(str::to_owned)
                .collect();
            Some((row.id.as_str(), version, urls))
        })
}

impl Machines {
    pub(crate) fn work_gallery(&self, id: &str) -> Option<&Gallery> {
        let session = self.session()?;
        session.gallery(session.prefs.page.project.as_deref()?, id)
    }
    pub(crate) fn defect_gallery(&self, source: &Source) -> Option<&Gallery> {
        self.session()?
            .galleries
            .iter()
            .find(|gallery| Arc::ptr_eq(&gallery.source, source))
    }
    pub(crate) fn gallery_mut(&mut self, source: &Source) -> Option<&mut Gallery> {
        self.session_mut()?
            .galleries
            .iter_mut()
            .find(|g| Arc::ptr_eq(&g.source, source))
    }
    pub(crate) fn retry_images(&mut self, source: &Source, url: Option<&str>) {
        if let Some(g) = self.gallery_mut(source) {
            g.loaded
                .retain(|key, result| result.is_ok() || url.is_some_and(|u| key != u));
        }
    }
    pub(crate) fn viewing_design(&self) -> Option<Review> {
        let s = self.session()?;
        let source = s.viewing.as_ref()?;
        s.galleries
            .iter()
            .find(|g| Arc::ptr_eq(&g.source, source))?
            .design(false)
    }
}

impl Shell {
    pub(super) fn prepare_far_images(&mut self, cx: &mut Context<Self>) {
        let m = &mut self.machines;
        if self.inbox.snapshot {
            return;
        }
        #[cfg(test)]
        let fixtures = m.image_fixture.clone();
        let route = m
            .routes
            .iter()
            .find(|r| Some(&r.key) == m.current() && r.state == "connected")
            .cloned();
        let Some(s) = m.session_mut() else { return };
        s.sync_galleries();
        let viewing = self
            .viewer
            .as_ref()
            .and_then(crate::viewer::Viewer::current_defect)
            .and_then(|(target, path)| match target {
                crate::go::pictures::Target::Paired(source) => Some((source, path)),
                crate::go::pictures::Target::Local(_) => None,
            });
        let viewing = match viewing {
            Some((source, _)) if !s.galleries.iter().any(|g| Arc::ptr_eq(&g.source, source)) => {
                self.viewer = None;
                None
            }
            other => other,
        };
        let ticket_pictures = s.prefs.page.tab == Tab::Go;
        let mut retained = 0_usize;
        for g in &mut s.galleries {
            if !g.visible.load(std::sync::atomic::Ordering::Relaxed)
                && s.viewing
                    .as_ref()
                    .is_none_or(|source| !Arc::ptr_eq(source, &g.source))
            {
                retained = retained.saturating_add(g.loaded.len());
                if retained > images::PRELOAD {
                    g.loaded.clear();
                }
            }
        }
        let Some(route) = route.filter(|_| s.state == Connection::Connected) else {
            return;
        };
        if s.galleries.iter().any(|g| g.state() == State::Fetching) {
            return;
        }
        for g in &mut s.galleries {
            let viewing_path = viewing
                .filter(|(source, _)| Arc::ptr_eq(source, &g.source))
                .map(|(_, path)| path);
            if viewing_path.is_none() && !g.visible.load(std::sync::atomic::Ordering::Relaxed) {
                continue;
            }
            let lead = g.urls.first().cloned();
            let requested = if ticket_pictures {
                viewing_path.or(lead.as_deref())
            } else {
                None
            };
            if ticket_pictures {
                g.loaded
                    .retain(|url, _| lead.as_ref() == Some(url) || requested == Some(url));
            }
            #[cfg(test)]
            while let Some(job) = g.next(requested) {
                let result = fixtures
                    .get(&job.image)
                    .ok_or("GitHub unavailable or offline")
                    .and_then(|bytes| images::decode(bytes));
                g.finish(&job, result);
            }
            if let Some(job) = g.next(requested) {
                cx.spawn(async move |this, cx| {
                    let key = route.key.clone();
                    let query = Arc::clone(&job);
                    let result = cx
                        .background_spawn(async move {
                            let bytes = super::transport::picture(&route, &query)?;
                            images::decode(&bytes)
                        })
                        .await;
                    drop(this.update(cx, |shell, cx| {
                        if let Some(session) = shell.machines.sessions.get_mut(&key) {
                            for gallery in &mut session.galleries {
                                gallery.finish(&job, result.clone());
                            }
                            cx.notify();
                        }
                    }));
                })
                .detach();
                return;
            }
        }
    }
    pub(crate) fn far_pick(&mut self, source: &Source, option: &str, cx: &mut Context<Self>) {
        let Some(machine) = self.machines.current().cloned() else {
            return;
        };
        let Some(session) = self.machines.session() else {
            return;
        };
        if session
            .data
            .as_ref()
            .is_none_or(|data| data.store != source.store)
        {
            return;
        }
        let Some(g) = session
            .galleries
            .iter()
            .find(|g| Arc::ptr_eq(&g.source, source))
        else {
            return;
        };
        let Some(card) = g.card.clone() else { return };
        if !g
            .design(true)
            .is_some_and(|r| r.can_pick(&card.question, option))
        {
            return;
        }
        let key = Target {
            machine,
            project: source.project.clone(),
            id: source.target.clone(),
            step: false,
        };
        self.far_click(
            &key,
            &Reviewed::Question(Box::new(card)),
            Click::Reply(docket_wire::Response::Pick(vec![option.into()])),
            cx,
        );
    }
    pub(crate) fn open_far_image(&mut self, source: &Source, url: Option<&str>) {
        let Some(s) = self.machines.session_mut() else {
            return;
        };
        let Some(g) = s.galleries.iter().find(|g| Arc::ptr_eq(&g.source, source)) else {
            return;
        };
        if let Some(review) = g.design(false) {
            s.viewing = Some(Arc::clone(source));
            self.show_review(&review, url);
        } else if let Some(url) = url {
            let pictures = g
                .urls
                .iter()
                .filter_map(|u| {
                    let Ok(image) = g.loaded.get(u)? else {
                        return None;
                    };
                    Some((u.clone(), Arc::clone(image)))
                })
                .collect();
            let entries = g.body.as_deref().map_or_else(
                || {
                    g.urls
                        .iter()
                        .cloned()
                        .map(crate::paired::Entry::Single)
                        .collect()
                },
                crate::paired::entries,
            );
            if let Ok(viewer) = crate::viewer::Viewer::screenshots(pictures, url, entries) {
                s.viewing = None;
                self.desk.image_question = None;
                self.viewer = Some(viewer);
            }
        }
    }
}
