use super::{
    BaseFreshness, CheckStatus, LiveCheck, MergeEvaluation, ProjectType, Provenance, ReceiptV2,
    Refused, Requirement, ReviewRouting, TrustSource, TypedPolicy, Verdict, decode_with_trust,
    pull_identity, valid_head,
};
use crate::{
    Repository,
    coordinator::Config,
    forge::Remote,
    pull::{
        carry::{Carry, GitGraph, NoCarry, carry},
        gate_record::{self, Outcome},
        merge_settings::{self, SettingsAllowed},
        merge_types::{self, Evidence, FactoryPolicy, Policy, Stages},
        records::FileList,
        rules::Rules,
        signed::{ApprovalJournal, KeyProvider, SignedApproveRequest, TrustLock, TrustStore},
    },
};
use docket_platform::{checkout, expand_home};
use std::{
    cell::LazyCell,
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    sync::OnceLock,
    time::Duration,
};

/// One configured checkout, bound to one pull. No fallback between stores.
#[derive(Debug)]
pub struct Store<'a> {
    checkout: PathBuf,
    base: PathBuf,
    watched: bool,
    // Linked rules are read eagerly, as before; others resolve on first use.
    rules: OnceLock<Rules>,
    type_policy: OnceLock<ProjectPolicy>,
    url: &'a str,
    slug: &'a str,
    number: u64,
    trust_root: Option<PathBuf>,
    // Checkouts that foreign blockers resolve through; `None` reads the coordinator config
    // when a foreign blocker needs it, as `docket ready` does.
    repos: Option<Vec<PathBuf>>,
}

#[derive(Debug, Default)]
struct ProjectPolicy {
    kind: ProjectType,
    policy: Option<Policy>,
    /// Set only when the project has moved over to following its settings (docket-n0r.3).
    follows: Option<Follows>,
}

/// A project whose merges follow its settings: where they are saved, and the protected
/// folders (the factory's and the project's) that the changed files are judged against.
/// `factory` is `None` when they can't be read, which asks for the owner's Approve.
#[derive(Debug)]
struct Follows {
    settings: crate::settings::Store,
    factory: Option<PathBuf>,
    legacy_protected: Option<Vec<String>>,
}

#[cfg(test)]
mod tests;

const fn gate_outcome(outcome: Outcome) -> Requirement {
    match outcome {
        Outcome::Pass => Requirement::Satisfied,
        Outcome::Fail => Requirement::Unmet,
    }
}

fn matches_origin(path: &Path, slug: &str) -> Result<bool, Verdict> {
    let target = match Repository::code_link(path) {
        Some(link) => match link.checkout {
            Ok(code) => code,
            Err(_) => return Ok(false),
        },
        None => path.to_path_buf(),
    };
    let mut git = Repository::checkout_git(&target);
    git.args(["remote", "get-url", "--all", "origin"]);
    let output = checkout::run(&target, None, Duration::from_secs(3), 65536, git)
        .map_err(|_error| Verdict::Unavailable)?;
    if output.status.code() == Some(2) {
        return Ok(false); // No origin configured.
    }
    if !output.status.success() {
        return Err(Verdict::Unavailable);
    }
    let urls = String::from_utf8(output.stdout).map_err(|_error| Verdict::Unavailable)?;
    let matched = urls.lines().any(|url| matches_url(url, slug));
    if matched && urls.lines().count() != 1 {
        return Err(Verdict::Ambiguous);
    }
    Ok(matched)
}

fn matches_url(url: &str, slug: &str) -> bool {
    let remote = url.trim().to_ascii_lowercase();
    let Remote::Hosted(repo) = Remote::parse(&remote) else {
        return false;
    };
    // Narrow the display parser to the guard's three origin spellings.
    let home = repo.home();
    let Some(host) = home
        .strip_prefix("https://")
        .and_then(|s| s.split_once('/').map(|(host, _)| host))
    else {
        return false;
    };
    let remote = remote.strip_suffix('/').unwrap_or(&remote);
    let origin = remote.strip_suffix(".git").unwrap_or(remote);
    repo.slug().eq_ignore_ascii_case(slug)
        && (origin == home
            || origin == format!("git@{host}:{}", repo.slug())
            || origin == format!("ssh://git@{host}/{}", repo.slug()))
}

/// The project's type and the factory's cached policy for it, read without a pull request.
fn routing_policy(checkout: &Path) -> Option<(String, Option<FactoryPolicy>)> {
    let Ok(main) = super::super::recorded::main_root(checkout) else {
        return None;
    };
    let settings = crate::config::project_merge_settings(&main)?;
    let kind = settings.kind?;
    let policy = settings
        .protected
        .and_then(|protected| match Config::read() {
            Ok(config) if config.contains(checkout) => {
                load_factory_policy(&config.repos, &kind, protected)
            }
            Ok(_) | Err(_) => None,
        });
    Some((kind, policy))
}

/// Read the project's ordinary build route without inspecting any pull request.
#[must_use]
pub fn review_routing(checkout: &Path) -> ReviewRouting {
    if let Some(store) = followed_store(checkout) {
        return store.effective_source(jiff::Timestamp::now()).map_or_else(
            ReviewRouting::default,
            |(document, effective)| ReviewRouting {
                project_type: Some(
                    crate::settings::format::words::template(document.template).to_owned(),
                ),
                needs_review: Some(
                    crate::rules::answer(
                        &effective.values().settings(),
                        crate::rules::Ticket::default(),
                        None,
                    )
                    .applies(crate::rules::Stage::Review),
                ),
            },
        );
    }
    let Some((kind, policy)) = routing_policy(checkout) else {
        return ReviewRouting::default();
    };
    let needs_review = policy.as_ref().map(FactoryPolicy::needs_review);
    let project_type =
        (policy.is_some() || ProjectType::from_kind(&kind) != ProjectType::Unknown).then_some(kind);
    ReviewRouting {
        project_type,
        needs_review,
    }
}

/// Return the active template or factory type and the ticket's rule answer.
/// Followed settings use the stricter of the current rules and the build copy, then apply
/// ticket exceptions. An unreadable followed rule never falls back to the factory type.
#[must_use]
pub fn ticket_rule_answer(
    checkout: &Path,
    id: &str,
    ticket: crate::rules::Ticket,
    pull: Option<&crate::rules::Pull>,
) -> (Option<String>, Option<crate::rules::Answer>) {
    use crate::{rules, settings::format::words};
    let Some(store) = followed_store(checkout) else {
        return match routing_policy(checkout) {
            Some((kind, Some(policy))) => (
                Some(kind),
                Some(rules::answer(&policy.settings(), ticket, pull)),
            ),
            _ => (None, None),
        };
    };
    let Some((document, effective)) = store.effective_source(jiff::Timestamp::now()) else {
        return (None, None);
    };
    let current = effective.values().settings();
    let baseline = match store.existing_copy(id) {
        Ok(Some(copy)) => copy.values.settings().stricter(current),
        Ok(None) => current,
        Err(_) => return (None, None),
    };
    let project_type = Some(words::template(document.template).to_owned());
    let Ok(exceptions) = store.ticket_rules(id) else {
        return (project_type, None);
    };
    let answer = rules::answer_with_exceptions(&baseline, ticket, pull, exceptions.entries());
    (project_type, Some(answer))
}

