use std::path::Path;

/// The CLI under test is the production binary. Do not inherit the owner's
/// sockets or PATH. Tests with a recording hc prepend only their scratch bin.
pub(super) fn sandbox(root: &Path) -> [(&'static str, &Path); 4] {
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
        ("HOME", root),
        ("XDG_CONFIG_HOME", root),
        ("XDG_RUNTIME_DIR", root),
        ("PATH", Path::new("/usr/bin:/bin")),
    ]
}
