use crate::watch::Watch;
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
#[derive(Deserialize, Default)]
struct Config {
    #[serde(default)]
    repos: Vec<PathBuf>,
}

pub(super) fn loading(elapsed: Duration) -> Option<&'static str> {
    (elapsed > Duration::from_millis(200)).then_some("Reading tickets…")
}

#[derive(Default)]
pub(super) struct Model {
    pub repos: Vec<docket_core::Repository>,
    pub notices: Vec<String>,
    pub watch: Option<Watch>,
    pub theme: crate::theme::Theme,
}
impl Model {
    pub(super) fn read(config: &Path) -> Self {
        let mut model = Self::default();
        match Watch::new() {
            Ok(watch) => model.watch = Some(watch),
            Err(e) => model.notices.push(format!("Could not watch files: {e}.")),
        }
        if let Some(parent) = config.parent() {
            model.observe(parent);
        }
        if let Some(path) = crate::theme::path()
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
                for path in data.repos {
                    let root = match (path.strip_prefix("~"), std::env::home_dir()) {
                        (Ok(relative), Some(home)) => home.join(relative),
                        _ => path,
                    };
                    model.observe(&root.join("tickets"));
                    match docket_core::Repository::load(&root) {
                        Ok(repo) => model.repos.push(repo),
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
        model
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

pub(super) struct Column<'a> {
    pub title: &'static str,
    pub cards: &'a [docket_core::graph::Card<'a>],
    empty: &'static str,
}
impl Column<'_> {
    pub(super) fn empty(&self) -> Option<&'static str> {
        self.cards.is_empty().then_some(self.empty)
    }
}
pub(super) fn columns<'a>(b: &'a docket_core::graph::Dashboard<'a>) -> [Column<'a>; 3] {
    [
        Column {
            title: "Building now",
            cards: &b.building,
            empty: "Nothing is building.",
        },
        Column {
            title: "Ready next",
            cards: &b.ready,
            empty: "Nothing is ready.",
        },
        Column {
            title: "Blocked",
            cards: &b.blocked,
            empty: "Nothing is blocked.",
        },
    ]
}

pub(super) fn detail(id: &str, blockers: &[&str], unblocks: usize) -> String {
    match blockers {
        [] if unblocks > 0 => format!("{id} · unblocks {unblocks}"),
        [] => id.to_owned(),
        [one] => format!("{id} · blocked by {one}"),
        many => format!("{id} · blocked by {}", many.len()),
    }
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
        assert_eq!(
            columns(&board).map(|c| c.empty()),
            [
                Some("Nothing is building."),
                Some("Nothing is ready."),
                Some("Nothing is blocked.")
            ]
        );
    }
    #[test]
    fn card_detail_prioritizes_open_blockers() {
        assert_eq!(detail("t-1", &["t-2"], 3), "t-1 · blocked by t-2");
        assert_eq!(detail("t-1", &["t-2", "t-3"], 0), "t-1 · blocked by 2");
        assert_eq!(detail("t-1", &[], 3), "t-1 · unblocks 3");
        assert_eq!(detail("t-1", &[], 0), "t-1");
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
