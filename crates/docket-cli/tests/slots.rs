//! Machine slot settings as `docket capacity` reports them: total, guaranteed, shared.
mod support;

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{
        fs::File,
        io::Write,
        path::{Path, PathBuf},
        process::{Command, Output},
    };

    #[derive(Debug, Deserialize)]
    struct Shown {
        total: Option<u32>,
        guaranteed: usize,
        shared: Option<u32>,
    }

    #[derive(Deserialize)]
    struct Ordered {
        order: Vec<String>,
    }

    fn docket(root: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .args(args)
            .output()
            .unwrap()
    }

    fn json(root: &Path) -> Shown {
        let out = docket(root, &["capacity", "--json"]);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8(out.stderr).unwrap()
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }

    /// A docket checkout whose owner config lists `repos` (the checkout itself first).
    /// Sibling projects are plain paths: they are configured, not checked out.
    fn checkout(root: &Path, settings: &str, repos: &[&str]) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        assert!(
            docket(root, &["init", "--prefix", "apple"])
                .status
                .success()
        );
        let listed: Vec<String> = repos.iter().map(|repo| format!("{repo:?}")).collect();
        std::fs::create_dir_all(root.join("docket")).unwrap();
        File::create(root.join("docket/config.toml"))
            .unwrap()
            .write_all(format!("repos = [{}]\n{settings}", listed.join(", ")).as_bytes())
            .unwrap();
    }

    fn root_path(dir: &tempfile::TempDir) -> PathBuf {
        dir.path().canonicalize().unwrap()
    }

    const SIBLINGS: [&str; 2] = ["/nope/b", "/nope/c"];

    #[test]
    fn text_and_json_show_total_guaranteed_and_shared() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        checkout(
            &root,
            "[builds]\nglobal = 8\n",
            &[&me, SIBLINGS[0], SIBLINGS[1]],
        );
        let value = json(&root);
        assert_eq!(
            (value.total, value.guaranteed, value.shared),
            (Some(8), 3, Some(5))
        );
    }

    #[test]
    fn parking_a_project_moves_its_guaranteed_slot_into_shared() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        let settings = format!("parked = [{:?}]\n[builds]\nglobal = 8\n", SIBLINGS[1]);
        checkout(&root, &settings, &[&me, SIBLINGS[0], SIBLINGS[1]]);
        let value = json(&root);
        assert_eq!((value.guaranteed, value.shared), (2, Some(6)));
    }

    #[test]
    fn more_unparked_projects_than_total_say_they_share_the_total() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        let repos = [&me, "/nope/b", "/nope/c", "/nope/d"];
        checkout(&root, "[builds]\nglobal = 3\n", &repos);
        let value = json(&root);
        assert_eq!((value.guaranteed, value.shared), (4, Some(0)));
    }

    #[test]
    fn unset_total_keeps_the_no_limit_path() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        checkout(&root, "", &[&me, SIBLINGS[0]]);
        let value = json(&root);
        assert!(value.total.is_none() && value.shared.is_none(), "{value:?}");
        assert_eq!(value.guaranteed, 2);
    }

    #[test]
    fn malformed_order_refuses_capacity_rather_than_ignoring_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        checkout(&root, "[builds]\nglobal = 8\norder = \"docket\"\n", &[&me]);
        let out = docket(&root, &["capacity"]);
        assert!(!out.status.success());
    }

    #[test]
    fn order_is_owner_only_and_limited_to_configured_projects() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        checkout(&root, "[builds]\nglobal = 8\n", &[&me, SIBLINGS[0]]);
        let no_owner = docket(&root, &["capacity", "order", &me]);
        assert!(!no_owner.status.success());
        let stranger = docket(&root, &["capacity", "order", "/nope/zzz", "--owner"]);
        assert!(!stranger.status.success());
        let repeated = docket(&root, &["capacity", "order", &me, &me, "--owner"]);
        assert!(!repeated.status.success());
        assert_eq!(
            std::fs::read_to_string(root.join("docket/config.toml")).unwrap(),
            format!(
                "repos = [{me:?}, {:?}]\n[builds]\nglobal = 8\n",
                SIBLINGS[0]
            )
        );
    }

    #[test]
    fn owner_order_write_keeps_unrelated_settings_and_comments() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        checkout(
            &root,
            "# keep me\nnotifications = false\n[builds]\nglobal = 8 # the total\n",
            &[&me, SIBLINGS[0]],
        );
        let out = docket(
            &root,
            &["capacity", "order", SIBLINGS[0], "--owner", "--json"],
        );
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8(out.stderr).unwrap()
        );
        let ordered: Ordered = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(ordered.order, [SIBLINGS[0]]);
        let saved = std::fs::read_to_string(root.join("docket/config.toml")).unwrap();
        assert!(saved.contains("# keep me"), "{saved}");
        assert!(saved.contains("notifications = false"), "{saved}");
        assert!(saved.contains("global = 8 # the total"), "{saved}");
        let shown = json(&root);
        assert_eq!(shown.total, Some(8));
    }
}
