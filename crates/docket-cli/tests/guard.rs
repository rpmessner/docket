mod support;

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{path::PathBuf, process::Command};

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Facts {
        git_common: Vec<String>,
        checkout: Vec<String>,
        data_root: PathBuf,
        data: Vec<String>,
        config: PathBuf,
        projects: PathBuf,
        projects_local: PathBuf,
        owner_flags: Vec<String>,
        owner_commands: Vec<String>,
        owner_ui_send: Vec<String>,
        settings: Vec<PathBuf>,
    }

    #[test]
    fn guard_contract_changes_require_review_even_when_a_store_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("XDG_DATA_HOME", root.join("data"))
            .env_remove("DOCKET_CONFIG_DIR")
            .args(["guard", "paths", "--json"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let facts: Facts = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            facts.git_common,
            [
                "docket/approvals",
                "docket/build-limit",
                "docket/go",
                "docket/hold",
                "docket/jev",
                "docket/kept",
                "docket/migrated",
                "docket/pause",
                "docket/questions",
                "docket/review",
                "docket/steps",
                "docket/work-branch"
            ]
        );
        assert_eq!(facts.checkout, ["questions", "steps"]);
        assert_eq!(facts.data_root, root.join("data/docket"));
        assert_eq!(
            facts.data,
            [
                "approvals",
                "first.json",
                "pulls",
                "remote",
                "requests.json",
                "sent-back",
                "signed-approval"
            ]
        );
        assert_eq!(facts.config, root.join("docket/config.toml"));
        assert_eq!(facts.projects, root.join("docket/projects.toml"));
        assert_eq!(
            facts.projects_local,
            root.join("docket/projects.local.toml")
        );
        assert_owner_surface(&facts);
        // Every settings path is under the data or config folder, which stay protected even when
        // this query fails. The dotfiles guard protects everything at or under each entry.
        assert_eq!(
            facts.settings,
            [
                root.join("data/docket/releases"),
                root.join("data/docket/rule-copies"),
                root.join("data/docket/settings"),
                root.join("docket/settings-local"),
            ]
        );
        assert!(!root.join("data").exists());
        assert!(!root.join("docket").exists());
    }

    fn assert_owner_surface(facts: &Facts) {
        // commands.py checks the deprecated spelling alongside its parser behavior.
        assert!(facts.owner_flags.iter().any(|flag| flag == "--owner"));
        assert_eq!(
            facts.owner_commands,
            [
                "build-limit",
                "capacity order",
                "capacity set",
                "check",
                "column switch",
                "first",
                "go",
                "model-defaults set",
                "park",
                "pause",
                "project-type",
                "pull unpair",
                "question answer",
                "question reopen",
                "remote act",
                "repo add",
                "resume",
                "settings change",
                "settings connect",
                "settings discard",
                "settings local",
                "settings preview",
                "settings resolve",
                "settings restore",
                "settings save",
                "settings sync",
                "settings template-update",
                "step cannot-do",
                "step done",
                "ticket-rules clear",
                "ticket-rules set",
                "triage",
                "unpark",
                "work-branch"
            ]
        );
        assert_eq!(facts.owner_ui_send, ["answer", "go", "ungo"]);
    }

    #[test]
    fn guard_registry_paths_follow_the_registry_override_and_stay_absolute() {
        let dir = tempfile::tempdir().unwrap();
        let alias = tempfile::tempdir().unwrap();
        let root = alias.path().join("checkout");
        std::os::unix::fs::symlink(dir.path(), &root).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(&root)
            .envs(super::support::sandbox(&root))
            .env("DOCKET_CONFIG_DIR", "registry")
            .args(["guard", "paths", "--json"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let facts: Facts = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(facts.config, root.join("docket/config.toml"));
        // The OS resolves cwd through symlinks, unlike an explicit XDG path.
        let cwd = dir.path().canonicalize().unwrap();
        assert_eq!(facts.projects, cwd.join("registry/projects.toml"));
        assert_eq!(
            facts.projects_local,
            cwd.join("registry/projects.local.toml")
        );
        assert!(!root.join("registry").exists());
    }
}
