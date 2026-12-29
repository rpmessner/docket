//! Owner-owned machine settings for new sessions. Availability never mutates a saved choice.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

mod catalog;
pub mod editor;
pub use catalog::{Catalog, Model, Resolution, Status};

pub const AUTOMATIC: &str = "automatic";
pub const SOL: &str = "openai-codex/gpt-6.2-sol";
pub const OPUS: &str = "claude:claude-opus-5-5";
pub const SONNET: &str = "claude:claude-sonnet-5-5";
const FORMAT: u8 = 1;
const MAX_RECORD: u64 = 8192;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Builds,
    Coordinators,
    Chats,
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Builds, Self::Coordinators, Self::Chats];

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Builds => "builds",
            Self::Coordinators => "coordinators",
            Self::Chats => "chats",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choices {
    pub builds: String,
    pub coordinators: String,
    pub chats: String,
}

impl Default for Choices {
    fn default() -> Self {
        Self {
            builds: SOL.into(),
            coordinators: OPUS.into(),
            chats: AUTOMATIC.into(),
        }
    }
}

impl Choices {
    #[must_use]
    pub fn get(&self, kind: Kind) -> &str {
        match kind {
            Kind::Builds => &self.builds,
            Kind::Coordinators => &self.coordinators,
            Kind::Chats => &self.chats,
        }
    }

    pub fn set(&mut self, kind: Kind, value: String) {
        *match kind {
            Kind::Builds => &mut self.builds,
            Kind::Coordinators => &mut self.coordinators,
            Kind::Chats => &mut self.chats,
        } = value;
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    version: u8,
    saved: Choices,
}

/// Kept under the same guarded tree as project settings, including the lock and temporary files.
#[derive(Clone, Debug)]
pub struct Store(PathBuf);

impl Store {
    /// # Errors
    /// Fails if the machine has no data folder.
    pub fn open() -> io::Result<Self> {
        Ok(Self::at(&docket_platform::data_dir()?))
    }

    #[must_use]
    pub fn at(data: &Path) -> Self {
        Self(data.join(super::store::SETTINGS).join("model-defaults"))
    }

    /// # Errors
    /// Fails if the record is unreadable, invalid or from another format version.
    pub fn read(&self) -> io::Result<Choices> {
        let file = match fs::File::open(self.0.join("choices.json")) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Choices::default()),
            Err(e) => return Err(e),
        };
        let mut bytes = Vec::new();
        file.take(MAX_RECORD).read_to_end(&mut bytes)?;
        if u64::try_from(bytes.len()).is_ok_and(|len| len >= MAX_RECORD) {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        let record: Record = serde_json::from_slice(&bytes)?;
        if record.version != FORMAT
            || Kind::ALL
                .into_iter()
                .any(|kind| !catalog::valid_choice(kind, record.saved.get(kind)))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid model defaults record",
            ));
        }
        Ok(record.saved)
    }

    /// Replace all three choices atomically. A stale editor cannot overwrite a newer save.
    /// Unchanged choices need not still be listed; newly selected ones must be eligible.
    /// # Errors
    /// Fails for an unavailable choice, a concurrent edit or a filesystem error.
    pub fn save(&self, expected: &Choices, draft: &Choices, catalog: &Catalog) -> io::Result<()> {
        for kind in Kind::ALL {
            let value = draft.get(kind);
            if expected.get(kind) != value && !catalog.allows(kind, value) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "{value} is not available for {} on this machine",
                        kind.key()
                    ),
                ));
            }
        }
        fs::create_dir_all(&self.0)?;
        let lock = docket_platform::open_private_lock(&self.0.join("write.lock"))?;
        lock.lock()?;
        if &self.read()? != expected {
            return Err(io::Error::other(
                "Model defaults changed elsewhere. Reopen the page or show the latest choices before saving again.",
            ));
        }
        if draft != expected {
            let mut tmp = tempfile::NamedTempFile::new_in(&self.0)?;
            serde_json::to_writer(
                &mut tmp,
                &Record {
                    version: FORMAT,
                    saved: draft.clone(),
                },
            )?;
            tmp.write_all(b"\n")?;
            tmp.as_file().sync_all()?;
            tmp.persist(self.0.join("choices.json"))
                .map_err(|error| error.error)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
