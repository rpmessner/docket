//! Read and change one project's `type` in this machine's project settings.
//! Reads follow `projects.toml` then `projects.local.toml`; a change goes to the local file,
//! which wins and is never shared with other machines.
use super::{Registration, Registry, is_project, registry};
use crate::pull::{
    merge_types::{MergeType, factory_types},
    receipt::skills_checkout,
};
use docket_platform::REGISTRY_FILES;
use std::{
    fs, io,
    io::Write as _,
    path::{Path, PathBuf},
};
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table};

/// Said wherever a type is explained: no type loosens these.
pub const ALWAYS: &str = "Protected paths and one-way changes always need your Approve.";

/// What the settings say about one project's type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Current {
    /// The project has no entry in the settings, so no type can be set.
    Unregistered,
    /// An entry with no type. It counts as production.
    Unset,
    Set(String),
    /// The settings cannot be read, the entry is ambiguous or its type is not text.
    Unreadable,
}

/// Production first, then the factory table's other types in table order. Only production
/// when the table cannot be read.
#[must_use]
pub fn types(repos: &[PathBuf]) -> Vec<MergeType> {
    let table = skills_checkout(repos)
        .and_then(|skills| factory_types(&skills))
        .unwrap_or_default();
    let mut types = vec![
        table
            .iter()
            .find(|t| t.key == "production")
            .cloned()
            .unwrap_or_else(MergeType::production),
    ];
    types.extend(table.into_iter().filter(|t| t.key != "production"));
    types
}

/// The type in force for the checkout at `main` (a canonical main checkout path), read
/// from the settings folder `dir` (`docket_platform::registry_dir()`).
#[must_use]
pub fn current(main: &Path, dir: &Path) -> Current {
    current_in(main, Some(dir))
}

fn current_in(main: &Path, dir: Option<&Path>) -> Current {
    match matching(main, dir) {
        Err(Lookup::Unregistered) => Current::Unregistered,
        Err(Lookup::Unreadable) => Current::Unreadable,
        Ok(repo) => match repo.project_type {
            None => Current::Unset,
            Some(toml::Value::String(kind)) => Current::Set(kind),
            Some(_) => Current::Unreadable,
        },
    }
}

/// The registry key of the project whose main checkout is `main`, in the settings folder `dir`.
/// # Errors
/// Refuses a project the settings do not list, and unreadable or ambiguous settings.
pub fn key(main: &Path, dir: &Path) -> io::Result<String> {
    match matching(main, Some(dir)) {
        Ok(repo) => Ok(repo.key),
        Err(Lookup::Unregistered) => Err(other("This project is not in your project settings")),
        Err(Lookup::Unreadable) => Err(other(
            "Your project settings are unreadable or list this project twice",
        )),
    }
}

enum Lookup {
    Unregistered,
    Unreadable,
}

fn matching(main: &Path, dir: Option<&Path>) -> Result<Registration, Lookup> {
    let Ok(repos) = registry(dir) else {
        return Err(Lookup::Unreadable);
    };
    let mut found = repos
        .unwrap_or_default()
        .into_iter()
        .filter(|repo| is_project(repo, main));
    let repo = found.next().ok_or(Lookup::Unregistered)?;
    if found.next().is_some() {
        return Err(Lookup::Unreadable);
    }
    Ok(repo)
}

/// Set the type of the project at `main` to `kind`, one of `offered`, in the settings
/// folder `dir`. Returns whether anything was written: choosing the type already in force
/// changes nothing.
/// # Errors
/// Refuses an unknown type, a project the settings do not list, unreadable settings and
/// a failed write.
pub fn set(main: &Path, kind: &str, offered: &[MergeType], dir: &Path) -> io::Result<bool> {
    set_in(main, kind, offered, dir)
}

fn other(message: impl Into<String>) -> io::Error {
    io::Error::other(message.into())
}

