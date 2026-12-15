//! Review one validated store snapshot. Each fetch gets a fresh identity, even
//! when a card is reopened with the same URLs. Only the original slot can settle.
use super::{Kind, Question, waiting};
use crate::{pulls::images, viewer::Viewer};
use gpui::RenderImage;
use std::{ffi::OsStr, path::Path, sync::Arc};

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

struct Picture {
    option: String,
    change: String,
    url: String,
    state: State,
    pending: Option<Arc<str>>,
    result: Option<ResultImage>,
}

struct Fetch(Arc<str>);
impl Fetch {
    // Run on the background executor, just like pull screenshots.
    fn run(self, cache: &Path, path: Option<&OsStr>) -> (Self, ResultImage) {
        let result = images::load(cache, &self.0, path);
        (self, result)
    }
}

struct Review {
    card: Question,
    pictures: Vec<Picture>,
}

impl Review {
    fn respond(&self, shell: &mut super::Shell, response: super::Response) -> Result<(), String> {
        let id = &self.card.header.id;
        if shell.question(id) != Some(&self.card) || self.superseded_by(shell.questions()).is_some()
        {
            return Err("This design changed. Refresh the proposal.".into());
        }
        if let super::Response::Pick(options) = &response
            && !matches!(options.as_slice(), [one] if self.can_pick(&self.card, one))
        {
            return Err("Review all images for this option before picking it.".into());
        }
        shell.respond(id, response)
    }

    fn superseded_by<'a>(&self, rows: &'a [Question]) -> Option<&'a str> {
        rows.iter()
            .find(|q| q.header.supersedes.as_ref() == Some(&self.card.header.id))
            .map(|q| q.header.id.as_str())
    }

    fn new(card: &Question) -> Result<Self, &'static str> {
        let h = &card.header;
        if h.kind != Kind::Design {
            return Err("Not a design question");
        }
        let mapping = h.design_options.as_ref().ok_or("Missing proposal")?;
        let mut pictures = Vec::new();
        for option in &h.options {
            for (change, urls) in mapping.changes(option).ok_or("Missing option")? {
                if urls.is_empty() {
                    return Err("Missing change images");
                }
                for url in urls {
                    if pictures.len() >= images::COUNT {
                        return Err("Too many proposal images");
                    }
                    if card.evidence.get(pictures.len()) != Some(url) {
                        return Err("Proposal images do not match evidence");
                    }
                    pictures.push(Picture {
                        option: option.clone(),
                        change: change.into(),
                        url: url.clone(),
                        state: State::Idle,
                        pending: None,
                        result: None,
                    });
                }
            }
        }
        if pictures.is_empty() {
            return Err("Missing proposal images");
        }
        Ok(Self {
            card: card.clone(),
            pictures,
        })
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

    fn can_pick(&self, card: &Question, option: &str) -> bool {
        card == &self.card
            && waiting(card)
            && card.header.options.iter().any(|key| key == option)
            && self
                .pictures
                .iter()
                .filter(|p| p.option == option)
                .all(|p| p.state == State::Loaded)
    }

    fn viewer(&self, option: &str, start: Option<&str>) -> Result<Viewer, String> {
        let available: Vec<_> = self
            .pictures
            .iter()
            .filter(|p| p.option == option)
            .filter_map(|p| {
                let Ok(image) = p.result.as_ref()? else {
                    return None;
                };
                Some((p.url.clone(), Arc::clone(image)))
            })
            .collect();
        let url = start
            .or_else(|| available.first().map(|(url, _)| url.as_str()))
            .ok_or("No preview available")?
            .to_owned();
        Viewer::screenshots(available, &url)
    }
}

#[cfg(test)]
mod tests;
