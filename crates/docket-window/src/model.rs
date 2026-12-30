use docket_core::question::{Question, QuestionDisplay, Questions, UnreadableQuestion};
use docket_platform::Watch;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
#[derive(Deserialize, Default)]
struct Config {
    owner_name: Option<String>,
    unclaimed_minutes: Option<u64>,
    #[serde(flatten)]
    routing: docket_core::coordinator::Config,
    #[serde(default)]
    builds: docket_core::capacity::Limits,
    notifications: Option<bool>,
}

pub(super) fn loading(elapsed: Duration) -> Option<&'static str> {
    (elapsed > Duration::from_millis(200)).then_some("Reading tickets…")
}

// Opening a question store validates the ticket repository. Keep the handles
// until the next full snapshot so question-only edits never reload tickets.
#[derive(Default)]
pub(super) struct QuestionFeed {
    stores: BTreeMap<PathBuf, Questions>,
    pub watch: Option<Watch>,
}
#[derive(Default)]
pub(super) struct QuestionSnapshot {
    pub records: BTreeMap<PathBuf, Vec<Question>>,
    unreadable: BTreeMap<PathBuf, Vec<UnreadableQuestion>>,
    failed: std::collections::BTreeSet<PathBuf>,
    pub notices: Vec<String>,
}
impl QuestionFeed {
    pub(super) fn read(&mut self) -> QuestionSnapshot {
        let mut snapshot = QuestionSnapshot::default();
        if self.stores.is_empty() {
            return snapshot;
        }
        // Re-arm even when questions/ didn't exist on the previous read.
        match Watch::new() {
            Ok(watch) => self.watch = Some(watch),
            Err(e) => snapshot
                .notices
                .push(format!("Could not watch questions: {e}.")),
        }
        for (root, store) in &self.stores {
            for dir in store.watch_paths() {
                if let Some(watch) = &self.watch
                    && let Err(e) = watch.directory(&dir)
                {
                    snapshot
                        .notices
                        .push(format!("Could not watch {}: {e}.", dir.display()));
                }
            }
            match store.read_for_display() {
                Ok(QuestionDisplay {
                    questions,
                    unreadable,
                }) => {
                    snapshot.records.insert(root.clone(), questions);
                    if !unreadable.is_empty() {
                        snapshot.unreadable.insert(root.clone(), unreadable);
                    }
                }
                Err(e) => {
                    snapshot.failed.insert(root.clone());
                    snapshot
                        .notices
                        .push(format!("Could not read questions for {}: {e}", name(root)));
                }
            }
        }
        snapshot
    }
}

pub(super) enum Health {
    Readable(Box<docket_core::Repository>),
    Watched,
    Unreadable { reason: String, since: String },
}

pub(super) struct Checkout {
    pub root: PathBuf,
    pub health: Health,
}

impl Checkout {
    pub(super) fn watched(&self) -> bool {
        matches!(self.health, Health::Watched)
    }
    pub(super) fn lists_pulls(&self) -> bool {
        !matches!(self.health, Health::Unreadable { .. })
    }
    pub(super) fn readable(&self) -> Option<&docket_core::Repository> {
        match &self.health {
            Health::Readable(repo) => Some(repo),
            Health::Watched | Health::Unreadable { .. } => None,
        }
    }

    pub(super) fn message(&self) -> Option<String> {
        let Health::Unreadable { reason, since } = &self.health else {
            return None;
        };
        Some(format!(
            "{} has been unreadable since {since}. {reason}. Run docket check in the repo for details.",
            name(&self.root)
        ))
    }
}

impl From<docket_core::Repository> for Checkout {
    fn from(repo: docket_core::Repository) -> Self {
        Self {
            root: repo.root.clone(),
            health: Health::Readable(Box::new(repo)),
        }
    }
}

// Repository errors also feed the CLI and journal. Translate only for the window.
pub(crate) fn approval_error(error: &docket_core::RepositoryError) -> String {
    if let Some(problem) = error.incomplete() {
        return problem.to_string().trim_end_matches('.').to_owned();
    }
    let docket_core::RepositoryError::Invalid { path, reason } = error else {
        return cause(error);
    };
    let message = match reason.trim_end_matches('.') {
        "Ready work changed. Review the Go list" => "Ready work changed. Review Work approvals",
        "Go mark changed. Review the ticket" => "Approval changed. Review the ticket",
        "Ticket changed. Review it before changing go" => {
            "Ticket changed. Review it before changing approval"
        }
        "Still in Backlog: no approved epic. Mark go to bring it back" => {
            "Still in Backlog: no approved epic. Choose Approve to bring it back"
        }
        "Undo would leave this ticket without Go. Mark go instead" => {
            "Undo would leave this ticket without approval. Choose Approve instead"
        }
        "Missing Go mark" => "Missing approval",
        _ => return cause(error),
    };
    format!("{}: {message}", name(path))
}

