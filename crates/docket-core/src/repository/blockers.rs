//! Resolve plan edges without importing foreign tickets into local lists or steering.
use super::{
    BTreeMap, BTreeSet, Path, PathBuf, Repository, RepositoryError, Serialize, Status, Ticket, fs,
    io,
};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ForeignBlocker {
    pub id: String,
    pub repo: Option<PathBuf>,
    pub status: Option<Status>,
    pub error: Option<String>,
    #[serde(skip)]
    pub label: String,
    #[serde(skip)]
    pub title: Option<String>,
    #[serde(skip)]
    pub(crate) decision: Option<crate::Decision>,
    #[serde(skip)]
    pub epic: Option<(String, String)>,
    /// The root's ancestors in its own repo, nearest first.
    #[serde(skip)]
    pub lineage: Vec<String>,
}

impl Ticket {
    pub(crate) fn blocking_epic<'a>(&'a self, repo: &'a Repository) -> Option<&'a Self> {
        self.parent
            .as_deref()
            .and_then(|id| repo.get(id))
            .filter(|t| t.ticket_type == crate::TicketType::Epic)
            .or_else(|| (self.ticket_type == crate::TicketType::Epic).then_some(self))
    }

    #[must_use]
    pub fn blocker_label<'a>(&'a self, id: &'a str) -> &'a str {
        self.foreign_blockers.get(id).map_or(id, |edge| &edge.label)
    }
}

// A foreign read never follows more edges. It waits only READ_LOCK_WAIT for a
// lock: a fork window can briefly hold a copy of an in-process writer's lock,
// but a real writer that outlasts the bound makes the read refuse.
fn read(root: &Path) -> Result<Repository, RepositoryError> {
    if !root.join(".git").try_exists().map_err(|e| io(root, e))? {
        return Repository::local_snapshot(root, None, None);
    }
    let common = Repository::common_dir(root)?;
    let lock = fs::File::open(&common).map_err(|e| io(&common, e))?;
    crate::capacity::lock_shared_within(&lock, crate::capacity::READ_LOCK_WAIT)
        .map_err(|e| io(&common, e))?;
    Repository::local_snapshot(root, None, Some(&common.join(crate::store_paths::ROOT)))
}

impl Repository {
    /// Ancestor epics of a ticket here, nearest first. Unknown ids have none.
    pub(crate) fn lineage(&self, id: &str) -> Vec<String> {
        self.get(id).map_or_else(Vec::new, |t| lineage(self, t))
    }
}

fn lineage(repo: &Repository, ticket: &Ticket) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut ids = Vec::new();
    let mut parent = ticket.parent.as_deref();
    while let Some(id) = parent
        && seen.insert(id)
    {
        ids.push(id.to_owned());
        parent = repo.get(id).and_then(|t| t.parent.as_deref());
    }
    ids
}

