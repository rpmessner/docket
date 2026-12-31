use crate::{child::TestChild, fixture_io::write, pty};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs::{self, File, Permissions},
    io::Write as _,
    os::unix::fs::PermissionsExt as _,
    path::PathBuf,
    process::Command,
    time::{Duration, Instant},
};

pub(super) const AT: &str = "2026-12-20T00:00:00Z";
pub(super) const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
pub(super) const PULL: &str = "https://github.com/example/atlas/pull/42";
const SYSTEM_PATH: &str = "/usr/bin:/bin";

pub(super) struct Inbox {
    scratch: tempfile::TempDir,
    pub(super) atlas: PathBuf,
    forge: bool,
}

impl Inbox {
    pub(super) fn new() -> Self {
        let scratch = tempfile::tempdir().unwrap();
        let atlas = scratch.path().join("atlas");
        for name in ["config/docket", "state", "cache", "run"] {
            fs::create_dir_all(scratch.path().join(name)).unwrap();
        }
        fs::set_permissions(scratch.path().join("run"), Permissions::from_mode(0o700)).unwrap();
        let repo = Self {
            scratch,
            atlas,
            forge: false,
        };
        repo.git(&["init", "-q", "-b", "main", "atlas"]);
        fs::create_dir(repo.atlas.join("tickets")).unwrap();
        write(repo.atlas.join("docket.toml"), "prefix = \"atlas\"\n");
        write(
            repo.scratch.path().join("config/docket/config.toml"),
            format!(
                "repos = [{}]\n",
                serde_json::to_string(&repo.atlas).unwrap()
            ),
        );
        repo
    }

    fn command(&self, program: &str) -> Command {
        let root = self.scratch.path();
        let mut cmd = Command::new(program);
        cmd.env_clear()
            .current_dir(root)
            .env("HOME", root)
            .env("TERM", "xterm-256color")
            .env("PATH", SYSTEM_PATH)
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_DATA_HOME", root.join("data"))
            .env("XDG_STATE_HOME", root.join("state"))
            .env("XDG_CACHE_HOME", root.join("cache"))
            .env("XDG_RUNTIME_DIR", root.join("run"))
            .env("HC_SOCKET", root.join("no-hc.sock"))
            .env("DOCKET_HERDR_FIXTURE_ROOT", root)
            .env("GIT_CONFIG_NOSYSTEM", "1");
        if self.forge {
            cmd.env(
                "PATH",
                std::env::join_paths(
                    std::iter::once(root.join("bin")).chain(std::env::split_paths(SYSTEM_PATH)),
                )
                .unwrap(),
            )
            .env("FIXTURE_PULLS", root.join("pulls.json"));
        }
        cmd
    }

    fn git(&self, args: &[&str]) {
        let out = self
            .command("git")
            .args(args)
            .output()
            .expect("fixture git");
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }

    pub(super) fn forge(&mut self, rows: &[Pull]) -> PathBuf {
        for args in [
            &["add", "docket.toml"][..],
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.test",
                "commit",
                "-qm",
                "Fixture",
            ],
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/example/atlas",
            ],
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        ] {
            self.git(&[&["-C", "atlas"][..], args].concat());
        }
        let bin = self.scratch.path().join("bin");
        fs::create_dir(&bin).unwrap();
        let gh = bin.join("gh");
        write(
            &gh,
            "#!/bin/sh\ncase \"$1 $2\" in\n'pr list') /bin/cat \"$FIXTURE_PULLS\";;\n*) exit 91;;\nesac\n",
        );
        fs::set_permissions(gh, Permissions::from_mode(0o700)).unwrap();
        let listing = self.scratch.path().join("pulls.json");
        write(&listing, serde_json::to_vec(rows).unwrap());
        self.forge = true;
        listing
    }

    pub(super) fn question(&self, number: u64, title: &str, ask: &str, kind: &str) -> PathBuf {
        self.write_question(
            &Question {
                id: format!("atlas-q-{number:016x}"),
                title,
                kind,
                ticket: "atlas-1",
                options: &[],
                status: "open",
                created: AT,
                design_options: None,
            },
            ask,
            None,
        )
    }

    fn write_question(&self, header: &Question<'_>, ask: &str, evidence: Option<&str>) -> PathBuf {
        let path = self
            .atlas
            .join(format!(".git/docket/questions/{}.md", header.id));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let header = serde_json::to_string(header).unwrap();
        let bullets = evidence.map_or_else(String::new, |item| {
            format!("- {}\n", serde_json::to_string(item).unwrap())
        });
        write(
            &path,
            format!("---\n{header}\n---\n\n{ask}\n\n## Evidence\n{bullets}\n## History\n"),
        );
        path
    }

    pub(super) fn design(&self) {
        let picture = format!(
            "https://github.com/example/atlas/blob/{HEAD}/atlas-1/layout/example.png?raw=true"
        );
        let design_options = BTreeMap::from([
            (
                "Full-screen",
                BTreeMap::from([("layout", Picture { after: &picture })]),
            ),
            ("Neither", BTreeMap::new()),
        ]);
        self.write_question(
            &Question {
                id: "atlas-q-0000000000000002".into(),
                title: "Pick the export layout",
                kind: "design",
                ticket: "atlas-1",
                options: &["Full-screen", "Neither"],
                status: "open",
                created: AT,
                design_options: Some(design_options),
            },
            "Choose a layout for the export summary.",
            Some(&picture),
        );
    }

    pub(super) fn step(&self) -> PathBuf {
        let path = self
            .atlas
            .join(".git/docket/steps/atlas-s-0000000000000003.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        write(
            &path,
            format!(
                r#"{{
            "id": "atlas-s-0000000000000003", "repo": "atlas", "instruction": "Check the empty list",
            "asked_by": "fixture", "then": "Tell the coordinator your result.", "created": "{AT}",
            "state": "open", "details": {{"actions": [{{"action": "Open the empty list",
            "run": "demo --empty", "expect": "No placeholder rows."}}]}}
        }}"#
            ),
        );
        path
    }

    fn inbox_command(&self) -> Command {
        let mut cmd = self.command(env!("CARGO_BIN_EXE_docket"));
        cmd.arg("inbox");
        cmd
    }

    pub(super) fn terminal(&self, cols: u16, rows: u16) -> Terminal {
        Terminal::new(self.inbox_command(), cols, rows)
    }

    #[cfg(feature = "scratch-owner")]
    pub(super) fn owner_terminal(&self, cols: u16, rows: u16) -> Terminal {
        let mut cmd = self.inbox_command();
        cmd.env(
            "DOCKET_INBOX_SCRATCH_OWNER",
            self.scratch.path().canonicalize().unwrap(),
        );
        Terminal::new(cmd, cols, rows)
    }
}

