use crate::{child::TestChild, fixture_io::write};
use serde::{
    Deserialize,
    de::{DeserializeOwned, IgnoredAny},
};
use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fs,
    io::{Read, Seek, SeekFrom},
    os::unix::{fs::PermissionsExt, net::UnixListener},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

pub(super) const BINARY: &str = env!("CARGO_BIN_EXE_docket");
const SYSTEM_PATH: &str = "/usr/bin";

pub(super) struct Repo {
    scratch: tempfile::TempDir,
    pub(super) root: PathBuf,
    path: PathBuf,
    pub(super) terminal_id: Option<&'static str>,
    listener: Option<UnixListener>,
}

pub(super) fn body() -> &'static str {
    include_str!("../../../docket-core/tests/fixtures/complete.ticket")
        .split_once("\n---\n\n")
        .expect("fixture body")
        .1
}

// Literal YAML values also let refusal tests supply deliberately malformed fields.
pub(super) fn ticket(id: &str, changes: &[(&str, &str)]) -> String {
    let mut facts = BTreeMap::from([
        ("id", id),
        ("title", "\"Read me\""),
        ("type", "task"),
        ("status", "open"),
        ("priority", "2"),
        ("parent", "null"),
        ("blocked_by", "[]"),
        ("related", "[]"),
        ("supersedes", "[]"),
        ("discovered_from", "null"),
        ("labels", "[]"),
        ("created", "2026-12-12"),
        ("closed", "null"),
        ("close_reason", "null"),
    ]);
    facts.extend(changes.iter().copied());
    let mut text = String::from("---\n");
    for (key, value) in facts {
        use std::fmt::Write as _;
        writeln!(text, "{key}: {value}").unwrap();
    }
    text.push_str("---\n\nHello.\n");
    text.push_str(body());
    text
}

impl Repo {
    pub(super) fn new() -> Self {
        let scratch = tempfile::Builder::new()
            .prefix("docket-cmd-")
            .tempdir()
            .unwrap();
        let root = scratch.path().join("repo");
        fs::create_dir_all(root.join("tickets")).unwrap();
        let repo = Self {
            scratch,
            root,
            path: SYSTEM_PATH.into(),
            terminal_id: None,
            listener: None,
        };
        repo.git(&["init", "--quiet"]);
        repo
    }

    fn command(&self, program: &str, cwd: &Path) -> Command {
        let mut cmd = Command::new(program);
        cmd.env_clear()
            .current_dir(cwd)
            .env("PATH", &self.path)
            .env("HOME", &self.root)
            .env("XDG_CONFIG_HOME", &self.root)
            .env("XDG_DATA_HOME", self.scratch.path().join("data"))
            .env("XDG_CACHE_HOME", self.scratch.path().join("cache"))
            .env("XDG_RUNTIME_DIR", self.scratch.path().join("run"))
            .env("XDG_STATE_HOME", self.scratch.path().join("state"))
            .env("DOCKET_HERDR_FIXTURE_ROOT", &self.root)
            .env("HC_SOCKET", self.root.join("hc.sock"))
            .env("HC_SESSION", "")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("LC_ALL", "C");
        if let Some(id) = self.terminal_id {
            cmd.env("HC_TERMINAL_ID", id);
        }
        cmd
    }

    pub(super) fn cli(&self, cwd: &Path) -> Command {
        if let Some(listener) = &self.listener {
            loop {
                match listener.accept() {
                    Ok((peer, _)) => drop(peer),
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(error) => panic!("fixture hc listener: {error}"),
                }
            }
        }
        self.command(BINARY, cwd)
    }

    pub(super) fn run_at(&self, cwd: &Path, args: &[&str]) -> Reply {
        self.run_command(self.cli(cwd).args(args))
    }

    pub(super) fn run_command(&self, cmd: &mut Command) -> Reply {
        // Regular files let us put a deadline on the child without having to
        // concurrently drain both pipes, even if the output is large.
        let mut stdout = tempfile::tempfile_in(self.scratch.path()).unwrap();
        let mut stderr = tempfile::tempfile_in(self.scratch.path()).unwrap();
        let mut child = TestChild(
            cmd.stdin(Stdio::null())
                .stdout(stdout.try_clone().unwrap())
                .stderr(stderr.try_clone().unwrap())
                .spawn()
                .unwrap_or_else(|error| panic!("{cmd:?}: {error}")),
        );
        let status = child
            .wait(Duration::from_secs(10))
            .unwrap_or_else(|| panic!("timed out: {cmd:?}"));
        let read = |file: &mut fs::File| {
            file.seek(SeekFrom::Start(0)).unwrap();
            let mut text = String::new();
            file.read_to_string(&mut text).unwrap();
            text
        };
        Reply {
            code: status.code(),
            stdout: read(&mut stdout),
            stderr: read(&mut stderr),
            args: cmd.get_args().map(OsStr::to_os_string).collect(),
        }
    }

