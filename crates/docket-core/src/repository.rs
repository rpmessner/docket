mod blockers;
mod columns;
pub use blockers::ForeignBlocker;
pub use columns::CutoverRow;
mod store;
pub(crate) use store::work_branch;
pub use store::{FirstReceipt, PauseBuilds, PauseImpact, PauseReceipt, message, steps};
pub(crate) use store::{read as read_record, records::Records};
mod write;
pub use write::{
    EpicParkPreview, EpicRestore, EpicRestoreReceipt, GoReceipt, ParkedEpic, Triage, TriageReceipt,
    WindowTriageUndo, Withdrawal,
};
pub(crate) use write::{WorkUndo, global_limit};

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt, fs,
    path::{Path, PathBuf},
    process::Command,
};

use serde::Serialize;

use crate::{Approval, Decision, ParseError, Status, Ticket, TicketType, natural_cmp, ticket};

#[derive(Debug)]
pub enum RepositoryError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse {
        path: PathBuf,
        source: ParseError,
    },
    Invalid {
        path: PathBuf,
        reason: String,
    },
}
impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Parse { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Invalid { path, reason } => write!(f, "{}: {reason}", path.display()),
        }
    }
}
impl Error for RepositoryError {}
pub(crate) fn invalid(path: &Path, reason: impl Into<String>) -> RepositoryError {
    RepositoryError::Invalid {
        path: path.into(),
        reason: reason.into(),
    }
}
pub(crate) fn io(path: &Path, source: std::io::Error) -> RepositoryError {
    RepositoryError::Io {
        path: path.into(),
        source,
    }
}

#[derive(Debug, Default)]
struct HoldSnapshot {
    records: BTreeMap<String, crate::pickup::Hold>,
    unreadable: BTreeSet<String>,
    approvals: BTreeSet<String>,
}

/// One validated checkout snapshot, including live steering at read time.
#[derive(Debug, Default)]
struct EpicWork {
    children: usize,
    closed: usize,
    open_descendants: usize,
}

#[derive(Debug)]
pub struct Repository {
    board_at: Option<jiff::Timestamp>,
    work: BTreeMap<String, EpicWork>,
    pub root: PathBuf,
    pub(crate) config: crate::config::Config,
    tickets: BTreeMap<String, Ticket>,
    legacy: BTreeMap<String, ticket::GoMark>,
    kept: BTreeMap<String, ticket::GoMark>,
    pub(crate) conflicts: BTreeSet<String>,
    stale: Vec<String>,
    unknown: Vec<String>,
    holds: Box<HoldSnapshot>,
    pauses: BTreeMap<String, crate::pause::Pause>,
    first: crate::first::List,
    hashes: BTreeMap<String, String>,
    parked_epics: Vec<ParkedEpic>,
    pub repo_limit: Option<u32>,
    pub(crate) dependency_errors: Vec<(String, String)>,
    /// Set only for a project that follows its settings (docket-n0r.4).
    follows: Option<Follows>,
}

/// What a project that follows its settings says about starting work.
#[derive(Debug)]
struct Follows {
    settings: crate::rules::Settings,
    store: crate::settings::Store,
    /// Where a build records that settings started it, beside its rule copy.
    started: PathBuf,
}

/// How a ticket without its own Go is covered after a load.
enum Plan {
    Inherit(Option<String>),
    Alone,
    Clear,
}

#[derive(Debug, Serialize)]
pub struct Tree<'a> {
    #[serde(flatten)]
    pub ticket: &'a Ticket,
    pub children: Vec<Self>,
}

fn children<'a>(ordered: &[&'a Ticket], parent: Option<&str>) -> Vec<Tree<'a>> {
    ordered
        .iter()
        .copied()
        .filter(|ticket| ticket.parent.as_deref() == parent)
        .map(|ticket| Tree {
            ticket,
            children: children(ordered, Some(&ticket.id)),
        })
        .collect()
}

