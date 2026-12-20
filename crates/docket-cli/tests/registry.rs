mod support;

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{
        fs,
        io::{self, Write as _},
        path::Path,
        process::{Command, Output},
    };

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(deny_unknown_fields)]
    struct FilePair {
        source: String,
        destination: String,
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Report {
        copied: Vec<FilePair>,
        skipped: Vec<FilePair>,
        message: Option<String>,
    }

    fn pair(source: &str, destination: &str) -> FilePair {
        FilePair {
            source: source.into(),
            destination: destination.into(),
        }
    }

    fn put(path: impl AsRef<Path>, text: &str) -> io::Result<()> {
        fs::File::create(path)?.write_all(text.as_bytes())
    }

    fn command(root: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_docket"));
        command
            .envs(super::support::sandbox(root))
            .env("DOCKET_CONFIG_DIR", root.join("docket"))
            .env("FOREMAN_CONFIG_DIR", root.join("foreman"))
            .current_dir(root);
        command
    }

    fn run(command: &mut Command) -> Output {
        let out = command.output().expect("docket");
        assert!(out.status.success(), "{out:?}");
        out
    }

    fn adopt(root: &Path) -> Report {
        let out = run(command(root).args(["registry", "adopt", "--json"]));
        serde_json::from_slice(&out.stdout).expect("report")
    }

    #[test]
    fn adopt_explains_when_no_foreman_registry_exists() {
        let temp = tempfile::tempdir().expect("sandbox");
        let report = adopt(temp.path());
        assert_eq!(report.copied, []);
        assert_eq!(report.skipped, []);
        assert_eq!(
            report.message.as_deref(),
            Some("No Foreman registry files found (foreman.toml or foreman.local.toml).")
        );
        assert!(!temp.path().join("docket").exists());
    }

    #[test]
    fn adopt_copies_foremans_registry_for_docket_to_read() {
        let temp = tempfile::tempdir().expect("sandbox");
        let root = temp.path().canonicalize().expect("physical path");
        let foreman = root.join("foreman");
        let config = root.join("docket");
        fs::create_dir(&foreman).expect("foreman dir");
        let shared = format!(
            "[[repos]]\nkey='fixture'\npath='{}'\nprefix='old'\n",
            root.display()
        );
        let local = "[[repos]]\nkey='fixture'\nprefix='local'\n";
        put(foreman.join("foreman.toml"), &shared).expect("shared");
        put(foreman.join("foreman.local.toml"), local).expect("local");

        let files = [
            pair("foreman.toml", "projects.toml"),
            pair("foreman.local.toml", "projects.local.toml"),
        ];
        let report = adopt(&root);
        assert_eq!(report.copied, files);
        assert_eq!(report.skipped, []);
        assert_eq!(
            fs::read_to_string(config.join("projects.toml")).expect("copied shared"),
            shared
        );
        assert_eq!(
            fs::read_to_string(config.join("projects.local.toml")).expect("copied local"),
            local
        );
        assert_eq!(
            fs::read_to_string(foreman.join("foreman.toml")).expect("original shared"),
            shared
        );
        assert_eq!(
            fs::read_to_string(foreman.join("foreman.local.toml")).expect("original local"),
            local
        );

        let out = run(command(&root).args(["doc", "path", "review", "local-a", "--json"]));
        let stderr = String::from_utf8(out.stderr).expect("stderr");
        assert!(!stderr.contains("foreman"), "{stderr}");

        let retry = adopt(&root);
        assert_eq!(retry.copied, []);
        assert_eq!(retry.skipped, files);
    }

    #[test]
    fn adopt_copies_only_the_shared_file_if_there_is_no_overlay() {
        let temp = tempfile::tempdir().expect("sandbox");
        let root = temp.path();
        let foreman = root.join(".config/foreman");
        fs::create_dir_all(&foreman).expect("default foreman dir");
        put(foreman.join("foreman.toml"), "# shared\r\n").expect("source");

        let out = run(command(root)
            .env_remove("FOREMAN_CONFIG_DIR")
            .args(["registry", "adopt"]));
        let report: Report = serde_json::from_slice(&out.stdout).expect("implicit piped JSON");
        assert_eq!(report.copied, [pair("foreman.toml", "projects.toml")]);
        assert_eq!(report.skipped, []);
        assert_eq!(
            fs::read(root.join("docket/projects.toml")).expect("copied shared"),
            b"# shared\r\n"
        );
        assert!(!root.join("docket/projects.local.toml").exists());
    }

    #[test]
    fn adopt_leaves_an_existing_docket_file_alone() {
        let temp = tempfile::tempdir().expect("sandbox");
        let root = temp.path();
        fs::create_dir(root.join("foreman")).expect("foreman dir");
        put(root.join("foreman/foreman.toml"), "# from Foreman").expect("shared");
        put(root.join("foreman/foreman.local.toml"), "# overlay").expect("local");
        fs::create_dir(root.join("docket")).expect("docket dir");
        let existing = root.join("docket/projects.toml");
        put(&existing, "# already in Docket").expect("existing");

        let report = adopt(root);
        assert_eq!(
            report.copied,
            [pair("foreman.local.toml", "projects.local.toml")]
        );
        assert_eq!(report.skipped, [pair("foreman.toml", "projects.toml")]);
        assert_eq!(
            fs::read_to_string(existing).expect("still there"),
            "# already in Docket"
        );
        assert_eq!(
            fs::read_to_string(root.join("docket/projects.local.toml")).expect("copied overlay"),
            "# overlay"
        );
    }
}