pub(super) fn cause(error: &docket_core::RepositoryError) -> String {
    use docket_core::RepositoryError::{Invalid, Io, Parse};
    match error {
        _ if error.is_write_locked() => "Another write has locked this repo".into(),
        Io { path, source } => format!("{}: {}", name(path), io_reason(source)),
        Parse { path, source } => format!("Could not read {}: {source}", name(path)),
        Invalid { reason, .. } if reason.starts_with("missing tickets/") => {
            "The tickets folder is missing".into()
        }
        Invalid { reason, .. } if reason.starts_with("not inside a git checkout") => {
            reason.replacen("not inside a git checkout", "Not a usable Git checkout", 1)
        }
        Invalid { path, reason } => format!("{}: {reason}", name(path)),
    }
}

pub(super) fn io_reason(error: &std::io::Error) -> String {
    use std::io::ErrorKind;
    if error.kind() == ErrorKind::PermissionDenied {
        "permission denied".into()
    } else if error.kind() == ErrorKind::NotFound {
        "file or folder missing".into()
    } else if error.kind() == ErrorKind::ReadOnlyFilesystem {
        "the file system is read-only".into()
    } else {
        error.to_string()
    }
}

#[derive(Clone, Default)]
pub(super) struct InitiativeIds(std::sync::Arc<BTreeMap<PathBuf, Vec<String>>>);

#[derive(Clone, Default)]
pub(super) struct Claimed(std::sync::Arc<[(PathBuf, Vec<String>)]>);

impl Claimed {
    pub(super) fn observe(&self, snapshot: &mut std::io::Result<docket_core::herdr::Snapshot>) {
        if let Ok(observed) = snapshot {
            for (root, ids) in self.0.iter() {
                observed.observe_claimed(root, ids.iter().map(String::as_str));
            }
        }
    }

    pub(super) fn observe_window(
        &self,
        snapshot: &mut std::io::Result<docket_core::herdr::Snapshot>,
    ) {
        self.observe(snapshot);
        if let Ok(observed) = snapshot {
            observed.inspect_live_usage_limits(
                self.0
                    .iter()
                    .flat_map(|(_, ids)| ids.iter().map(String::as_str)),
            );
        }
    }
}

type InitiativeLinks = BTreeMap<PathBuf, BTreeMap<String, docket_core::coordinator::link::Link>>;

impl InitiativeIds {
    pub(super) fn observe(
        &self,
        routing: &docket_core::coordinator::Config,
        snapshot: &std::io::Result<docket_core::herdr::Snapshot>,
    ) -> InitiativeLinks {
        self.0
            .iter()
            .map(|(root, ids)| {
                (
                    root.clone(),
                    routing.initiative_links(root, ids.clone(), snapshot),
                )
            })
            .collect()
    }
}

#[derive(Clone, Debug)]
pub(super) struct CheckinFeed {
    pub registry: Result<docket_core::checkins::Registry, String>,
    pub receipt: Option<docket_core::checkins::InstallReceipt>,
}

impl Default for CheckinFeed {
    fn default() -> Self {
        Self {
            registry: Ok(docket_core::checkins::Registry::default()),
            receipt: None,
        }
    }
}

#[derive(Default)]
pub(super) struct StageFeed {
    pub watch: Option<std::sync::Arc<Watch>>,
    targets: BTreeMap<PathBuf, (PathBuf, Vec<String>)>,
}

type StagesByRoot = BTreeMap<PathBuf, crate::graph::stages::Stages>;
type StatusRecords = BTreeMap<PathBuf, BTreeMap<String, crate::display_state::BuildRecord>>;

pub(super) fn observe_build_rounds(current: &mut StatusRecords, previous: &StatusRecords) {
    for (root, records) in current {
        if let Some(old_records) = previous.get(root) {
            for (id, record) in records {
                if let Some(old) = old_records.get(id) {
                    record.observe_after(old);
                }
            }
        }
    }
}

impl StageFeed {
    fn new(notices: &mut Vec<String>) -> Self {
        match Watch::new() {
            Ok(watch) => Self {
                watch: Some(std::sync::Arc::new(watch)),
                ..Self::default()
            },
            Err(error) => {
                notices.push(format!("Could not watch build files: {error}."));
                Self::default()
            }
        }
    }

