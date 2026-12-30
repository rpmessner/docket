use crate::{Shell, model::Checkout};
use docket_core::Repository;
use std::path::Path;

impl Shell {
    pub(crate) fn home_status_repos(&self) -> impl Iterator<Item = &Repository> {
        self.model
            .iter()
            .flat_map(crate::model::Model::active_projects)
            .filter(|(_, checkout)| !checkout.watched())
            .filter_map(|(_, checkout)| Checkout::readable(checkout))
    }

    pub(crate) fn home_merged_at(&self, root: &Path, id: &str) -> Option<jiff::Timestamp> {
        self.home.landed.get(root)?.merged.get(id).copied()
    }
}
