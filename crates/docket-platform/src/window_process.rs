//! Locate a desktop session and start a passive replacement window there.
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{WindowProcess, relaunch_runtime};
#[cfg(not(target_os = "linux"))]
mod unsupported;
#[cfg(not(target_os = "linux"))]
pub use unsupported::{WindowProcess, relaunch_runtime};

pub const PID_FILE: &str = "DOCKET_RELAUNCH_PID_FILE";
const WINDOW_ENV: &[&str] = &[
    "HOME",
    "PATH",
    "XDG_RUNTIME_DIR",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_STATE_HOME",
    "DOCKET_CONFIG_DIR",
    "WAYLAND_DISPLAY",
    "DISPLAY",
    "HYPRLAND_INSTANCE_SIGNATURE",
];

#[derive(Debug)]
pub struct Desktop {
    env: BTreeMap<OsString, OsString>,
    pub home: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Workspace {
    // Hyprland omits the numeric ID for named special workspaces.
    id: Option<i32>,
    name: String,
}

impl Desktop {
    /// Use the verified window's login and storage, not the installer's environment.
    /// # Errors
    /// The window's environment or home directory is unavailable.
    pub fn read(window: &WindowProcess) -> io::Result<Self> {
        let env = window.environment()?;
        let env_path = |key: &str| {
            env.get(OsStr::new(key))
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
        };
        let home = env_path("HOME")
            .ok_or_else(|| io::Error::other("the Docket window has no absolute HOME"))?;
        let config = env_path("XDG_CONFIG_HOME")
            .unwrap_or_else(|| home.join(".config"))
            .join("docket/config.toml");
        let data = env_path("XDG_DATA_HOME")
            .unwrap_or_else(|| home.join(".local/share"))
            .join("docket");
        Ok(Self {
            env,
            home,
            config,
            data,
        })
    }

    /// The workspace of the compositor client with this exact PID, if mapped.
    /// # Errors
    /// Hyprland could not be reached or its client list could not be read.
    pub fn workspace(&self, pid: u32) -> io::Result<Option<Workspace>> {
        #[derive(Deserialize)]
        struct Client {
            pid: u32,
            workspace: Workspace,
        }
        let clients: Vec<Client> =
            serde_json::from_slice(&self.hyprctl(&["-j", "clients"])?).map_err(io::Error::other)?;
        Ok(clients
            .into_iter()
            .find(|client| client.pid == pid)
            .map(|client| client.workspace))
    }

    fn hyprctl(&self, args: &[&str]) -> io::Result<Vec<u8>> {
        let setting = |name: &str| {
            self.env
                .get(OsStr::new(name))
                .filter(|v| !v.is_empty())
                .ok_or_else(|| {
                    io::Error::other(format!(
                        "cannot find the owner's Hyprland session: the running window has no {name}"
                    ))
                })
        };
        let output = Command::new("timeout")
            .args(["--foreground", "3s", "hyprctl"])
            .env("XDG_RUNTIME_DIR", setting("XDG_RUNTIME_DIR")?)
            .env(
                "HYPRLAND_INSTANCE_SIGNATURE",
                setting("HYPRLAND_INSTANCE_SIGNATURE")?,
            )
            .args(args)
            .stdin(Stdio::null())
            .output()?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "Hyprland command failed ({}): {}",
                output.status,
                std::str::from_utf8(&output.stderr)
                    .unwrap_or("invalid UTF-8 in stderr")
                    .trim()
            )));
        }
        Ok(output.stdout)
    }

    /// Request an unfocused replacement in its own process group and session.
    /// # Errors
    /// The arguments could not be encoded, or Hyprland refused the command.
    pub fn launch(&self, workspace: &Workspace, binary: &Path, pid_file: &Path) -> io::Result<()> {
        let mut command = vec![
            "exec".to_owned(),
            "setsid".into(),
            "env".into(),
            "-C".into(),
            shell_arg(self.home.as_os_str())?,
        ];
        for key in WINDOW_ENV.iter().copied().chain(["DOCKET_WINDOW_PID"]) {
            command.push(format!("--unset={key}"));
        }
        for &key in WINDOW_ENV {
            if let Some(value) = self.env.get(OsStr::new(key)) {
                let mut pair = OsString::from(format!("{key}="));
                pair.push(value);
                command.push(shell_arg(&pair)?);
            }
        }
        let mut pair = OsString::from(format!("{PID_FILE}="));
        pair.push(pid_file);
        command.extend([
            shell_arg(&pair)?,
            shell_arg(binary.as_os_str())?,
            "ui --relaunch-candidate </dev/null >/dev/null 2>&1".into(),
        ]);
        let selector = if let Some(id) = workspace.id.filter(|id| *id > 0) {
            id.to_string()
        } else if workspace.name.starts_with("special:") {
            workspace.name.clone()
        } else {
            format!("name:{}", workspace.name)
        };
        let lua = format!(
            "hl.exec_cmd({}, {{ workspace = {}, no_initial_focus = true }})",
            lua_arg(&command.join(" "))?,
            lua_arg(&format!("{selector} silent"))?
        );
        let reply = self.hyprctl(&["eval", &lua])?;
        if reply.trim_ascii() != b"ok" {
            return Err(io::Error::other(format!(
                "Hyprland refused the relaunch: {}",
                std::str::from_utf8(&reply)
                    .unwrap_or("invalid UTF-8 in reply")
                    .trim()
            )));
        }
        Ok(())
    }
}

fn shell_arg(arg: &OsStr) -> io::Result<String> {
    let arg = arg
        .to_str()
        .ok_or_else(|| io::Error::other("cannot pass a non-UTF-8 launch argument to Hyprland"))?;
    Ok(format!("'{}'", arg.replace('\'', "'\\''")))
}

fn lua_arg(arg: &str) -> io::Result<String> {
    // Decimal byte escapes cover control characters as well as both quote layers.
    let mut quoted = String::from("\"");
    for byte in arg.bytes() {
        if byte.is_ascii_graphic() && !matches!(byte, b'"' | b'\\') || byte == b' ' {
            quoted.push(char::from(byte));
        } else {
            use std::fmt::Write as _;
            write!(quoted, "\\{byte:03}").map_err(io::Error::other)?;
        }
    }
    quoted.push('"');
    Ok(quoted)
}
