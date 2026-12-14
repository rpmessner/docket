//! Opt-in, read-only: `DOCKET_CHECK_PARITY=1 cargo test --release --test check_parity -- --nocapture`
mod support;
#[cfg(test)]
mod tests {
    #[derive(Debug, PartialEq, serde::Deserialize)]
    #[serde(untagged)]
    enum Answer {
        Path {
            path: String,
        },
        Check {
            valid: bool,
            errors: Vec<String>,
            warnings: Option<Vec<String>>,
        },
    }
    use std::{
        env, fs,
        io::{self, Write},
        path::{Path, PathBuf},
        process::Command,
        time::Instant,
    };
    const DOCKET: &str = env!("CARGO_BIN_EXE_docket");
    fn compare(root: &Path, args: &[&str]) {
        let config = tempfile::tempdir().expect("scratch config");
        let run = |bin: &str, flags: &[&str]| {
            let mut command = Command::new(bin);
            if bin == DOCKET {
                command.envs(super::support::sandbox(config.path()));
            }
            let out = command
                .current_dir(root)
                .args(args)
                .args(flags)
                .output()
                .expect("run");
            assert!(out.status.success(), "{bin} {args:?}: {out:?}");
            out.stdout
        };
        if args.starts_with(&["doc", "path"]) {
            assert_eq!(
                run(DOCKET, &[]),
                run("foreman", &[]),
                "{} {args:?}",
                root.display()
            );
        }
        let json = |bin| serde_json::from_slice::<Answer>(&run(bin, &["--json"])).expect("JSON");
        assert_eq!(json(DOCKET), json("foreman"), "{} {args:?}", root.display());
    }
    #[test]
    fn registered_checks() {
        if env::var_os("DOCKET_CHECK_PARITY").is_none() {
            return;
        }
        let dir = env::var_os("FOREMAN_CONFIG_DIR").map_or_else(
            || env::home_dir().expect("home").join(".config/foreman"),
            PathBuf::from,
        );
        let config = fs::read_to_string(dir.join("foreman.toml"))
            .expect("registry")
            .parse::<toml::Table>()
            .expect("TOML");
        let mut largest = None;
        for repo in config
            .get("repos")
            .and_then(toml::Value::as_array)
            .expect("repos")
        {
            let path = repo
                .get("path")
                .and_then(toml::Value::as_str)
                .expect("path");
            let root = path.strip_prefix("~/").map_or_else(
                || PathBuf::from(path),
                |rest| env::home_dir().expect("home").join(rest),
            );
            compare(&root, &["check"]);
            let count = fs::read_dir(root.join("tickets"))
                .expect("tickets")
                .filter(|e| {
                    e.as_ref()
                        .expect("file")
                        .path()
                        .extension()
                        .is_some_and(|ext| ext == "md")
                })
                .count();
            writeln!(io::stdout(), "{} {count} PASS", root.display()).expect("log");
            largest = largest.max(Some((count, root)));
        }
        let (_, root) = largest.expect("registered repo");
        let scratch = tempfile::tempdir().expect("scratch config");
        let mut times = Vec::new();
        for _run in 0..31 {
            let start = Instant::now();
            assert!(
                Command::new(DOCKET)
                    .envs(super::support::sandbox(scratch.path()))
                    .current_dir(&root)
                    .arg("check")
                    .output()
                    .expect("check")
                    .status
                    .success()
            );
            times.push(start.elapsed());
        }
        times.sort();
        writeln!(
            io::stdout(),
            "{} min {:?} median {:?} p95 {:?} max {:?}",
            root.display(),
            times.first(),
            times.get(15),
            times.get(29),
            times.last()
        )
        .expect("log");
    }
    #[test]
    fn all_document_kinds() {
        if env::var_os("DOCKET_CHECK_PARITY").is_none() {
            return;
        }
        let cwd = env::current_dir().expect("cwd");
        for root in [
            &cwd,
            &docket_core::Repository::main_checkout(&cwd).expect("main"),
        ] {
            for kind in [
                "brief", "report", "review", "message", "loop", "plan", "pr", "evidence",
            ] {
                compare(root, &["doc", "path", kind, "docket-dnc.4", "--next"]);
            }
            for kind in [
                "research",
                "diagnostic",
                "audit",
                "update",
                "message",
                "check",
                "decision",
                "retro",
            ] {
                compare(root, &["doc", "path", "note", kind, "test-slug"]);
            }
        }
    }
}
