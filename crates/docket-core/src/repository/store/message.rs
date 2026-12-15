//! Agent messages are independent of every work queue. Serialize expiry and
//! owner edits on the common Git directory, including across linked checkouts.
use super::{Repository, RepositoryError as Error, Role, directory, invalid, io, read};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
#[cfg(test)]
mod tests;

docket_fsm::machine! {
states { Absent, Unread, Read, Saved, Dismissed }
events { File, Open, MarkUnread, Save, Move, Dismiss, RestoreRead, RestoreSaved, Expire, NotOwner }
effects { Publish, Delete }
refusals { InvalidState, OwnerOnly }
transitions {
Absent + File => Unread / [Publish];
Unread + Open => Read / [Publish];
Read + MarkUnread => Unread / [Publish];
Read + Save => Saved / [Publish];
Saved + Move => Read / [Publish];
Read | Saved + Dismiss => Dismissed / [Publish];
Dismissed + RestoreRead => Read / [Publish];
Dismissed + RestoreSaved => Saved / [Publish];
Dismissed + Expire => Absent / [Delete];
}
refuse {
Unread | Read | Saved | Dismissed + File => InvalidState;
Absent | Read | Saved | Dismissed + Open => InvalidState;
Absent | Unread | Saved | Dismissed + MarkUnread => InvalidState;
Absent | Unread | Saved | Dismissed + Save => InvalidState;
Absent | Unread | Read | Dismissed + Move => InvalidState;
Absent | Unread | Dismissed + Dismiss => InvalidState;
Absent | Unread | Read | Saved + RestoreRead => InvalidState;
Absent | Unread | Read | Saved + RestoreSaved => InvalidState;
Absent | Unread | Read | Saved + Expire => InvalidState;
Absent | Unread | Read | Saved | Dismissed + NotOwner => OwnerOnly;
}}
#[derive(Serialize, Deserialize)]
#[serde(remote = "State", rename_all = "snake_case")]
enum Stored {
    Absent,
    Unread,
    Read,
    Saved,
    Dismissed,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub author: String,
    pub ticket: Option<String>,
    pub asked: Option<String>,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub body: String,
    pub evidence: Vec<String>,
}
impl Draft {
    fn validate(&self, path: &Path) -> Result<(), Error> {
        let line = |s: &str| !s.trim().is_empty() && !s.contains(char::is_control);
        if !line(&self.title)
            || !line(&self.author)
            || self.body.trim().is_empty()
            || self.evidence.iter().any(|s| !line(s))
        {
            return Err(invalid(
                path,
                "provide a single-line title, author and evidence, and a nonempty body",
            ));
        }
        if self.ticket.is_none() && self.asked.is_none()
            || self.ticket.as_deref().is_some_and(|s| !crate::valid_id(s))
            || self.asked.as_ref().is_some_and(|s| s.trim().is_empty())
        {
            return Err(invalid(path, "provide a ticket ID or the owner's question"));
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Dismissal {
    at: String,
    #[serde(with = "Stored")]
    prior: State,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub created: String,
    #[serde(with = "Stored")]
    pub state: State,
    dismissal: Option<Dismissal>,
    #[serde(flatten)]
    pub content: Draft,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Open,
    MarkUnread,
    Save,
    Move,
    Dismiss,
    Restore,
}
#[derive(Debug, Default, Clone)]
pub struct Mailbox {
    pub rows: Vec<Message>,
    pub errors: Vec<String>,
}
fn timestamp(path: &Path, s: &str) -> Result<Timestamp, Error> {
    s.parse()
        .map_err(|e: jiff::Error| invalid(path, e.to_string()))
}
fn decode(path: &Path) -> Result<Message, Error> {
    let raw = read(path)?;
    let (header, body) = raw
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---\n"))
        .ok_or_else(|| invalid(path, "invalid message header"))?;
    let mut row: Message =
        serde_json::from_str(header).map_err(|e| invalid(path, e.to_string()))?;
    if path.file_stem() != Some(row.id.as_ref())
        || !valid_key(&row.id)
        || !row.content.body.is_empty()
    {
        return Err(invalid(path, "invalid message identity or body"));
    }
    body.clone_into(&mut row.content.body);
    row.content.validate(path)?;
    timestamp(path, &row.created)?;
    match (&row.dismissal, row.state) {
        (
            Some(Dismissal {
                at,
                prior: State::Read | State::Saved,
            }),
            State::Dismissed,
        ) => {
            timestamp(path, at)?;
        }
        (None, State::Unread | State::Read | State::Saved) => (),
        _ => return Err(invalid(path, "invalid message state")),
    }
    Ok(row)
}
fn valid_key(id: &str) -> bool {
    id.strip_prefix("m-")
        .is_some_and(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}
fn apply(path: &Path, mut row: Message, event: Event, now: Timestamp) -> Result<Message, Error> {
    let next = step(row.state, event)
        .map_err(|reason| invalid(path, format!("message change refused: {reason:?}")))?;
    row.dismissal = (event == Event::Dismiss).then(|| Dismissal {
        at: now.to_string(),
        prior: row.state,
    });
    row.state = next.to;
    for effect in next.effects {
        match effect {
            Effect::Delete => fs::remove_file(path).map_err(|e| io(path, e))?,
            Effect::Publish => {
                let body = std::mem::take(&mut row.content.body);
                let header =
                    serde_json::to_string(&row).map_err(|e| invalid(path, e.to_string()))?;
                Repository::publish(
                    path,
                    &format!("---\n{header}\n---\n{body}"),
                    event != Event::File,
                    "read-only message",
                    || Ok(()),
                )?;
                row.content.body = body;
            }
        }
    }
    Ok(row)
}
fn create(dir: &Path, content: Draft, now: Timestamp) -> Result<Message, Error> {
    content.validate(dir)?;
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|e| invalid(dir, e.to_string()))?;
    let random = u128::from_be_bytes(bytes);
    let id = format!("m-{random:032x}");
    let path = dir.join(format!("{id}.md"));
    fs::create_dir_all(dir).map_err(|e| io(dir, e))?;
    apply(
        &path,
        Message {
            id,
            content,
            state: State::Absent,
            created: now.to_string(),
            dismissal: None,
        },
        Event::File,
        now,
    )
}
fn expired(row: &Message, path: &Path, now: Timestamp) -> Result<bool, Error> {
    let Some(d) = &row.dismissal else {
        return Ok(false);
    };
    Ok(now.duration_since(timestamp(path, &d.at)?) >= jiff::SignedDuration::from_hours(720))
}
fn update(
    dir: &Path,
    expected: &Message,
    action: Action,
    role: Option<Role>,
    now: Timestamp,
) -> Result<Message, Error> {
    if !valid_key(&expected.id) {
        return Err(invalid(dir, "invalid message ID"));
    }
    let path = dir.join(format!("{}.md", expected.id));
    let row = decode(&path)?;
    if &row != expected || expired(&row, &path, now)? {
        return Err(invalid(&path, "message changed or expired; refresh"));
    }
    let event = if role == Some(Role::Owner) {
        match action {
            Action::Open => Event::Open,
            Action::Save => Event::Save,
            Action::MarkUnread => Event::MarkUnread,
            Action::Move => Event::Move,
            Action::Dismiss => Event::Dismiss,
            Action::Restore
                if row
                    .dismissal
                    .as_ref()
                    .is_some_and(|d| d.prior == State::Saved) =>
            {
                Event::RestoreSaved
            }
            Action::Restore => Event::RestoreRead,
        }
    } else {
        Event::NotOwner
    };
    apply(&path, row, event, now)
}
fn scan(dir: &Path, now: Timestamp) -> Result<Mailbox, Error> {
    let mut mail = Mailbox::default();
    if !directory(dir)? {
        return Ok(mail);
    }
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let path = entry.map_err(|e| io(dir, e))?.path();
        if path.extension().is_none_or(|s| s != "md") {
            continue;
        }
        let result = decode(&path).and_then(|row| {
            if expired(&row, &path, now)? {
                apply(&path, row, Event::Expire, now)?;
            } else {
                mail.rows.push(row);
            }
            Ok(())
        });
        if let Err(e) = result {
            mail.errors.push(e.to_string());
        }
    }
    mail.rows.sort_by_cached_key(|r| {
        std::cmp::Reverse((
            r.created.parse::<Timestamp>().unwrap_or(Timestamp::MIN),
            r.id.clone(),
        ))
    });
    Ok(mail)
}
#[derive(Clone, Debug)]
pub struct Messages(PathBuf);
impl Messages {
    /// # Errors
    /// Requires a Git checkout.
    pub fn open(root: &Path) -> Result<Self, Error> {
        Repository::common_dir(root).map(Self)
    }
    #[must_use]
    pub fn path(&self) -> PathBuf {
        self.0.join(crate::store_paths::ROOT).join("messages")
    }
    fn locked<T>(&self, f: impl FnOnce(&Path, Timestamp) -> Result<T, Error>) -> Result<T, Error> {
        let lock = fs::File::open(&self.0).map_err(|e| io(&self.0, e))?;
        lock.lock().map_err(|e| io(&self.0, e))?;
        directory(&self.0.join(crate::store_paths::ROOT))?;
        let dir = self.path();
        directory(&dir)?;
        f(&dir, Timestamp::now())
    }
    /// # Errors
    /// Refuses incomplete messages and failed writes.
    pub fn file(&self, draft: Draft) -> Result<Message, Error> {
        self.locked(|dir, now| create(dir, draft, now))
    }
    /// # Errors
    /// Reports directory failures directly and per-file failures alongside readable rows.
    pub fn list(&self) -> Result<Mailbox, Error> {
        self.locked(scan)
    }
    /// # Errors
    /// Refuses stale, expired, unauthorized or invalid changes.
    pub fn change(
        &self,
        row: &Message,
        action: Action,
        role: Option<Role>,
    ) -> Result<Message, Error> {
        self.locked(|dir, now| update(dir, row, action, role, now))
    }
}
