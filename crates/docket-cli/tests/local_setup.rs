mod support;
#[cfg(test)]
mod tests {
    use std::{
        fs,
        io::Write as _,
        path::Path,
        process::{Command, Output},
    };

    fn fixture(path: &Path, text: &str) {
        let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap()).unwrap();
        file.write_all(text.as_bytes()).unwrap();
        file.persist(path).unwrap();
    }

    fn run(home: &Path, cwd: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(cwd)
            .envs(super::support::sandbox(&home.join("config")))
            .env("HOME", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .args(args)
            .output()
            .unwrap()
    }

    #[test]
    fn missing_config_points_to_local_setup_before_contacting_herdr() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let out = run(home, home, &["coordinator"]);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let message = String::from_utf8(out.stderr).unwrap();
        assert!(message.contains("config.toml"));
        assert!(message.contains("docket repo add --owner"));
    }

    fn checkout(home: &Path) -> std::path::PathBuf {
        let repo = home.join("demo repo");
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .arg(&repo)
                .status()
                .unwrap()
                .success()
        );
        assert!(
            run(home, &repo, &["init", "--prefix", "demo"])
                .status
                .success()
        );
        repo
    }

    #[test]
    fn refuses_non_owner_and_non_checkout_without_creating_config() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let repo = checkout(home);
        let refused = run(home, &repo, &["repo", "add"]);
        assert_eq!(refused.status.code(), Some(2));
        assert!(
            String::from_utf8(refused.stderr)
                .unwrap()
                .contains("Only the owner")
        );
        let outside = run(home, home, &["repo", "add", "--owner"]);
        assert_eq!(outside.status.code(), Some(2));
        assert!(
            String::from_utf8(outside.stderr)
                .unwrap()
                .contains("not inside a git checkout")
        );
        assert!(!home.join("config/docket/config.toml").exists());
    }

    #[test]
    fn preserves_preferences_comments_and_existing_home_relative_membership() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().canonicalize().unwrap();
        let repo = checkout(&home);
        let config = home.join("config/docket/config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        let add = || run(&home, &repo, &["repo", "add", "--owner"]);
        let before =
            "# local\nnotifications=false\nrepos = ['~/other'] # keep\n[builds]\nglobal = 2\n";
        fixture(&config, before);
        assert!(add().status.success());
        let after = fs::read_to_string(&config).unwrap();
        assert_eq!(
            after,
            before.replace("'~/other'", &format!("'~/other', \"{}\"", repo.display()))
        );
        let listed = "repos=['~/demo repo'] # unchanged";
        fixture(&config, listed);
        assert!(add().status.success());
        assert_eq!(fs::read_to_string(&config).unwrap(), listed);
        fixture(&config, "repos = 42");
        assert_eq!(add().status.code(), Some(2));
        assert_eq!(fs::read_to_string(config).unwrap(), "repos = 42");
    }

    #[test]
    fn owner_can_add_a_checkout_once_and_check_it_every_time() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().canonicalize().unwrap();
        let repo = checkout(&home);
        let config = home.join("config/docket/config.toml");
        let in_repo = |args: &[&str]| run(&home, &repo, args);
        let add = || in_repo(&["repo", "add", "--owner"]);
        let out = add();
        assert!(out.status.success(), "{out:?}");
        let expected = |added: bool| {
            let check = String::from_utf8(in_repo(&["check"]).stdout).unwrap();
            format!(
                r#"{{"repo":{},"config":{},"added":{added},"check":{}}}"#,
                serde_json::to_string(&repo).unwrap(),
                serde_json::to_string(&config).unwrap(),
                check.trim()
            )
        };
        assert_eq!(
            String::from_utf8(out.stdout).unwrap().trim(),
            expected(true)
        );
        let before = fs::read_to_string(&config).unwrap();
        assert!(before.contains(repo.to_str().unwrap()));
        fixture(&repo.join("tickets/bad.md"), "broken");
        let out = add();
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(
            String::from_utf8(out.stdout).unwrap().trim(),
            expected(false)
        );
        assert_eq!(fs::read_to_string(config).unwrap(), before);
    }
}
