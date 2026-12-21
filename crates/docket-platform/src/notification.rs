#[cfg(any(target_os = "macos", test))]
mod center;
#[cfg(target_os = "macos")]
pub(crate) mod mac;
use std::io;

/// A normal-urgency desktop notice. The caller deduplicates by key; it is
/// local bookkeeping, never part of the message sent to the desktop.
#[derive(Clone, Debug)]
pub struct Notification {
    pub key: String,
    pub title: String,
    pub body: String,
}

impl Notification {
    /// Send from a background executor, suspending while macOS asks for permission.
    /// # Errors
    /// Returns an error on denial or if the desktop rejects the notice.
    pub fn deliver(&self) -> impl Future<Output = io::Result<()>> + Send {
        #[cfg(target_os = "macos")]
        return mac::send(self);
        #[cfg(not(target_os = "macos"))]
        std::future::ready(notify(self))
    }
}

/// # Errors
/// Returns `Unsupported` when there is no desktop delivery backend.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn notify(notice: &Notification) -> io::Result<()> {
    crate::unavailable::notify(notice)
}

/// Send from a blocking worker.
/// # Errors
/// Returns an error if the desktop does not accept the notification.
#[cfg(target_os = "macos")]
pub fn notify(notice: &Notification) -> io::Result<()> {
    async_io::block_on(notice.deliver())
}

/// Send from a background worker.
/// # Errors
/// Returns an error if the desktop does not accept the notification.
#[cfg(target_os = "linux")]
pub fn notify(notice: &Notification) -> io::Result<()> {
    // Freedesktop bodies can contain markup. Titles from repositories are plain text.
    let body = notice
        .body
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    notify_rust::Notification::new()
        .appname("docket")
        .urgency(notify_rust::Urgency::Normal)
        .summary(&notice.title)
        .body(&body)
        .show()
        .map(drop)
        .map_err(io::Error::other)
}
