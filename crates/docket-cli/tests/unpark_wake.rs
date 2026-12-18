mod executable;
mod support;

#[cfg(test)]
mod tests {
    use std::{fs, io::Write as _, path::Path, process::Command};

    fn cmd(home: &Path, cwd: &Path, bin: Option<&Path>) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_docket"));
        c.current_dir(cwd)
            .envs(super::support::sandbox(home))
            .env("XDG_DATA_HOME", home);
        if let Some(dir) = bin {
            c.env("PATH", format!("{}:/usr/bin:/bin", dir.display()));
        }
        c
    }

    fn run(home: &Path, cwd: &Path, bin: Option<&Path>, args: &[&str]) -> String {
        let out = cmd(home, cwd, bin).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    fn setup(home: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
        let repo = home.join("alpha");
        let worktree = home.join("alpha-wt");
        fs::create_dir_all(&repo).unwrap();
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
        run(home, &repo, None, &["init", "--prefix", "app"]);
        fs::create_dir_all(home.join("docket")).unwrap();
        writeln!(
            fs::File::create(home.join("docket/config.toml")).unwrap(),
            "repos = ['{}']",
            repo.display()
        )
        .unwrap();
        (repo, worktree)
    }

    fn install_hc(home: &Path, bin: &Path, repo: &Path) {
        fs::create_dir_all(bin).unwrap();
        let script = format!(
            r#"#!/bin/sh
[ ! -f "{home}/offline" ] || exit 1
echo "$*" >> "{home}/calls"
case "$1" in
ls)
  if [ -f "{home}/global" ]; then
    echo '{{"terminals":[{{"address":"t99","state":"live"}}]}}'
  else
    echo '{{"terminals":[{{"address":"t42","state":"live"}}]}}'
  fi
  ;;
get)
  if [ "$2" = "t99" ]; then
    echo '{{"address":"t99","state":"live","cwd":"{home}","labels":{{"role":"global-coordinator"}},"foreground":{{"name":"pi"}},"status":{{"app":"pi","state":"working"}}}}'
  elif [ "$2" = "t42" ]; then
    echo '{{"address":"t42","state":"live","cwd":"{repo}","labels":{{"role":"coordinator"}},"foreground":{{"name":"pi"}},"status":{{"app":"pi","state":"working"}}}}'
  else
    exit 1
  fi
  ;;
send)
  echo "$*" >> "{home}/sends"
  [ ! -f "{home}/fail-send" ] || exit 1
  echo '{{}}'
  ;;
*) exit 1 ;;
esac
"#,
            home = home.display(),
            repo = repo.canonicalize().unwrap().display(),
        );
        crate::executable::install(&bin.join("hc"), &script, 0o700);
    }

    fn read_log(path: &Path) -> String {
        match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => panic!("read {}: {e}", path.display()),
        }
    }

    fn sends(home: &Path) -> String {
        read_log(&home.join("sends"))
    }

    fn calls(home: &Path) -> String {
        read_log(&home.join("calls"))
    }

    #[test]
    fn unpark_sends_notice_once_on_parked_to_active_including_from_worktree() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let bin = home.join("bin");
        let (repo, worktree) = setup(home);
        install_hc(home, &bin, &repo);

        assert_eq!(run(home, &repo, Some(&bin), &["park", "--owner"]), "true\n");
        assert_eq!(sends(home), "");

        assert_eq!(
            run(home, &repo, Some(&bin), &["unpark", "--owner"]),
            "false\n"
        );
        let expected = "send --json --if working t42 [docket] unparked: alpha\n";
        assert_eq!(sends(home), expected);

        // Unparking again when already active sends nothing.
        assert_eq!(
            run(home, &repo, Some(&bin), &["unpark", "--owner"]),
            "false\n"
        );
        assert_eq!(sends(home), expected);

        // Unparking from a linked worktree still identifies the main project name.
        assert_eq!(
            run(home, &worktree, Some(&bin), &["park", "--owner"]),
            "true\n"
        );
        assert_eq!(
            run(home, &worktree, Some(&bin), &["unpark", "--owner"]),
            "false\n"
        );
        assert_eq!(sends(home), format!("{expected}{expected}"));
    }

    #[test]
    fn unpark_when_already_active_sends_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let bin = home.join("bin");
        let (repo, _) = setup(home);
        install_hc(home, &bin, &repo);

        assert_eq!(
            run(home, &repo, Some(&bin), &["unpark", "--owner"]),
            "false\n"
        );
        assert_eq!(sends(home), "");
        assert_eq!(calls(home), "");
    }

    #[test]
    fn unpark_succeeds_and_sends_nothing_when_herdr_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let bin = home.join("bin");
        let (repo, _) = setup(home);
        install_hc(home, &bin, &repo);

        // Case 1: hc returns error (Herdr server unavailable).
        run(home, &repo, Some(&bin), &["park", "--owner"]);
        fs::File::create_new(home.join("offline")).unwrap();
        assert_eq!(
            run(home, &repo, Some(&bin), &["unpark", "--owner"]),
            "false\n"
        );
        assert_eq!(sends(home), "");
        let config = fs::read_to_string(home.join("docket/config.toml")).unwrap();
        assert!(config.contains("parked = []"), "{config}");

        // Case 2: hc binary not on PATH at all.
        run(home, &repo, None, &["park", "--owner"]);
        assert_eq!(run(home, &repo, None, &["unpark", "--owner"]), "false\n");
        assert_eq!(sends(home), "");
        let config = fs::read_to_string(home.join("docket/config.toml")).unwrap();
        assert!(config.contains("parked = []"), "{config}");
    }

    #[test]
    fn unpark_routes_to_global_coordinator_and_ignores_send_failure() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let bin = home.join("bin");
        let (repo, _) = setup(home);
        install_hc(home, &bin, &repo);
        fs::File::create_new(home.join("global")).unwrap();

        run(home, &repo, Some(&bin), &["park", "--owner"]);
        assert_eq!(
            run(home, &repo, Some(&bin), &["unpark", "--owner"]),
            "false\n"
        );
        assert_eq!(
            sends(home),
            "send --json --if working t99 [docket] unparked: alpha This repo has no coordinator.\n"
        );

        // Even if hc send fails, unparking still succeeds.
        fs::File::create_new(home.join("fail-send")).unwrap();
        run(home, &repo, Some(&bin), &["park", "--owner"]);
        assert_eq!(
            run(home, &repo, Some(&bin), &["unpark", "--owner"]),
            "false\n"
        );
        let config = fs::read_to_string(home.join("docket/config.toml")).unwrap();
        assert!(config.contains("parked = []"), "{config}");
    }
}
