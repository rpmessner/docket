//! Resolve one observation before any paste. A failed paste is not a new routing decision.
use super::{Config, Repository, Route, Snapshot};
use std::{collections::BTreeMap, io, path::Path};

#[derive(Debug)]
pub struct Notices {
    pub repo: Route,
    scopes: BTreeMap<String, Route>,
    tickets: Option<Repository>,
    holders: BTreeMap<String, String>,
}

impl Config {
    /// Scope observations for batching new work, not permission to paste.
    #[must_use]
    pub fn notice_scopes(
        &self,
        snapshot: &io::Result<Snapshot>,
    ) -> BTreeMap<std::path::PathBuf, BTreeMap<String, Route>> {
        let Ok(live) = snapshot else {
            return BTreeMap::new();
        };
        self.repos
            .iter()
            .cloned()
            .map(docket_platform::expand_home)
            .filter_map(|root| {
                let Ok(main) = Repository::main_checkout(&root) else {
                    return None;
                };
                let routes = self.initiatives(&main, live);
                (!routes.is_empty()).then_some((root, routes))
            })
            .collect()
    }

    /// Watch-only roots have no ticket authority. Never infer it from a terminal label.
    #[must_use]
    pub fn notices(&self, root: &Path, snapshot: &io::Result<Snapshot>) -> Notices {
        let mut routes = Notices {
            repo: self.resolve(root, snapshot),
            scopes: BTreeMap::new(),
            tickets: None,
            holders: BTreeMap::new(),
        };
        if matches!(routes.repo, Route::NotConfigured | Route::Parked) {
            return routes;
        }
        let (Ok(live), Ok(main)) = (snapshot, Repository::main_checkout(root)) else {
            return routes;
        };
        routes.scopes = self.initiatives(&main, live);
        if routes.scoped()
            && let Ok(repo) = Repository::load(root)
        {
            routes.holders = repo
                .observed_holds(&[])
                .into_iter()
                .filter(|(_, h)| routes.owner(&h.by).is_some())
                .map(|(id, h)| (id, h.by))
                .collect();
            for (id, build) in live.ticket_terminals() {
                if repo.get(&id).is_none() || routes.holders.contains_key(&id) {
                    continue;
                }
                let Some(t) = live.terminals.get(&build.terminal) else {
                    continue;
                };
                let Some(cwd) = &t.cwd else { continue };
                let Some(label) = t.labels.as_ref().and_then(|l| l.ticket.as_deref()) else {
                    continue;
                };
                // A multi-ticket launch has one journal under its primary ticket.
                for primary in crate::herdr::ticket_ids(label) {
                    if let Ok(record) = crate::doc::read_loop(&main, primary)
                        && let Some(owner) = record.launcher(&id, &build.terminal, cwd)
                    {
                        routes.holders.entry(id).or_insert_with(|| owner.to_owned());
                        break;
                    }
                }
            }
            routes.tickets = Some(repo);
        }
        routes
    }
}

impl Notices {
    #[must_use]
    pub fn scoped(&self) -> bool {
        !self.scopes.is_empty()
    }

    pub(crate) fn repair(&self, pull: &crate::remote::Pull) -> &Route {
        let Some(repo) = &self.tickets else {
            return &self.repo;
        };
        self.ticket(pull.ticket_hint(repo).as_deref())
    }
}
impl crate::remote::Pull {
    #[must_use]
    pub fn ticket_hint(&self, repo: &Repository) -> Option<String> {
        let files = self.details.files.iter().flatten().filter_map(|f| {
            f.path
                .strip_prefix("tickets/")?
                .strip_suffix(".md")
                .map(str::to_owned)
        });
        for source in [&self.head, &self.title, &self.body]
            .into_iter()
            .map(|s| crate::forge::mentions(s))
            .chain(std::iter::once(files.collect()))
        {
            let mut ids = source.iter().filter(|id| repo.open_ticket(id).is_some());
            if let Some(first) = ids.next() {
                return ids.all(|id| id == first).then(|| first.clone());
            }
        }
        None
    }
}
impl Notices {
    fn owner(&self, address: &str) -> Option<&Route> {
        std::iter::once(&self.repo)
            .chain(self.scopes.values())
            .find(|route| route.own_address() == Some(address))
    }

    /// New work follows current ancestry. Existing work first checks its live owner.
    #[must_use]
    pub fn ticket(&self, id: Option<&str>) -> &Route {
        let Some(id) = id else { return &self.repo };
        if let Some(route) = self.holders.get(id).and_then(|owner| self.owner(owner)) {
            return route;
        }
        self.tickets
            .as_ref()
            .and_then(|repo| repo.initiative(id))
            .and_then(|scope| self.scopes.get(scope))
            .filter(|route| route.own_address().is_some())
            .unwrap_or(&self.repo)
    }
}
