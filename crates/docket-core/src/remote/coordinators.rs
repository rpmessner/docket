//! Herdr owns sessions. Only the reviewed version and owner receipt are durable.
use super::{Args, Notice, Outcome, Overview, Request, actions::digest, now};
use crate::{
    coordinator::{
        Config, Route,
        global::Global,
        link::{self, Ended, Session},
    },
    herdr::{
        self,
        agy_coordinator::{self, Start},
        owner_chat::{self, Mode},
    },
};
use docket_platform::{checkout, expand_home};
use serde::{Deserialize, Serialize};
use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

// The wire uses null for the machine-wide scope. No project key is empty.
pub(super) mod scope {
    use serde::{Deserialize, Deserializer, Serializer};
    pub(crate) fn serialize<S: Serializer>(key: &str, s: S) -> Result<S::Ok, S::Error> {
        if key.is_empty() {
            s.serialize_none()
        } else {
            s.serialize_str(key)
        }
    }
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        match Option::<String>::deserialize(d)? {
            None => Ok(String::new()),
            Some(key) if key.is_empty() => Err(serde::de::Error::custom("Empty project key")),
            Some(key) => Ok(key),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Presence {
    Missing,
    Offline,
    Live {
        address: String,
    },
    Ended {
        ended: Ended,
    },
    Choose,
    Trouble {
        reason: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        incomplete: bool,
    },
}
impl Presence {
    /// A client lookup failure says nothing about a previously reviewed session.
    #[must_use]
    pub fn incomplete(&self) -> bool {
        matches!(
            self,
            Self::Offline
                | Self::Trouble {
                    incomplete: true,
                    ..
                }
        )
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Coordinator {
    pub version: String,
    pub group: String,
    pub launch_enabled: bool,
    #[serde(flatten)]
    pub presence: Presence,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat: Option<String>,
    /// Absent on older peers. Navigation only; not coordinator authority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_chats: Option<std::collections::BTreeMap<String, crate::issue_chat::Chat>>,
    pub covered: Option<String>,
    pub warning: Option<String>,
    pub candidates: Vec<Session>,
}
impl Overview {
    #[must_use]
    pub fn coordinator(&self, key: &str) -> Option<&Coordinator> {
        if key.is_empty() {
            return self.global.as_ref();
        }
        self.projects
            .iter()
            .find(|p| p.key == key && p.kind == super::Kind::Repos)?
            .coordinator
            .as_ref()
    }
}
#[must_use]
pub fn terminal_id(address: &str) -> bool {
    address
        .strip_prefix('t')
        .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()))
}
fn launcher(config: &Config, key: &str) -> Option<PathBuf> {
    let root = Path::new(key);
    if config.coordinator_start.is_some()
        || config
            .coordinator_starts
            .keys()
            .any(|p| expand_home(p.clone()) == root)
    {
        return config.launcher(root);
    }
    Some(expand_home(
        "~/.claude/skills/dispatch/scripts/coordinator-start".into(),
    ))
}
impl Coordinator {
    #[must_use]
    pub fn observe(
        config: &Config,
        snapshot: &io::Result<herdr::Snapshot>,
        key: &str,
    ) -> Option<Self> {
        let mut c = Self {
            version: String::new(),
            group: String::new(),
            launch_enabled: false,
            presence: Presence::Offline,
            issue_chats: None,
            chat: None,
            covered: None,
            warning: None,
            candidates: vec![],
        };
        if key.is_empty() {
            c.presence = match config.global(snapshot) {
                Global::Global { address } => Presence::Live { address },
                Global::GlobalConfig { address } => Presence::Trouble {
                    incomplete: false,
                    reason: format!("Label {address} role=global-coordinator before focusing."),
                },
                Global::Missing => Presence::Missing,
                Global::Offline => Presence::Offline,
                Global::Conflict { fix } => Presence::Trouble {
                    reason: fix,
                    incomplete: false,
                },
                Global::Ended { ended } => Presence::Ended { ended },
            };
        } else {
            let root = Path::new(key);
            if !root.is_absolute()
                || !config
                    .repos
                    .iter()
                    .cloned()
                    .map(expand_home)
                    .any(|p| p == root)
            {
                return None;
            }
            if let Some(link) = config.link(root, snapshot) {
                let Ok(group) = digest(&link.main) else {
                    return None;
                };
                c.group = group;
                c.project(link);
            } else if config.resolve(root, snapshot) == Route::Parked {
                return None;
            }
        }
        if let Some(reason) = herdr::missing_client(snapshot) {
            c.presence = Presence::Trouble {
                incomplete: true,
                reason: reason.into(),
            };
        }
        let executable = launcher(config, key);
        if executable.is_none() && matches!(c.presence, Presence::Missing | Presence::Ended { .. })
        {
            c.warning = Some(format!(
                "{}Launcher disabled. Set coordinator_start.",
                c.warning.map_or_else(String::new, |w| format!("{w} "))
            ));
        }
        c.launch_enabled = executable.is_some();
        let Ok(version) = digest(&(key, &c, executable)) else {
            return None;
        };
        c.version = version;
        // Turn changes must not stale unrelated coordinator actions.
        if !key.is_empty() {
            c.issue_chats = Some(
                snapshot
                    .iter()
                    .flat_map(herdr::Snapshot::issue_chats)
                    .filter_map(|((root, id), chat)| (root == Path::new(key)).then_some((id, chat)))
                    .collect(),
            );
        }
        Some(c)
    }
    fn project(&mut self, link: link::Link) {
        let state = link.state(false);
        if let Route::Covered {
            global_address,
            warning,
        } = &link.route
        {
            self.covered = Some(global_address.clone());
            self.warning.clone_from(warning);
        }
        if link::step(state, link::Event::Select).is_ok() {
            self.candidates = link.sessions;
        }
        self.presence = match link.route {
            Route::Label { address } => {
                self.chat = link.chat;
                if self.chat.is_none() {
                    self.warning = Some(
                        "Chat is not running on that machine. Focus opens the coordinator.".into(),
                    );
                }
                Presence::Live { address }
            }
            Route::Repo { address } => Presence::Trouble {
                incomplete: false,
                reason: format!("Label {address} role=coordinator before focusing."),
            },
            Route::Conflict { fix } => Presence::Trouble {
                reason: fix,
                incomplete: false,
            },
            _ if state == link::State::Choose => Presence::Choose,
            _ if state.can_resume()
                && let Some(ended) = link.ended =>
            {
                Presence::Ended { ended }
            }
            _ if state.can_start() => Presence::Missing,
            Route::Parked
            | Route::NotConfigured
            | Route::Covered { .. }
            | Route::Ambiguous { .. }
            | Route::Unreachable { .. } => Presence::Offline,
        };
    }
}
struct Launched {
    address: String,
    chat: Option<String>,
}

fn launch_reply(bytes: &[u8], global: bool) -> Result<Launched, &'static str> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Single {
        address: String,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Terminal {
        address: String,
        role: String,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Pair {
        coordinator: Terminal,
        chat: Terminal,
    }
    const INVALID: &str = "Invalid reply from coordinator-start";
    if global {
        let reply: Single = serde_json::from_slice(bytes).map_err(|_error| INVALID)?;
        return Ok(Launched {
            address: reply.address,
            chat: None,
        });
    }
    let Pair { coordinator, chat } = serde_json::from_slice(bytes).map_err(|_error| INVALID)?;
    if coordinator.role != "coordinator"
        || chat.role != "owner-chat"
        || !terminal_id(&chat.address)
        || coordinator.address == chat.address
    {
        return Err(INVALID);
    }
    Ok(Launched {
        address: coordinator.address,
        chat: Some(chat.address),
    })
}

fn launch(
    config: &Config,
    r: &Request,
    c: &Coordinator,
    observed_agy: bool,
) -> Result<Launched, &'static str> {
    let main = (!r.project.is_empty())
        .then(|| crate::Repository::main_checkout(Path::new(&r.project)))
        .transpose()
        .map_err(|_error| "Cannot locate the main checkout")?;
    let mode = main
        .as_deref()
        .map(|main| owner_chat::mode(main, c.chat.as_deref()))
        .transpose()
        .map_err(|_error| "Cannot verify the project's chat")?;
    let mut cmd =
        Command::new(launcher(config, &r.project).ok_or("Coordinator launcher disabled")?);
    if let Some(Mode::Legacy { after_agy }) = mode {
        cmd.arg("--pair");
        if after_agy {
            cmd.args(["--chat-agent", "claude"]);
        }
    }
    cmd.args(["--headless", "--json"]);
    if let Some(main) = &main
        && let Some(address) = start_agy_coordinator(main, r, c, observed_agy)?
    {
        if let Some(chat) = &c.chat {
            return Ok(Launched {
                address,
                chat: Some(chat.clone()),
            });
        }
        if let Some(Mode::Agy { model }) = mode {
            return launch_agy(main, address, model.as_deref(), true);
        }
        let chat = owner_chat::ensure_claude(main, &address).map_err(|_error| {
            "Antigravity coordinator started, but the Claude chat did not. Check Herdr on that machine."
        })?;
        return Ok(Launched {
            address,
            chat: Some(chat),
        });
    }
    match (&c.presence, r.op.as_str(), &r.args) {
        (Presence::Live { address }, "start_chat", Args::Address { address: expected })
            if !r.project.is_empty()
                && c.chat.is_none()
                && address == expected
                && terminal_id(address) =>
        {
            if let (Some(main), Some(Mode::Agy { model })) = (&main, &mode) {
                return launch_agy(main, address.clone(), model.as_deref(), false);
            }
            if let Some(main) = &main
                && observed_agy
            {
                let chat = owner_chat::ensure_claude(main, address)
                    .map_err(|_error| "Claude chat did not start. Check Herdr on that machine.")?;
                return Ok(Launched {
                    address: address.clone(),
                    chat: Some(chat),
                });
            }
            cmd.args(["--expect", address]);
        }
        (Presence::Missing, "start", Args::Empty {}) => (),
        (Presence::Ended { ended }, "resume", Args::Empty {}) if terminal_id(&ended.address) => {
            cmd.args(["--resume-from", &ended.address]);
        }
        (Presence::Ended { .. }, "fresh", Args::Empty {}) => {
            cmd.arg("--fresh");
        }
        _ => return Err("Coordinator action unavailable"),
    }
    cmd.arg(if r.project.is_empty() {
        "--global"
    } else {
        &r.project
    });
    let output = run_launcher(cmd)?;
    if !output.status.success() {
        return Err("Coordinator launch failed. Check coordinator-start on that machine.");
    }
    if let (Some(main), Some(Mode::Agy { model })) = (&main, &mode) {
        let coordinator = launch_reply(&output.stdout, true)?;
        return launch_agy(main, coordinator.address, model.as_deref(), true);
    }
    launch_reply(&output.stdout, r.project.is_empty())
}

fn start_agy_coordinator(
    main: &Path,
    r: &Request,
    c: &Coordinator,
    observed_agy: bool,
) -> Result<Option<String>, &'static str> {
    let start = |request| {
        agy_coordinator::start(main, request, c.chat.as_deref()).map_err(|_error| {
        "Antigravity coordinator did not start. Check the house guard and Herdr on that machine."
    })
    };
    match (&c.presence, r.op.as_str(), &r.args) {
        (Presence::Missing, "start", Args::Empty {})
        | (Presence::Ended { .. }, "fresh", Args::Empty {}) => agy_coordinator::choice()
            .map_err(|_error| "Cannot read the coordinator model")?
            .as_deref()
            .map(|model| start(Start::New { model }))
            .transpose(),
        (Presence::Ended { ended }, "resume", Args::Empty {}) if observed_agy => {
            start(Start::Resume {
                address: &ended.address,
                stopped: false,
            })
            .map(Some)
        }
        _ => Ok(None),
    }
}