    pub(super) fn run(&self, args: &[&str]) -> Reply {
        self.run_at(&self.root, args)
    }

    pub(super) fn read<T: DeserializeOwned>(&self, args: &[&str]) -> T {
        self.run(args).json()
    }

    pub(super) fn read_at<T: DeserializeOwned>(&self, cwd: &Path, args: &[&str]) -> T {
        self.run_at(cwd, args).json()
    }

    pub(super) fn ok(&self, args: &[&str]) {
        let _reply: IgnoredAny = self.read(args);
    }

    pub(super) fn ok_at(&self, cwd: &Path, args: &[&str]) {
        let _reply: IgnoredAny = self.read_at(cwd, args);
    }

    pub(super) fn ids(&self, args: &[&str]) -> Vec<String> {
        self.ids_at(&self.root, args)
    }

    pub(super) fn ids_at(&self, cwd: &Path, args: &[&str]) -> Vec<String> {
        self.read_at::<Vec<Id>>(cwd, args)
            .into_iter()
            .map(|row| row.id)
            .collect()
    }

    pub(super) fn reset_history(&self) {
        match fs::remove_file(self.scratch.path().join("data/docket/wait-history.jsonl")) {
            Ok(()) => (),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => panic!("remove fixture wait history: {error}"),
        }
    }

    pub(super) fn put(&self, id: &str, changes: &[(&str, &str)]) {
        write(
            self.root.join(format!("tickets/{id}.md")),
            ticket(id, changes),
        );
    }

    pub(super) fn card(&self, id: &str, column: &str) -> PathBuf {
        let (source, cause, actor) = match column {
            "ready" => ("backlog", "schedule", "owner"),
            "in_progress" => ("ready", "pick_up", "coordinator"),
            _ => panic!("unexpected fixture column {column}"),
        };
        self.ok(&["ls"]); // Complete migration before saving the move.
        let path = self.root.join(format!("tickets/{id}.column.json"));
        let record = format!(
            r#"{{"column":"{column}","cause":"{cause}","actor":"{actor}","from":"{source}","at":"2026-12-29T00:00:00Z"}}"#
        );
        write(&path, format!("{record}\n"));
        path
    }

    pub(super) fn git_command(&self, cwd: &Path) -> Command {
        let mut cmd = self.command("git", cwd);
        cmd.args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "-c",
            "commit.gpgSign=false",
        ]);
        cmd
    }

    pub(super) fn git_at(&self, cwd: &Path, args: &[&str]) -> String {
        let result = self.run_command(self.git_command(cwd).args(args));
        assert_eq!(result.code, Some(0), "{result}");
        result.stdout
    }

    pub(super) fn git(&self, args: &[&str]) -> String {
        self.git_at(&self.root, args)
    }

    pub(super) fn worktree(&self, name: &str) -> PathBuf {
        let path = self.scratch.path().join(name);
        self.git(&["worktree", "add", "-q", "-b", name, path.to_str().unwrap()]);
        path
    }

    pub(super) fn scratch_path(&self, name: &str) -> PathBuf {
        self.scratch.path().join(name)
    }

    pub(super) fn config(&self, text: &str) {
        write(self.root.join("docket.toml"), text);
    }

    pub(super) fn install_hc(&mut self, script: &str) -> PathBuf {
        let path = self.script("hc", script);
        if self.listener.is_none() {
            let listener = UnixListener::bind(self.root.join("hc.sock")).unwrap();
            listener.set_nonblocking(true).unwrap();
            self.listener = Some(listener);
        }
        self.path = std::env::join_paths([self.root.as_path(), Path::new(SYSTEM_PATH)])
            .unwrap()
            .into();
        path
    }

    pub(super) fn only_fixture_path(&mut self) {
        self.path = self.root.clone();
    }

    pub(super) fn script(&self, name: &str, body: &str) -> PathBuf {
        let path = self.root.join(name);
        write(&path, format!("#!/bin/sh\n{body}"));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        path
    }
}

#[derive(Debug)]
pub(super) struct Reply {
    pub(super) code: Option<i32>,
    pub(super) stdout: String,
    pub(super) stderr: String,
    args: Vec<std::ffi::OsString>,
}

impl Reply {
    pub(super) fn json<T: DeserializeOwned>(&self) -> T {
        assert_eq!(self.code, Some(0), "{self}");
        serde_json::from_str(&self.stdout).unwrap_or_else(|error| panic!("{error}: {self}"))
    }
}

impl std::fmt::Display for Reply {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            fmt,
            "{:?} exited {:?}:\nstdout: {}\nstderr: {}",
            self.args, self.code, self.stdout, self.stderr
        )
    }
}

#[derive(Deserialize)]
pub(super) struct Id {
    pub(super) id: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Check {
    pub(super) valid: bool,
    #[serde(default)]
    pub(super) warnings: Vec<String>,
}

pub(super) fn descendants(root: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            paths.extend(descendants(&path));
        }
        paths.push(path);
    }
    paths
}
