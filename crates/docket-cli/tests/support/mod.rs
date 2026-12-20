#![cfg(test)]

use std::path::{Path, PathBuf};

/// The CLI under test is the production binary. Do not inherit the owner's
/// sockets or PATH. Tests with a recording hc prepend only their scratch bin.
pub(super) fn sandbox(root: &Path) -> [(&'static str, PathBuf); 7] {
    assert!(root.is_absolute());
    for system in [
        "/usr/bin/hc",
        "/bin/hc",
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        "/opt/homebrew/bin/hc",
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        "/usr/local/bin/hc",
    ] {
        assert!(
            matches!(Path::new(system).try_exists(), Ok(false)),
            "{system} would expose a non-recording Herdr client to tests"
        );
    }
    let socket = if ["hc", "bin/hc", ".local/bin/hc"]
        .iter()
        .any(|hc| root.join(hc).is_file())
    {
        recording_socket(root)
    } else {
        root.join("hc.sock")
    };
    [
        ("HC_SESSION", PathBuf::new()),
        ("HC_SOCKET", socket),
        ("HOME", root.to_owned()),
        ("XDG_CONFIG_HOME", root.to_owned()),
        ("XDG_RUNTIME_DIR", root.to_owned()),
        // The default under HOME, so the owner's data folder (and its wait
        // history) never leaks in from the environment.
        ("XDG_DATA_HOME", root.join(".local/share")),
        ("PATH", PathBuf::from("/usr/bin:/bin")),
    ]
}

fn recording_socket(root: &Path) -> PathBuf {
    let socket = root.join("hc.sock");
    #[cfg(unix)]
    listen(&socket);
    socket
}

#[cfg(unix)]
fn listen(socket: &Path) {
    use std::{
        collections::BTreeMap,
        os::unix::net::UnixListener,
        sync::{Mutex, OnceLock},
    };
    static SOCKETS: OnceLock<Mutex<BTreeMap<PathBuf, UnixListener>>> = OnceLock::new();
    let mut sockets = SOCKETS.get_or_init(Mutex::default).lock().unwrap();
    sockets.retain(|path, _| path.exists());
    let listener = sockets.entry(socket.to_owned()).or_insert_with(|| {
        let listener = UnixListener::bind(socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        listener
    });
    // The preflight connects and disconnects without sending a message.
    // Drain queued connections before giving the next command the fixture.
    while listener.accept().is_ok() {}
}
