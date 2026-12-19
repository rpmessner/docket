#![cfg(feature = "client")]

#[cfg(test)]
mod tests {
    use docket_platform::{
        control, data_dir, expand_home, legacy_registry_dir, registry_dir, window_config,
    };
    use std::{env, path::PathBuf, process::Command};

    #[test]
    fn user_directories() {
        if let Some(case) = env::var_os("DOCKET_TEST_DIRECTORY_CASE") {
            let home = PathBuf::from(env::var_os("HOME").unwrap());
            let absolute = case == "absolute";
            let base = home.join("custom");
            let expected = |default: &str| {
                if absolute {
                    base.join("docket")
                } else {
                    home.join(default).join("docket")
                }
            };
            assert_eq!(
                window_config().unwrap(),
                expected(".config").join("config.toml")
            );
            assert_eq!(data_dir().unwrap(), expected(".local/share"));
            #[cfg(feature = "window")]
            assert_eq!(
                docket_platform::journal_dir().unwrap(),
                expected(".local/state")
            );
            assert_eq!(expand_home("~/repos".into()), home.join("repos"));
            let (registry, legacy) = match case.to_str().unwrap() {
                "missing" => (home.join(".config/docket"), home.join(".config/foreman")),
                "absolute" => (base.join("docket"), PathBuf::from("legacy")),
                _ => (PathBuf::from("registry"), PathBuf::from("legacy")),
            };
            assert_eq!(registry_dir().unwrap(), registry);
            assert_eq!(legacy_registry_dir().unwrap(), legacy);
            if absolute {
                assert_eq!(control::runtime().unwrap(), base.join("docket"));
            } else if case == "relative" || cfg!(not(target_os = "macos")) {
                assert!(control::runtime().is_err());
            }
            return;
        }
        let home = tempfile::tempdir().unwrap();
        let path = home.path().canonicalize().unwrap();
        for case in ["missing", "relative", "absolute"] {
            let mut test = Command::new(env::current_exe().unwrap());
            test.args(["--exact", "tests::user_directories"])
                .env_clear()
                .env("HOME", &path)
                .env("DOCKET_TEST_DIRECTORY_CASE", case);
            if case != "missing" {
                test.env("FOREMAN_CONFIG_DIR", "legacy");
                if case == "relative" {
                    test.env("DOCKET_CONFIG_DIR", "registry");
                }
                let value = if case == "absolute" {
                    path.join("custom")
                } else {
                    PathBuf::from("relative")
                };
                for key in [
                    "XDG_CONFIG_HOME",
                    "XDG_DATA_HOME",
                    "XDG_STATE_HOME",
                    "XDG_RUNTIME_DIR",
                ] {
                    test.env(key, &value);
                }
            }
            let output = test.output().unwrap();
            assert!(
                output.status.success()
                    && str::from_utf8(&output.stdout).unwrap().contains("1 passed"),
                "{case}: {output:?}"
            );
        }
    }
}