#[derive(Default)]
struct Catalog {
    repos: Vec<Repository>,
    failures: Vec<(PathBuf, Option<String>, String)>,
}
impl Catalog {
    fn load(local: &Path, roots: &[PathBuf]) -> Self {
        Self::configured(roots, BTreeSet::from([local.to_owned()]))
    }
    fn configured(roots: &[PathBuf], mut seen: BTreeSet<PathBuf>) -> Self {
        let mut catalog = Self::default();
        for path in roots {
            let root = docket_platform::expand_home(path.clone());
            if !seen.insert(root.clone()) {
                continue;
            }
            match read(&root) {
                Ok(repo) => catalog.repos.push(repo),
                Err(error) => {
                    let prefix = match crate::config::Config::load(&root) {
                        Ok(config) => config.prefix,
                        Err(_unreadable) => None,
                    };
                    catalog.failures.push((root, prefix, error.to_string()));
                }
            }
        }
        catalog
    }
    fn target(&self, id: &str) -> Result<&Repository, String> {
        let prefix = id.split_once('-').map(|(p, _)| p);
        let mut matches = self
            .repos
            .iter()
            .filter(|r| r.prefix() == prefix || r.get(id).is_some());
        let found = matches.next();
        if matches.next().is_some() {
            return Err(format!(
                "ambiguous blocker prefix for {id}; configure unique prefixes"
            ));
        }
        if let Some((path, _, reason)) = self
            .failures
            .iter()
            .find(|(_, p, _)| p.as_deref() == prefix || (p.is_none() && found.is_none()))
        {
            return Err(format!(
                "unreadable repo {} for blocker {id}: {reason}",
                path.display()
            ));
        }
        found.ok_or_else(|| format!("missing blocker: {id}; repo not configured"))
    }
    fn edge(&self, id: &str) -> ForeignBlocker {
        let target = self.target(id);
        let repo = match &target {
            Ok(r) => Some(r.root.clone()),
            Err(_unresolved) => None,
        };
        let name = repo
            .as_deref()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .unwrap_or("unresolved");
        let label = format!("{name} · {id}");
        let blocker = target.and_then(|r| {
            r.get(id)
                .map(|t| (r, t))
                .ok_or_else(|| format!("missing blocker: {id} in {}", r.root.display()))
        });
        let (status, decision, title, epic, lineage, error) = match blocker {
            Ok((r, t)) => (
                Some(t.status()),
                Some(t.decision().clone()),
                Some(t.title.clone()),
                t.blocking_epic(r).map(|e| (e.id.clone(), e.title.clone())),
                lineage(r, t),
                None,
            ),
            Err(reason) => (None, None, None, None, Vec::new(), Some(reason)),
        };
        ForeignBlocker {
            id: id.to_owned(),
            repo,
            status,
            error,
            label,
            decision,
            title,
            epic,
            lineage,
        }
    }
    fn cycle(&self, local: &Repository, start: &Ticket) -> bool {
        let mut pending: Vec<_> = start.blocked_by.iter().collect();
        let mut seen = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if id == &start.id {
                return true;
            }
            if seen.insert(id)
                && let Some(next) = local.get(id).or_else(|| match self.target(id) {
                    Ok(r) => r.get(id),
                    Err(_unresolved) => None,
                })
            {
                pending.extend(&next.blocked_by);
            }
        }
        false
    }
}
impl Repository {
    pub(super) fn configured_ask_root(id: &str, roots: &[PathBuf]) -> Option<PathBuf> {
        let catalog = Catalog::configured(roots, BTreeSet::new());
        let Ok(repo) = catalog.target(id) else {
            return None;
        };
        Some(repo.root.clone())
    }
    pub(super) fn configured_target(
        &self,
        id: &str,
        roots: &[PathBuf],
    ) -> Option<(PathBuf, Status)> {
        let catalog = Catalog::load(&self.root, roots);
        let Ok(repo) = catalog.target(id) else {
            return None;
        };
        Some((repo.root.clone(), repo.get(id)?.status()))
    }
    pub(super) fn configured_statuses<'a>(
        &self,
        ids: BTreeSet<&'a str>,
        roots: &[PathBuf],
    ) -> BTreeMap<&'a str, Status> {
        if ids.is_empty() {
            return BTreeMap::new();
        }
        let catalog = Catalog::load(&self.root, roots);
        ids.into_iter()
            .filter_map(|id| {
                let Ok(repo) = catalog.target(id) else {
                    return None;
                };
                Some((id, repo.get(id)?.status()))
            })
            .collect()
    }

    pub(super) fn foreign(&self, id: &str) -> bool {
        let Some((prefix, _)) = id.split_once('-') else {
            return false;
        };
        crate::valid_id(id)
            && self.prefix() != Some(prefix)
            && !self
                .tickets
                .keys()
                .any(|local| local.split_once('-').is_some_and(|(p, _)| p == prefix))
    }
    pub(super) fn resolve_blockers(&mut self) {
        self.resolve_with(None);
    }
    /// Join dependencies using the same configured roots as the window's other views.
    pub(super) fn resolve_with(&mut self, roots: Option<&[PathBuf]>) {
        self.dependency_errors.clear();
        let mut catalog = None;
        for ticket in self.tickets.values_mut() {
            ticket.foreign_blockers.clear();
        }
        let mut edges = BTreeMap::new();
        for ticket in self.tickets.values() {
            for id in &ticket.blocked_by {
                if self.get(id).is_some() {
                    continue;
                }
                let sources = catalog.get_or_insert_with(|| {
                    if let Some(paths) = roots {
                        return Catalog::load(&self.root, paths);
                    }
                    match crate::coordinator::Config::read() {
                        Ok(config) => Catalog::load(&self.root, &config.repos),
                        Err(error) => Catalog {
                            repos: Vec::new(),
                            failures: vec![(PathBuf::from("config.toml"), None, error.to_string())],
                        },
                    }
                });
                let edge = sources.edge(id);
                if let Some(error) = &edge.error {
                    self.dependency_errors
                        .push((ticket.id.clone(), error.clone()));
                }
                edges.insert((ticket.id.clone(), id.clone()), edge);
            }
        }
        if let Some(sources) = catalog {
            for ticket in self.tickets.values().filter(|t| !t.blocked_by.is_empty()) {
                if sources.cycle(self, ticket) {
                    self.dependency_errors.push((
                        ticket.id.clone(),
                        format!("blocked_by cycle through {}", ticket.id),
                    ));
                }
            }
        }
        for ((waiting, id), edge) in edges {
            if let Some(t) = self.tickets.get_mut(&waiting) {
                t.foreign_blockers.insert(id, edge);
            }
        }
    }
    #[must_use]
    pub fn blocker_closed(&self, ticket: &Ticket, id: &str) -> bool {
        if self.board_active()
            && let Some(blocker) = self.get(id)
        {
            return blocker.column() == crate::column::Column::Done
                || (!blocker.on_board() && blocker.status() == Status::Closed);
        }
        matches!(
            self.get(id)
                .map(Ticket::status)
                .or_else(|| ticket.foreign_blockers.get(id)?.status),
            Some(Status::Closed)
        )
    }
}
