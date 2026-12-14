#![cfg(feature = "client")]

#[cfg(test)]
mod tests {

    use docket_platform::{control, data_dir, expand_home, registry_dir, window_config};
    use std::{env, path::PathBuf, process::Command};

    #[test]
    fn user_directories() {
        if let Some(case) = env::var_os("DOCKET_TEST_DIRECTORY_CASE") {
            let home = PathBuf::from(env::var_os("HOME").unwrap());
            let absolute = case == "absolute";
            let base = home.join("custom");
            let config = if absolute {
                base.clone()
            } else {
                home.join(".config")
            };
            let data = if absolute {
                base.clone()
            } else {
                home.join(".local/share")
            };
            assert_eq!(window_config().unwrap(), config.join("docket/config.toml"));
            assert_eq!(data_dir().unwrap(), data.join("docket"));
            #[cfg(feature = "window")]
            {
                let state = if absolute {
                    base.clone()
                } else {
                    home.join(".local/state")
                };
                assert_eq!(
                    docket_platform::journal_dir().unwrap(),
                    state.join("docket")
                );
            }
            assert_eq!(expand_home("~/repos".into()), home.join("repos"));
            let registry = if case == "missing" {
                home.join(".config/foreman")
            } else {
                PathBuf::from("legacy")
            };
            assert_eq!(registry_dir().unwrap(), registry);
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
