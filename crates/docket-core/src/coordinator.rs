//! Coordinator addresses are observations, never part of the repository record.
pub mod global;
pub mod link;
mod notices;
pub use notices::Notices;
pub mod parking;
use crate::{Repository, herdr::Snapshot};
use global::{Role, role};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Config {
    pub repos: Vec<PathBuf>,
    #[serde(skip)]
    pub parked: std::collections::BTreeSet<PathBuf>,
    /// Machine-local ticket prefixes opted in to collision admission.
    pub collision_enforce: std::collections::BTreeSet<String>,
    pub watch: Vec<PathBuf>,
    pub coordinator: Option<String>,
    pub coordinators: BTreeMap<PathBuf, String>,
    pub coordinator_start: Option<PathBuf>,
    pub coordinator_starts: BTreeMap<PathBuf, PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "source", rename_all = "snake_case")]
pub enum Route {
    Parked,
    NotConfigured,
    #[serde(rename = "own")]
    Label {
        address: String,
    },
    #[serde(rename = "repo_config")]
    Repo {
        address: String,
    },
    Covered {
        global_address: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        warning: Option<String>,
    },
    Conflict {
        fix: String,
    },
    Ambiguous {
        addresses: Vec<String>,
        fix: &'static str,
    },
    Unreachable {
        reason: &'static str,
    },
}
impl Route {
    #[must_use]
    pub fn address(&self) -> Option<&str> {
        match self {
            Self::Label { address }
            | Self::Repo { address }
            | Self::Covered {
                global_address: address,
                ..
            } => Some(address),
            Self::Conflict { .. }
            | Self::Parked
            | Self::NotConfigured
            | Self::Ambiguous { .. }
            | Self::Unreachable { .. } => None,
        }
    }
    #[must_use]
    pub fn label_warning(&self) -> Option<&str> {
        let Self::Covered { warning, .. } = self else {
            return None;
        };
        warning.as_deref()
    }
    #[must_use]
    pub fn own_address(&self) -> Option<&str> {
        self.address()
            .filter(|_| !matches!(self, Self::Covered { .. }))
    }
    #[must_use]
    pub fn notice_suffix(&self) -> &'static str {
        if matches!(self, Self::Covered { .. }) {
            " This repo has no coordinator."
        } else {
            ""
        }
    }
    #[must_use]
    pub fn warning(&self, name: &str, marks: usize, answers: usize) -> Option<String> {
        let reason = match self {
            Self::Ambiguous { addresses, fix } => {
                let count = if addresses.len() == 2 {
                    "Two".into()
                } else {
                    addresses.len().to_string()
                };
                return Some(format!(
                    "{count} coordinators are running for {name} ({}): {fix}",
                    addresses.join(", ")
                ));
            }
            Self::Conflict { fix } => return Some(fix.clone()),
            Self::Unreachable { reason } => reason,
            Self::Covered { warning, .. } => return warning.clone(),
            Self::Parked | Self::NotConfigured | Self::Label { .. } | Self::Repo { .. } => {
                return None;
            }
        };
        let waiting = Self::waiting(marks, answers)?;
        Some(format!("{reason} for {name}: {waiting}"))
    }

    #[must_use]
    pub fn waiting(marks: usize, answers: usize) -> Option<String> {
        Some(match (marks, answers) {
            (0, 0) => return None,
            (1, 0) => "1 Go mark is waiting".into(),
            (n, 0) => format!("{n} Go marks are waiting"),
            (0, 1) => "1 answer is waiting".into(),
            (0, n) => format!("{n} answers are waiting"),
            _ => format!("Go marks waiting: {marks}, answers waiting: {answers}"),
        })
    }
}

impl std::fmt::Display for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parked => f.write_str("Project parked"),
            Self::NotConfigured => f.write_str("this repo is not in the owner's docket config; the window will not show this; run docket repo request"),
            Self::Label { address } => write!(f, "{address} (role=coordinator)"),
            Self::Conflict {fix} => f.write_str(fix),
            Self::Repo { address } => write!(f, "{address} (repo config)"),
            Self::Covered { global_address, warning } => match warning {
                Some(message) => write!(f, "Covered by global {global_address} · {message}"),
                None => write!(f, "No repo coordinator · covered by global {global_address}"),
            },
            Self::Ambiguous { addresses, fix } => {
                write!(f, "Ambiguous: {}. {fix}", addresses.join(", "))
            }
            Self::Unreachable { reason } => f.write_str(reason),
        }
    }
}