fn set_in(main: &Path, kind: &str, offered: &[MergeType], dir: &Path) -> io::Result<bool> {
    if !offered.iter().any(|t| t.key == kind) {
        return Err(other(format!("{kind} is not a type the factory defines")));
    }
    let repo = match matching(main, Some(dir)) {
        Ok(repo) => repo,
        Err(Lookup::Unregistered) => {
            return Err(other("This project is not in your project settings"));
        }
        Err(Lookup::Unreadable) => {
            return Err(other(
                "Your project settings are unreadable or list this project twice",
            ));
        }
    };
    match &repo.project_type {
        None if kind == "production" => return Ok(false),
        Some(toml::Value::String(now)) if now == kind => return Ok(false),
        _ => {}
    }
    let path = dir.join(REGISTRY_FILES[1]);
    if path.is_symlink() {
        return Err(other("cannot replace symlinked projects.local.toml"));
    }
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut doc = text.parse::<DocumentMut>().map_err(io::Error::other)?;
    write_type(&mut doc, &repo.key, kind)?;
    let updated = doc.to_string();
    toml::from_str::<Registry>(&updated).map_err(io::Error::other)?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(updated.as_bytes())?;
    tmp.as_file().sync_all()?;
    if let Ok(meta) = fs::metadata(&path) {
        tmp.as_file().set_permissions(meta.permissions())?;
    }
    let unchanged = match fs::read_to_string(&path) {
        Ok(now) => now == text,
        Err(e) => e.kind() == io::ErrorKind::NotFound && text.is_empty(),
    };
    if !unchanged {
        return Err(other("project settings changed; try again"));
    }
    tmp.persist(&path).map_err(|e| e.error)?;
    Ok(true)
}

