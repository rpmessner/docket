//! Owner preference shared by all worktrees of a checkout.
use super::Config;
use std::{
    io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub config: Config,
    pub main: PathBuf,
    pub unparked: bool,
}

impl Change {
    #[must_use]
    pub fn project(&self) -> String {
        self.main
            .file_name()
            .unwrap_or(self.main.as_os_str())
            .to_string_lossy()
            .into_owned()
    }
}

docket_fsm::machine! {
    states { Active, Parked }
    events { Park, BringBack }
    effects { Add, Remove }
    refusals {}
    transitions {
        Active + Park => Parked / [Add];
        Parked + BringBack => Active / [Remove];
        Parked + Park => Parked / [];
        Active + BringBack => Active / [];
    }
    refuse {}
}

impl Config {
    #[must_use]
    pub fn is_parked(&self, root: &Path) -> bool {
        if self.parked.is_empty() {
            return false;
        }
        if self.parked.contains(root) {
            return true;
        }
        // Normal checkouts need no Git subprocess when refreshing the picker.
        if root.join(".git").is_dir() {
            return root
                .canonicalize()
                .is_ok_and(|main| self.parked.contains(&main));
        }
        super::common_dir(root).is_ok_and(|dir| {
            dir.ends_with(".git") && dir.parent().is_some_and(|main| self.parked.contains(main))
        })
    }
}

/// Apply an explicit action, not a toggle against a possibly stale window.
/// # Errors
/// Refuses an unlisted project, an invalid checkout or a failed config edit.
pub fn change(path: &Path, root: &Path, action: Event) -> io::Result<Change> {
    let main = crate::Repository::main_checkout(root)
        .map_err(io::Error::other)?
        .canonicalize()?;
    let mut updated = Config::default();
    let mut unparked = false;
    crate::capacity::edit_config(path, |doc| {
        let mut config: Config = toml::from_str(&doc.to_string()).map_err(io::Error::other)?;
        if config.scope_in(root, &config.watch).is_none() {
            return Err(io::Error::other("Project is not in your docket config"));
        }
        let from = if config.parked.contains(&main) {
            State::Parked
        } else {
            State::Active
        };
        let Ok(next) = step(from, action);
        let changed = !next.effects.is_empty();
        for effect in next.effects {
            match effect {
                Effect::Add => {
                    config.parked.insert(main.clone());
                }
                Effect::Remove => {
                    config.parked.remove(&main);
                    unparked = true;
                }
            }
            let mut paths = toml_edit::Array::new();
            for p in &config.parked {
                paths.push(
                    p.to_str()
                        .ok_or_else(|| io::Error::other("Project path is not UTF-8"))?,
                );
            }
            doc.insert("parked", toml_edit::value(paths));
        }
        updated = config;
        Ok(changed)
    })?;
    Ok(Change {
        config: updated,
        main,
        unparked,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn repeated_actions_do_not_toggle() {
        use super::{Event, State, TABLE, step};
        assert_eq!(TABLE.len(), 4);
        for (event, state) in [
            (Event::Park, State::Parked),
            (Event::BringBack, State::Active),
        ] {
            assert_eq!(step(state, event).unwrap().effects, []);
        }
    }

    #[test]
    fn change_reports_unparked_only_on_parked_to_active() {
        use super::{Event, change};
        use std::{fs, io::Write as _, process::Command};

        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("alpha");
        let worktree = dir.path().join("alpha-wt");
        fs::create_dir(&repo).unwrap();
        for args in [
            vec!["init", "-q"],
            vec![
                "worktree",
                "add",
                "-q",
                "--orphan",
                "-b",
                "topic",
                worktree.to_str().unwrap(),
            ],
        ] {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(&repo)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let config_path = dir.path().join("config.toml");
        writeln!(
            fs::File::create(&config_path).unwrap(),
            "repos = ['{}']",
            repo.display()
        )
        .unwrap();

        let already_active = change(&config_path, &repo, Event::BringBack).unwrap();
        assert!(!already_active.unparked);
        assert_eq!(already_active.project(), "alpha");

        let parked = change(&config_path, &repo, Event::Park).unwrap();
        assert!(!parked.unparked);
        assert!(parked.config.is_parked(&repo));

        let parked_again = change(&config_path, &repo, Event::Park).unwrap();
        assert!(!parked_again.unparked);

        let brought_back = change(&config_path, &worktree, Event::BringBack).unwrap();
        assert!(brought_back.unparked);
        assert!(!brought_back.config.is_parked(&repo));
        assert_eq!(brought_back.project(), "alpha");

        let brought_back_again = change(&config_path, &repo, Event::BringBack).unwrap();
        assert!(!brought_back_again.unparked);
    }
}