#[derive(Serialize)]
struct Question<'a> {
    id: String,
    ticket: &'static str,
    title: &'a str,
    kind: &'a str,
    options: &'a [&'a str],
    status: &'static str,
    created: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    design_options: Option<BTreeMap<&'static str, BTreeMap<&'static str, Picture<'a>>>>,
}

#[derive(Serialize)]
struct Picture<'a> {
    after: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Pull {
    number: u32,
    title: &'static str,
    url: String,
    head_ref_name: &'static str,
    head_ref_oid: &'static str,
    base_ref_name: &'static str,
    created_at: &'static str,
    is_draft: bool,
    mergeable: &'static str,
    status_check_rollup: [(); 0],
    body: &'static str,
    files: [(); 0],
}

impl Pull {
    pub(super) fn titled(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub(super) fn conflicting(mut self) -> Self {
        self.mergeable = "CONFLICTING";
        self
    }
}

pub(super) fn pull(number: u32) -> Pull {
    Pull {
        number,
        title: "Add the export",
        url: format!("https://github.com/example/atlas/pull/{number}"),
        head_ref_name: "feat/atlas-42-export",
        head_ref_oid: HEAD,
        base_ref_name: "main",
        created_at: AT,
        is_draft: false,
        mergeable: "MERGEABLE",
        status_check_rollup: [],
        body: "Review: [Export checklist](https://example.test/checklist)",
        files: [],
    }
}

pub(super) struct Terminal {
    master: File,
    child: TestChild,
    output: Vec<u8>,
}

impl Terminal {
    fn new(mut cmd: Command, cols: u16, rows: u16) -> Self {
        let (master, slave) = pty::open_pair(cols, rows);
        let child = TestChild(
            cmd.stdin(slave.try_clone().unwrap())
                .stdout(slave.try_clone().unwrap())
                .stderr(slave)
                .spawn()
                .expect("docket inbox"),
        );
        Self {
            master,
            child,
            output: Vec::new(),
        }
    }

    pub(super) fn resize(&self, cols: u16, rows: u16) {
        pty::resize(&self.master, cols, rows);
    }

    pub(super) fn send(&mut self, keys: &[u8]) {
        self.master.write_all(keys).unwrap();
    }

    pub(super) fn until(&mut self, text: &str) -> String {
        let start = Instant::now();
        let timeout = Duration::from_secs(6);
        let offset = self.output.len();
        while let Some(chunk) = pty::read(&mut self.master, timeout.saturating_sub(start.elapsed()))
        {
            self.output.extend(chunk);
            // Reads can split a multibyte character, so only inspect UTF-8 once
            // the complete character arrives.
            match std::str::from_utf8(&self.output[offset..]) {
                Ok(seen) if seen.contains(text) => return seen.to_owned(),
                Ok(_) => (),
                Err(error) if error.error_len().is_none() => (),
                Err(error) => panic!("invalid UTF-8 from inbox: {error}"),
            }
            if start.elapsed() >= timeout {
                break;
            }
        }
        panic!(
            "missing {text:?} since the last wait; PTY output: {:?}",
            self.output()
        );
    }

    pub(super) fn output(&self) -> &str {
        std::str::from_utf8(&self.output).expect("UTF-8 terminal output")
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if self.master.write_all(b"\x03").is_ok() {
            // If it doesn't exit on Ctrl-C, TestChild kills and reaps it.
            let _status = self.child.wait(Duration::from_secs(2));
        }
    }
}