    pub(super) fn take_reader(&mut self) -> Self {
        Self {
            watch: self.watch.clone(),
            targets: std::mem::take(&mut self.targets),
        }
    }

    pub(super) fn read(&self) -> (StagesByRoot, StatusRecords) {
        let mut stages_by_root = BTreeMap::new();
        let mut records_by_root = BTreeMap::new();
        for (root, (main, ids)) in &self.targets {
            let mut stages = BTreeMap::new();
            let mut records = BTreeMap::new();
            let mut other_members = BTreeMap::<_, Option<_>>::new();
            for id in ids {
                let Ok(record) = docket_core::doc::read_loop_in(main, id) else {
                    continue;
                };
                let observed = record.last_stage_move();
                if let Some(stage) = &observed {
                    stages.insert(
                        id.clone(),
                        crate::graph::stages::Stage::new(
                            stage.destination,
                            stage.off_graph,
                            stage.origin,
                        ),
                    );
                }
                if !record.abandoned() {
                    let facts = crate::display_state::BuildRecord::read(&record, main, id);
                    for member in record.tickets().iter().filter(|member| *member != id) {
                        other_members
                            .entry(member.clone())
                            .and_modify(|entry| *entry = None)
                            .or_insert_with(|| Some(facts.clone()));
                    }
                    records.insert(id.clone(), facts);
                }
            }
            for (id, record) in other_members {
                if let Some(record) = record {
                    records.entry(id).or_insert(record);
                }
            }
            stages_by_root.insert(root.clone(), stages);
            records_by_root.insert(root.clone(), records);
        }
        (stages_by_root, records_by_root)
    }
}

