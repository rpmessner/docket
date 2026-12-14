//! Coordinator addresses are observations, never part of the repository record.
use crate::{Repository, herdr::Snapshot};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Config {
    pub repos: Vec<PathBuf>,
    pub watch: Vec<PathBuf>,
    pub coordinator: Option<String>,
    pub coordinators: BTreeMap<PathBuf, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "source", rename_all = "snake_case")]
pub enum Route {
    NotConfigured,
    Label {
        address: String,
    },
    Agent {
        address: String,
    },
    Repo {
        address: String,
    },
    Global {
        address: String,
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
            | Self::Agent { address }
            | Self::Repo { address }
            | Self::Global { address } => Some(address),
            Self::NotConfigured | Self::Ambiguous { .. } | Self::Unreachable { .. } => None,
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
            Self::Unreachable { reason } => reason,
            Self::NotConfigured
            | Self::Label { .. }
            | Self::Agent { .. }
            | Self::Repo { .. }
            | Self::Global { .. } => {
                return None;
            }
        };
        let waiting = match (marks, answers) {
            (0, 0) => return None,
            (1, 0) => "1 Go mark is waiting".into(),
            (n, 0) => format!("{n} Go marks are waiting"),
            (0, 1) => "1 answer is waiting".into(),
            (0, n) => format!("{n} answers are waiting"),
            _ => format!("Go marks waiting: {marks}, answers waiting: {answers}"),
        };
        Some(format!("{reason} for {name}: {waiting}"))
    }
}

impl std::fmt::Display for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotConfigured => f.write_str("not a configured repo: no notice sent"),
            Self::Label { address } => write!(f, "{address} (role=coordinator)"),
            Self::Agent { address } => write!(f, "{address} (independent agent)"),
            Self::Repo { address } => write!(f, "{address} (repo config)"),
            Self::Global { address } => write!(f, "{address} (global config)"),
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

impl Config {
    /// # Errors
    /// Invalid or unreadable user configuration.
    pub fn read() -> io::Result<Self> {
        match fs::read_to_string(docket_platform::window_config()?) {
            Ok(text) => toml::from_str(&text).map_err(io::Error::other),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    #[must_use]
    pub fn routes(&self, snapshot: &io::Result<Snapshot>) -> BTreeMap<PathBuf, Route> {
        self.repos
            .iter()
            .cloned()
            .map(docket_platform::expand_home)
            .map(|root| {
                let route = self.resolve(&root, snapshot);
                (root, route)
            })
            .collect()
    }
    #[must_use]
    pub fn watched_routes(&self, snapshot: &io::Result<Snapshot>) -> BTreeMap<PathBuf, Route> {
        if self.watch.is_empty() {
            return BTreeMap::new();
        }
        // This scope is never shared with answers, Go or triage.
        let mut scoped = self.clone();
        scoped.repos = std::mem::take(&mut scoped.watch);
        scoped.routes(snapshot)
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
    pub fn resolve(&self, root: &Path, snapshot: &io::Result<Snapshot>) -> Route {
        let Ok(common) = common_dir(root) else {
            return Route::NotConfigured;
        };
        let same_repo =
            |path: PathBuf| path == root || common_dir(&path).is_ok_and(|dir| dir == common);
        // The window resolves every listed root on each refresh. Avoid a Git
        // subprocess for each pair of repos when the path is already listed.
        let mut roots = self.repos.iter().cloned().map(docket_platform::expand_home);
        if !roots.clone().any(|path| path == root) && !roots.any(same_repo) {
            return Route::NotConfigured;
        }
        let Ok(snapshot) = snapshot else {
            return Route::Unreachable {
                reason: "Herdr is unavailable",
            };
        };
        let main = common.parent().filter(|_| common.ends_with(".git"));
        let mut labelled = Vec::new();
        let mut agents = Vec::new();
        for (address, t) in &snapshot.terminals {
            let cwd = t
                .foreground
                .as_ref()
                .and_then(|p| p.cwd.as_ref())
                .or(t.cwd.as_ref());
            if !cwd.is_some_and(|p| {
                p.is_absolute()
                    && p.canonicalize()
                        .is_ok_and(|dir| main == Some(dir.as_path()))
            }) {
                continue;
            }
            let Some(labels) = &t.labels else { continue };
            if labels.role.as_deref() == Some("coordinator") {
                labelled.push(address.clone());
            } else if labels.ticket.is_none() && t.parent.is_none() && t.foreground_agent().is_ok()
            {
                agents.push(address.clone());
            }
        }
        let explicit = !labelled.is_empty();
        let candidates = if explicit { labelled } else { agents };
        let reachable = |address: &String| {
            snapshot
                .terminals
                .get(address)
                .is_some_and(|t| t.agent().is_ok())
        };
        match candidates.as_slice() {
            [address] if !reachable(address) => {
                return Route::Unreachable {
                    reason: "The coordinator cannot receive notices",
                };
            }
            [address] if explicit => {
                return Route::Label {
                    address: address.clone(),
                };
            }
            [address] => {
                return Route::Agent {
                    address: address.clone(),
                };
            }
            [] => (),
            _ => {
                return Route::Ambiguous {
                    addresses: candidates,
                    fix: if explicit {
                        "keep only one role=coordinator label"
                    } else {
                        "label one of them role=coordinator"
                    },
                };
            }
        }
        if let Some((_, address)) = self
            .coordinators
            .iter()
            .find(|(path, _)| same_repo(docket_platform::expand_home((*path).clone())))
            && reachable(address)
        {
            return Route::Repo {
                address: address.clone(),
            };
        }
        if let Some(address) = self.coordinator.as_ref().filter(|a| reachable(a)) {
            return Route::Global {
                address: address.clone(),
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
            coordinator: Some("t1".into()),
            coordinators: BTreeMap::from([(root.to_owned(), "t1".into())]),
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
                Route::Agent {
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
            assert_eq!(config.watched_routes(&live).get(root), Some(&source));
            config.repos.push(root.to_owned());
            assert_eq!(config.resolve(&root.join("linked"), &live), source);
            config.repos.pop();
        }
        assert_eq!(
            Config::default().resolve(root, &Err(io::Error::other("offline"))),
            Route::NotConfigured
        );
    }
}