fn common_dir(root: &Path) -> io::Result<PathBuf> {
    Repository::common_dir(root)
        .map_err(io::Error::other)?
        .canonicalize()
}

/// A resolved pull notice destination, without any start or selection controls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullContact {
    pub address: String,
    pub name: Option<String>,
}

struct Scope<'a> {
    main: Option<PathBuf>,
    hint: Option<&'a String>,
}

impl Config {
    /// # Errors
    /// Invalid or unreadable user configuration.
    pub fn read() -> io::Result<Self> {
        Self::read_at(&docket_platform::window_config()?)
    }

    /// Read the config at a specific window's config path.
    /// # Errors
    /// Invalid or unreadable user configuration.
    pub fn read_at(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).map_err(io::Error::other),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    #[must_use]
    pub fn deprecations(&self) -> Vec<&'static str> {
        let mut lines = Vec::new();
        if self.coordinator.is_some() {
            lines.push("coordinator is deprecated. Use role=global-coordinator.");
        }
        if !self.coordinators.is_empty() {
            lines.push("[coordinators] is deprecated. Use role=coordinator.");
        }
        lines
    }
    fn checkout_keys(&self) -> impl Iterator<Item = PathBuf> + '_ {
        self.repos.iter().cloned().map(docket_platform::expand_home)
    }

    /// Parking state for an exact coordinator key that still names a main checkout.
    #[must_use]
    pub fn parked_checkout(&self, path: &Path) -> Option<bool> {
        if !path.is_absolute()
            || !self
                .checkout_keys()
                .any(|key| key.as_os_str() == path.as_os_str())
        {
            return None;
        }
        let main = self.scope(path)?.main?;
        path.canonicalize()
            .is_ok_and(|checkout| checkout == main)
            .then(|| self.parked.contains(&main))
    }

    #[must_use]
    pub fn routes(&self, snapshot: &io::Result<Snapshot>) -> BTreeMap<PathBuf, Route> {
        self.checkout_keys()
            .map(|root| {
                let route = self.resolve(&root, snapshot);
                (root, route)
            })
            .collect()
    }
    #[must_use]
    pub fn watched_contacts(
        &self,
        snapshot: &io::Result<Snapshot>,
    ) -> BTreeMap<PathBuf, PullContact> {
        let Ok(live) = snapshot else {
            return BTreeMap::new();
        };
        self.watch
            .iter()
            .cloned()
            .map(docket_platform::expand_home)
            .filter_map(|root| {
                let route = self.resolve_pull(&root, snapshot);
                let address = route.address()?;
                let name = live.terminals.get(address)?.name.clone();
                Some((
                    root,
                    PullContact {
                        address: address.to_owned(),
                        name,
                    },
                ))
            })
            .collect()
    }

    #[must_use]
    pub fn watched_roots(&self) -> Vec<PathBuf> {
        if self.watch.is_empty() {
            return Vec::new();
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut identity =
            |root: &PathBuf| seen.insert(common_dir(root).unwrap_or_else(|_| root.clone()));
        for path in &self.repos {
            identity(&docket_platform::expand_home(path.clone()));
        }
        self.watch
            .iter()
            .cloned()
            .map(docket_platform::expand_home)
            .filter(identity)
            .collect()
    }

    #[must_use]
    pub fn resolve_pull(&self, root: &Path, snapshot: &io::Result<Snapshot>) -> Route {
        let Some(scope) = self.scope_in(root, &self.watch) else {
            return Route::NotConfigured;
        };
        self.resolve_at(&scope, snapshot)
    }

    /// Observe the checkout's send-back route and the name to put on its receipt.
    #[must_use]
    pub fn resolve_send_back(
        &self,
        root: &Path,
        ticket: Option<&str>,
        watched: bool,
    ) -> (Route, Option<String>) {
        let snapshot = crate::herdr::send_back_snapshot();
        let route = if watched {
            self.resolve_pull(root, &snapshot)
        } else {
            self.notices(root, &snapshot).ticket(ticket).clone()
        };
        let name = route.address().map(|address| {
            snapshot
                .as_ref()
                .map_or(address, |live| {
                    live.terminal_name(address).unwrap_or(address)
                })
                .to_owned()
        });
        (route, name)
    }

    #[must_use]
    pub fn launcher(&self, root: &Path) -> Option<PathBuf> {
        self.coordinator_starts
            .iter()
            .find(|(p, _)| docket_platform::expand_home((*p).clone()) == root)
            .map(|(_, p)| p)
            .or(self.coordinator_start.as_ref())
            .cloned()
            .map_or_else(
                || Some("coordinator-start".into()),
                |p| (!p.as_os_str().is_empty()).then(|| docket_platform::expand_home(p)),
            )
    }
    fn scope(&self, root: &Path) -> Option<Scope<'_>> {
        self.scope_in(root, &[])
    }
    fn scope_in(&self, root: &Path, extra: &[PathBuf]) -> Option<Scope<'_>> {
        let Ok(common) = common_dir(root) else {
            return None;
        };
        let same_repo =
            |path: PathBuf| path == root || common_dir(&path).is_ok_and(|dir| dir == common);
        // The window resolves every listed root on each refresh. Avoid a Git
        // subprocess for each pair of repos when the path is already listed.
        let mut roots = self
            .repos
            .iter()
            .chain(extra)
            .cloned()
            .map(docket_platform::expand_home);
        if !roots.clone().any(|path| path == root) && !roots.any(same_repo) {
            return None;
        }
        let hint = self
            .coordinators
            .iter()
            .find(|(path, _)| same_repo(docket_platform::expand_home((*path).clone())))
            .map(|(_, address)| address);
        let main = common
            .parent()
            .filter(|_| common.ends_with(".git"))
            .map(Path::to_owned);
        Some(Scope { main, hint })
    }
    #[must_use]
    pub fn contains(&self, root: &Path) -> bool {
        self.scope(root).is_some()
    }
    #[must_use]
    pub fn resolve(&self, root: &Path, snapshot: &io::Result<Snapshot>) -> Route {
        let Some(scope) = self.scope(root) else {
            return Route::NotConfigured;
        };
        self.resolve_at(&scope, snapshot)
    }
    /// Labelled initiative routes in one main checkout. No legacy or global
    /// fallback: only an unambiguous, reachable owner takes work out of repo.
    #[must_use]
    pub fn initiatives(&self, main: &Path, snapshot: &Snapshot) -> BTreeMap<String, Route> {
        let mut routes = BTreeMap::new();
        if self.parked.contains(main) {
            return routes;
        }
        let mut groups = BTreeMap::<&str, Vec<(&String, &crate::herdr::Terminal)>>::new();
        for (address, t) in &snapshot.terminals {
            if let Some(id) = t.scope().filter(|id| crate::valid_id(id))
                && matches!(role(t), Role::Repo | Role::Conflict)
                && link::belongs(t, main)
            {
                groups.entry(id).or_default().push((address, t));
            }
        }
        for (id, candidates) in groups {
            if let Some(route) = self.label_route(snapshot, &candidates, None) {
                routes.insert(id.to_owned(), route);
            }
        }
        routes
    }

    fn label_route(
        &self,
        snapshot: &Snapshot,
        candidates: &[(&String, &crate::herdr::Terminal)],
        fallback: Option<&str>,
    ) -> Option<Route> {
        for &(address, terminal) in candidates {
            if role(terminal) != Role::Repo
                || (self.coordinator.as_ref() == Some(address)
                    && !snapshot.terminals.values().any(|t| role(t) == Role::Global))
            {
                return Some(Route::Conflict {
                    fix: format!(
                        "{address} has conflicting roles. Remove the global label or global coordinator setting."
                    ),
                });
            }
        }
        Some(match candidates {
            [] => return None,
            [(address, terminal)] if terminal.agent_or_child() => Route::Label {
                address: (*address).clone(),
            },
            [(address, _)] => match fallback {
                Some(global) => Route::Covered {
                    global_address: global.to_owned(),
                    warning: Some(format!(
                        "{address} cannot receive notices. Remove its role=coordinator label."
                    )),
                },
                None => Route::Unreachable {
                    reason: "The coordinator cannot receive notices",
                },
            },
            _ => Route::Ambiguous {
                addresses: candidates
                    .iter()
                    .map(|&(address, _)| address.clone())
                    .collect(),
                fix: "keep only one role=coordinator label",
            },
        })
    }

    fn resolve_at(&self, scope: &Scope<'_>, snapshot: &io::Result<Snapshot>) -> Route {
        if scope.main.as_ref().is_some_and(|p| self.parked.contains(p)) {
            return Route::Parked;
        }
        let global = self.global(snapshot);
        let Ok(snapshot) = snapshot else {
            return Route::Unreachable {
                reason: crate::herdr::missing_client(snapshot).unwrap_or("Herdr is unavailable"),
            };
        };
        let mut candidates = Vec::new();
        let mut malformed = None;
        for (address, t) in &snapshot.terminals {
            if !scope
                .main
                .as_ref()
                .is_some_and(|path| link::belongs(t, path))
            {
                continue;
            }
            if let Some(id) = t.scope() {
                if role(t) == Role::Repo && !crate::valid_id(id) {
                    malformed = Some(address);
                }
                if !matches!(role(t), Role::Global) {
                    continue;
                }
            }
            if role(t) != Role::Neither {
                candidates.push((address, t));
            }
        }
        if let Some(route) = self.label_route(snapshot, &candidates, global.address()) {
            return route;
        }
        if let Some(address) = malformed {
            return Route::Conflict {
                fix: format!(
                    "{address} has an invalid coordinator scope. Set scope to a top-level epic ID."
                ),
            };
        }
        if let Some(address) = scope.hint
            && let Some(t) = snapshot.terminals.get(address)
            && !link::owner_chat(t)
            && !t.issue_chat()
            && t.agent().is_ok()
        {
            if self.coordinator.as_ref() == Some(address)
                || role(t) != Role::Neither
                || t.scope().is_some()
            {
                return Route::Conflict {
                    fix: format!(
                        "{address} has conflicting roles. Remove its [coordinators] setting."
                    ),
                };
            }
            return Route::Repo {
                address: address.clone(),
            };
        }
        if let Some(address) = global.address() {
            return Route::Covered {
                global_address: address.to_owned(),
                warning: None,
            };
        }
        Route::Unreachable {
            reason: "No coordinator is running",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn unconfigured_repo_has_no_link_even_with_a_launcher() {
        let dir = tempfile::tempdir().expect("fixture");
        let root = dir.path();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .expect("git")
                .success()
        );
        let config = Config {
            coordinator_start: Some("launcher".into()),
            ..Config::default()
        };
        for snapshot in [Ok(Snapshot::default()), Err(io::Error::other("offline"))] {
            assert!(config.link(root, &snapshot).is_none());
            assert!(config.links(&snapshot).is_empty());
            assert_eq!(config.resolve(root, &snapshot), Route::NotConfigured);
        }
    }

    #[test]
    fn blocked_coordinator_needs_live_global_and_unparked_repo() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
        let mut config = Config {
            repos: vec![root.clone()],
            ..Config::default()
        };
        let mut snapshot = Snapshot::default();
        let mut blocked: crate::herdr::Terminal = serde_json::from_str(
            r#"{"state":"live","labels":{"role":"coordinator"},"foreground":{"name":"pi"},"status":{"app":"pi","state":"blocked"}}"#,
        ).unwrap();
        blocked.cwd = Some(root.clone());
        snapshot.terminals.insert("t5".into(), blocked);
        let mut live = Ok(snapshot);
        assert!(matches!(
            config.resolve(&root, &live),
            Route::Unreachable {
                reason: "The coordinator cannot receive notices"
            }
        ));
        let global = serde_json::from_str(
            r#"{"state":"live","cwd":"/","labels":{"role":"global-coordinator"},"foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"}}"#,
        ).unwrap();
        live.as_mut().unwrap().terminals.insert("t1".into(), global);
        let route = config.resolve(&root, &live);
        assert_eq!(route.address(), Some("t1"));
        assert_eq!(route.own_address(), None);
        assert!(route.to_string().contains("t5"));
        assert_eq!(
            route.warning("demo", 0, 0).as_deref(),
            route.label_warning()
        );
        config.parked.insert(root.clone());
        assert_eq!(config.resolve(&root, &live), Route::Parked);
    }

    #[test]
    fn conflicts_candidates_and_recovery_are_local_to_one_initiative() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
        let config = Config {
            repos: vec![root.clone()],
            ..Config::default()
        };
        let mut snapshot = Snapshot::default();
        for (address, scope) in [
            ("t1", None),
            ("t2", Some("app-a")),
            ("t3", Some("app-b")),
            ("t4", Some("app-a")),
        ] {
            let mut t: crate::herdr::Terminal = serde_json::from_str(r#"{"state":"live","labels":{"role":"coordinator"},"foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"}}"#).unwrap();
            t.cwd = Some(root.clone());
            t.labels.as_mut().unwrap().scope = scope.map(str::to_owned);
            snapshot.terminals.insert(address.into(), t);
        }
        for (address, scope) in [("t5", None), ("t6", Some("app-a")), ("t7", Some(""))] {
            let mut chat: crate::herdr::Terminal = serde_json::from_str(r#"{"state":"live","labels":{"role":"owner-chat"},"foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"}}"#).unwrap();
            chat.cwd = Some(root.clone());
            chat.labels.as_mut().unwrap().scope = scope.map(str::to_owned);
            snapshot.terminals.insert(address.into(), chat);
        }
        let mut live = Ok(snapshot);
        let link = |scope, snapshot: &io::Result<Snapshot>| {
            config.link_for(&root, scope, snapshot).unwrap()
        };
        let a = link(Some("app-a"), &live);
        assert!(matches!(a.route, Route::Ambiguous { .. }));
        assert_eq!(a.sessions.len(), 2);
        assert!(a.chat.is_none());
        assert_eq!(link(Some("app-b"), &live).route.own_address(), Some("t3"));
        let repo = link(None, &live);
        assert_eq!(repo.route.own_address(), Some("t1"));
        assert_eq!(repo.sessions.len(), 1);
        assert_eq!(repo.chat.as_deref(), Some("t5"));
        live.as_mut().unwrap().terminals.remove("t1");
        let mut legacy = config.clone();
        legacy.coordinators.insert(root.clone(), "t5".into());
        assert!(legacy.resolve(&root, &live).address().is_none());
        let observed = live.as_mut().unwrap();
        observed.terminals.clear();
        for (address, scope, when, exit) in [
            ("t1", None, 1, 129),
            ("t2", Some("app-a"), 2, 143),
            ("t3", Some("app-b"), 3, 0),
        ] {
            let mut t: crate::herdr::Terminal =
                serde_json::from_str(r#"{"state":"finished","labels":{"role":"coordinator"}}"#)
                    .unwrap();
            t.cwd = Some(root.clone());
            t.labels.as_mut().unwrap().scope = scope.map(str::to_owned);
            t.finished_ms = Some(when);
            t.exit_code = Some(exit);
            observed.finished.insert(address.into(), t);
        }
        assert_eq!(link(None, &live).ended.unwrap().address, "t1");
        assert_eq!(link(Some("app-a"), &live).ended.unwrap().address, "t2");
        assert!(link(Some("app-b"), &live).ended.is_none());
    }

    #[test]
    fn an_agy_coordinator_that_exits_cleanly_can_resume() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
        let config = Config {
            repos: vec![root.clone()],
            ..Config::default()
        };
        let mut session: crate::herdr::Terminal = serde_json::from_str(
            r#"{"address":"t4","state":"finished","finished_ms":1,"exit_code":0,"labels":{"role":"coordinator","session-agent":"agy"}}"#,
        ).unwrap();
        session.cwd = Some(root.clone());
        let mut snapshot = Snapshot::default();
        snapshot.finished.insert("t4".into(), session);
        let link = config.link(&root, &Ok(snapshot)).unwrap();
        assert!(link.state(false).can_resume());
        assert!(link.agy);
        assert_eq!(link.ended.unwrap().address, "t4");
    }

    #[test]
    fn busy_coordinator_running_a_child_command_stays_reachable() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
        let config = Config {
            repos: vec![root.clone()],
            watch: vec![root.clone()],
            ..Config::default()
        };
        // The agent runs a child command, so its foreground program is not the agent.
        let mut t: crate::herdr::Terminal = serde_json::from_str(r#"{"state":"live","labels":{"role":"coordinator"},"foreground":{"name":"git"},"status":{"app":"pi","state":"working"}}"#).unwrap();
        t.cwd = Some(root.clone());
        let mut snapshot = Snapshot::default();
        snapshot.terminals.insert("t1".into(), t);
        let live = Ok(snapshot);
        assert_eq!(config.resolve(&root, &live).own_address(), Some("t1"));
        assert_eq!(config.resolve_pull(&root, &live).own_address(), Some("t1"));
    }

    #[test]
    fn coverage_never_grants_repo_focus() {
        let dir = tempfile::tempdir().expect("fixture");
        let root = dir.path();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .expect("git")
                .success()
        );
        let config = Config {
            repos: vec![root.into()],
            ..Config::default()
        };
        let mut snapshot = Snapshot::default();
        for (address, role, cwd) in [
            ("t1", "global-coordinator", root.parent()),
            ("t2", "", Some(root)),
        ] {
            let mut t: crate::herdr::Terminal = serde_json::from_str(
                r#"{"state":"live","foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"}}"#,
            ).expect("terminal");
            t.labels = Some(crate::herdr::Labels {
                space: None,
                role: Some(role.into()),
                ticket: None,
                scratch: None,
                scope: None,
                slot_launch: None,
                session_agent: None,
                session: None,
                session_model: None,
            });
            t.cwd = cwd.map(Path::to_owned);
            snapshot.terminals.insert(address.into(), t);
        }
        let mut live = Ok(snapshot);
        let link = config.link(root, &live).expect("repo");
        assert_eq!(link.route.address(), Some("t1"));
        assert!(!link.state(false).can_focus());
        assert!(link.state(false).can_start());
        assert_eq!(link.sessions.len(), 1);
        let mut conflict = config.clone();
        conflict.coordinators.insert(root.into(), "t1".into());
        assert_eq!(conflict.resolve(root, &live).address(), None);
        assert!(conflict.resolve(root, &live).to_string().contains("t1"));
        assert!(conflict.global(&live).address().is_none());
        let snapshot = live.as_mut().expect("snapshot");
        snapshot.terminals.get_mut("t1").expect("global").cwd = Some(root.into());
        let inside = live;
        assert_eq!(config.global(&inside).address(), None);
        assert!(matches!(
            config.resolve(root, &inside),
            Route::Conflict { .. }
        ));
    }

    #[test]
    fn parked_precedes_missing_herdr_and_suppresses_notices() {
        use crate::question::delivery::{Wake, answer};
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
        let config: Config =
            toml::from_str(&format!("repos=['{0}']\nparked=['{0}']", root.display())).unwrap();
        let route = config.resolve(&root, &Err(io::Error::other("offline")));
        assert_eq!(route.to_string(), "Project parked");
        assert!(route.warning("demo", 1, 1).is_none());
        assert!(Wake::Ready(vec!["app-1".into()]).attempt(&route).is_err());
        assert!(Wake::Unparked("app".into()).attempt(&route).is_err());
        assert!(
            answer(
                None,
                Some(&route),
                "app-1",
                crate::question::State::Answered,
                "ok"
            )
            .1
            .is_err()
        );
    }

    #[test]
    fn scope_precedes_live_candidates_and_both_fallbacks() {
        let dir = tempfile::tempdir().expect("fixture");
        let root = dir.path();
        for args in [
            &["init", "-q"][..],
            &["init", "-q", "other"],
            &["worktree", "add", "-q", "--orphan", "-b", "topic", "linked"],
        ] {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(root)
                    .status()
                    .expect("git")
                    .success()
            );
        }
        let mut config = Config {
            repos: vec![root.join("other")],
            watch: vec![root.to_owned()],
            coordinator: Some("t9".into()),
            coordinators: BTreeMap::from([(root.to_owned(), "t1".into())]),
            coordinator_start: Some("launcher".into()),
            ..Config::default()
        };
        for (labels, source) in [
            (
                r#"{"role":"coordinator"}"#,
                Route::Label {
                    address: "t1".into(),
                },
            ),
            (
                "{}",
                Route::Repo {
                    address: "t1".into(),
                },
            ),
            (
                r#"{"ticket":"test-1"}"#,
                Route::Repo {
                    address: "t1".into(),
                },
            ),
        ] {
            let mut snapshot = Snapshot::default();
            let mut terminal: crate::herdr::Terminal = serde_json::from_str(
                r#"{
                "state":"live", "foreground":{"name":"pi"}, "status":{"app":"pi", "state":"idle"}
            }"#,
            )
            .expect("terminal");
            terminal.labels = Some(serde_json::from_str(labels).expect("labels"));
            terminal.cwd = Some(root.to_owned());
            snapshot.terminals.insert("t1".into(), terminal);
            let live = Ok(snapshot);
            assert_eq!(config.resolve(root, &live), Route::NotConfigured);
            assert_eq!(config.resolve_pull(root, &live), source);
            assert!(config.link(root, &live).is_none());
            config.repos.push(root.to_owned());
            assert_eq!(config.resolve(&root.join("linked"), &live), source);
            assert_eq!(
                config
                    .link(&root.join("linked"), &live)
                    .expect("linked checkout")
                    .route,
                source
            );
            config.repos.pop();
        }
        assert_eq!(
            Config::default().resolve(root, &Err(io::Error::other("offline"))),
            Route::NotConfigured
        );
    }
}
