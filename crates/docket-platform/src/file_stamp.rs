use std::fs::Metadata;

/// Identity, size and change times from one open file's metadata.
/// Use on append-only files; growth does not prove a prefix is unchanged on other files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStamp {
    identity: (u64, u64),
    changed: (i64, i64, i64, i64),
    len: u64,
}

impl FileStamp {
    /// None on hosts without a stable identity for this observation.
    #[must_use]
    #[cfg(unix)]
    pub fn of(meta: &Metadata) -> Option<Self> {
        use std::os::unix::fs::MetadataExt as _;
        Some(Self {
            identity: (meta.dev(), meta.ino()),
            changed: (
                meta.mtime(),
                meta.mtime_nsec(),
                meta.ctime(),
                meta.ctime_nsec(),
            ),
            len: meta.len(),
        })
    }

    #[must_use]
    #[cfg(not(unix))]
    pub fn of(_: &Metadata) -> Option<Self> {
        None
    }

    #[must_use]
    pub fn grew_since(self, old: Self) -> bool {
        self.identity == old.identity && self.len > old.len
    }
}
