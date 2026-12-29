use super::{Action, Effect, Event, Kind, State, Step, step};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::io::{self, Error};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Asker {
    pub name: Option<String>,
    pub address: String,
}

#[derive(Debug)]
pub struct Draft {
    pub ticket: Option<String>,
    pub pull: Option<String>,
    pub title: String,
    pub kind: Kind,
    pub options: Vec<String>,
    pub recommendation: Option<String>,
    pub asked_by: Option<Asker>,
    pub ask: String,
    pub evidence: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub at: String,
    pub action: Action,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub always: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub by: Option<crate::Role>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub proposal: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "State", rename_all = "snake_case")]
enum Status {
    Absent,
    Open,
    SetAside,
    NeedsEvidence,
    Answered,
    Withdrawn,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Header {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull: Option<String>,
    pub title: String,
    pub kind: Kind,
    pub options: Vec<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub design_options: Option<super::DesignOptions>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub supersedes: Option<String>,
    pub recommendation: Option<String>,
    pub asked_by: Option<Asker>,
    #[serde(with = "Status")]
    pub status: State,
    pub created: String,
    pub answered: Option<String>,
    pub answer: Option<Action>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Question {
    #[serde(flatten)]
    pub header: Header,
    pub ask: String,
    pub evidence: Vec<String>,
    pub history: Vec<Entry>,
}

// An absent design field is fine. Explicit null must not make previously
// rejected metadata readable on a legacy confirmation.
fn present<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

impl Action {
    // A review is the owner's to finish or dismiss: an agent may add notes, nothing else.
    fn event(&self, role: Option<crate::Role>, kind: Kind) -> Event {
        let owner = role == Some(crate::Role::Owner);
        match self {
            Self::AddEvidence(_) => Event::AddEvidence,
            Self::Withdraw if owner || kind != Kind::Review => Event::Withdraw,
            _ if !owner => Event::AgentAnswer,
            Self::Withdraw => Event::Withdraw,
            Self::Accept | Self::Write(_) | Self::Pick(_) | Self::Review(_) => Event::Answer,
            Self::SetAside => Event::SetAside,
            Self::RequestEvidence => Event::RequestEvidence,
            Self::Reopen => Event::Reopen,
        }
    }
    fn validate(&self, h: &Header, notes: &[String], always: bool) -> io::Result<()> {
        if always
            && !(h.kind.allows_standing_answer() && matches!(self, Self::Write(_) | Self::Pick(_)))
        {
            return Err(Error::other("Always requires a text or choice answer"));
        }
        let valid = match self {
            Self::Accept => h.kind == Kind::Confirm,
            Self::Write(text) => h.kind != Kind::Review && !text.trim().is_empty(),
            Self::Review(verdict) => h.kind == Kind::Review && verdict.valid(notes),
            Self::Pick(items) => {
                (h.kind == Kind::Multi
                    || (matches!(h.kind, Kind::Choice | Kind::Design) && items.len() == 1))
                    && !items.is_empty()
                    && items.iter().all(|item| h.options.contains(item))
                    && unique(items)
            }
            Self::AddEvidence(items) => !items.is_empty() && items.iter().all(|s| evidence(s)),
            Self::SetAside | Self::RequestEvidence | Self::Reopen | Self::Withdraw => true,
        };
        if valid {
            Ok(())
        } else {
            Err(Error::other(
                "invalid response for question kind, options or evidence",
            ))
        }
    }
}
fn unique(items: &[String]) -> bool {
    items
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        == items.len()
}
fn evidence(s: &str) -> bool {
    if s.trim().is_empty() || s.contains(['\r', '\n']) {
        return false;
    }
    if let Some(url) = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
    {
        return !url.is_empty() && !url.starts_with('/') && !url.contains(char::is_whitespace);
    }
    local_evidence(s)
}
pub(crate) fn local_evidence(s: &str) -> bool {
    crate::valid_id(s)
        || (!s.contains("://")
            && std::path::Path::new(s)
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_))))
}
fn transition(state: State, event: Event) -> io::Result<Step> {
    use crate::consumer_contract::RefusalCode;
    step(state, event).map_err(|reason| match reason {
        super::Refused::OwnerOnly => RefusalCode::OwnerOnly.error(
            io::ErrorKind::Other,
            "only the owner may answer or reopen a question",
        ),
        super::Refused::InvalidTransition => RefusalCode::NotAllowed.error(
            io::ErrorKind::Other,
            format!("{event:?} refused: question is {}", state.as_str()),
        ),
    })
}
pub use crate::forge::pull_identity;