#[derive(Default)]
pub(super) struct Model {
    pub checkins: CheckinFeed,
    pub owner_name: Option<String>,
    pub unclaimed_minutes: Option<u64>,
    pub holds: BTreeMap<PathBuf, BTreeMap<String, docket_core::pickup::Hold>>,
    pub status_holds: BTreeMap<PathBuf, BTreeMap<String, docket_core::pickup::Hold>>,
    pub repos: Vec<Checkout>,
    pub remotes: BTreeMap<PathBuf, docket_core::forge::Remote>,
    pub links: BTreeMap<PathBuf, docket_core::CodeLink>,
    pub design_sources: BTreeMap<PathBuf, docket_core::evidence::Source>,
    pub config_path: PathBuf,
    /// Where project settings (`projects.toml`, `projects.local.toml`) live.
    pub registry_dir: Option<PathBuf>,
    /// Docket's data folder, where each project's saved settings live.
    pub data_dir: Option<PathBuf>,
    pub parked: std::collections::BTreeSet<PathBuf>,
    pub requests: Vec<docket_core::onboarding::Request>,
    pub limits: docket_core::capacity::Limits,
    pub routing: docket_core::coordinator::Config,
    pub routes: BTreeMap<PathBuf, docket_core::coordinator::link::Link>,
    pub initiative_ids: InitiativeIds,
    pub claimed: Claimed,
    pub initiatives: InitiativeLinks,
    pub scopes: BTreeMap<PathBuf, BTreeMap<String, docket_core::coordinator::Route>>,
    pub global: docket_core::coordinator::global::GlobalLink,
    pub watched_contacts: BTreeMap<PathBuf, docket_core::coordinator::PullContact>,
    pub notifications: Option<bool>,
    // Compare disk candidates before checking liveness. A poll failure or an
    // optimistic drawer edit must not manufacture a second Go edge.
    pub queue: BTreeMap<PathBuf, std::collections::BTreeSet<String>>,
    pub list_dates: BTreeMap<PathBuf, BTreeMap<String, (i32, i32)>>,
    pub stages: StagesByRoot,
    pub factory: Option<docket_core::factory::Blueprint>,
    pub status_records: StatusRecords,
    pub stage_feed: StageFeed,
    pub notices: Vec<String>,
    pub questions: BTreeMap<PathBuf, Vec<Question>>,
    pub messages: BTreeMap<PathBuf, docket_core::message::Mailbox>,
    pub steps: BTreeMap<PathBuf, Vec<docket_core::steps::OwnerStep>>,
    pub step_results: BTreeMap<(PathBuf, String), docket_core::steps::Delivery>,
    pub question_notices: Vec<String>,
    pub unreadable_steps: std::collections::BTreeSet<PathBuf>,
    pub unreadable_step_records: BTreeMap<PathBuf, Vec<String>>,
    pub unreadable_questions: std::collections::BTreeSet<PathBuf>,
    pub unreadable_question_records: BTreeMap<PathBuf, Vec<UnreadableQuestion>>,
    pub feed: QuestionFeed,
    pub roots: BTreeMap<PathBuf, PathBuf>,
    pub watch: Option<std::sync::Arc<Watch>>,
    pub theme: crate::theme::Theme,
}
impl Model {
    pub(super) fn active_projects(&self) -> impl Iterator<Item = (usize, &Checkout)> {
        self.repos
            .iter()
            .enumerate()
            .filter(|(_, r)| !self.parked.contains(&r.root))
    }
    pub(super) fn refresh_parking(&mut self) {
        self.parked = self
            .repos
            .iter()
            .filter(|r| {
                self.routing.is_parked(&r.root)
                    && !r
                        .readable()
                        .is_some_and(docket_core::Repository::board_active)
            })
            .map(|r| r.root.clone())
            .collect();
        self.routes.retain(|root, _| !self.parked.contains(root));
        self.watched_contacts
            .retain(|root, _| !self.parked.contains(root));
    }
    pub(super) fn coordinator(&self, root: &Path) -> Option<&str> {
        self.routes.get(root)?.route.address()
    }
    pub(super) fn ready_coordinator(
        &self,
        repo: &docket_core::Repository,
        id: &str,
    ) -> Option<&str> {
        self.scopes
            .get(&repo.root)
            .and_then(|routes| routes.get(repo.initiative(id)?))
            .and_then(docket_core::coordinator::Route::own_address)
            .or_else(|| self.coordinator(&repo.root))
    }
    pub(super) fn pull_coordinator(&self, root: &Path) -> Option<&str> {
        self.coordinator(root).or_else(|| {
            self.watched_contacts
                .get(root)
                .map(|contact| contact.address.as_str())
        })
    }
    pub(super) fn refresh_routes(&mut self) -> std::io::Result<docket_core::herdr::Snapshot> {
        let mut snapshot = docket_core::herdr::window_snapshot();
        self.claimed = Claimed(
            self.repos
                .iter()
                .filter_map(|checkout| {
                    let repo = checkout.readable()?;
                    let ids: Vec<_> = repo
                        .list(Some("in_progress"), None)
                        .into_iter()
                        .map(|ticket| ticket.id.clone())
                        .collect();
                    (!ids.is_empty()).then(|| (repo.root.clone(), ids))
                })
                .collect(),
        );
        self.claimed.observe_window(&mut snapshot);
        self.global = self.routing.global_link(&snapshot);
        self.routes = self.routing.links(&snapshot);
        self.initiative_ids = InitiativeIds(std::sync::Arc::new(
            self.active_projects()
                .filter_map(|(_, checkout)| {
                    let repo = checkout.readable()?;
                    let ids = repo
                        .list(None, Some("epic"))
                        .into_iter()
                        .filter(|ticket| {
                            ticket.parent.is_none()
                                && ticket.status() != docket_core::Status::Closed
                        })
                        .map(|ticket| ticket.id.clone())
                        .collect();
                    Some((repo.root.clone(), ids))
                })
                .collect(),
        ));
        self.initiatives = self.initiative_ids.observe(&self.routing, &snapshot);
        self.scopes = self.routing.notice_scopes(&snapshot);
        self.watched_contacts = self.routing.watched_contacts(&snapshot);
        snapshot
    }
    pub(super) fn add_repo(&mut self, repo: docket_core::Repository) {
        let today = docket_core::status::today();
        match repo.ages(&today, None, None) {
            Ok(ages) => {
                use docket_core::ages::days_ago;
                let dates = ages
                    .into_iter()
                    .map(|a| {
                        let latest = a
                            .idle_days
                            .into_iter()
                            .chain(a.last_note.and_then(|date| days_ago(&today, date)))
                            .chain(
                                a.ticket
                                    .closed
                                    .as_deref()
                                    .and_then(|date| days_ago(&today, date)),
                            )
                            .min()
                            .unwrap_or(a.age_days);
                        (a.ticket.id.clone(), (a.age_days, latest))
                    })
                    .collect();
                self.list_dates.insert(repo.root.clone(), dates);
            }
            Err(error) => self.notices.push(format!(
                "Could not read ticket dates for {}: {error}",
                name(&repo.root)
            )),
        }
        self.status_holds
            .insert(repo.root.clone(), repo.observed_holds(&self.routing.repos));
        match repo.active_holds(&self.routing.repos) {
            Ok(holds) => {
                self.holds.insert(repo.root.clone(), holds);
            }
            Err(error) => {
                self.repos.push(Checkout {
                    root: repo.root,
                    health: Health::Unreadable {
                        reason: cause(&error),
                        since: jiff::Zoned::now().to_string(),
                    },
                });
                return;
            }
        }
        let messages = crate::view::messages::load(&repo.root);
        self.messages.insert(repo.root.clone(), messages);
        let main = self.roots.get(&repo.root).unwrap_or(&repo.root);
        if docket_core::steps::Steps::may_have_records(main)
            || self
                .holds
                .get(&repo.root)
                .is_some_and(|h| h.values().any(|hold| hold.waits_on == "owner"))
        {
            match docket_core::steps::Steps::open(&repo.root)
                .and_then(|s| Ok((s.read_for_display()?, s)))
            {
                Ok((display, store)) => {
                    for row in display.steps.iter().filter(|r| r.resolved.is_some()) {
                        match store.delivery(row) {
                            Ok(Some(receipt)) => {
                                self.step_results
                                    .insert((repo.root.clone(), row.id.clone()), receipt);
                            }
                            Ok(None) => {}
                            Err(e) => self
                                .notices
                                .push(format!("Could not read step result for {}: {e}", row.id)),
                        }
                    }
                    self.steps.insert(repo.root.clone(), display.steps);
                    if !display.unreadable.is_empty() {
                        self.unreadable_step_records
                            .insert(repo.root.clone(), display.unreadable);
                    }
                }
                Err(e) => {
                    self.unreadable_steps.insert(repo.root.clone());
                    self.notices.push(format!(
                        "Could not read owner steps for {}: {e}",
                        name(&repo.root)
                    ));
                }
            }
        }
        self.queue.insert(
            repo.root.clone(),
            repo.ready_go_with_live(None, None, Some(&std::collections::BTreeSet::new()))
                .into_iter()
                .map(|ticket| ticket.id.clone())
                .collect(),
        );
        self.read_remote(&repo.root);
        self.repos.push(repo.into());
    }