/// Whether the committed project instructions declare a post-merge install.
/// # Errors
/// The cached declaration exists but cannot be read or parsed.
fn declares_install(main: &Path) -> io::Result<bool> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Declaration {
        target: String,
        install: String,
    }
    let Some(text) = merge_types::committed_blob(main, "HEAD", ".agents/closeout.toml")? else {
        return Ok(false);
    };
    let parsed: Declaration = toml::from_str(&text).map_err(io::Error::other)?;
    Ok(!parsed.target.trim().is_empty() && !parsed.install.trim().is_empty())
}

/// A Foreman merge may close the ticket only when no post-merge step applies.
/// Unreadable rules retain the ticket for the coordinator instead of assuming a skip.
#[must_use]
pub fn post_merge_required(
    repo: &Repository,
    ticket: &crate::Ticket,
    pull: impl FnOnce() -> Option<crate::rules::Pull>,
) -> bool {
    use crate::{
        rules::{Stage, Ticket},
        settings::format::StepPoint,
    };
    let Ok(declared) = declares_install(&repo.root) else {
        return true;
    };
    let Some(store) = followed_store(&repo.root) else {
        return declared;
    };
    let Some((document, _)) = store.effective_source(jiff::Timestamp::now()) else {
        return true;
    };
    let Ok(copy) = store.existing_copy(&ticket.id) else {
        return true;
    };
    let after_merge = |steps: &[crate::settings::format::CustomStep]| {
        steps.iter().any(|step| step.point == StepPoint::AfterMerge)
    };
    if after_merge(&document.custom_steps)
        || copy.as_ref().is_some_and(|c| after_merge(&c.custom_steps))
    {
        return true;
    }
    (declared || document.install_step.is_some() || copy.is_some_and(|c| c.install_step.is_some()))
        && ticket_rule_answer(
            &repo.root,
            &ticket.id,
            Ticket::read(repo, ticket),
            pull().as_ref(),
        )
        .1
        .is_none_or(|answer| answer.applies(Stage::Install))
}

fn followed_store(checkout: &Path) -> Option<crate::settings::Store> {
    let Ok(main) = super::super::recorded::main_root(checkout) else {
        return None;
    };
    let project = crate::config::project_merge_settings(&main)?;
    let Ok(store) = crate::settings::Store::open(&project.key) else {
        return None;
    };
    store.follows().then(|| settings_checkout(store, &main))
}

fn settings_checkout(store: crate::settings::Store, main: &Path) -> crate::settings::Store {
    match docket_platform::registry_dir() {
        Some(dir) => store.for_checkout(main, &dir),
        None => store,
    }
}

fn load_factory_policy(
    repos: &[PathBuf],
    kind: &str,
    protected: Vec<String>,
) -> Option<FactoryPolicy> {
    FactoryPolicy::load(&skills_checkout(repos)?, kind, protected)
}

/// The owner must have registered the skills checkout. Do not use the skills
/// working tree, an arbitrary neighbor, or a pull request's factory blob.
pub(crate) fn skills_checkout(repos: &[PathBuf]) -> Option<PathBuf> {
    let mut skills = None;
    for path in repos {
        let path = expand_home(path.clone());
        let Ok(exists) = path.join(".git").try_exists() else {
            return None;
        };
        if !path.is_absolute() || !exists {
            continue;
        }
        let Ok(matches) = matches_origin(&path, merge_types::SKILLS_ORIGIN) else {
            return None;
        };
        if matches {
            let Ok(path) = path.canonicalize() else {
                return None;
            };
            if skills.as_ref().is_some_and(|other| other != &path) {
                return None;
            }
            skills = Some(path);
        }
    }
    skills
}

/// Why an open pull request may merge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Allowed {
    /// The owner approved this exact head at this time.
    Owner(jiff::Timestamp),
    /// docket-p9m.8: the owner approved the earlier `head` at this time, and every commit
    /// since is a clean tip merge (`pull::carry`).
    Carried { head: String, at: jiff::Timestamp },
    /// The project type permits the gate and clean review without the owner.
    Personal,
    /// The project type permits the build and tests without a review or the owner.
    Prototyping,
    /// docket-0my: records only, without the owner.
    Records,
    /// docket-n0r.3: the project follows its settings and they allow this merge.
    Settings(SettingsAllowed),
}

/// The live head and branch names of one pull request.
#[derive(Clone, Copy, Debug)]
pub struct PullHead<'a> {
    pub oid: &'a str,
    pub branch: &'a str,
    pub base: &'a str,
}

impl<'a> PullHead<'a> {
    #[must_use]
    pub const fn new(oid: &'a str, branch: &'a str, base: &'a str) -> Self {
        Self { oid, branch, base }
    }
}

/// Read-only details for a listed pull. Not a merge verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowExplanation {
    /// No blocker list is available for watch-only pulls.
    pub open_blockers: Result<Vec<String>, Verdict>,
    pub release_target: bool,
}

impl Default for RowExplanation {
    fn default() -> Self {
        Self {
            open_blockers: Err(Verdict::Unavailable),
            release_target: false,
        }
    }
}

/// Fresh pull metadata for the rules that inspect changes. Records-only needs just the files.
#[derive(Debug)]
pub struct PullChanges<'a> {
    pub body: Option<&'a str>,
    pub files: FileList,
}

impl From<FileList> for PullChanges<'_> {
    fn from(files: FileList) -> Self {
        Self { body: None, files }
    }
}

/// Inputs for sealing and publishing one strict remote v2 receipt.
#[derive(Debug)]
pub struct PairedPublish<'a> {
    pub head: &'a str,
    pub at: jiff::Timestamp,
    pub window: String,
    pub proof: SignedApproveRequest,
    pub key_handle: &'a str,
}

impl<'a> Store<'a> {
    /// # Errors
    /// Requires one distinct matching checkout. A tracked checkout also listed
    /// under watch is tracked, not a second chance to find permission.
    pub fn resolve(url: &'a str, config: &Config) -> Result<Self, Verdict> {
        let (slug, _) = pull_identity(url).ok_or(Verdict::WrongPull)?;
        let mut roots = BTreeMap::new();
        for (paths, tracked) in [(&config.watch, false), (&config.repos, true)] {
            for path in paths {
                let root = expand_home(path.clone());
                if !root.is_absolute() {
                    return Err(Verdict::Unavailable);
                }
                if root
                    .join(".git")
                    .try_exists()
                    .map_err(|_error| Verdict::Unavailable)?
                {
                    roots.insert(
                        root.canonicalize().map_err(|_error| Verdict::Unavailable)?,
                        tracked,
                    );
                }
            }
        }
        let mut found = None;
        for (root, tracked) in roots {
            if matches_origin(&root, slug)? {
                if found.is_some() {
                    return Err(Verdict::Ambiguous);
                }
                found = Some((root, tracked));
            }
        }
        let (checkout, tracked) = found.ok_or(Verdict::Unconfigured)?;
        Self::local(url, &checkout, !tracked).map(|store| store.with_repos(config.repos.clone()))
    }

