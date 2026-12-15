//! Each question or step has one authoritative file. Only absence permits fallback.
use super::{Repository, RepositoryError, directory, invalid, io, read, steps};
use crate::question::Questions;
use std::{
    collections::BTreeSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy)]
pub(crate) enum Records {
    Questions,
    Steps,
}

impl Records {
    fn folder(self) -> &'static str {
        match self {
            Self::Questions => crate::store_paths::QUESTIONS,
            Self::Steps => crate::store_paths::STEPS,
        }
    }
    fn extension(self) -> &'static str {
        match self {
            Self::Questions => "md",
            Self::Steps => "json",
        }
    }
    // document_root has already resolved the clone's main checkout.
    pub(crate) fn dirs(self, main: &Path) -> [PathBuf; 2] {
        [
            main.join(".git")
                .join(crate::store_paths::ROOT)
                .join(self.folder()),
            main.join(self.folder()),
        ]
    }
    pub(crate) fn local(self, main: &Path) -> Result<PathBuf, RepositoryError> {
        directory(&main.join(".git").join(crate::store_paths::ROOT))?;
        let [local, _] = self.dirs(main);
        directory(&local)?;
        Ok(local)
    }
    pub(crate) fn source(self, main: &Path, id: &str) -> Result<PathBuf, RepositoryError> {
        let name = format!("{id}.{}", self.extension());
        let path = self.local(main)?.join(&name);
        match fs::symlink_metadata(&path) {
            Ok(_) => Ok(path),
            Err(e) if e.kind() == ErrorKind::NotFound => {
                let legacy = main.join(self.folder());
                directory(&legacy)?;
                Ok(legacy.join(name))
            }
            Err(e) => Err(io(&path, e)),
        }
    }
    fn ids(self, dir: &Path) -> Result<BTreeSet<String>, RepositoryError> {
        let mut ids = BTreeSet::new();
        if directory(dir)? {
            for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
                let path = entry.map_err(|e| io(dir, e))?.path();
                if path.extension().is_some_and(|ext| ext == self.extension()) {
                    let id = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .ok_or_else(|| invalid(&path, "invalid record filename"))?;
                    ids.insert(id.to_owned());
                }
            }
        }
        Ok(ids)
    }
    pub(crate) fn joined(self, main: &Path) -> Result<BTreeSet<String>, RepositoryError> {
        let mut ids = self.ids(&self.local(main)?)?;
        ids.extend(self.ids(&main.join(self.folder()))?);
        Ok(ids)
    }
    fn ticket(
        self,
        path: &Path,
        prefix: &str,
        text: &str,
    ) -> Result<Option<String>, RepositoryError> {
        Ok(match self {
            Self::Questions => Questions::decode(path, prefix, text)?.header.ticket,
            Self::Steps => steps::parse(path, prefix, text)?.ticket,
        })
    }
}

impl Repository {
    pub(crate) fn check_records(&self) -> Result<(), RepositoryError> {
        if !self
            .root
            .join(".git")
            .try_exists()
            .map_err(|e| io(&self.root, e))?
        {
            return Ok(());
        }
        let main = Self::main_checkout(&self.root)?;
        let loaded;
        let repo = if main == self.root {
            self
        } else {
            loaded = Self::load(&main)?;
            &loaded
        };
        for kind in [Records::Questions, Records::Steps] {
            let local = kind.local(&main)?;
            for id in kind.ids(&local)? {
                let path = local.join(format!("{id}.{}", kind.extension()));
                if let Some(ticket) =
                    kind.ticket(&path, repo.prefix().unwrap_or_default(), &read(&path)?)?
                    && repo.get(&ticket).is_none()
                {
                    return Err(invalid(&path, format!("missing ticket {ticket}")));
                }
            }
        }
        Ok(())
    }

    /// Copy validated legacy records without replacing local decisions or editing Git files.
    /// # Errors
    /// Reports invalid records and lock or publication failures. Safe to retry.
    pub fn copy_records(cwd: &Path) -> Result<Vec<String>, RepositoryError> {
        let main = crate::config::document_root(cwd, None)?;
        let repo = Self::load(&main)?;
        let prefix = repo
            .prefix()
            .ok_or_else(|| invalid(&main, "missing prefix"))?;
        Self::with_store(&main, |_| {
            let mut copied = Vec::new();
            for kind in [Records::Questions, Records::Steps] {
                let local = kind.local(&main)?;
                let legacy = main.join(kind.folder());
                for id in kind.ids(&legacy)? {
                    let source = kind.source(&main, &id)?;
                    let text = read(&source)?;
                    kind.ticket(&source, prefix, &text)?;
                    if source.starts_with(&local) {
                        continue;
                    }
                    fs::create_dir_all(&local).map_err(|e| io(&local, e))?;
                    let name = format!("{id}.{}", kind.extension());
                    Repository::publish(
                        &local.join(&name),
                        &text,
                        false,
                        "read-only record",
                        || Ok(()),
                    )?;
                    copied.push(format!("{}/{name}", kind.folder()));
                }
            }
            Ok(copied)
        })
    }
}
