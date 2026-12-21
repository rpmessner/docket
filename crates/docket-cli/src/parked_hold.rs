use docket_core::{
    coordinator::Config,
    pickup::{Hold, HoldKind},
};
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
pub(super) struct ParkedWait<'a> {
    parked_repo: &'a Path,
    #[serde(skip_serializing_if = "Option::is_none")]
    ready_to_resume: Option<bool>,
}

impl<'a> ParkedWait<'a> {
    pub(super) fn observe(hold: &'a Hold, config: &Config, read_succeeded: bool) -> Option<Self> {
        let HoldKind::ParkedRepo(parked_repo) = hold.kind()? else {
            return None;
        };
        let ready = read_succeeded && config.parked_checkout(parked_repo) == Some(false);
        Some(Self {
            parked_repo,
            ready_to_resume: ready.then_some(true),
        })
    }

    pub(super) fn ready(&self) -> bool {
        self.ready_to_resume == Some(true)
    }
}
