//! Jev scoring after the owner's Go in the window. Only the real window turns
//! it on, so window tests never read the owner's settings or reach the network.
use std::{path::Path, sync::OnceLock, thread};

static ENABLED: OnceLock<()> = OnceLock::new();

/// Called once by the real window at startup.
pub(crate) fn enable() {
    ENABLED.get_or_init(|| ());
}

/// Score what is due in `root` off the window's threads. Go has already been
/// saved; the result never reaches the window.
pub(crate) fn after_go(root: &Path) {
    if ENABLED.get().is_none() {
        return;
    }
    let root = root.to_owned();
    drop(
        thread::Builder::new()
            .name("jev".into())
            .spawn(move || docket_core::jev::after_write(&root)),
    );
}
