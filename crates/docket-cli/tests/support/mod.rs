use std::path::{Path, PathBuf};

/// The CLI under test permits recording clients only inside this fixture.
pub(super) fn sandbox(root: &Path) -> [(&'static str, PathBuf); 6] {
    assert!(root.is_absolute());
    [
        ("HOME", root.to_owned()),
        ("DOCKET_HERDR_FIXTURE_ROOT", root.to_owned()),
        ("XDG_CONFIG_HOME", root.to_owned()),
        ("XDG_RUNTIME_DIR", root.to_owned()),
        // The default under HOME, so the owner's data folder (and its wait
        // history) never leaks in from the environment.
        ("XDG_DATA_HOME", root.join(".local/share")),
        ("PATH", PathBuf::from("/usr/bin:/bin")),
    ]
}