impl Repository {
    /// Resolve git's current checkout, including linked worktrees and subdirectories.
    ///
    /// # Errors
    /// Returns an error outside a checkout or when git cannot be executed.
    pub fn discover(directory: &Path) -> Result<PathBuf, RepositoryError> {
        let output = Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .current_dir(directory)
            .output()
            .map_err(|error| io(directory, error))?;
        if !output.status.success() {
            let bare = Command::new("git")
                .args(["rev-parse", "--is-bare-repository"])
                .current_dir(directory)
                .output()
                .is_ok_and(|result| result.status.success() && result.stdout == b"true\n");
            return Err(invalid(
                directory,
                if bare {
                    "not inside a git checkout: Git reports it as bare"
                } else {
                    "not inside a git checkout"
                },
            ));
        }
        let root = String::from_utf8(output.stdout)
            .map_err(|error| invalid(directory, error.to_string()))?;
        Ok(PathBuf::from(root.trim_end_matches('\n')))
    }

    /// Read and validate all files and graph relationships before exposing any ticket.
    ///
    /// # Errors
    /// Reports non-regular files, invalid UTF-8/frontmatter, missing edges and cycles.
    pub fn load(root: &Path) -> Result<Self, RepositoryError> {
        Self::load_with(root, None)
    }

    /// Use the caller's configured checkout list, or read it lazily for foreign edges.
    /// # Errors
    /// Reports the same local failures as `load`.
    pub fn load_with(root: &Path, roots: Option<&[PathBuf]>) -> Result<Self, RepositoryError> {
        Self::load_with_pause_cleanup(root, roots, true)
    }

    /// Read the migration inputs without removing superseded pauses from disk.
    /// # Errors
    /// Reports the same local read errors as `load_with`.
    pub fn load_for_column_preview(
        root: &Path,
        roots: &[PathBuf],
    ) -> Result<Self, RepositoryError> {
        Self::load_with_pause_cleanup(root, Some(roots), false)
    }

    fn load_with_pause_cleanup(
        root: &Path,
        roots: Option<&[PathBuf]>,
        cleanup: bool,
    ) -> Result<Self, RepositoryError> {
        let mut repo = if root.join(".git").try_exists().map_err(|e| io(root, e))? {
            let common = Self::common_dir(root)?;
            let lock = fs::File::open(&common).map_err(|e| io(&common, e))?;
            lock.lock_shared().map_err(|e| io(&common, e))?;
            let mut repo =
                Self::local_snapshot(root, None, Some(&common.join(crate::store_paths::ROOT)))?;
            repo.read_parked_epics();
            repo
        } else {
            Self::local_snapshot(root, None, None)?
        };
        if !repo.board_active() {
            repo.first = docket_platform::data_dir()
                .and_then(|data| crate::first::List::read(&data))
                .unwrap_or_else(|_| crate::first::List::default());
            repo.settle_pauses(roots, cleanup)?;
        }
        repo.resolve_with(roots);
        Ok(repo)
    }

    /// Whether the project follows its settings; if so, remember how it starts work.
    /// Without the marker nothing changes. Settings that cannot be read, with no last good
    /// copy, ask for the owner's Go on every ticket, the strictest choice.
    fn read_follows(&mut self, root: &Path) -> bool {
        let Some(store) = crate::settings::Store::following(root) else {
            return false;
        };
        let settings = match store.effective(jiff::Timestamp::now()) {
            Some(
                crate::settings::Effective::Current(values)
                | crate::settings::Effective::LastGood { values, .. },
            ) => values.settings(),
            None => {
                let mut strict =
                    crate::rules::Settings::template(crate::rules::Template::Production);
                strict.go = crate::rules::GoScope::EveryTicket;
                strict
            }
        };
        self.follows = Some(Follows {
            settings,
            started: store.started_alone_dir(),
            store,
        });
        true
    }

