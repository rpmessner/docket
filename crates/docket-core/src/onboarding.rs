//! Untrusted requests are snapshots, never a checkout registry.
#[cfg(test)]
mod tests;
use crate::{Repository, coordinator::Config};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Error, Write},
    path::{Path, PathBuf},
};

docket_fsm::machine! {
    states { Withdrawn, Requested, Added, Declined }
    events { Request, Withdraw, Add, Decline }
    effects { AppendRepo }
    refusals { NotPending, AlreadyAsked }
    transitions {
        Withdrawn + Request => Requested;
        Requested + Withdraw => Withdrawn;
        Requested + Add => Added / [AppendRepo];
        Requested + Decline => Declined;
    }
    refuse {
        Added | Declined | Requested + Request => AlreadyAsked;
        Withdrawn | Added | Declined + Withdraw => NotPending;
        Withdrawn | Added | Declined + Add => NotPending;
        Withdrawn | Added | Declined + Decline => NotPending;
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "State")]
enum Status {
    Withdrawn,
    Requested,
    Added,
    Declined,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub root: PathBuf,
    pub prefix: String,
    pub tickets: usize,
    pub requester: String,
    #[serde(with = "Status")]
    state: State,
}

impl Request {
    fn validate(&self) -> io::Result<()> {
        let path = self.root.to_str().unwrap_or_default();
        if !path.starts_with('/')
            || path
                .split('/')
                .skip(1)
                .any(|part| matches!(part, "" | "." | ".."))
            || path.len() > 4096
            || path.chars().any(|c| !c.is_ascii_graphic() && c != ' ')
            || self.prefix.len() > 128
            || !crate::valid_id(&format!("{}-1", self.prefix))
            || self.requester.is_empty()
            || self.requester.len() > 80
            || !self.requester.bytes().all(|c| c.is_ascii_graphic())
        {
            return Err(Error::other("invalid repo request"));
        }
        Ok(())
    }

    fn snapshot(root: &Path, requester: String) -> io::Result<Self> {
        if !root.join("docket.toml").is_file()
            || root.canonicalize()? != root
            || Repository::discover(root).map_err(Error::other)? != root
            || Repository::main_checkout(root).map_err(Error::other)? != root
        {
            return Err(Error::other("expected an initialized main checkout"));
        }
        let repo = Repository::load(root).map_err(Error::other)?;
        let request = Self {
            root: root.to_owned(),
            prefix: repo
                .prefix()
                .ok_or_else(|| Error::other("missing prefix"))?
                .to_owned(),
            tickets: repo.list(None, None).len(),
            requester,
            state: State::Requested,
        };
        request.validate()?;
        Ok(request)
    }
}

const MAX_BYTES: u64 = 1_048_576;

fn read(dir: &Path) -> io::Result<Vec<Request>> {
    let path = dir.join(crate::store_paths::REQUESTS);
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
        Ok(m) if !m.is_file() || m.len() > MAX_BYTES => {
            return Err(Error::other("invalid requests file"));
        }
        Ok(_) => {}
    }
    let entries: Vec<Request> = serde_json::from_slice(&fs::read(path)?)?;
    let mut roots = std::collections::BTreeSet::new();
    for entry in &entries {
        entry.validate()?;
        if !roots.insert(&entry.root) {
            return Err(Error::other("duplicate request"));
        }
    }
    Ok(entries)
}

/// Only compare path strings here. Do not probe unapproved checkouts.
/// # Errors
/// Refuses malformed records or unreadable data.
pub fn pending(dir: &Path, config: &Config) -> io::Result<Vec<Request>> {
    let mut entries = read(dir)?;
    entries.retain(|r| {
        r.state == State::Requested
            && !config
                .repos
                .iter()
                .any(|p| docket_platform::expand_home(p.clone()) == r.root)
    });
    Ok(entries)
}

fn update(dir: &Path, change: impl FnOnce(&mut Vec<Request>) -> io::Result<()>) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let lock = fs::File::open(dir)?;
    crate::capacity::lock_within(&lock, crate::capacity::LOCK_WAIT)?;
    let mut entries = read(dir)?;
    change(&mut entries)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(&serde_json::to_vec(&entries)?)?;
    if tmp.as_file().metadata()?.len() > MAX_BYTES {
        return Err(Error::other("repo request file is full"));
    }
    tmp.as_file().sync_all()?;
    tmp.persist(dir.join(crate::store_paths::REQUESTS))
        .map_err(|e| e.error)?;
    Ok(())
}

