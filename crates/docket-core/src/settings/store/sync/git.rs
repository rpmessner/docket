//! A bare cache, with no checkout, hooks or merge drivers. Only explicit owner operations push.
//! Each project has an independent fast-forward ref; another machine winning a push leaves the
//! local version pending. Fetching into a separate namespace never changes a published ref.
use docket_platform::checkout::{self, NULL_DEVICE};
use std::{
    env,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Output},
    time::Duration,
};

const LIMIT: u64 = 1024 * 1024;
const DEADLINE: Duration = Duration::from_secs(6);

#[derive(Debug)]
pub(super) enum Failure {
    Offline,
    Other,
}

impl From<io::Error> for Failure {
    fn from(_: io::Error) -> Self {
        Self::Other
    }
}

pub(super) struct Git {
    home: PathBuf,
    repo: PathBuf,
    branch: String,
    incoming: String,
}

impl Git {
    pub(super) fn open(home: &Path, project: &str) -> Result<Self, Failure> {
        // Existing project names need not be legal Git ref components (e.g. `foo.lock`).
        let mut key = String::new();
        for byte in project.bytes() {
            use std::fmt::Write as _;
            write!(key, "{byte:02x}").map_err(|_error| Failure::Other)?;
        }
        let repo = home.join("repository.git");
        let git = Self {
            home: home.to_owned(),
            repo,
            // The existing agent shell guard refuses main and any */main destination.
            branch: format!("refs/heads/settings/{key}/main"),
            incoming: format!("refs/settings-incoming/{key}/main"),
        };
        if !git.repo.join("HEAD").is_file() {
            git.checked(["init", "--bare", "--quiet", "--template="])?;
        }
        Ok(git)
    }

    fn command(&self) -> Command {
        let mut command = Command::new("git");
        // A caller's Git index, repo, environment config, credential prompt or alternate objects
        // must not become part of the guarded repository. No project config is loaded here.
        for (key, _) in env::vars_os() {
            if key.to_str().is_some_and(|key| key.starts_with("GIT_")) {
                command.env_remove(key);
            }
        }
        command
            .env("LC_ALL", "C")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", NULL_DEVICE)
            .env("GIT_SSH_COMMAND", "ssh -oBatchMode=yes -oConnectTimeout=4")
            .env("GIT_AUTHOR_NAME", "Docket owner")
            .env("GIT_AUTHOR_EMAIL", "owner@docket.invalid")
            .env("GIT_COMMITTER_NAME", "Docket owner")
            .env("GIT_COMMITTER_EMAIL", "owner@docket.invalid")
            .arg("--git-dir")
            .arg(&self.repo)
            .arg("-c")
            .arg(format!("core.hooksPath={NULL_DEVICE}"))
            .args([
                "-c",
                "protocol.allow=never",
                "-c",
                "protocol.ssh.allow=always",
                "-c",
                "protocol.https.allow=always",
                "-c",
                "protocol.file.allow=always",
                "-c",
                "commit.gpgSign=false",
                "-c",
                "maintenance.auto=false",
            ]);
        command
    }

    fn run(&self, command: Command) -> Result<Output, Failure> {
        checkout::run(&self.home, None, DEADLINE, LIMIT, command).map_err(|error| {
            if error.kind() == io::ErrorKind::TimedOut {
                Failure::Offline
            } else {
                Failure::Other
            }
        })
    }

    fn checked<const N: usize>(&self, args: [&str; N]) -> Result<Vec<u8>, Failure> {
        let mut command = self.command();
        command.args(args);
        let output = self.run(command)?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        // Do not expose Git's transport output: it may contain the private URL or paths.
        let error = std::str::from_utf8(&output.stderr).map_err(|_error| Failure::Other)?;
        if [
            "Could not resolve",
            "Network is unreachable",
            "Connection timed out",
            "No route to host",
        ]
        .iter()
        .any(|message| error.contains(message))
        {
            Err(Failure::Offline)
        } else {
            Err(Failure::Other)
        }
    }

    pub(super) fn fetch(&self, remote: &str) -> Result<Option<String>, Failure> {
        self.checked([
            "fetch",
            "--no-tags",
            "--prune",
            "--no-write-fetch-head",
            "--",
            remote,
            "+refs/heads/settings/*:refs/settings-incoming/*",
        ])
        .map_err(|error| {
            if Path::new(remote).is_absolute()
                && matches!(Path::new(remote).try_exists(), Ok(false))
            {
                Failure::Offline
            } else {
                error
            }
        })?;
        let reply = self.checked([
            "for-each-ref",
            "--format=%(objectname) %(refname)",
            &self.incoming,
        ])?;
        let reply = std::str::from_utf8(&reply).map_err(|_error| Failure::Other)?;
        reply
            .lines()
            .filter_map(|line| line.split_once(' '))
            .find(|(_, reference)| *reference == self.incoming)
            .map(|(id, _)| oid(id.as_bytes()))
            .transpose()
    }

    pub(super) fn contains(&self, tip: &str, ancestor: &str) -> Result<bool, Failure> {
        let mut cmd = self.command();
        cmd.args(["merge-base", "--is-ancestor", ancestor, tip]);
        match self.run(cmd)?.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(Failure::Other),
        }
    }

    pub(super) fn snapshot(&self, commit: &str) -> Result<Vec<u8>, Failure> {
        self.checked(["cat-file", "blob", &format!("{commit}:settings.json")])
    }

    pub(super) fn commit(&self, parent: Option<&str>, json: &[u8]) -> Result<String, Failure> {
        let mut file = tempfile::NamedTempFile::new_in(&self.home)?;
        file.write_all(json)?;
        file.flush()?;
        let file = file.path().to_str().ok_or(Failure::Other)?;
        let blob = oid(&self.checked(["hash-object", "-w", "--no-filters", "--", file])?)?;
        let index = tempfile::tempdir_in(&self.home)?;
        let indexed = |args: &[&str]| -> Result<String, Failure> {
            let mut command = self.command();
            command
                .env("GIT_INDEX_FILE", index.path().join("index"))
                .args(args);
            let output = self.run(command)?;
            if output.status.success() {
                Ok(String::from_utf8(output.stdout)
                    .map_err(|_error| Failure::Other)?
                    .trim()
                    .to_owned())
            } else {
                Err(Failure::Other)
            }
        };
        indexed(&[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("100644,{blob},settings.json"),
        ])?;
        let tree = oid(indexed(&["write-tree"])?.as_bytes())?;
        let mut args = vec!["commit-tree", &tree, "-m", "Save project settings"];
        if let Some(parent) = parent {
            args.extend(["-p", parent]);
        }
        oid(&indexed(&args)?.into_bytes())
    }

    pub(super) fn push(
        &self,
        remote: &str,
        commit: &str,
        parent: Option<&str>,
    ) -> Result<(), Failure> {
        // The candidate was constructed as a direct child of `parent`, so this is a
        // fast-forward compare-and-swap (it also refuses to recreate a concurrently deleted ref).
        self.checked([
            "push",
            "--quiet",
            &format!(
                "--force-with-lease={}:{}",
                self.branch,
                parent.unwrap_or_default()
            ),
            "--",
            remote,
            &format!("{commit}:{}", self.branch),
        ])?;
        Ok(())
    }
}

pub(super) fn oid(bytes: &[u8]) -> Result<String, Failure> {
    let id = std::str::from_utf8(bytes)
        .map_err(|_error| Failure::Other)?
        .trim();
    if matches!(id.len(), 40 | 64) && id.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(id.to_owned())
    } else {
        Err(Failure::Other)
    }
}