    /// Record that the project's settings started `id`, so its type is fixed from here on
    /// (a later relabel neither starts nor stops it). A project that does not follow its
    /// settings, or a ticket they did not start, records nothing.
    /// # Errors
    /// A failed write.
    pub fn record_started_alone(&self, id: &str) -> std::io::Result<bool> {
        let Some(follows) = &self.follows else {
            return Ok(false);
        };
        if !matches!(
            self.get(id).map(Ticket::decision),
            Some(Decision::Go(Approval::Settings { .. }))
        ) {
            return Ok(false);
        }
        fs::create_dir_all(&follows.started)?;
        let mut file = tempfile::NamedTempFile::new_in(&follows.started)?;
        // Line one is the type that made it start alone; a marker that names anything else
        // keeps nothing going.
        let ticket_type = self.get(id).map_or("", |t| t.ticket_type.as_str());
        std::io::Write::write_all(
            &mut file,
            format!("{ticket_type}\n{}\n", jiff::Timestamp::now()).as_bytes(),
        )?;
        file.as_file().sync_all()?;
        file.persist(follows.started.join(id))
            .map_err(|e| e.error)?;
        Ok(true)
    }

    fn source_hash(path: &Path, text: &str) -> Result<String, RepositoryError> {
        use sha2::{Digest as _, Sha256};
        Sha256::digest(text.as_bytes()).iter().try_fold(
            String::with_capacity(64),
            |mut hex, byte| {
                use std::fmt::Write as _;
                write!(hex, "{byte:02x}").map_err(|e| invalid(path, e.to_string()))?;
                Ok(hex)
            },
        )
    }

    fn load_snapshot(
        root: &Path,
        sources: Option<&mut BTreeMap<PathBuf, String>>,
        store: Option<&Path>,
    ) -> Result<Self, RepositoryError> {
        let mut repo = Self::local_snapshot(root, sources, store)?;
        if !repo.board_active()
            && let Some(store) = store
        {
            repo.settle_local_pauses_locked(store)?;
        }
        repo.resolve_blockers();
        Ok(repo)
    }

    /// Record the single prefix found in existing tickets without rewriting them.
    /// # Errors
    /// Refuses invalid tickets, ambiguous prefixes and existing config.
    pub fn adopt(root: &Path) -> Result<String, RepositoryError> {
        Self::with_write_lock(root, || {
            let repo = Self::local_snapshot(root, None, None)?;
            let mut prefixes = repo
                .tickets
                .keys()
                .filter_map(|id| id.split_once('-').map(|p| p.0));
            let prefix = prefixes
                .next()
                .ok_or_else(|| invalid(root, "no ticket IDs to adopt"))?;
            if prefixes.any(|other| other != prefix) {
                return Err(invalid(root, "mixed ticket prefixes"));
            }
            Self::publish(
                &root.join("docket.toml"),
                &format!("prefix = \"{prefix}\"\n"),
                false,
                "",
                || Ok(()),
            )?;
            Ok(prefix.to_owned())
        })
    }