    fn read_remote(&mut self, root: &Path) {
        self.design_sources.insert(
            root.to_owned(),
            docket_core::evidence::Source::for_repo(root),
        );
        let remote = if let Some(link) = docket_core::Repository::code_link(root) {
            let remote = link.remote.clone().unwrap_or_default();
            self.links.insert(root.to_owned(), link);
            remote
        } else {
            crate::pulls::checkout(root)
        };
        self.remotes.insert(root.to_owned(), remote);
    }

    fn load_checkout(
        &mut self,
        root: &Path,
    ) -> Result<docket_core::Repository, docket_core::RepositoryError> {
        use docket_core::Repository;
        self.observe(root);
        if root.join(".git").is_dir() {
            self.observe(&root.join(".git"));
        }
        Repository::discover(root)?;
        let main = Repository::main_checkout(root)?;
        // Watches are not recursive. Missing paths arm their nearest ancestor.
        let store = main.join(".git/docket");
        self.observe(&store);
        self.observe(&store.join("messages"));
        self.observe(&store.join("go"));
        self.observe(&store.join("kept"));
        self.observe(&store.join("hold"));
        self.observe(&store.join(docket_core::store_paths::PAUSE));
        for dir in docket_core::steps::Steps::watch_paths(&main) {
            self.observe(&dir);
        }
        self.observe(&store.join("migrated"));
        if main != root {
            self.observe(&Repository::git_dir(root)?);
            self.observe(&main);
            self.observe(&main.join(".git"));
            self.observe(&main.join("tickets"));
        }
        self.observe(&root.join("tickets"));
        let repo = Repository::load_with(root, Some(&self.routing.repos))?;
        if main.join("docket.toml").is_file() {
            let store = Questions::open(root)?;
            self.feed.stores.insert(root.to_owned(), store);
        }
        for dir in [root.join("builds"), main.join("builds")] {
            if dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                self.observe(&dir);
            }
        }
        self.watch_stages(&repo, &main);
        self.roots.insert(root.to_owned(), main);
        Ok(repo)
    }

    fn watch_stages(&mut self, repo: &docket_core::Repository, main: &Path) {
        let builds = main.join("builds");
        if !builds.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return;
        }
        let targets: Vec<_> = repo
            .list(None, None)
            .into_iter()
            .filter(|ticket| {
                ticket.status() != docket_core::Status::Closed
                    && builds
                        .join(&ticket.id)
                        .symlink_metadata()
                        .is_ok_and(|m| m.is_dir())
            })
            .map(|ticket| ticket.id.clone())
            .collect();
        if let Some(watch) = &self.stage_feed.watch {
            for id in &targets {
                let path = builds.join(id);
                if let Err(error) = watch.directory(&path) {
                    self.notices
                        .push(format!("Could not watch {}: {error}.", path.display()));
                }
            }
        }
        self.stage_feed
            .targets
            .insert(repo.root.clone(), (main.to_owned(), targets));
    }

    fn read_factory(&mut self) {
        let mut paths = self
            .remotes
            .iter()
            .filter_map(|(root, remote)| {
                remote
                    .repo()
                    .filter(|repo| repo.slug().eq_ignore_ascii_case("rpmessner/skills"))?;
                let Ok(main) = docket_core::Repository::main_checkout(root) else {
                    return None;
                };
                Some(main.join("factory/factory.yaml"))
            })
            .collect::<std::collections::BTreeSet<_>>();
        if paths.len() == 1
            && let Some(path) = paths.pop_first()
        {
            if let Some(parent) = path.parent().filter(|parent| parent.is_dir()) {
                self.observe(parent);
            }
            if let Ok(blueprint) = docket_core::factory::Blueprint::read(&path) {
                self.factory = Some(blueprint);
            }
        }
    }

    fn read_requests(&mut self, data: &Config) {
        let requests = docket_platform::data_dir()
            .and_then(|dir| docket_core::onboarding::pending(&dir, &data.routing));
        match requests {
            Ok(entries) => self.requests = entries,
            Err(e) => self
                .notices
                .push(format!("Could not read repo requests: {e}")),
        }
    }
    fn read_checkins(&mut self) {
        let Ok(dir) = docket_platform::data_dir() else {
            return;
        };
        // Slot ranking opens and appends wait history in this same directory.
        // Only records consumed by the model can invalidate this snapshot.
        for name in [
            docket_core::store_paths::REQUESTS,
            docket_core::checkins::REGISTRY_FILE,
            docket_core::checkins::RECEIPT_FILE,
        ] {
            let path = dir.join(name);
            if let Some(watch) = &self.watch
                && let Err(error) = watch.file(&path)
            {
                self.notices
                    .push(format!("Could not watch {}: {error}.", path.display()));
            }
        }
        self.read_checkins_from(&dir);
    }
    fn read_checkins_from(&mut self, dir: &Path) {
        let path = dir.join(docket_core::checkins::REGISTRY_FILE);
        match docket_core::checkins::Registry::read(&path) {
            Ok(registry) => self.checkins.registry = Ok(registry),
            Err(_error) => {
                let message = String::from("Could not read machine check-ins.");
                self.checkins.registry = Err(message.clone());
                self.notices.push(message);
            }
        }
        self.checkins.receipt = docket_core::checkins::InstallReceipt::read(
            &dir.join(docket_core::checkins::RECEIPT_FILE),
        )
        .into_iter()
        .flatten()
        .next();
    }
    fn read_data_dir(&mut self) {
        self.data_dir = docket_platform::data_dir().into_iter().next();
        if let (Some(watch), Some(data)) = (&self.watch, &self.data_dir)
            && let Err(error) = watch.file(&docket_core::first::path(data))
        {
            self.notices
                .push(format!("Could not watch First: {error}."));
        }
    }

    pub(super) fn read(config: &Path) -> Self {
        let mut model = Self::default();
        match Watch::new() {
            Ok(watch) => model.watch = Some(std::sync::Arc::new(watch)),
            Err(e) => model.notices.push(format!("Could not watch files: {e}.")),
        }
        if model.watch.is_some() {
            model.stage_feed = StageFeed::new(&mut model.notices);
        }
        config.clone_into(&mut model.config_path);
        model.registry_dir = docket_platform::registry_dir();
        model.read_data_dir();
        if let Some(parent) = config.parent() {
            model.observe(parent);
        }
        if let Some(path) = docket_platform::theme_source()
            && let Some(parent) = path.parent()
            && parent.is_dir()
        {
            model.observe(parent);
            if let Ok(text) = std::fs::read_to_string(path) {
                model.theme = crate::theme::Theme::parse(&text);
            }
        }
        let config_data = std::fs::read_to_string(config)
            .or_else(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    Ok(String::new())
                } else {
                    Err(e)
                }
            })
            .and_then(|s| toml::from_str::<Config>(&s).map_err(std::io::Error::other));
        if docket_platform::window_config().is_ok_and(|p| p == config) {
            model.read_checkins();
            if let Ok(data) = &config_data {
                model.read_requests(data);
            }
        }
        match config_data {
            Ok(data) if data.routing.repos.is_empty() && data.routing.watch.is_empty() => {
                if model.requests.is_empty() {
                    model.notices.push(format!(
                        "No repos yet. Run docket repo request in a checkout or edit {}.",
                        config.display()
                    ));
                }
            }
            Ok(data) => {
                model.owner_name = data.owner_name.filter(|name| !name.trim().is_empty());
                model.routing = data.routing;
                model.limits = data.builds;
                model.notifications = data.notifications;
                model.unclaimed_minutes = data.unclaimed_minutes;
                model.routing.watch = model.routing.watched_roots();
                for path in model.routing.repos.clone() {
                    let root = docket_platform::expand_home(path);
                    match model.load_checkout(&root) {
                        Ok(repo) => model.add_repo(repo),
                        Err(error) => {
                            // A bare checkout or broken ticket can still have a usable remote.
                            // Never inherit a parent repo's remote from a missing checkout.
                            if root.join(".git").exists() {
                                model.read_remote(&root);
                            }
                            model.repos.push(Checkout {
                                health: Health::Unreadable {
                                    reason: if matches!(root.try_exists(), Ok(false)) {
                                        "The configured folder is missing".into()
                                    } else {
                                        cause(&error)
                                    },
                                    since: jiff::Zoned::now()
                                        .strftime("%Y-%m-%d %H:%M:%S %Z")
                                        .to_string(),
                                },
                                root,
                            });
                        }
                    }
                }
                for root in &model.routing.watch {
                    if root.join(".git").exists() {
                        model
                            .remotes
                            .insert(root.clone(), crate::pulls::checkout(root));
                    }
                    model.repos.push(Checkout {
                        root: root.clone(),
                        health: Health::Watched,
                    });
                }
            }
            Err(e) => model
                .notices
                .push(format!("Could not read {}: {e}.", config.display())),
        }
        model.refresh_parking();
        model.read_factory();
        (model.stages, model.status_records) = model.stage_feed.read();
        let snapshot = model.feed.read();
        model.set_questions(snapshot);
        model
    }
    pub(super) fn status_terminals(&self) -> Vec<(String, String)> {
        self.status_records
            .values()
            .flat_map(|records| records.iter())
            .filter_map(|(id, record)| Some((id.clone(), record.terminal.clone()?)))
            .collect()
    }
    pub(super) fn partial_questions(&self, root: &Path) -> &[UnreadableQuestion] {
        self.unreadable_question_records
            .get(root)
            .map_or(&[], Vec::as_slice)
    }

    pub(super) fn incomplete_steps(&self, root: &Path) -> bool {
        self.unreadable_steps.contains(root) || self.unreadable_step_records.contains_key(root)
    }

    pub(super) fn complete_steps(&self, root: &Path) -> &[docket_core::steps::OwnerStep] {
        if self.incomplete_steps(root) {
            return &[];
        }
        self.steps.get(root).map_or(&[], Vec::as_slice)
    }

    pub(super) fn incomplete_questions(&self, root: &Path) -> bool {
        self.unreadable_questions.contains(root) || !self.partial_questions(root).is_empty()
    }

    pub(super) fn set_questions(&mut self, snapshot: QuestionSnapshot) {
        self.unreadable_questions = snapshot.failed;
        self.unreadable_question_records = snapshot.unreadable;
        self.questions = snapshot.records;
        self.question_notices = snapshot.notices;
    }
    fn observe(&mut self, path: &Path) {
        if let Some(w) = &self.watch
            && let Err(e) = w.directory(path)
        {
            self.notices
                .push(format!("Could not watch {}: {e}.", path.display()));
        }
    }
}