fn launch_agy(
    main: &Path,
    address: String,
    model: Option<&str>,
    new_coordinator: bool,
) -> Result<Launched, &'static str> {
    let chat = owner_chat::ensure(main, &address, model, new_coordinator)
        .map_err(|_error| "Antigravity chat did not start. Check the house guard and Herdr.")?;
    Ok(Launched {
        address,
        chat: Some(chat),
    })
}

pub(crate) fn launcher_search_path() -> Result<std::ffi::OsString, &'static str> {
    let exe = std::env::current_exe().map_err(|_error| "Cannot locate docket")?;
    let path = docket_platform::herdr::client_path()
        .map_err(|_error| "Invalid launcher path")?
        .or_else(|| std::env::var_os("PATH"))
        .unwrap_or_default();
    std::env::join_paths(
        exe.parent()
            .into_iter()
            .map(Path::to_owned)
            .chain(std::env::split_paths(&path)),
    )
    .map_err(|_error| "Invalid launcher path")
}

pub(crate) fn run_launcher(cmd: Command) -> Result<std::process::Output, &'static str> {
    let paths = launcher_search_path()?;
    checkout::run(
        Path::new("."),
        Some(&paths),
        Duration::from_secs(10),
        4096,
        cmd,
    )
    .map_err(|_error| "Cannot confirm launch. Check coordinator-start and Herdr.")
}
fn perform(
    config: &Config,
    r: &Request,
    c: &Coordinator,
    observed_agy: bool,
) -> Result<Launched, &'static str> {
    if let ("choose_coordinator", Args::Address { address }) = (r.op.as_str(), &r.args) {
        let selected = c
            .candidates
            .iter()
            .find(|s| s.address == *address && terminal_id(address))
            .ok_or("Not an offered coordinator")?;
        config
            .choose(Path::new(&r.project), selected)
            .map_err(|_error| "Could not set coordinator labels. Check Herdr.")?;
        return Ok(Launched {
            address: address.clone(),
            chat: None,
        });
    }
    launch(config, r, c, observed_agy)
}
pub(super) fn execute(config: &Config, r: &Request) -> Outcome {
    let snapshot = herdr::coordinator_snapshot();
    let Some(c) = Coordinator::observe(config, &snapshot, &r.project) else {
        return Outcome::Refused {
            reason: "Project unavailable".into(),
        };
    };
    if r.version != c.version {
        return Outcome::Changed {
            reason: "Coordinator changed. Review the current sessions.".into(),
        };
    }
    if r.op == "issue_chat" {
        if r.project.is_empty() || !matches!(r.args, Args::Empty {}) || r.target == "coordinator" {
            return Outcome::Refused {
                reason: "Expected a project ticket".into(),
            };
        }
        return match crate::issue_chat::open(
            Path::new(&r.project),
            &r.target,
            launcher(config, &r.project).as_deref(),
        ) {
            Ok(chat) => Outcome::Confirmed {
                at: now(),
                version: c.version,
                notice: Notice::None,
                address: Some(chat.address),
            },
            Err(reason) => Outcome::Refused {
                reason: reason.into(),
            },
        };
    }
    let observed_agy = !r.project.is_empty()
        && config
            .link(Path::new(&r.project), &snapshot)
            .is_some_and(|link| link.agy);
    let Launched { address, chat } = match perform(config, r, &c, observed_agy) {
        Ok(a) => a,
        Err(reason) => {
            return Outcome::Refused {
                reason: reason.into(),
            };
        }
    };
    if terminal_id(&address)
        && !matches!(&c.presence, Presence::Live { address: before } if *before != address)
        && let Ok(latest) = Config::read()
        && let Some(after) = Coordinator::observe(&latest, &herdr::snapshot(), &r.project)
        && after.group == c.group
        && (chat.is_none() || chat == after.chat)
        && matches!(&after.presence,Presence::Live{address:a} if *a==address)
    {
        return Outcome::Confirmed {
            at: now(),
            version: after.version,
            notice: Notice::None,
            address: if r.op == "start_chat" {
                chat
            } else {
                Some(address)
            },
        };
    }
    Outcome::Refused {
        reason: "Herdr could not verify that coordinator. Check the current sessions.".into(),
    }
}