    fn local_snapshot(
        root: &Path,
        mut sources: Option<&mut BTreeMap<PathBuf, String>>,
        store: Option<&Path>,
    ) -> Result<Self, RepositoryError> {
        let directory = root.join("tickets");
        let metadata = fs::symlink_metadata(&directory).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                invalid(&directory, "missing tickets/; run docket init --prefix app for a new repo, or mkdir tickets if docket.toml exists")
            } else {
                io(&directory, error)
            }
        })?;
        if !metadata.is_dir() {
            return Err(invalid(
                &directory,
                "expected a real directory, not a symlink",
            ));
        }
        let mut paths = fs::read_dir(&directory)
            .map_err(|error| io(&directory, error))?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| io(&directory, error))?;
        paths.sort();
        let mut hashes = BTreeMap::new();
        let mut tickets = BTreeMap::new();
        let mut legacy = BTreeMap::new();
        let (column_paths, ticket_paths): (Vec<_>, Vec<_>) = paths
            .into_iter()
            .partition(|path| columns::ticket_id(path).is_some());
        for path in ticket_paths {
            if path.extension().is_none_or(|extension| extension != "md") {
                continue;
            }
            if !fs::symlink_metadata(&path)
                .map_err(|error| io(&path, error))?
                .is_file()
            {
                return Err(invalid(
                    &path,
                    "expected regular file, not directory or symlink",
                ));
            }
            let text = fs::read_to_string(&path).map_err(|error| io(&path, error))?;
            let (ticket, mark) =
                crate::codec::parse_stored(&text).map_err(|source| RepositoryError::Parse {
                    path: path.clone(),
                    source,
                })?;
            if path.file_stem().and_then(|name| name.to_str()) != Some(ticket.id.as_str()) {
                return Err(invalid(&path, "id must match filename"));
            }
            hashes.insert(ticket.id.clone(), Self::source_hash(&path, &text)?);
            if let Some(files) = &mut sources {
                files.insert(path, text);
            }
            if let Some(mark) = mark {
                legacy.insert(ticket.id.clone(), mark);
            }
            tickets.insert(ticket.id.clone(), ticket);
        }
        for path in column_paths {
            let ticket = columns::ticket_id(&path)
                .and_then(|id| tickets.get_mut(id))
                .ok_or_else(|| invalid(&path, "column record has no matching ticket"))?;
            ticket.column_move = columns::read(&path)?;
        }
        let mut repository = Self {
            board_at: None,
            root: root.into(),
            work: BTreeMap::new(),
            legacy,
            kept: BTreeMap::new(),
            conflicts: BTreeSet::new(),
            stale: Vec::new(),
            unknown: Vec::new(),
            holds: Box::default(),
            pauses: BTreeMap::new(),
            first: crate::first::List::default(),
            hashes,
            parked_epics: Vec::new(),
            repo_limit: None,
            dependency_errors: Vec::new(),
            follows: None,
            config: crate::config::Config::load(root)?,
            tickets,
        };
        repository.load_board()?;
        repository.validate()?;
        repository.load_admission(root, store)?;
        Ok(repository)
    }

    fn load_admission(&mut self, root: &Path, store: Option<&Path>) -> Result<(), RepositoryError> {
        let mut marks = self.legacy.clone();
        if let Some(dir) = store {
            self.join_store(dir, &mut marks)?;
        }
        if self.board_active() {
            return Ok(());
        }
        for (id, go) in marks {
            if let Some(ticket) = self.tickets.get_mut(&id) {
                if ticket.is_backlogged() {
                    self.conflicts.insert(id);
                } else {
                    ticket.load_mark(go);
                }
            }
        }
        self.read_follows(root);
        self.resolve_inheritance();
        Ok(())
    }

    /// Prefer docket.toml, then the Docket registry, then unambiguous ticket IDs.
    #[must_use]
    pub fn prefix(&self) -> Option<&str> {
        if let Some(prefix) = self.config.prefix.as_deref() {
            return Some(prefix);
        }
        let prefixes: BTreeSet<_> = self
            .tickets
            .keys()
            .filter_map(|id| id.split_once('-').map(|(prefix, _)| prefix))
            .collect();
        if prefixes.len() == 1 {
            prefixes.first().copied()
        } else {
            None
        }
    }

    #[must_use]
    pub fn initiative(&self, id: &str) -> Option<&str> {
        // Validation guarantees a complete, acyclic parent chain.
        let mut root = self.get(id)?;
        while let Some(parent) = &root.parent {
            root = self.get(parent)?;
        }
        (root.ticket_type == TicketType::Epic).then_some(root.id.as_str())
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Ticket> {
        self.tickets.get(id)
    }

    #[must_use]
    pub fn open_ticket(&self, id: &str) -> Option<&Ticket> {
        self.get(id)
            .filter(|t| t.status() != Status::Closed && !t.is_backlogged())
    }

    #[must_use]
    pub fn list(&self, status: Option<&str>, ticket_type: Option<&str>) -> Vec<&Ticket> {
        let mut tickets: Vec<_> = self
            .tickets
            .values()
            .filter(|ticket| {
                status.is_none_or(|value| value == ticket.status().as_str())
                    && ticket_type.is_none_or(|value| value == ticket.ticket_type.as_str())
            })
            .collect();
        tickets.sort_by(|a, b| natural_cmp(&a.id, &b.id));
        tickets
    }

    #[must_use]
    pub fn ready(&self, status: Option<&str>, ticket_type: Option<&str>) -> Vec<&Ticket> {
        self.ready_with_live(status, ticket_type, None)
    }

    #[must_use]
    pub fn ready_with_live(
        &self,
        status: Option<&str>,
        ticket_type: Option<&str>,
        live: Option<&BTreeSet<String>>,
    ) -> Vec<&Ticket> {
        if self.board_active() {
            return self.ready_columns(status, ticket_type);
        }
        let mut tickets = self.list(status, ticket_type);
        tickets.retain(|ticket| {
            ticket.ticket_type != TicketType::Epic
                && matches!(
                    crate::graph::state(self, ticket, live),
                    crate::graph::State::Ready
                )
        });
        tickets.sort_by(|a, b| {
            a.priority
                .cmp(&b.priority)
                .then_with(|| a.created.cmp(&b.created))
                .then_with(|| natural_cmp(&a.id, &b.id))
        });
        tickets
    }

    pub(crate) fn approved_work(&self) -> impl Iterator<Item = &Ticket> {
        self.tickets.values().filter(|t| {
            t.ticket_type != TicketType::Epic
                && t.status() != Status::Closed
                && matches!(t.decision(), Decision::Go(_))
        })
    }

    /// Closed dependants and their known, still-open blockers (including foreign edges).
    pub fn review_edges(&self) -> impl Iterator<Item = (&str, &str)> {
        self.tickets
            .values()
            .filter(|t| t.status() == Status::Closed)
            .flat_map(move |t| {
                t.blocked_by.iter().filter_map(move |id| {
                    let status = self
                        .get(id)
                        .map(Ticket::status)
                        .or_else(|| t.foreign_blockers.get(id)?.status)?;
                    (status != Status::Closed).then_some((t.id.as_str(), id.as_str()))
                })
            })
    }

    /// Direct child count for an open epic awaiting closure. Parked descendants
    /// and open sub-epics still count as outstanding work.
    #[must_use]
    pub fn finished_epic(&self, id: &str) -> Option<usize> {
        self.open_ticket(id)?;
        let work = self.work.get(id)?;
        (work.open_descendants == 0).then_some(work.children)
    }

    /// Counts the closed and total direct children of an epic, including Backlog.
    #[must_use]
    pub fn epic_counts(&self, id: &str) -> Option<(usize, usize)> {
        self.work.get(id).map(|work| (work.closed, work.children))
    }

    pub(crate) fn open_below(&self, id: &str) -> bool {
        self.work.get(id).is_some_and(|w| w.open_descendants != 0)
    }

    /// Predict the notice from the locked pre-close snapshot, even when an
    /// intervening parent was closed out of order.
    #[must_use]
    pub fn epic_finished_by(&self, id: &str) -> Option<(&str, usize)> {
        let ticket = self.get(id).filter(|t| t.status() != Status::Closed)?;
        let mut next = ticket.parent.as_deref();
        while let Some(parent) = next {
            if let Some(work) = self.work.get(parent)
                && work.open_descendants == 1
                && self.open_ticket(parent).is_some()
            {
                return Some((parent, work.children));
            }
            next = self.get(parent)?.parent.as_deref();
        }
        None
    }

    #[must_use]
    pub fn waiting_go(&self, live: Option<&BTreeSet<String>>) -> Vec<&Ticket> {
        let mut rows: Vec<_> = self
            .tickets
            .values()
            .filter(|t| !self.work.contains_key(&t.id) && t.unmarked())
            .collect();
        rows.sort_by(|a, b| {
            b.created
                .cmp(&a.created)
                .then_with(|| natural_cmp(&a.id, &b.id))
        });
        rows.sort_by_cached_key(|t| {
            crate::graph::state(self, t, live) != crate::graph::State::Ready
        });
        rows
    }

    fn resolve_inheritance(&mut self) {
        let plans: Vec<_> = self
            .tickets
            .values()
            .filter(|t| t.status() != Status::Closed && !t.is_backlogged() && t.own_go().is_none())
            .filter_map(|t| self.plan(t).map(|plan| (t.id.clone(), plan)))
            .collect();
        for (id, plan) in plans {
            if let Some(ticket) = self.tickets.get_mut(&id) {
                match plan {
                    Plan::Inherit(epic) => ticket.inherit(epic),
                    Plan::Alone => ticket.start_alone(),
                    Plan::Clear => ticket.clear_unowned(),
                }
            }
        }
    }

    /// What covers `t` when it has no Go of its own. Without the settings marker this is
    /// today's rule: the Go of an approved epic above it.
    fn plan(&self, t: &Ticket) -> Option<Plan> {
        let epic = self.approved_ancestor(t).map(|p| p.id.clone());
        let inherited = || {
            if epic.is_some() {
                Some(Plan::Inherit(epic.clone()))
            } else {
                matches!(t.decision(), Decision::Go(Approval::Inherited { .. }))
                    .then_some(Plan::Inherit(None))
            }
        };
        let Some(follows) = &self.follows else {
            return inherited();
        };
        if t.ticket_type == TicketType::Epic {
            return inherited();
        }
        // Once the build starts its type is fixed: the record says settings started it.
        if t.status() == Status::InProgress {
            let recorded =
                fs::read_to_string(follows.started.join(&t.id)).unwrap_or_else(|_| String::new());
            return if matches!(recorded.lines().next(), Some("bug" | "chore")) {
                Some(Plan::Alone)
            } else {
                inherited()
            };
        }
        let Ok(exceptions) = follows.store.ticket_rules(&t.id) else {
            return Some(Plan::Clear);
        };
        match crate::rules::answer_with_exceptions(
            &follows.settings,
            crate::rules::Ticket::read(self, t),
            None,
            exceptions.entries(),
        )
        .start
        {
            crate::rules::Start::OwnMark => Some(Plan::Clear),
            crate::rules::Start::EpicMark => {
                if epic.is_some() {
                    inherited()
                } else {
                    Some(Plan::Clear)
                }
            }
            crate::rules::Start::Alone => {
                if epic.is_some() {
                    inherited()
                } else {
                    Some(Plan::Alone)
                }
            }
        }
    }

    #[must_use]
    pub fn go_source(&self, id: &str) -> Option<&Ticket> {
        let ticket = self.get(id)?;
        match ticket.decision() {
            Decision::Go(Approval::Own { .. } | Approval::Settings { .. }) => Some(ticket),
            Decision::Go(Approval::Inherited { go_from }) => self.get(go_from),
            Decision::Backlog { .. } | Decision::Undecided => None,
        }
    }

    /// The ticket whose Go covers `id`. A settings start is nobody's Go, so it has none.
    #[must_use]
    pub fn go_approver(&self, id: &str) -> Option<&str> {
        if matches!(
            self.get(id).map(Ticket::decision),
            Some(Decision::Go(Approval::Settings { .. }))
        ) {
            return None;
        }
        self.go_source(id).map(|t| t.id.as_str())
    }

    #[must_use]
    pub fn ready_go(&self, status: Option<&str>, ticket_type: Option<&str>) -> Vec<&Ticket> {
        self.ready_go_with_live(status, ticket_type, None)
    }

    #[must_use]
    pub fn ready_go_with_live(
        &self,
        status: Option<&str>,
        ticket_type: Option<&str>,
        live: Option<&BTreeSet<String>>,
    ) -> Vec<&Ticket> {
        if self.board_active() {
            return Vec::new();
        }
        let mut tickets = self.list(status, ticket_type);
        tickets.retain(|t| {
            t.ticket_type != TicketType::Epic
                && self.go_source(&t.id).is_some()
                && crate::graph::eligibility(self, t, live) == crate::graph::State::Ready
        });
        tickets.sort_by(|a, b| {
            a.priority
                .cmp(&b.priority)
                .then_with(|| natural_cmp(&a.id, &b.id))
        });
        tickets
    }

    fn ready_columns(&self, status: Option<&str>, ticket_type: Option<&str>) -> Vec<&Ticket> {
        let mut tickets = self.list(status, ticket_type);
        tickets
            .retain(|ticket| ticket.on_board() && ticket.column() == crate::column::Column::Ready);
        tickets.sort_by_key(|ticket| (ticket.priority, &ticket.created));
        tickets
    }

    /// The graph state an open, non-epic ticket that has no Go would have once
    /// approved, for the forecast of approving it. `None` for any other ticket.
    #[must_use]
    pub fn unapproved_state(
        &self,
        ticket: &Ticket,
        live: Option<&BTreeSet<String>>,
    ) -> Option<crate::graph::State> {
        (ticket.ticket_type != TicketType::Epic
            && ticket.status() != Status::Closed
            && self.go_source(&ticket.id).is_none())
        .then(|| crate::graph::state_if_approved(self, ticket, live))
    }

    #[must_use]
    pub fn tree(&self, id: &str) -> Option<Tree<'_>> {
        self.get(id).map(|ticket| Tree {
            ticket,
            children: children(&self.list(None, None), Some(id)),
        })
    }

    #[must_use]
    pub fn roots(&self) -> Vec<Tree<'_>> {
        children(&self.list(None, None), None)
    }

    fn validate(&mut self) -> Result<(), RepositoryError> {
        let mut work = BTreeMap::<String, EpicWork>::new();
        for ticket in self.tickets.values() {
            let path = self.root.join("tickets").join(format!("{}.md", ticket.id));
            if let Some(parent) = &ticket.parent
                && !self.tickets.contains_key(parent)
            {
                return Err(invalid(&path, format!("missing parent: {parent}")));
            }
            for blocker in &ticket.blocked_by {
                if !self.tickets.contains_key(blocker) && !self.foreign(blocker) {
                    return Err(invalid(&path, format!("missing blocker: {blocker}")));
                }
            }
            self.check_cycle(ticket, false, &path)?;
            self.check_cycle(ticket, true, &path)?;
            let mut parent = ticket.parent.as_deref();
            let mut ancestors = BTreeSet::new();
            while let Some(ancestor) = parent.and_then(|id| self.get(id)) {
                if !ancestors.insert(&ancestor.id) {
                    return Err(invalid(&path, "parent cycle"));
                }
                if ancestor.ticket_type == TicketType::Epic {
                    let entry = work.entry(ancestor.id.clone()).or_default();
                    if ticket.parent.as_ref() == Some(&ancestor.id) {
                        entry.children = entry.children.saturating_add(1);
                        if ticket.status() == Status::Closed {
                            entry.closed = entry.closed.saturating_add(1);
                        }
                    }
                    if ticket.status() != Status::Closed {
                        entry.open_descendants = entry.open_descendants.saturating_add(1);
                    }
                }
                if ancestor.ticket_type == TicketType::Epic
                    && ticket.blocked_by.contains(&ancestor.id)
                {
                    return Err(invalid(
                        &path,
                        format!("epic {} cannot block its own child", ancestor.id),
                    ));
                }
                parent = ancestor.parent.as_deref();
            }
        }
        self.work = work;
        Ok(())
    }

    fn check_cycle(
        &self,
        ticket: &Ticket,
        parents: bool,
        path: &Path,
    ) -> Result<(), RepositoryError> {
        let mut seen = BTreeSet::new();
        let mut pending: Vec<&str> = if parents {
            ticket.parent.iter().map(String::as_str).collect()
        } else {
            ticket.blocked_by.iter().map(String::as_str).collect()
        };
        while let Some(id) = pending.pop() {
            if id == ticket.id {
                return Err(invalid(
                    path,
                    if parents {
                        "parent cycle"
                    } else {
                        "blocked_by cycle"
                    },
                ));
            }
            if !seen.insert(id) {
                continue;
            }
            if let Some(next) = self.get(id) {
                if parents {
                    pending.extend(next.parent.iter().map(String::as_str));
                } else {
                    pending.extend(next.blocked_by.iter().map(String::as_str));
                }
            }
        }
        Ok(())
    }
}