/// Touch only the `type` of the last local entry for `key`, or add a minimal entry.
fn write_type(doc: &mut DocumentMut, key: &str, kind: &str) -> io::Result<()> {
    let repos = doc
        .entry("repos")
        .or_insert(Item::ArrayOfTables(ArrayOfTables::new()));
    let Some(tables) = repos.as_array_of_tables_mut() else {
        return Err(other(
            "projects.local.toml lists repos in a form docket cannot edit; use [[repos]] tables",
        ));
    };
    let entry = tables
        .iter_mut()
        .filter(|t| t.get("key").and_then(Item::as_str) == Some(key))
        .last();
    let Some(entry) = entry else {
        let mut entry = Table::new();
        entry.insert("key", toml_edit::value(key));
        entry.insert("type", toml_edit::value(kind));
        tables.push(entry);
        return Ok(());
    };
    match entry.get_mut("type") {
        Some(item) => {
            // Keep a trailing comment on the line.
            let mut value = toml_edit::Value::from(kind);
            if let Some(old) = item.as_value() {
                *value.decor_mut() = old.decor().clone();
            }
            *item = Item::Value(value);
        }
        None => {
            entry.insert("type", toml_edit::value(kind));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(path: impl AsRef<Path>, text: impl AsRef<[u8]>) -> io::Result<()> {
        // Each fixture file is written once, to a scratch folder.
        io::Write::write_all(&mut fs::File::create_new(path)?, text.as_ref())
    }

    struct Scratch {
        _dir: tempfile::TempDir,
        main: PathBuf,
        config: PathBuf,
    }
    impl Scratch {
        fn new(shared: &str, local: Option<&str>) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().canonicalize().unwrap();
            let main = root.join("atlas");
            fs::create_dir(&main).unwrap();
            let config = root.join("config");
            fs::create_dir(&config).unwrap();
            let fill = |text: &str| text.replace("MAIN", main.to_str().unwrap());
            put(config.join("projects.toml"), fill(shared)).unwrap();
            if let Some(local) = local {
                put(config.join("projects.local.toml"), fill(local)).unwrap();
            }
            Self {
                _dir: dir,
                main,
                config,
            }
        }
        fn current(&self) -> Current {
            current_in(&self.main, Some(&self.config))
        }
        fn set(&self, kind: &str) -> io::Result<bool> {
            set_in(&self.main, kind, &offered(), &self.config)
        }
        fn local(&self) -> String {
            fs::read_to_string(self.config.join("projects.local.toml")).unwrap()
        }
        fn shared(&self) -> String {
            fs::read_to_string(self.config.join("projects.toml")).unwrap()
        }
    }
    fn offered() -> Vec<MergeType> {
        vec![
            MergeType::production(),
            MergeType {
                key: "personal".into(),
                name: "Personal".into(),
                owner_approve: false,
                rule: String::new(),
                needs: String::new(),
            },
        ]
    }
    fn shared_with(kind: &str) -> String {
        SHARED.replace("path = 'MAIN'\n", &format!("path = 'MAIN'\n{kind}"))
    }
    const SHARED: &str = "# my projects\n[[repos]]\nkey = 'atlas'\npath = 'MAIN'\n\n[[repos]]\nkey = 'other'\npath = '/nowhere' # keep\n";

    #[test]
    fn no_type_counts_as_unset_and_an_unlisted_project_cannot_be_set() {
        let s = Scratch::new(SHARED, None);
        assert_eq!(s.current(), Current::Unset);
        let nowhere = s.config.join("elsewhere");
        fs::create_dir(&nowhere).unwrap();
        assert_eq!(current_in(&nowhere, Some(&s.config)), Current::Unregistered);
        assert!(
            set_in(&nowhere, "personal", &offered(), &s.config)
                .unwrap_err()
                .to_string()
                .contains("not in your project settings")
        );
    }

    #[test]
    fn a_change_goes_to_the_local_file_and_leaves_the_shared_one_byte_for_byte() {
        let s = Scratch::new(SHARED, None);
        assert!(s.set("personal").unwrap());
        assert_eq!(s.shared(), SHARED.replace("MAIN", s.main.to_str().unwrap()));
        assert_eq!(
            s.local(),
            "[[repos]]\nkey = \"atlas\"\ntype = \"personal\"\n"
        );
        assert_eq!(s.current(), Current::Set("personal".into()));
    }

    #[test]
    fn the_local_files_type_is_the_one_in_force_and_a_change_replaces_only_it() {
        let local = "# local\n[[repos]]\nkey = 'other'\n\n[[repos]]\nkey = 'atlas'\ntype = 'staging' # why\nprotected_paths = ['x/']\n\n# tail\n";
        let s = Scratch::new(&shared_with("type = 'personal'\n"), Some(local));
        assert_eq!(s.current(), Current::Set("staging".into()));
        assert!(s.set("production").unwrap());
        assert_eq!(s.current(), Current::Set("production".into()));
        assert_eq!(s.local(), local.replace("'staging'", "\"production\""));
    }

    #[test]
    fn choosing_the_type_already_in_force_writes_nothing() {
        let s = Scratch::new(SHARED, None);
        assert!(!s.set("production").unwrap());
        assert!(!s.config.join("projects.local.toml").exists());
        s.set("personal").unwrap();
        let before = s.local();
        assert!(!s.set("personal").unwrap());
        assert_eq!(s.local(), before);
    }

    #[test]
    fn a_type_the_factory_does_not_define_is_refused() {
        let s = Scratch::new(SHARED, None);
        assert!(s.set("staging").is_err());
        assert!(s.set("").is_err());
        assert!(!s.config.join("projects.local.toml").exists());
    }

    #[test]
    fn an_unknown_or_unreadable_type_is_reported_as_set_or_unreadable() {
        let s = Scratch::new(&shared_with("type = 'staging'\n"), None);
        assert_eq!(s.current(), Current::Set("staging".into()));
        let s = Scratch::new(&shared_with("type = 3\n"), None);
        assert_eq!(s.current(), Current::Unreadable);
        let s = Scratch::new("not valid TOML [", None);
        assert_eq!(s.current(), Current::Unreadable);
        assert!(s.set("personal").is_err());
    }

    #[test]
    fn a_symlinked_or_uneditable_local_file_is_refused() {
        let s = Scratch::new(SHARED, Some("repos = [{ key = 'x' }]\n"));
        assert!(
            s.set("personal")
                .unwrap_err()
                .to_string()
                .contains("[[repos]]")
        );
        let real = s.config.join("real.toml");
        put(&real, "").unwrap();
        fs::remove_file(s.config.join("projects.local.toml")).unwrap();
        std::os::unix::fs::symlink(&real, s.config.join("projects.local.toml")).unwrap();
        assert!(
            s.set("personal")
                .unwrap_err()
                .to_string()
                .contains("symlink")
        );
        assert_eq!(fs::read_to_string(real).unwrap(), "");
    }

    #[test]
    fn types_are_production_alone_without_a_readable_factory_table() {
        let types = types(&[]);
        assert_eq!(types.len(), 1);
        assert_eq!(types[0].key, "production");
    }
}