pub(super) fn name(root: &Path) -> String {
    root.file_name()
        .unwrap_or(root.as_os_str())
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absent_config_identifies_where_to_add_repos() {
        let tmp = tempfile::tempdir().expect("fixture");
        let path = tmp.path().join("config.toml");
        assert_eq!(
            Model::read(&path).notices,
            [format!(
                "No repos yet. Run docket repo request in a checkout or edit {}.",
                path.display()
            )]
        );
    }
    #[test]
    #[cfg(target_os = "linux")]
    fn loop_edits_do_not_invalidate_the_ticket_snapshot() {
        use std::{
            io::Write,
            task::{Context, Waker},
        };
        let tmp = tempfile::tempdir().expect("fixture");
        let root = tmp.path();
        assert!(
            std::process::Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .expect("git")
                .success()
        );
        let model_config = root.join("config.toml");
        writeln!(
            std::fs::File::create(&model_config).expect("config"),
            "repos = ['{}']",
            root.display()
        )
        .expect("config");
        std::fs::create_dir(root.join("tickets")).expect("tickets");
        std::fs::File::create(root.join("tickets/test-1.md")).expect("ticket").write_all(b"---\nid: test-1\ntitle: Test\ntype: task\nstatus: open\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-19\nclosed: null\nclose_reason: null\n---\n").expect("ticket");
        let build = root.join("builds/test-1");
        std::fs::create_dir_all(&build).expect("build folder");
        let model = Model::read(&model_config);
        assert!(model.repos[0].readable().is_some());
        let watch = model.watch.as_ref().expect("watch");
        let poll = || std::pin::pin!(watch.changed()).poll(&mut Context::from_waker(Waker::noop()));
        assert!(poll().is_pending());
        let stage = build.join("loop.md");
        let staged = build.join("new");
        std::fs::File::create(&staged).expect("staged loop").write_all(concat!("# Loop: test-1 (factory blueprint pilot)\n",
            r#"- Stage log: {"at":"2026-12-19T00:00:00Z","kind":"stage","to":"review","graph":"off-graph"}"#,
            "\n").as_bytes()).expect("loop record");
        std::fs::rename(&staged, &stage).expect("publish loop");
        assert!(poll().is_pending(), "loop writes must not reload tickets");
        let stages_watch = model.stage_feed.watch.as_ref().expect("stage watch");
        assert!(
            std::pin::pin!(stages_watch.changed())
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_ready()
        );
        assert_eq!(
            model.stage_feed.read().0[root]["test-1"],
            crate::graph::stages::Stage::new("review", true, None)
        );
    }

    #[test]
    fn failed_repo_keeps_healthy_neighbor_and_empty_copy() {
        use std::io::Write;
        let tmp = tempfile::tempdir().expect("fixture");
        let path = tmp.path().join("config.toml");
        assert!(
            std::process::Command::new("git")
                .args(["init", "-q"])
                .current_dir(tmp.path())
                .status()
                .expect("git")
                .success()
        );
        std::fs::create_dir(tmp.path().join("tickets")).expect("tickets");
        writeln!(
            std::fs::File::create(&path).expect("config"),
            "repos = ['{0}/missing','{0}']",
            tmp.path().display()
        )
        .expect("fixture");
        let model = Model::read(&path);
        let message = model
            .repos
            .first()
            .expect("missing repo")
            .message()
            .expect("unreadable");
        assert!(
            message.contains("missing has been unreadable since")
                && message.contains("docket check")
        );
        let repo = model
            .repos
            .last()
            .and_then(Checkout::readable)
            .expect("healthy repo lost");
        let board = docket_core::graph::dashboard(repo, None);
        assert_eq!(board.empty, Some("No open work."));
        assert!(board.rows.is_empty());
    }
    #[test]
    fn owner_label_is_optional_and_ignores_blank_names() {
        let tmp = tempfile::tempdir().expect("fixture");
        let path = tmp.path().join("config.toml");
        for (setting, expected) in [
            ("", None),
            ("owner_name = '  '", None),
            ("owner_name = 'Alex'", Some("Alex")),
        ] {
            use std::io::Write;
            writeln!(
                std::fs::File::create(&path).expect("config"),
                "repos = ['{}']\n{setting}",
                tmp.path().display()
            )
            .expect("write");
            assert_eq!(Model::read(&path).owner_name.as_deref(), expected);
        }
    }
    #[test]
    fn configured_addresses_are_not_live_until_observed() {
        use std::io::Write;
        let tmp = tempfile::tempdir().expect("fixture");
        let path = tmp.path().join("config.toml");
        writeln!(
            std::fs::File::create_new(&path).expect("config"),
            "repos = ['{}']\ncoordinator = 't1'\n[coordinators]\n'~/other/project' = 't66'",
            tmp.path().display()
        )
        .expect("write");
        let model = Model::read(&path);
        assert_eq!(model.routing.coordinator.as_deref(), Some("t1"));
        assert_eq!(
            model
                .routing
                .coordinators
                .get(Path::new("~/other/project"))
                .map(String::as_str),
            Some("t66")
        );
        assert_eq!(model.coordinator(tmp.path()), None);
    }
    #[test]
    fn slow_read_only() {
        assert_eq!(loading(Duration::from_millis(200)), None);
        assert_eq!(
            loading(Duration::from_millis(201)),
            Some("Reading tickets…")
        );
    }
    #[test]
    fn corrupt_checkins_adds_notice_without_claiming_empty() {
        use std::io::Write;
        let dir = tempfile::tempdir().expect("dir");
        std::fs::File::create(dir.path().join(docket_core::checkins::REGISTRY_FILE))
            .expect("create")
            .write_all(b"{corrupt")
            .expect("write");
        let mut model = Model::default();
        model.read_checkins_from(dir.path());
        assert!(model.checkins.registry.is_err());
        assert_eq!(model.notices, ["Could not read machine check-ins."]);
    }
}
