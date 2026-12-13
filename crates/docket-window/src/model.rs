use docket_core::question::{Question, Questions};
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
    #[serde(default)]
    repos: Vec<PathBuf>,
    #[serde(default)]
    builds: docket_core::capacity::Limits,
    coordinator: Option<String>,
    #[serde(default)]
    coordinators: BTreeMap<PathBuf, String>,
    notifications: Option<bool>,
}

pub(super) fn loading(elapsed: Duration) -> Option<&'static str> {
    (elapsed > Duration::from_millis(200)).then_some("Reading tickets…")
}

// Opening a question store validates the ticket repository. Keep the handles
// until the next full snapshot so question-only edits never reload tickets.
#[derive(Default)]
pub(super) struct QuestionFeed {
    stores: BTreeMap<PathBuf, (PathBuf, Questions)>,
    pub watch: Option<Watch>,
}
#[derive(Default)]
pub(super) struct QuestionSnapshot {
    pub records: BTreeMap<PathBuf, Vec<Question>>,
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
        for (root, (dir, store)) in &self.stores {
            if let Some(watch) = &self.watch
                && let Err(e) = watch.directory(dir)
            {
                snapshot
                    .notices
                    .push(format!("Could not watch {}: {e}.", dir.display()));
            }
            match store.list() {
                Ok(records) => {
                    snapshot.records.insert(root.clone(), records);
                }
                Err(e) => snapshot
                    .notices
                    .push(format!("Could not read questions for {}: {e}", name(root))),
            }
        }
        snapshot
    }
}

#[derive(Default)]
pub(super) struct Model {
    pub owner_name: Option<String>,
    pub repos: Vec<docket_core::Repository>,
    pub remotes: BTreeMap<PathBuf, docket_core::forge::Remote>,
    pub config_path: PathBuf,
    pub limits: docket_core::capacity::Limits,
    pub coordinator: Option<String>,
    pub coordinators: BTreeMap<PathBuf, String>,
    pub notifications: Option<bool>,
    // Keep the last disk snapshot independent of optimistic drawer edits.
    pub queue: BTreeMap<PathBuf, std::collections::BTreeSet<String>>,
    pub timelines: BTreeMap<PathBuf, crate::timeline::Timeline>,
    pub notices: Vec<String>,
    pub questions: BTreeMap<PathBuf, Vec<Question>>,
    pub question_notices: Vec<String>,
    pub feed: QuestionFeed,
    pub roots: BTreeMap<PathBuf, PathBuf>,
    pub watch: Option<std::sync::Arc<Watch>>,
    pub theme: crate::theme::Theme,
}
impl Model {
    pub(super) fn coordinator(&self, root: &Path) -> Option<&str> {
        self.coordinators
            .get(root)
            .or(self.coordinator.as_ref())
            .map(String::as_str)
    }
    pub(super) fn add_repo(&mut self, repo: docket_core::Repository) {
        match crate::timeline::Timeline::read(&repo) {
            Ok(chart) => {
                self.timelines.insert(repo.root.clone(), chart);
            }
            Err(error) => self.notices.push(format!(
                "Could not read timeline for {}: {error}",
                name(&repo.root)
            )),
        }
        self.queue.insert(
            repo.root.clone(),
            repo.ready_go(None, None)
                .into_iter()
                .map(|ticket| ticket.id.clone())
                .collect(),
        );
        self.remotes
            .insert(repo.root.clone(), crate::pulls::checkout(&repo.root));
        self.repos.push(repo);
    }
    pub(super) fn read(config: &Path) -> Self {
        let mut model = Self::default();
        match Watch::new() {
            Ok(watch) => model.watch = Some(std::sync::Arc::new(watch)),
            Err(e) => model.notices.push(format!("Could not watch files: {e}.")),
        }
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
        match config_data {
            Ok(data) if data.repos.is_empty() => model.notices.push(format!(
                "No repos yet. Add one to the config file at {}.",
                config.display()
            )),
            Ok(data) => {
                model.owner_name = data.owner_name.filter(|name| !name.trim().is_empty());
                model.coordinator = data.coordinator;
                config.clone_into(&mut model.config_path);
                model.limits = data.builds;
                model.coordinators = data
                    .coordinators
                    .into_iter()
                    .map(|(path, address)| (docket_platform::expand_home(path), address))
                    .collect();
                model.notifications = data.notifications;
                for path in data.repos {
                    let root = docket_platform::expand_home(path);
                    model.observe(&root.join("tickets"));
                    let main = if root.join(".git").is_file() {
                        docket_core::Repository::main_checkout(&root)
                            .unwrap_or_else(|_e| root.clone())
                    } else {
                        root.clone()
                    };
                    model.roots.insert(root.clone(), main.clone());
                    if main.join("docket.toml").is_file() {
                        match Questions::open(&root) {
                            Ok(store) => {
                                model
                                    .feed
                                    .stores
                                    .insert(root.clone(), (main.join("questions"), store));
                            }
                            Err(e) => model
                                .notices
                                .push(format!("Could not read questions for {}: {e}", name(&root))),
                        }
                    }
                    for dir in [root.join("builds"), main.join("builds")] {
                        if dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                            model.observe(&dir);
                        }
                    }
                    match docket_core::Repository::load(&root) {
                        Ok(repo) => model.add_repo(repo),
                        Err(e) => model
                            .notices
                            .push(format!("Could not read {}: {e}.", name(&root))),
                    }
                }
            }
            Err(e) => model
                .notices
                .push(format!("Could not read {}: {e}.", config.display())),
        }
        let snapshot = model.feed.read();
        model.set_questions(snapshot);
        model
    }
    pub(super) fn set_questions(&mut self, snapshot: QuestionSnapshot) {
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
                "No repos yet. Add one to the config file at {}.",
                path.display()
            )]
        );
    }
    #[test]
    fn failed_repo_keeps_healthy_neighbor_and_empty_copy() {
        use std::io::Write;
        let tmp = tempfile::tempdir().expect("fixture");
        let path = tmp.path().join("config.toml");
        std::fs::create_dir(tmp.path().join("tickets")).expect("tickets");
        writeln!(
            std::fs::File::create(&path).expect("config"),
            "repos = ['{0}/missing','{0}']",
            tmp.path().display()
        )
        .expect("fixture");
        let model = Model::read(&path);
        assert!(
            model
                .notices
                .iter()
                .any(|s| s.starts_with("Could not read missing: ") && s.ends_with('.'))
        );
        let repo = model.repos.first().expect("healthy repo lost");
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
    fn coordinator_override_matches_expanded_path_and_falls_back_to_global() {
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
        assert_eq!(
            model.coordinator(&docket_platform::expand_home("~/other/project".into())),
            Some("t66")
        );
        assert_eq!(
            model.coordinator(Path::new("/different/project")),
            Some("t1")
        );
    }
    #[test]
    fn slow_read_only() {
        assert_eq!(loading(Duration::from_millis(200)), None);
        assert_eq!(
            loading(Duration::from_millis(201)),
            Some("Reading tickets…")
        );
    }
}
