//! No polling, unchecked file opens or clipboard substitution on hosts without these services.
use crate::Notification;
use std::io;
#[cfg(not(target_os = "macos"))]
use std::{fs::File, path::Path};

/// # Errors
/// Refuse the read until descriptor-relative traversal is available.
#[cfg(not(target_os = "macos"))]
pub fn open_beneath(_: &Path, _: &Path) -> io::Result<File> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "protected file reads are unavailable",
    ))
}

/// # Errors
/// No desktop delivery backend is available.
pub(crate) fn notify(_: &Notification) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "desktop notifications are unavailable",
    ))
}

#[cfg(not(target_os = "macos"))]
#[derive(Debug)]
pub enum Watch {}

#[cfg(not(target_os = "macos"))]
impl Watch {
    /// # Errors
    /// Report the missing watcher while the caller can still load a snapshot.
    pub fn new() -> io::Result<Self> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "file watching is unavailable",
        ))
    }

    /// # Errors
    /// No watch can be constructed on this backend.
    pub fn directory(&self, _: &Path) -> io::Result<()> {
        match *self {}
    }

    /// # Errors
    /// No watch can be constructed on this backend.
    pub fn file(&self, _: &Path) -> io::Result<()> {
        match *self {}
    }

    /// # Errors
    /// No watch can be constructed on this backend.
    pub fn changed(&self) -> std::future::Ready<io::Result<()>> {
        match *self {}
    }
}

/// Selection alone must not overwrite the system clipboard.
pub fn select_text(_: &gpui::App, _: &str) {}

#[must_use]
pub fn primary_text(_: &gpui::App) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_backend_never_reports_delivery() {
        let notice = Notification {
            key: "test".into(),
            title: "Test".into(),
            body: String::new(),
        };
        let error = notify(&notice).expect_err("no notification backend");
        assert_eq!(error.kind(), io::ErrorKind::Unsupported);
        assert!(error.to_string().contains("desktop notifications"));
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn protected_reads_refuse_even_readable_files() {
        let root = tempfile::tempdir().expect("fixture");
        File::create(root.path().join("proof")).expect("readable fixture");
        let error = open_beneath(root.path(), Path::new("proof")).expect_err("no safe opener");
        assert_eq!(error.kind(), io::ErrorKind::Unsupported);
        assert!(error.to_string().contains("protected file reads"));
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn missing_watcher_fails_before_arming() {
        let error = Watch::new().expect_err("no watcher");
        assert_eq!(error.kind(), io::ErrorKind::Unsupported);
        assert!(error.to_string().contains("file watching"));
    }
}
