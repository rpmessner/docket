#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::{env, ffi::OsString, fs, os::unix::fs::PermissionsExt};
use std::{io, path::PathBuf, process::Command};

/// A resolved Herdr client. Each passive invocation probes the same endpoint.
#[derive(Debug)]
pub struct Client {
    program: PathBuf,
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    path: OsString,
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    socket: PathBuf,
}

impl Client {
    /// Resolve the same `hc` and endpoint for the duration of an operation.
    /// # Errors
    /// Returns an error if the client is missing or its environment is invalid.
    pub fn resolve() -> io::Result<Self> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            let path = super::client_path()?.ok_or(io::ErrorKind::NotFound)?;
            let program = env::split_paths(&path)
                .map(|dir| dir.join("hc"))
                .find(|hc| {
                    hc.metadata()
                        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
                })
                .ok_or(io::ErrorKind::NotFound)?;
            Ok(Self {
                program,
                path,
                socket: endpoint()?,
            })
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        Ok(Self {
            program: "hc".into(),
        })
    }

    /// Build a passive command after checking that the core accepts connections.
    /// # Errors
    /// On Linux and macOS, returns `NotConnected` if the socket refuses a connection.
    pub fn command(&self) -> io::Result<Command> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            super::probe_socket(&self.socket)
                .map_err(|error| io::Error::new(io::ErrorKind::NotConnected, error))?;
            let mut command = self.startable_command();
            // hc 0.1.23 has no passive flag. With HC_SOCKET pinned, a live
            // call needs no local state; autostart must create its state
            // directory before spawning. An unusable state home blocks that
            // fallback even if the listener disappears after the probe.
            command.env("XDG_STATE_HOME", "/dev/null");
            Ok(command)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        Ok(self.startable_command())
    }

    /// For an explicit machine registration, which may wake the core.
    #[must_use]
    pub fn startable_command(&self) -> Command {
        let command = Command::new(&self.program);
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let command = {
            let mut command = command;
            command
                .env("PATH", &self.path)
                .env("HC_SOCKET", &self.socket);
            command
        };
        command
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn xdg(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[derive(serde::Deserialize)]
struct Config {
    socket: Option<PathBuf>,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn endpoint() -> io::Result<PathBuf> {
    let raw = env::var_os("HC_SESSION");
    let session = raw
        .as_deref()
        .and_then(std::ffi::OsStr::to_str)
        .map(str::trim)
        .filter(|session| !session.is_empty())
        .unwrap_or("default");
    if matches!(session, "." | "..")
        || session
            .chars()
            .any(|c| c.is_control() || r#"/\:*?"<>|"#.contains(c))
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if let Some(socket) = xdg("HC_SOCKET") {
        return Ok(socket);
    }
    let home = env::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    let config = xdg("XDG_CONFIG_HOME")
        .unwrap_or_else(|| home.join(".config"))
        .join("herdr-core/config.toml");
    if let Ok(text) = fs::read_to_string(config)
        && let Ok(Config {
            socket: Some(socket),
        }) = toml::from_str(&text)
    {
        return Ok(socket);
    }
    // Match hc's XDG, login, then per-session state fallback. See Herdr's
    // docs/security.md, "State and endpoints".
    let run = xdg("XDG_RUNTIME_DIR").or_else(|| {
        let login = PathBuf::from(format!("/run/user/{}", rustix::process::getuid().as_raw()));
        login.is_dir().then_some(login)
    });
    let dir = match run {
        Some(runtime) => runtime.join("herdr-core"),
        None => xdg("XDG_STATE_HOME")
            .unwrap_or_else(|| home.join(".local/state"))
            .join("herdr-core")
            .join(session),
    };
    Ok(dir.join(format!("{session}.sock")))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    #[test]
    fn passive_commands_refuse_a_missing_or_stale_listener() {
        let root = tempfile::tempdir().unwrap();
        let client = Client {
            program: "/unused/hc".into(),
            path: OsString::new(),
            socket: root.path().join("hc.sock"),
        };
        assert_eq!(
            client.command().unwrap_err().kind(),
            io::ErrorKind::NotConnected
        );
        let listener = UnixListener::bind(&client.socket).unwrap();
        assert!(client.command().is_ok());
        drop(listener);
        assert_eq!(
            client.command().unwrap_err().kind(),
            io::ErrorKind::NotConnected
        );
    }
}
