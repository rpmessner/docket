use std::path::{Path, PathBuf};

/// The CLI under test is the production binary. Do not inherit the owner's
/// sockets or PATH. Tests with a recording hc prepend only their scratch bin.
pub(super) fn sandbox(root: &Path) -> [(&'static str, PathBuf); 5] {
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
    [
        ("HOME", root.to_owned()),
        ("XDG_CONFIG_HOME", root.to_owned()),
        ("XDG_RUNTIME_DIR", root.to_owned()),
        // The default under HOME, so the owner's data folder (and its wait
        // history) never leaks in from the environment.
        ("XDG_DATA_HOME", root.join(".local/share")),
        ("PATH", PathBuf::from("/usr/bin:/bin")),
    ]
}
