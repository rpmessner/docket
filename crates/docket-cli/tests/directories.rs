mod executable;
mod support;

#[cfg(test)]
mod tests {
    use docket_core::{coordinator::Config, pull::receipt::Store};
    use std::{env, fs, io::Write as _, path::PathBuf, process::Command};

    const URL: &str = "https://github.com/demo/app/pull/42";
    const HEAD: &str = "1234567890123456789012345678901234567890";

    #[derive(serde::Deserialize)]
    struct Verdict {
        head: String,
        approved: bool,
        reason: String,
    }

    /// A cloned origin whose work branch is its default branch.
    fn cache_origin(repo: &std::path::Path) {
        for args in [
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "--allow-empty",
                "-qm",
                "seed",
            ][..],
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        ] {
            let status = Command::new("git").current_dir(repo).args(args).status();
            assert!(status.unwrap().success(), "{args:?}");
        }
    }

    #[test]
    fn requests_and_watched_approvals_survive_restart() {
        if let Some(repo) = env::var_os("DOCKET_TEST_APPROVAL_REPO") {
            let config = Config::read().unwrap();
            let store = Store::resolve(URL, &config).unwrap();
            assert_eq!(store.checkout(), PathBuf::from(repo));
            store.publish(HEAD).unwrap();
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
                .env_clear()
                .envs(super::support::sandbox(&root))
                .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
                .env("HOME", &root)
                .env_remove("XDG_CONFIG_HOME")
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
        assert!(
            command("git".into())
                .args(["remote", "add", "origin", "git@github.com:demo/app.git"])
                .status()
                .unwrap()
                .success()
        );
        cache_origin(&repo);
        let config = root.join(".config/docket");
        fs::create_dir_all(&config).unwrap();
        writeln!(
            fs::File::create_new(config.join("config.toml")).unwrap(),
            "watch = [{repo:?}]"
        )
        .unwrap();
        let gh = root.join("gh");
        crate::executable::install(
            &gh,
            &format!(
                "#!/bin/sh\necho '{{\"url\":\"{URL}\",\"state\":\"OPEN\",\"headRefOid\":\"{HEAD}\",\"headRefName\":\"feat/demo-1\",\"baseRefName\":\"main\"}}'\n"
            ),
            0o755,
        );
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
            let verdict: Verdict =
                serde_json::from_str(&run(&["pull", "show", URL], data)).unwrap();
            assert_eq!(verdict.head, HEAD);
            assert_eq!(verdict.approved, same);
            assert_eq!(
                verdict.reason,
                if same { "owner_approved" } else { "missing" }
            );
        }
    }
}