/// Read this checkout's request. Only config establishes current membership.
/// # Errors
/// Fails outside a checkout or if config or request data cannot be read.
pub fn status(root: &Path) -> io::Result<Option<State>> {
    let main = Repository::main_checkout(root)
        .map_err(Error::other)?
        .canonicalize()?;
    // Parser errors can quote unrelated paths and coordinator addresses.
    let config = Config::read().map_err(|_private| Error::other("cannot read docket config"))?;
    if config.contains(&main) {
        return Ok(Some(State::Added));
    }
    let entries = read(&docket_platform::data_dir()?)
        .map_err(|_private| Error::other("cannot read repo requests"))?;
    Ok(entries
        .iter()
        .find(|r| r.root == main && r.state != State::Added)
        .map(|r| r.state))
}

/// Submit or retract a request and return the main checkout. Never edits config.
/// # Errors
/// Refuses duplicate requests and invalid checkouts.
pub fn submit(root: &Path, withdraw: bool) -> io::Result<PathBuf> {
    let main = Repository::main_checkout(root)
        .map_err(Error::other)?
        .canonicalize()?;
    let event = if withdraw {
        Event::Withdraw
    } else {
        Event::Request
    };
    update(&docket_platform::data_dir()?, |entries| {
        let current = entries.iter_mut().find(|r| r.root == main);
        let old = current.as_ref().map_or(State::Withdrawn, |r| r.state);
        let next =
            step(old, event).map_err(|_refused| Error::other(format!("repo request: {old:?}")))?;
        if next.to == State::Requested {
            if Config::read()?.contains(&main) {
                return Err(Error::other("repo already configured"));
            }
            let requester = std::env::var("HC_TERMINAL_ID")
                .or_else(|_| std::env::var("USER"))
                .unwrap_or_else(|_| "local".into());
            let snapshot = Request::snapshot(&main, requester)?;
            if let Some(entry) = current {
                *entry = snapshot;
            } else {
                entries.push(snapshot);
            }
        } else if let Some(entry) = current {
            entry.state = next.to;
        }
        Ok(())
    })?;
    Ok(main)
}

/// List a local checkout without reading or deciding any pending request.
/// Returns false if the checkout was already listed.
/// # Errors
/// Refuses invalid paths, malformed config and a config lock still busy after the wait.
pub fn add_local(config: &Path, root: &Path) -> io::Result<bool> {
    crate::capacity::edit_config(config, |doc| {
        let current: Config = toml::from_str(&doc.to_string()).map_err(Error::other)?;
        if current.contains(root) {
            return Ok(false);
        }
        if !doc.contains_key("repos") {
            doc.insert("repos", toml_edit::value(toml_edit::Array::new()));
        }
        doc.get_mut("repos")
            .and_then(toml_edit::Item::as_array_mut)
            .ok_or_else(|| Error::other("expected repos array"))?
            .push(root.to_str().ok_or_else(|| Error::other("invalid path"))?);
        Ok(true)
    })
    .map(|(_, added)| added)
}

/// Window only: act on exactly the snapshot shown to the owner.
/// # Errors
/// Refuses stale records, changed checkouts and failed config writes.
pub fn decide(dir: &Path, config: &Path, shown: &Request, add: bool) -> io::Result<()> {
    update(dir, |entries| {
        let entry = entries
            .iter_mut()
            .find(|r| *r == shown)
            .ok_or_else(|| Error::other("request changed; reopen it"))?;
        let event = if add { Event::Add } else { Event::Decline };
        let next = step(entry.state, event)
            .map_err(|_refused| Error::other("request no longer pending"))?;
        for Effect::AppendRepo in next.effects {
            if Request::snapshot(&entry.root, entry.requester.clone())? != *entry {
                return Err(Error::other("checkout changed; withdraw and request again"));
            }
            add_local(config, &entry.root)?;
        }
        entry.state = next.to;
        Ok(())
    })
}