    /// Bind the window's displayed checkout. Guards must use `resolve` instead.
    /// # Errors
    /// Invalid URL or unavailable storage root.
    pub fn local(url: &'a str, root: &Path, watched: bool) -> Result<Self, Verdict> {
        let (slug, number) = pull_identity(url).ok_or(Verdict::WrongPull)?;
        let checkout = root.canonicalize().map_err(|_error| Verdict::Unavailable)?;
        let base = if watched {
            docket_platform::data_dir().map_err(|_error| Verdict::Unavailable)?
        } else {
            Repository::common_dir(&checkout)
                .map_err(|_error| Verdict::Unavailable)?
                .join(crate::store_paths::ROOT)
        };
        let rules = OnceLock::new();
        if let Some(link) = Repository::code_link(&checkout) {
            drop(rules.set(Rules::from_link(link)));
        }
        Ok(Self {
            checkout,
            base,
            watched,
            rules,
            type_policy: OnceLock::new(),
            url,
            slug,
            number,
            trust_root: None,
            repos: None,
        })
    }

    /// Reuse rules already resolved for this checkout (one resolution per listing).
    #[must_use]
    pub fn with_rules(self, rules: &Rules) -> Self {
        // A link was read eagerly and is the same answer.
        drop(self.rules.set(rules.clone()));
        self
    }

    /// Resolve foreign blockers through these checkouts instead of the coordinator config.
    #[must_use]
    pub fn with_repos(mut self, repos: Vec<PathBuf>) -> Self {
        self.repos = Some(repos);
        self
    }

    /// Override the protected trust-store and journal root (for isolated scratch tests).
    #[must_use]
    pub fn with_trust_root(mut self, root: PathBuf) -> Self {
        self.trust_root = Some(root);
        self
    }

    fn trust_and_journal(&self) -> Option<(TrustStore, ApprovalJournal)> {
        let root = match &self.trust_root {
            Some(root) => root.clone(),
            None => match docket_platform::data_dir() {
                Ok(dir) => dir.join(crate::store_paths::SIGNED_APPROVAL),
                Err(_) => return None,
            },
        };
        Some((TrustStore::new(root.clone()), ApprovalJournal::new(root)))
    }

    #[must_use]
    pub fn checkout(&self) -> &Path {
        &self.checkout
    }

    /// The merge rules for this checkout's pull requests.
    #[must_use]
    pub fn rules(&self) -> &Rules {
        self.rules.get_or_init(|| Rules::resolve(&self.checkout))
    }

    #[must_use]
    pub fn is_linked(&self) -> bool {
        self.rules().is_linked()
    }

    #[must_use]
    pub fn target_branch(&self) -> Option<&str> {
        self.rules().work_branch()
    }