impl Question {
    pub(super) fn create(id: String, mut d: Draft) -> io::Result<Self> {
        if let Some(url) = &d.pull
            && !d.evidence.contains(url)
        {
            d.evidence.push(url.clone());
        }
        let initial = transition(State::Absent, Event::Create)?;
        Ok(Self {
            header: Header {
                id,
                ticket: d.ticket,
                pull: d.pull,
                title: d.title,
                kind: d.kind,
                options: d.options,
                design_options: None,
                supersedes: None,
                recommendation: d.recommendation,
                asked_by: d.asked_by,
                status: initial.to,
                created: jiff::Timestamp::now().to_string(),
                answered: None,
                answer: None,
            },
            ask: d.ask,
            evidence: d.evidence,
            history: Vec::new(),
        })
    }
    #[must_use]
    pub fn approves(&self, pull_request: &str, current: &str, merged: bool) -> bool {
        self.accepted_pull(pull_request)
            && self.history.last().is_some_and(|entry| {
                entry.action == Action::Accept
                    && entry.head.as_deref().map_or(merged, |head| {
                        crate::pull::valid_head(head) && head == current
                    })
            })
    }
    /// Whether the current answer is marked Always. Reopen clears the current answer.
    #[must_use]
    pub fn has_standing_answer(&self) -> bool {
        self.header.status == State::Answered
            && self.history.last().is_some_and(|entry| entry.always)
    }
    /// Historical acceptance for activity displays, not permission to merge.
    #[must_use]
    pub fn accepted_pull(&self, pull_request: &str) -> bool {
        self.header
            .status
            .accepted(self.header.kind, self.header.answer.as_ref())
            && self.evidence.iter().any(|item| item == pull_request)
    }
    /// Is this an unanswered confirmation for this exact evidence URL?
    #[must_use]
    pub fn open_confirmation(&self, url: &str) -> bool {
        self.header.kind == Kind::Confirm
            && matches!(self.header.status, State::Open | State::SetAside)
            && self.evidence.iter().any(|item| item == url)
    }
    /// Pull subjects are validated on read. Legacy ticket questions may name
    /// multiple pulls, so keep their conservative review guard.
    #[must_use]
    pub fn can_accept_pull(&self, url: &str) -> bool {
        self.open_confirmation(url)
            && match &self.header.pull {
                Some(subject) => subject == url,
                None => !self
                    .evidence
                    .iter()
                    .any(|item| item != url && crate::forge::mentions_pull(item)),
            }
    }
    pub(super) fn apply(&mut self, action: Action, role: Option<crate::Role>) -> io::Result<Step> {
        self.apply_with_scope(action, role, false)
    }
    pub(super) fn apply_with_scope(
        &mut self,
        action: Action,
        role: Option<crate::Role>,
        always: bool,
    ) -> io::Result<Step> {
        let next = transition(self.header.status, action.event(role, self.header.kind))?;
        let mut notes = self.evidence.clone();
        if let Action::AddEvidence(items) = &action {
            notes.extend_from_slice(items);
        }
        action.validate(&self.header, &notes, always)?;
        let at = jiff::Timestamp::now().to_string();
        for effect in next.effects {
            match effect {
                Effect::RecordAnswer => {
                    self.header.answer = Some(action.clone());
                    self.header.answered = Some(at.clone());
                }
                Effect::ClearAnswer => {
                    self.header.answer = None;
                    self.header.answered = None;
                }
                Effect::Publish | Effect::Notify => {} // Applied by the store after validation.
            }
        }
        if let Action::AddEvidence(items) = &action {
            self.evidence.extend_from_slice(items);
        }
        let design = self.header.kind == Kind::Design;
        let signed = design || self.header.kind == Kind::Review;
        let proposal = if design && next.effects.contains(&Effect::RecordAnswer) {
            Some(self.fingerprint(self.evidence.len())?)
        } else {
            None
        };
        self.history.push(Entry {
            at,
            by: if signed { role } else { None },
            proposal,
            action,
            always,
            remote_id: None,
            head: None,
        });
        self.header.status = next.to;
        Ok(next)
    }
    fn single_pull(&self) -> bool {
        let mut urls = self
            .evidence
            .iter()
            .filter(|item| pull_identity(item).is_some());
        urls.next()
            .is_some_and(|first| urls.all(|url| url == first))
    }
    pub(super) fn bind_head(&mut self, head: &str) -> io::Result<()> {
        let entry = self
            .history
            .last_mut()
            .ok_or_else(|| Error::other("missing acceptance"))?;
        entry.head = Some(head.into());
        self.validate()
    }
    // Replay on read: never expose stale approval metadata after a reopening.
    fn validate(&self) -> io::Result<()> {
        let h = &self.header;
        let valid_subject = match (&h.ticket, &h.pull) {
            (Some(id), None) => crate::valid_id(id),
            (None, Some(url)) => {
                h.kind == Kind::Confirm
                    && pull_identity(url).is_some()
                    && self.evidence.contains(url)
                    && !self
                        .evidence
                        .iter()
                        .any(|s| s != url && pull_identity(s).is_some())
            }
            _ => false,
        };
        if !valid_subject {
            return Err(Error::other(
                "expected a ticket or a confirm question for one GitHub pull request",
            ));
        }
        if h.title.trim().is_empty()
            || self.ask.trim().is_empty()
            || h.created.parse::<jiff::Timestamp>().is_err()
            || h.options.iter().any(|s| s.trim().is_empty())
            || !unique(&h.options)
            || !self.evidence.iter().all(|s| evidence(s))
        {
            return Err(Error::other("invalid question fields or evidence"));
        }
        self.validate_design()?;
        let mut state = transition(State::Absent, Event::Create)?.to;
        let mut added = Vec::new();
        for entry in &self.history {
            entry.at.parse::<jiff::Timestamp>().map_err(Error::other)?;
            entry.action.validate(h, &self.evidence, entry.always)?;
            if let Some(head) = &entry.head
                && (entry.action != Action::Accept || !crate::pull::valid_head(head))
            {
                return Err(Error::other("invalid pull approval head"));
            }
            if let Action::AddEvidence(items) = &entry.action {
                added.extend_from_slice(items);
            }
            let role = if matches!(h.kind, Kind::Design | Kind::Review) {
                entry.by
            } else {
                Some(crate::Role::Owner)
            };
            state = transition(state, entry.action.event(role, h.kind))?.to;
        }
        let answer = self.history.last().filter(|_| state == State::Answered);
        // Evidence can grow after a reopen. Only the live acceptance binds today's evidence.
        if answer.is_some_and(|entry| entry.head.is_some()) && !self.single_pull() {
            return Err(Error::other("ambiguous pull approval"));
        }
        if state != h.status
            || h.answer.as_ref() != answer.map(|e| &e.action)
            || h.answered.as_ref() != answer.map(|e| &e.at)
            || !self.evidence.ends_with(&added)
        {
            return Err(Error::other("question does not match history"));
        }
        Ok(())
    }
    // JSON is a YAML subset. One JSON value per bullet escapes newlines;
    // split from the right so even section headings in the ask are literal.
    pub(super) fn encode(&self) -> io::Result<String> {
        let mut text = format!(
            "---\n{}\n---\n\n{}\n\n## Evidence\n",
            serde_json::to_string_pretty(&self.header)?,
            self.ask
        );
        bullets(&mut text, &self.evidence)?;
        text.push_str("\n## History\n");
        bullets(&mut text, &self.history)?;
        Ok(text)
    }
    pub(super) fn decode(text: &str) -> io::Result<Self> {
        let malformed = || Error::other("malformed question Markdown");
        let (head, body) = text
            .strip_prefix("---\n")
            .and_then(|s| s.split_once("\n---\n\n"))
            .ok_or_else(malformed)?;
        let (body, history) = body.rsplit_once("\n## History\n").ok_or_else(malformed)?;
        let (ask, items) = body
            .rsplit_once("\n\n## Evidence\n")
            .ok_or_else(malformed)?;
        let q = Self {
            header: serde_json::from_str(head)?,
            ask: ask.into(),
            evidence: parse_list(items)?,
            history: parse_list(history)?,
        };
        q.validate()?;
        Ok(q)
    }
}
fn bullets<T: Serialize>(text: &mut String, items: &[T]) -> io::Result<()> {
    for item in items {
        text.push_str("- ");
        text.push_str(&serde_json::to_string(item)?);
        text.push('\n');
    }
    Ok(())
}
fn parse_list<T: DeserializeOwned>(text: &str) -> io::Result<Vec<T>> {
    text.lines()
        .map(|line| {
            let value = line
                .strip_prefix("- ")
                .ok_or_else(|| Error::other("invalid question list"))?;
            Ok(serde_json::from_str(value)?)
        })
        .collect()
}
