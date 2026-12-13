use std::io;

/// A normal-urgency desktop notice. The caller deduplicates by key; it is
/// local bookkeeping, never part of the message sent to the desktop.
#[derive(Clone, Debug)]
pub struct Notification {
    pub key: String,
    pub title: String,
    pub body: String,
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

/// # Errors
/// Desktop notifications are not implemented on this platform yet.
#[cfg(not(target_os = "linux"))]
pub fn notify(_: &Notification) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