    #[must_use]
    pub const fn slug(&self) -> &'a str {
        self.slug
    }

    /// Check the base-only target policy. Use `allows_pull` for the full check,
    /// including the head-specific exception for an epic's closing pull.
    #[must_use]
    pub fn allows_target(&self, base_ref_name: &str) -> bool {
        self.rules().allows_target(base_ref_name)
    }

    /// Watch-only receipts can be displayed but do not identify a merge target.
    #[must_use]
    pub fn tracked_checkout(&self) -> Option<&Path> {
        (!self.watched).then_some(self.checkout())
    }

    fn directory(&self, create: bool) -> Result<PathBuf, Verdict> {
        let mut dir = PathBuf::new();
        let (owner, repo) = self.slug.split_once('/').ok_or(Verdict::WrongPull)?;
        for part in [
            &self.base,
            Path::new(crate::store_paths::APPROVALS),
            Path::new(owner),
            Path::new(repo),
            Path::new(&self.number.to_string()),
        ] {
            dir.push(part);
            if create {
                if dir == self.base {
                    fs::create_dir_all(&dir).map_err(|_error| Verdict::Unavailable)?;
                } else if let Err(e) = fs::create_dir(&dir)
                    && e.kind() != io::ErrorKind::AlreadyExists
                {
                    return Err(Verdict::Unavailable);
                }
            }
            match dir.symlink_metadata() {
                Ok(meta) if meta.is_dir() => (),
                Ok(_) => return Err(Verdict::Malformed),
                Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(Verdict::Missing),
                Err(_) => return Err(Verdict::Unavailable),
            }
        }
        Ok(dir)
    }

    /// Only an exact key can pass. Validate sibling keys too: a conflicting
    /// claim must not be ignored just because the live file sorted first.
    #[must_use]
    pub fn check(&self, head: &str) -> Verdict {
        self.approved_at(head)
            .map_or_else(|reason| reason, |_| Verdict::OwnerApproved)
    }

    /// Return whether a pull request in this checkout is recorded (either by its
    /// build branch pattern naming an existing ticket or by committed `recorded-pulls.txt`).
    /// Checkouts whose work branch is their default branch permit all pull requests.
    /// # Errors
    /// Fails closed on an unresolved work branch, malformed/symlinked
    /// `HEAD:recorded-pulls.txt` or unreadable git/tickets.
    pub fn is_recorded(&self, head_ref_name: &str) -> Result<bool, Verdict> {
        match self.rules() {
            Rules::Open | Rules::OpenConfigured { .. } => return Ok(true),
            Rules::Unresolved(_) => return Err(Verdict::WorkBranchUnresolved),
            Rules::WorkBranch { .. } => {}
        }
        let recorded = super::super::recorded::Recorded::load(&self.checkout)?;
        Ok(recorded.recognizes_pull(self.url, head_ref_name))
    }

    /// Check both recorded status and target branch for this checkout.
    /// # Errors
    /// Returns `Verdict::WorkBranchUnresolved`, `Verdict::Unrecorded`, `Verdict::WrongTarget`,
    /// or a store read error.
    pub fn allows_pull(&self, head_ref_name: &str, base_ref_name: &str) -> Result<(), Verdict> {
        if self.rules().error().is_some() {
            return Err(Verdict::WorkBranchUnresolved);
        }
        if !self.is_recorded(head_ref_name)? {
            return Err(Verdict::Unrecorded);
        }
        if !self.allows_target(base_ref_name)
            && !self.rules().is_epic_close(head_ref_name, base_ref_name)
        {
            return Err(Verdict::WrongTarget);
        }
        Ok(())
    }

    /// Check live GitHub checks and work-branch freshness for linked repositories.
    /// Unlinked checkouts permit any check/base state here.
    /// # Errors
    /// Returns `ChecksMissing`, `ChecksPending`, `ChecksFailed`, `BaseBehind`, or `Unavailable`.
    pub fn allows_freshness(&self, live: LiveCheck) -> Result<(), Verdict> {
        if !self.is_linked() {
            return Ok(());
        }
        match live.checks {
            CheckStatus::Passed => {}
            CheckStatus::Missing => return Err(Verdict::ChecksMissing),
            CheckStatus::Pending => return Err(Verdict::ChecksPending),
            CheckStatus::Failed => return Err(Verdict::ChecksFailed),
        }
        match live.base {
            BaseFreshness::ContainsLatest => Ok(()),
            BaseFreshness::Behind => Err(Verdict::BaseBehind),
            BaseFreshness::Unavailable => Err(Verdict::Unavailable),
        }
    }

    /// Whether to request the extra live metadata a type rule needs. Watch-only and
    /// ordinary production requests do not fetch any of it.
    #[must_use]
    pub fn has_type_rule(&self) -> bool {
        let project = self.project_policy();
        project.policy.is_some() || project.follows.is_some()
    }

    fn project_policy(&self) -> &ProjectPolicy {
        self.type_policy.get_or_init(|| self.load_project_policy())
    }

    fn load_project_policy(&self) -> ProjectPolicy {
        if self.watched {
            return ProjectPolicy::default();
        }
        let Ok(main) = super::super::recorded::main_root(&self.checkout) else {
            return ProjectPolicy::default();
        };
        let Some(settings) = crate::config::project_merge_settings(&main) else {
            return ProjectPolicy::default();
        };
        // The marker is a file the guard keeps agents from writing; no marker, no change.
        let follows = match crate::settings::Store::open(&settings.key) {
            Ok(store) if store.follows() => Some(Follows {
                settings: settings_checkout(store, &main),
                factory: self.repos.as_deref().and_then(skills_checkout),
                legacy_protected: settings.protected.clone(),
            }),
            Ok(_) | Err(_) => None,
        };
        ProjectPolicy {
            kind: settings
                .kind
                .as_deref()
                .map_or(ProjectType::Unknown, ProjectType::from_kind),
            policy: settings
                .kind
                .as_deref()
                .and_then(|kind| self.load_type_policy(kind, settings.protected?)),
            follows,
        }
    }

    fn load_type_policy(&self, kind: &str, protected: Vec<String>) -> Option<Policy> {
        if kind == "production" {
            return None;
        }
        load_factory_policy(self.repos.as_deref()?, kind, protected)?.into_typed()
    }

    fn build_location(&self, branch: &str) -> Option<(PathBuf, String)> {
        let Ok(Some(ticket)) = super::super::recorded::branch_ticket(&self.checkout, branch) else {
            return None;
        };
        let id = ticket.file_stem()?.to_str()?.to_owned();
        Some((ticket.parent()?.parent()?.to_path_buf(), id))
    }

    /// The ticket named by a tracked pull branch, not a watch-only pull.
    #[must_use]
    pub fn tracked_build_location(&self, branch: &str) -> Option<(PathBuf, String)> {
        self.build_location(branch).filter(|_| !self.watched)
    }

    fn type_stages(&self, head_ref_name: &str, head: &str) -> Option<(String, Stages)> {
        let (main, id) = self.build_location(head_ref_name)?;
        let stages = Stages::load(&main, &id, head_ref_name, head)?;
        Some((id, stages))
    }

    /// Save coordinator gate evidence for the pinned pull head in the caller's worktree.
    /// The caller verifies the URL, state, branch and head with the forge before writing.
    /// # Errors
    /// The worktree does not belong to the tracked ticket repository, the branch does not
    /// name a ticket, or the record is invalid or cannot be written.
    pub fn record_gate(
        &self,
        root: &Path,
        head: PullHead<'_>,
        outcome: Outcome,
        commands: &[&str],
    ) -> io::Result<String> {
        let Some((main, id)) = self.tracked_build_location(head.branch) else {
            return Err(io::Error::other(
                "expected a tracked pull branch that names a Docket ticket",
            ));
        };
        if Repository::main_checkout(root).map_err(io::Error::other)? != main {
            return Err(io::Error::other(
                "run in the pull request's ticket repository",
            ));
        }
        gate_record::write(root, &main, &id, self.url, head.oid, outcome, commands)
    }

    fn gate_requirement(
        &self,
        head: PullHead<'_>,
        stages: Option<&(String, Stages)>,
    ) -> Requirement {
        let Some((main, id)) = self.build_location(head.branch) else {
            return Requirement::Unreadable;
        };
        let Ok(records) = gate_record::Records::load(&main, &id) else {
            return Requirement::Unreadable;
        };
        let result = |oid: &str| {
            records
                .for_pull(self.url)
                .find(|(sha, _)| *sha == oid)
                .map(|(_, outcome)| outcome)
        };
        if let Some(outcome) = result(head.oid) {
            return gate_outcome(outcome);
        }
        let legacy = self.legacy_gate_requirement(head, stages);
        // An explicit check at the live head takes precedence over a carry from an older head.
        if legacy != Requirement::Unmet
            || stages.is_some_and(|(_, stages)| stages.has_gate_check())
            || records.for_pull(self.url).next().is_none()
        {
            return legacy;
        }
        let Ok(mut graph) = self.carry_graph(head) else {
            return Requirement::Unreadable;
        };
        match merge_types::carried_gate_head(&mut graph, head.oid, &id, |oid| result(oid).is_some())
        {
            Ok(tested) => tested
                .as_deref()
                .and_then(result)
                .map_or(legacy, gate_outcome),
            Err(_) => Requirement::Unreadable,
        }
    }

    fn legacy_gate_requirement(
        &self,
        head: PullHead<'_>,
        stages: Option<&(String, Stages)>,
    ) -> Requirement {
        stages.map_or(Requirement::Unreadable, |(ticket, stages)| {
            stages.gate(head.oid, |tested| {
                let Ok(mut graph) = self.carry_graph(head) else {
                    return Requirement::Unreadable;
                };
                match merge_types::gate_carries(&mut graph, head.oid, tested, ticket) {
                    Ok(true) => Requirement::Satisfied,
                    Ok(false) => Requirement::Unmet,
                    Err(_) => Requirement::Unreadable,
                }
            })
        })
    }

    fn review_requirement(
        &self,
        head: PullHead<'_>,
        stages: Option<&(String, Stages)>,
    ) -> Requirement {
        stages.map_or(Requirement::Unreadable, |(_, stages)| {
            stages.review(head.oid, |review| {
                match self.carry_from(head, |oid| oid == review) {
                    Ok(_) => Requirement::Satisfied,
                    Err(NoCarry::Unreadable) => Requirement::Unreadable,
                    Err(_) => Requirement::Unmet,
                }
            })
        })
    }

    /// What the rules a followed project merges under say about this pull request, or `None`
    /// when anything they need can't be read (the owner's Approve is then needed).
    fn settings_answer<'b>(
        &self,
        head: PullHead<'_>,
        follows: &Follows,
        changes: impl FnOnce() -> &'b PullChanges<'b>,
        refresh: bool,
    ) -> Option<merge_settings::SettingsAnswer> {
        let stages = self.type_stages(head.branch, head.oid);
        let (id, _) = stages.as_ref()?;
        let Ok(main) = super::super::recorded::main_root(&self.checkout) else {
            return None;
        };
        let Ok(repository) = Repository::load(&main) else {
            return None;
        };
        let ticket = crate::rules::Ticket::read(&repository, repository.get(id)?);
        let copy = match follows.settings.existing_copy(id) {
            Ok(Some(copy)) => Some(copy.values.settings()),
            Ok(None) | Err(_) => None,
        };
        let now = jiff::Timestamp::now();
        let reading = if refresh {
            follows.settings.refresh_for_merge(now)
        } else {
            follows.settings.cached_merge_reading(now)
        };
        let (document, effective) = follows.settings.effective_reading(reading)?;
        let current = effective.values().settings();
        let combined = copy?.stricter(current);
        let Ok(exceptions) = follows.settings.ticket_rules(id) else {
            return None;
        };
        let pull = self.followed_facts(
            head,
            follows,
            &document,
            combined,
            stages.as_ref(),
            changes(),
        )?;
        merge_settings::answer(copy, Some(current), ticket, &pull, exceptions.entries())
    }

    fn followed_facts(
        &self,
        head: PullHead<'_>,
        follows: &Follows,
        document: &crate::settings::Document,
        settings: crate::rules::Settings,
        stages: Option<&(String, Stages)>,
        changes: &PullChanges<'_>,
    ) -> Option<crate::rules::Pull> {
        let protected = document
            .protected_paths
            .as_ref()
            .or(follows.legacy_protected.as_ref())?;
        // Shared protected paths come from the same trusted factory, regardless of template.
        let (one_way, named_folders) =
            Policy::followed(follows.factory.as_deref()?, settings, protected.clone())?
                .check_changes(changes.body, &changes.files)
                .facts();
        Some(crate::rules::Pull {
            one_way,
            named_folders,
            new_dependency: merge_settings::touches_dependencies(&changes.files),
            size: merge_settings::changed_lines(&changes.files),
            gate: self.gate_requirement(head, stages).evidence(),
            review: self.review_requirement(head, stages).evidence(),
        })
    }

    /// Facts under the followed document, if selected. Unreadable followed facts are distinct
    /// from the legacy route so callers cannot silently substitute type facts.
    #[must_use]
    pub fn followed_pull_facts<'b>(
        &self,
        head: PullHead<'_>,
        changes: impl FnOnce() -> PullChanges<'b>,
    ) -> Option<Result<crate::rules::Pull, Verdict>> {
        let follows = self.project_policy().follows.as_ref()?;
        let read = || {
            let (document, effective) = follows.settings.effective_source(jiff::Timestamp::now())?;
            self.followed_facts(
                head,
                follows,
                &document,
                effective.values().settings(),
                self.type_stages(head.branch, head.oid).as_ref(),
                &changes(),
            )
        };
        Some(read().ok_or(Verdict::Unavailable))
    }

    /// The merge answer for a project that follows its settings (docket-n0r.3): the rules the
    /// build started under and the settings as saved now, whichever is stricter, applied to
    /// this pull request. Anything that can't be read or isn't there asks for the owner's Approve.
    fn settings_approval<'b>(
        &self,
        head: PullHead<'_>,
        follows: &Follows,
        reason: Verdict,
        changes: impl FnOnce() -> &'b PullChanges<'b>,
    ) -> Result<Allowed, Verdict> {
        let answer = self
            .settings_answer(head, follows, changes, true)
            .ok_or(reason)?;
        match answer.allowance {
            Some(allowance) => Ok(Allowed::Settings(SettingsAllowed {
                allowance,
                why: answer.why,
                ticket_rules: answer.ticket_rules,
            })),
            None => Err(reason),
        }
    }

    /// Why a followed project's pull request waits for the owner's Approve: the Approve setting
    /// and the risks that counted. `None` for a project that does not follow its settings, and
    /// when the rules or facts can't be read (then there is no rule to name).
    #[must_use]
    pub fn settings_waiting<'b>(
        &self,
        head: PullHead<'_>,
        changes: impl FnOnce() -> PullChanges<'b>,
    ) -> Option<crate::rules::Why> {
        let project = self.project_policy();
        let follows = project.follows.as_ref()?;
        let changes = LazyCell::new(changes);
        let answer = self.settings_answer(head, follows, || &changes, false)?;
        answer.allowance.is_none().then_some(answer.why)
    }

    /// docket-n0r.14: true when this pull request may not merge because review was skipped as
    /// not risky (the build's stage log) and docket's rules now say review applies here.
    /// No approval overrides it. `facts` reads the pull request as `repo rules --pull` does,
    /// `None` when it cannot be read. Anything unreadable on the way refuses; a branch that
    /// names no ticket, or a build with no skip on record, does not.
    #[must_use]
    pub fn review_skipped(
        &self,
        head: PullHead<'_>,
        facts: impl FnOnce() -> Option<crate::rules::Pull>,
    ) -> bool {
        use crate::rules::{self, Evidence, Fact, Stage};
        let Ok(Some(ticket)) = super::super::recorded::branch_ticket(&self.checkout, head.branch)
        else {
            return false;
        };
        let Some(id) = ticket.file_stem().and_then(|id| id.to_str()) else {
            return false;
        };
        let Some(main) = ticket.parent().and_then(Path::parent) else {
            return false;
        };
        match super::super::review_skip::read(main, id, head.oid) {
            super::super::review_skip::Skip::Settled => return false,
            super::super::review_skip::Skip::Unreadable => return true,
            super::super::review_skip::Skip::Open => {}
        }
        let Ok(repository) = Repository::load(main) else {
            return true;
        };
        let Some(ticket) = repository.get(id) else {
            return true;
        };
        let ticket = rules::Ticket::read(&repository, ticket);
        let pull = facts().unwrap_or(rules::Pull {
            one_way: Fact::Unreadable,
            named_folders: Fact::Unreadable,
            new_dependency: Fact::Unreadable,
            size: Fact::Unreadable,
            gate: Evidence::Unreadable,
            review: Evidence::Unreadable,
        });
        let (_, Some(answer)) = ticket_rule_answer(&self.checkout, id, ticket, Some(&pull)) else {
            return true;
        };
        let mut review = answer.stages.iter().filter(|s| s.stage == Stage::Review);
        match (review.next(), review.next()) {
            (Some(row), None) => row.applies,
            _ => true,
        }
    }

    fn typed_approval<'b>(
        &self,
        head: PullHead<'_>,
        approval: Result<Allowed, Verdict>,
        changes: impl FnOnce() -> &'b PullChanges<'b>,
        explanation: Option<&mut TypedPolicy>,
    ) -> Result<Allowed, Verdict> {
        let Err(reason @ (Verdict::Missing | Verdict::Stale)) = approval else {
            return approval;
        };
        let project = self.project_policy();
        if let Some(follows) = &project.follows {
            return self.settings_approval(head, follows, reason, changes);
        }
        let Some(policy) = &project.policy else {
            if let Some(typed @ TypedPolicy::NotEvaluated) = explanation {
                *typed = TypedPolicy::PolicyUnavailable;
            }
            return Err(reason);
        };
        let stages = self.type_stages(head.branch, head.oid);
        let gate = self.gate_requirement(head, stages.as_ref());
        // The legacy verdict needs neither review nor paths once the gate fails. An
        // explanation also reports independent missing items and confirmed path refusals.
        if gate != Requirement::Satisfied && explanation.is_none() {
            return Err(reason);
        }
        let review = policy
            .needs_review()
            .then(|| self.review_requirement(head, stages.as_ref()));
        let changes = changes();
        let changes = policy.check_changes(changes.body, &changes.files);
        if let Some(typed) = explanation {
            *typed = TypedPolicy::Evaluated {
                gate,
                review,
                changes,
            };
        }
        merge_types::verdict(
            approval,
            head.oid,
            Some(Evidence {
                policy,
                gate_head: if gate == Requirement::Satisfied {
                    head.oid
                } else {
                    ""
                },
                review_clean: review == Some(Requirement::Satisfied),
                changes,
            }),
        )
    }

    /// Release targets are refused after preflight, before any approval or rule.
    /// Otherwise, exact owner approval, carried approval, type rule, then records only.
    /// Linked freshness and open blockers still apply to all but records only.
    /// `live_base_tip` reads GitHub's exact base ref once, only to corroborate an owner carry.
    /// # Errors
    /// The refusal from preflight, approval, freshness, records or blockers checks.
    pub fn merge_verdict<'b, Changes: Into<PullChanges<'b>>>(
        &self,
        head: PullHead<'_>,
        freshness: impl FnOnce() -> LiveCheck,
        live_base_tip: impl FnOnce() -> Option<String>,
        checks: &[super::CheckRollup],
        changes: impl FnOnce() -> Changes,
    ) -> Result<Allowed, Refused> {
        self.evaluate_merge(head, freshness, live_base_tip, checks, changes, None)
    }

    fn evaluate_merge<'b, Changes: Into<PullChanges<'b>>>(
        &self,
        head: PullHead<'_>,
        freshness: impl FnOnce() -> LiveCheck,
        live_base_tip: impl FnOnce() -> Option<String>,
        checks: &[super::CheckRollup],
        changes: impl FnOnce() -> Changes,
        explanation: Option<&mut TypedPolicy>,
    ) -> Result<Allowed, Refused> {
        if self.rules().is_release_target(head.base) {
            if !valid_head(head.oid) {
                return Err(Verdict::Unavailable.into());
            }
            self.allows_pull(head.branch, head.base)?;
            self.linked_freshness(freshness)?;
            return Err(Verdict::ReleaseBranch.into());
        }
        let changes = LazyCell::new(|| changes().into());
        let linked = LazyCell::new(|| self.linked_freshness(freshness));
        let owner = match self.provenance_pull(head.oid, head.branch, head.base) {
            Ok(provenance) => Ok(Allowed::Owner(provenance.at())),
            Err(Verdict::Stale) => self.carried(head, || *linked, live_base_tip),
            Err(refused) => Err(refused),
        };
        let approval = self
            .typed_approval(head, owner, || &changes, explanation)
            .and_then(|allowed| linked.map(|()| allowed));
        match approval {
            Ok(allowed) => {
                let open = self.open_blockers(head.branch)?;
                if open.is_empty() {
                    Ok(allowed)
                } else {
                    Err(Refused::Blocked(open))
                }
            }
            Err(refused) => self
                .allows_records(refused, head.base, checks, || changes.files.clone())
                .map(|()| Allowed::Records)
                .map_err(Refused::Verdict),
        }
    }

    /// Evaluate the verdict and explain the typed route for this exact pull and head.
    /// The reader must supply metadata for this head; unavailable or unpinned change
    /// metadata should be passed as unreadable. Unlike `merge_verdict`, this may read
    /// it even when the gate has not passed, to identify a confirmed change refusal.
    #[must_use]
    pub fn merge_evaluation<'b, 'h, Changes: Into<PullChanges<'b>>>(
        &'h self,
        head: PullHead<'h>,
        freshness: impl FnOnce() -> LiveCheck,
        live_base_tip: impl FnOnce() -> Option<String>,
        checks: &[super::CheckRollup],
        changes: impl FnOnce() -> Changes,
    ) -> MergeEvaluation<'h> {
        let project_type = self.project_policy().kind;
        let mut typed = if project_type == ProjectType::Production || self.watched {
            TypedPolicy::NotApplicable
        } else {
            TypedPolicy::NotEvaluated
        };
        let verdict = self.evaluate_merge(
            head,
            freshness,
            live_base_tip,
            checks,
            changes,
            Some(&mut typed),
        );
        MergeEvaluation {
            pull: self.url,
            head: head.oid,
            project_type,
            typed,
            verdict,
        }
    }

    /// Explain the listed head using the current ticket and target rules, without reading
    /// approval receipts or requiring the pull to qualify for merging.
    #[must_use]
    pub fn row_explanation(&self, head: PullHead<'_>) -> RowExplanation {
        let release_target = self.rules().is_release_target(head.base);
        let open_blockers = if self.watched || !valid_head(head.oid) {
            Err(Verdict::Unavailable)
        } else {
            self.open_blockers(head.branch)
        };
        RowExplanation {
            open_blockers,
            release_target,
        }
    }

    /// The open blockers of the ticket the head branch names, read as `docket ready` reads
    /// them: a local blocker from this project's tickets, a foreign one through the configured
    /// checkouts. A blocker is open until closed. A branch that names no ticket, or names one
    /// with no ticket file, has none (decision 15).
    /// # Errors
    /// `Unavailable` when the tickets or a foreign blocker cannot be read.
    pub fn open_blockers(&self, head_ref_name: &str) -> Result<Vec<String>, Verdict> {
        let Some(path) = super::super::recorded::branch_ticket(&self.checkout, head_ref_name)?
        else {
            return Ok(Vec::new());
        };
        match path.symlink_metadata() {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_error) => return Err(Verdict::Unavailable),
            Ok(_) => {}
        }
        let (Some(main), Some(id)) = (
            path.parent().and_then(Path::parent),
            path.file_stem().and_then(|stem| stem.to_str()),
        ) else {
            return Err(Verdict::Unavailable);
        };
        let repo = Repository::load_with(main, self.repos.as_deref())
            .map_err(|_error| Verdict::Unavailable)?;
        let ticket = repo.get(id).ok_or(Verdict::Unavailable)?;
        let mut open = Vec::new();
        for blocker in &ticket.blocked_by {
            let status = match repo.get(blocker) {
                Some(local) => local.status(),
                None => ticket
                    .foreign_blockers
                    .get(blocker)
                    .and_then(|edge| edge.status)
                    .ok_or(Verdict::Unavailable)?,
            };
            if status != crate::Status::Closed {
                open.push(blocker.clone());
            }
        }
        Ok(open)
    }

    fn linked_freshness(&self, read: impl FnOnce() -> LiveCheck) -> Result<(), Verdict> {
        if self.is_linked() {
            self.allows_freshness(read())
        } else {
            Ok(())
        }
    }

    fn carried(
        &self,
        head: PullHead<'_>,
        linked_freshness: impl FnOnce() -> Result<(), Verdict>,
        live_base_tip: impl FnOnce() -> Option<String>,
    ) -> Result<Allowed, Verdict> {
        let receipts = self
            .receipts_with_lock(None)
            .map_err(|_refused| Verdict::Stale)?;
        let (candidate, graph) = self
            .carry_from(head, |oid| receipts.iter().any(|(key, _)| key == oid))
            .map_err(|_no_carry| Verdict::Stale)?;
        let (_, provenance) = receipts
            .into_iter()
            .find(|(key, _)| *key == candidate.approved_head)
            .ok_or(Verdict::Stale)?;
        linked_freshness()?;
        let tip = live_base_tip().ok_or(Verdict::Unavailable)?;
        if !graph
            .on_live_base_line(&tip, &candidate.second_parents)
            .map_err(|_error| Verdict::Unavailable)?
        {
            return Err(Verdict::Stale);
        }
        Ok(Allowed::Carried {
            head: candidate.approved_head,
            at: provenance.at(),
        })
    }

    fn carry_from(
        &self,
        head: PullHead<'_>,
        attested: impl Fn(&str) -> bool,
    ) -> Result<(Carry, GitGraph), NoCarry> {
        let mut graph = self.carry_graph(head)?;
        let candidate = carry(&mut graph, head.oid, attested, || self.visual(head.branch))?;
        Ok((candidate, graph))
    }

    fn carry_graph(&self, head: PullHead<'_>) -> Result<GitGraph, NoCarry> {
        let repo = match Repository::code_link(&self.checkout) {
            Some(link) => link.checkout.map_err(|_error| NoCarry::Unreadable)?,
            None => self.checkout.clone(),
        };
        GitGraph::open(&repo, head.base, head.oid).map_err(|_error| NoCarry::Unreadable)
    }

    /// Whether the ticket the head branch names may need new pictures (decision 12). A branch
    /// naming no ticket is not visual; a named ticket counts unless it reads `Visual change: No`.
    fn visual(&self, head_ref_name: &str) -> bool {
        use crate::work_approval::{Visual, check};
        let Ok(found) = super::super::recorded::branch_ticket(&self.checkout, head_ref_name) else {
            return true;
        };
        let Some(path) = found else {
            return false;
        };
        let ticket = match path.symlink_metadata() {
            Ok(meta) if meta.is_file() => fs::read_to_string(&path),
            Ok(_) => return true,
            Err(error) => Err(error),
        };
        let Ok(Ok(ticket)) = ticket.map(|text| crate::codec::parse(&text)) else {
            return true;
        };
        !matches!(check(&ticket).visual, Some(Visual::No))
    }

    /// docket-0my: after the owner path refused with `refused`, may this open pull request
    /// merge as records only? Only a missing, stale or unrecorded approval gives way, only
    /// into the work branch of an unlinked project that turned `records_merge` on, and only
    /// when the complete file list (read lazily) changes nothing outside `tickets/` and `builds/`. Then
    /// the required checks decide. Otherwise the owner refusal stands unchanged.
    /// # Errors
    /// `refused`, `Unavailable` for an incomplete file list, or `ChecksMissing`,
    /// `ChecksPending` or `ChecksFailed` for a records pull request.
    pub fn allows_records(
        &self,
        refused: Verdict,
        base_ref_name: &str,
        checks: &[super::CheckRollup],
        files: impl FnOnce() -> FileList,
    ) -> Result<(), Verdict> {
        use crate::pull::records::{only_records, required_checks};
        let Some((branch, policy)) = self.rules().records_merge() else {
            return Err(refused);
        };
        if !matches!(
            refused,
            Verdict::Missing | Verdict::Stale | Verdict::Unrecorded
        ) || branch != base_ref_name
        {
            return Err(refused);
        }
        let FileList::Complete(files) = files() else {
            return Err(Verdict::Unavailable);
        };
        if !only_records(&files) {
            return Err(refused);
        }
        match super::evaluate_checks(&required_checks(checks, &policy.advisory_checks)) {
            CheckStatus::Passed => Ok(()),
            CheckStatus::Missing => Err(Verdict::ChecksMissing),
            CheckStatus::Pending => Err(Verdict::ChecksPending),
            CheckStatus::Failed => Err(Verdict::ChecksFailed),
        }
    }

    /// Check recorded status, permitted target branch, exact head receipt, and live freshness.
    #[must_use]
    pub fn check_pull(
        &self,
        head: &str,
        head_ref_name: &str,
        base_ref_name: &str,
        live: LiveCheck,
    ) -> Verdict {
        self.approved_at_pull(head, head_ref_name, base_ref_name, live)
            .map_or_else(|reason| reason, |_| Verdict::OwnerApproved)
    }

    /// Return the validated approval time for this exact head, refusing unrecorded or
    /// off-target pull requests where the work branch is not the default branch, and
    /// unverified-check or behind-base pull requests in linked repositories, even when a
    /// receipt exists.
    /// # Errors
    /// Returns `Verdict::Unrecorded`, `Verdict::WrongTarget`, `Verdict::ChecksMissing`,
    /// `Verdict::ChecksPending`, `Verdict::ChecksFailed`, `Verdict::BaseBehind`, or the
    /// same refusal as `approved_at`.
    pub fn approved_at_pull(
        &self,
        head: &str,
        head_ref_name: &str,
        base_ref_name: &str,
        live: LiveCheck,
    ) -> Result<jiff::Timestamp, Verdict> {
        let provenance = self.provenance_pull(head, head_ref_name, base_ref_name)?;
        self.allows_freshness(live)?;
        Ok(provenance.at())
    }

    /// Return the validated approval provenance for this exact head, refusing unrecorded or
    /// off-target pull requests where the work branch is not the default branch, even when
    /// a receipt exists.
    /// # Errors
    /// Returns `Verdict::Unrecorded`, `Verdict::WrongTarget`, or the same refusal as `provenance`.
    pub fn provenance_pull(
        &self,
        head: &str,
        head_ref_name: &str,
        base_ref_name: &str,
    ) -> Result<Provenance, Verdict> {
        if !valid_head(head) {
            return Err(Verdict::Unavailable);
        }
        self.allows_pull(head_ref_name, base_ref_name)?;
        self.provenance(head)
    }

    /// Return the validated approval time for this exact head.
    /// # Errors
    /// Returns the same refusal as `check` if the head is not approved.
    pub fn approved_at(&self, head: &str) -> Result<jiff::Timestamp, Verdict> {
        self.provenance(head).map(|p| p.at())
    }

    /// Return the validated approval provenance (local window or paired window) for this exact head.
    /// # Errors
    /// Returns the same refusal as `check` if the head is not approved.
    pub fn provenance(&self, head: &str) -> Result<Provenance, Verdict> {
        if !valid_head(head) {
            return Err(Verdict::Unavailable);
        }
        match self.best(head)? {
            Some((key, provenance)) if key == head => Ok(provenance),
            Some(_) => Err(Verdict::Stale),
            None => Err(Verdict::Missing),
        }
    }

    /// Prefer the displayed head, otherwise show the newest earlier approval.
    /// # Errors
    /// Any malformed or unreadable entry invalidates the entire listing.
    pub fn for_display(&self, head: &str) -> Result<Option<String>, Verdict> {
        Ok(self.best(head)?.map(|(key, _)| key))
    }

    fn best(&self, head: &str) -> Result<Option<(String, Provenance)>, Verdict> {
        self.best_with_lock(head, None)
    }

    fn best_with_lock(
        &self,
        head: &str,
        trust_lock: Option<&TrustLock<'_>>,
    ) -> Result<Option<(String, Provenance)>, Verdict> {
        let mut best: Option<(bool, jiff::Timestamp, String, Provenance)> = None;
        for (key, provenance) in self.receipts_with_lock(trust_lock)? {
            let at = provenance.at();
            let candidate_key = (key == head, at, key.clone());
            let replace = match &best {
                None => true,
                Some((b_match, b_at, b_key, _)) => candidate_key > (*b_match, *b_at, b_key.clone()),
            };
            if replace {
                best = Some((key == head, at, key, provenance));
            }
        }
        Ok(best.map(|(_, _, key, provenance)| (key, provenance)))
    }

    /// Every valid receipt for this pull, keyed by head. Any malformed or unreadable entry
    /// invalidates the entire listing.
    fn receipts_with_lock(
        &self,
        trust_lock: Option<&TrustLock<'_>>,
    ) -> Result<Vec<(String, Provenance)>, Verdict> {
        let dir = match self.directory(false) {
            Err(Verdict::Missing) => return Ok(Vec::new()),
            other => other?,
        };
        let unavailable = |_: io::Error| Verdict::Unavailable;
        let trust = self.trust_and_journal();
        let mut receipts = Vec::new();
        for entry in fs::read_dir(dir).map_err(unavailable)? {
            let entry = entry.map_err(unavailable)?;
            let name = entry.file_name();
            let Some(key) = name
                .to_str()
                .and_then(|s| s.strip_suffix(".json"))
                .filter(|s| valid_head(s))
            else {
                return Err(Verdict::Malformed);
            };
            if !entry.file_type().map_err(unavailable)?.is_file() {
                return Err(Verdict::Malformed);
            }
            let bytes = fs::read(entry.path()).map_err(unavailable)?;
            let trust_ref = trust.as_ref().map(|(t, j)| {
                let source = match trust_lock {
                    Some(lock) => TrustSource::Locked(lock),
                    None => TrustSource::Unlocked(t),
                };
                (source, j)
            });
            let provenance = match decode_with_trust(self.url, key, &bytes, trust_ref) {
                Err(Verdict::Stale) => return Err(Verdict::Ambiguous),
                result => result?,
            };
            receipts.push((key.to_owned(), provenance));
        }
        Ok(receipts)
    }

    fn check_with_lock(&self, head: &str, trust_lock: Option<&TrustLock<'_>>) -> Verdict {
        if !valid_head(head) {
            return Verdict::Unavailable;
        }
        match self.best_with_lock(head, trust_lock) {
            Ok(Some((key, _))) if key == head => Verdict::OwnerApproved,
            Ok(Some(_)) => Verdict::Stale,
            Ok(None) => Verdict::Missing,
            Err(why) => why,
        }
    }

    /// Publish the displayed head once, before notifying. The per-pull directory
    /// lock is shared across linked checkouts. Stage outside the scanned directory.
    /// # Errors
    /// Refuses changed origins, redirected stores, bad history or duplicate clicks.
    pub fn publish(&self, head: &str) -> Result<(), crate::RepositoryError> {
        self.publish_checked(head, || Ok(()))
    }

    /// Run the window's live evidence check inside the same locks as publication.
    /// # Errors
    /// As for `publish`, or if the displayed inputs are no longer current.
    pub fn publish_checked(
        &self,
        head: &str,
        check: impl FnOnce() -> io::Result<()>,
    ) -> Result<(), crate::RepositoryError> {
        let write = || {
            self.publish_locked(head, check)
                .map_err(|e| crate::repository::io(&self.base, e))
        };
        if self.watched {
            write()
        } else {
            let root = Repository::discover(&self.checkout)?;
            Repository::with_write_lock(&Repository::main_checkout(&root)?, write)
        }
    }

    fn publish_locked(&self, head: &str, check: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        if !valid_head(head) || matches_origin(&self.checkout, self.slug) != Ok(true) {
            return Err(io::Error::other("Cannot verify saved approval"));
        }
        if self.watched {
            super::super::outside_checkout(&self.checkout, &self.base)?;
        }
        let dir = self
            .directory(true)
            .map_err(|_error| io::Error::other("Cannot verify saved approval"))?;
        let lock = fs::File::open(&dir)?;
        crate::capacity::lock_within(&lock, crate::capacity::LOCK_WAIT)?;
        if !matches!(self.check(head), Verdict::Missing | Verdict::Stale) {
            return Err(io::Error::other("Cannot verify saved approval"));
        }
        check()?;
        let mut temp =
            tempfile::NamedTempFile::new_in(self.base.join(crate::store_paths::APPROVALS))?;
        serde_json::to_writer(
            &mut temp,
            &super::Receipt {
                version: 1,
                pull: self.url.into(),
                head: head.into(),
                by: "owner".into(),
                source: "window".into(),
                at: jiff::Timestamp::now().to_string(),
            },
        )?;
        temp.as_file().sync_all()?;
        drop(
            temp.persist_noclobber(dir.join(format!("{head}.json")))
                .map_err(|e| e.error)?,
        );
        lock.sync_all()
    }

    /// Publish one strict remote v2 receipt for a tracked checkout under the same
    /// main-checkout and per-pull directory locks as local Approve.
    ///
    /// # Errors
    /// Refuses watched checkouts, changed origins, existing receipts, or failed checks/sealing.
    pub fn publish_paired(
        &self,
        input: PairedPublish<'_>,
        provider: &dyn KeyProvider,
        check: impl FnOnce() -> io::Result<()>,
    ) -> Result<(), crate::RepositoryError> {
        self.publish_paired_inner(input, None, provider, check)
    }

    /// Publish one strict remote v2 receipt when the caller already holds the
    /// `TrustStore` pairing lock (maintaining global lock order without recursive locking).
    ///
    /// # Errors
    /// Refuses watched checkouts, changed origins, existing receipts, or failed checks/sealing.
    pub fn publish_paired_with_trust_lock(
        &self,
        input: PairedPublish<'_>,
        trust_lock: &TrustLock<'_>,
        provider: &dyn KeyProvider,
        check: impl FnOnce() -> io::Result<()>,
    ) -> Result<(), crate::RepositoryError> {
        self.publish_paired_inner(input, Some(trust_lock), provider, check)
    }

    fn publish_paired_inner(
        &self,
        input: PairedPublish<'_>,
        trust_lock: Option<&TrustLock<'_>>,
        provider: &dyn KeyProvider,
        check: impl FnOnce() -> io::Result<()>,
    ) -> Result<(), crate::RepositoryError> {
        if self.watched {
            return Err(crate::repository::io(
                &self.base,
                io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Signed far approval is only permitted for tracked projects",
                ),
            ));
        }
        let root = Repository::discover(&self.checkout)?;
        Repository::with_write_lock(&Repository::main_checkout(&root)?, || {
            self.publish_paired_locked(input, trust_lock, provider, check)
                .map_err(|e| crate::repository::io(&self.base, e))
        })
    }

    fn publish_paired_locked(
        &self,
        input: PairedPublish<'_>,
        trust_lock: Option<&TrustLock<'_>>,
        provider: &dyn KeyProvider,
        check: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        let PairedPublish {
            head,
            at,
            window,
            proof,
            key_handle,
        } = input;
        if !valid_head(head) || matches_origin(&self.checkout, self.slug) != Ok(true) {
            return Err(io::Error::other("Cannot verify saved approval"));
        }
        let dir = self
            .directory(true)
            .map_err(|_error| io::Error::other("Cannot verify saved approval"))?;
        let lock = fs::File::open(&dir)?;
        crate::capacity::lock_within(&lock, crate::capacity::LOCK_WAIT)?;
        if !matches!(
            self.check_with_lock(head, trust_lock),
            Verdict::Missing | Verdict::Stale
        ) {
            return Err(io::Error::other(
                "Approval already exists or store is invalid",
            ));
        }
        check()?;
        let receipt = ReceiptV2::seal(
            self.url.into(),
            head.into(),
            at,
            window,
            proof,
            key_handle,
            provider,
        )?;
        let mut temp =
            tempfile::NamedTempFile::new_in(self.base.join(crate::store_paths::APPROVALS))?;
        serde_json::to_writer(&mut temp, &receipt)?;
        temp.as_file().sync_all()?;
        drop(
            temp.persist_noclobber(dir.join(format!("{head}.json")))
                .map_err(|e| e.error)?,
        );
        lock.sync_all()
    }
}
