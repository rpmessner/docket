mod support;

#[cfg(test)]
mod tests {
    use docket_core::pull::Approval;
    use std::{env, path::PathBuf, process::Command};

    const URL: &str = "https://github.com/demo/app/pull/42";
    const HEAD: &str = "1234567890123456789012345678901234567890";

    #[test]
    fn requests_and_watched_approvals_survive_restart() {
        if let Some(repo) = env::var_os("DOCKET_TEST_APPROVAL_REPO") {
            Approval::publish(&PathBuf::from(repo), URL, HEAD).unwrap();
            return;
        }
        let home = tempfile::tempdir().unwrap();
        let root = home.path().canonicalize().unwrap();
        let repo = root.join("demo");
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .arg(&repo)
                .status()
                .unwrap()
                .success()
        );
        let command = |exe: PathBuf| {
            let mut cmd = Command::new(exe);
            cmd.current_dir(&repo)
                .envs(super::support::sandbox(&root))
                .env("HOME", &root)
                .env_remove("XDG_CONFIG_HOME")
                .env_remove("XDG_DATA_HOME")
                .env_remove("XDG_STATE_HOME")
                .env_remove("FOREMAN_CONFIG_DIR")
                .env("HC_TERMINAL_ID", "t99");
            cmd
        };
        let run = |args: &[&str], data: Option<&str>| {
            let mut cmd = command(env!("CARGO_BIN_EXE_docket").into());
            if let Some(path) = data {
                cmd.env("XDG_DATA_HOME", root.join(path));
            }
            let result = cmd.args(args).arg("--json").output().unwrap();
            assert!(result.status.success(), "{result:?}");
            String::from_utf8(result.stdout).unwrap()
        };
        run(&["init", "--prefix", "demo"], None);
        run(&["repo", "request"], None);
        // Only the window writes watched receipts. Use its publisher in a fresh process.
        let published = command(env::current_exe().unwrap())
            .env("DOCKET_TEST_APPROVAL_REPO", &repo)
            .args([
                "--exact",
                "tests::requests_and_watched_approvals_survive_restart",
            ])
            .output()
            .unwrap();
        assert!(published.status.success(), "{published:?}");
        for data in [None, Some("other"), Some(".local/share")] {
            let same = data != Some("other");
            assert_eq!(run(&["repo", "status"], data).contains("Requested"), same);
            assert_eq!(run(&["pull", "show", URL], data).contains(HEAD), same);
        }
    }
}
