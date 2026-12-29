//! Durable owner requests and a read-through view of active owner holds.
mod delivery;
mod details;
use super::records::Records;
use super::{Repository, RepositoryError, Role, Status, directory, invalid, io, read};
use crate::pickup::retention::Event as HoldEvent;
use crate::question::delivery::DeliveryError;
pub use delivery::{Delivery, State as DeliveryState};
pub use details::{Context, Details, Instruction};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

docket_fsm::machine! {
    states { Open, Done, CannotDo, Withdrawn }
    events { Complete, Decline, Withdraw, NotOwner, NotAsker }
    effects { Publish, Notify }
    refusals { Closed, OwnerOnly, AskerOnly }
    transitions {
        Open + Complete => Done / [Publish, Notify];
        Open + Decline => CannotDo / [Publish, Notify];
        Open + Withdraw => Withdrawn / [Publish];
    }
    refuse {
        Done | CannotDo | Withdrawn + Complete => Closed;
        Done | CannotDo | Withdrawn + Decline => Closed;
        Done | CannotDo | Withdrawn + Withdraw => Closed;
        Open | Done | CannotDo | Withdrawn + NotOwner => OwnerOnly;
        Open | Done | CannotDo | Withdrawn + NotAsker => AskerOnly;
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "State", rename_all = "snake_case")]
enum StoredState {
    Open,
    Done,
    CannotDo,
    Withdrawn,
}

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OwnerStep {
    pub id: String,
    pub repo: String,
    pub ticket: Option<String>,
    pub instruction: String,
    pub then: String,
    pub copy: Option<String>,
    #[serde(default)]
    pub evidence: Vec<String>,
    pub result: Option<String>,
    pub asked_by: String,
    pub created: String,
    #[serde(with = "StoredState")]
    pub state: State,
    pub reason: Option<String>,
    pub resolved: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<Details>,
}

#[derive(Debug, Default)]
pub struct Extras {
    pub evidence: Vec<String>,
    pub details: Option<Details>,
}

#[derive(Debug, Clone, Copy)]
pub enum Action<'a> {
    Done(Option<&'a str>),
    CannotDo(&'a str),
    Withdraw(&'a str),
}
#[derive(Debug, Serialize)]
pub struct Receipt {
    #[serde(flatten)]
    pub record: OwnerStep,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivered: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

fn line(text: &str) -> bool {
    !text.trim().is_empty() && !text.contains(char::is_control)
}
impl OwnerStep {
    fn validate(&self, root: &Path, prefix: &str) -> Result<(), RepositoryError> {
        if let Some(details) = &self.details {
            details
                .validate(self.copy.as_deref())
                .map_err(|e| invalid(root, e))?;
        }
        if !self
            .evidence
            .iter()
            .all(|s| line(s) && crate::question::local_evidence(s))
        {
            return Err(invalid(
                root,
                "expected a repository-relative evidence path or ticket ID",
            ));
        }
        if let Some(text) = &self.result
            && (self.state != State::Done
                || text.trim().is_empty()
                || text
                    .chars()
                    .any(|c| c.is_control() && !matches!(c, '\n' | '\t')))
        {
            return Err(invalid(root, "only Done accepts a nonempty text result"));
        }
        let valid = self.repo == prefix
            && self.id.starts_with(&format!("{prefix}-s-"))
            && self
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'))
            && [&self.instruction, &self.then, &self.asked_by]
                .into_iter()
                .all(|s| line(s))
            && self.copy.as_deref().is_none_or(line)
            && self.reason.as_deref().is_none_or(line)
            && self.ticket.as_deref().is_none_or(crate::valid_id)
            && (self.state == State::CannotDo) == self.reason.is_some()
            && (self.state != State::Open) == self.resolved.is_some()
            && std::iter::once(&self.created)
                .chain(&self.resolved)
                .all(|s| s.parse::<jiff::Timestamp>().is_ok());
        if !valid
            || (self.state == State::Open && self.id.starts_with(&format!("{prefix}-s-hold-")))
        {
            return Err(invalid(
                root,
                "invalid step: use nonempty single lines and supply a reason only for cannot-do",
            ));
        }
        Ok(())
    }
    fn path(&self, dir: &Path) -> PathBuf {
        dir.join(format!("{}.json", self.id))
    }
    fn publish(&self, dir: &Path, previous: Option<(&Self, &Path)>) -> Result<(), RepositoryError> {
        self.validate(dir, &self.repo)?;
        directory(dir)?;
        fs::create_dir_all(dir).map_err(|e| io(dir, e))?;
        let path = self.path(dir);
        let text = serde_json::to_string_pretty(self).map_err(|e| invalid(&path, e.to_string()))?;
        Repository::publish(
            &path,
            &format!("{text}\n"),
            previous.is_some_and(|(_, source)| source == path),
            "read-only step",
            || {
                if let Some((old, source)) = previous
                    && &decode(source, &self.repo)? != old
                {
                    return Err(invalid(&path, "step changed"));
                }
                Ok(())
            },
        )
    }
}
fn decode(path: &Path, prefix: &str) -> Result<OwnerStep, RepositoryError> {
    parse(path, prefix, &read(path)?)
}
pub(super) fn parse(path: &Path, prefix: &str, text: &str) -> Result<OwnerStep, RepositoryError> {
    let record: OwnerStep = serde_json::from_str(text).map_err(|e| invalid(path, e.to_string()))?;
    record.validate(path, prefix)?;
    if path.file_stem() != Some(record.id.as_ref()) {
        return Err(invalid(path, "step id does not match file"));
    }
    Ok(record)
}

/// A published outcome with an optional result, never the private decline reason.
#[derive(Debug)]
pub struct Notice {
    root: PathBuf,
    previous: Option<Delivery>,
    ticket: Option<String>,
    id: String,
    state: State,
    result: Option<String>,
}
impl Notice {
    /// Recheck configured repository scope and destination on every attempt.
    /// # Errors
    /// Only a proven refusal is retryable. Never repeat an ambiguous paste.
    pub fn attempt(&self) -> Result<(), DeliveryError> {
        self.attempt_recorded()
            .map_err(|e| DeliveryError::Uncertain(e.to_string()))?
            .1
    }

    /// # Errors
    /// The outer error means no reliable receipt; never retry it. The inner
    /// result describes the paste and is paired with its exact saved receipt.
    pub fn attempt_recorded(
        &self,
    ) -> Result<(Delivery, Result<(), DeliveryError>), RepositoryError> {
        let Ok(config) = crate::coordinator::Config::read() else {
            let error = || DeliveryError::Invalid("cannot read coordinator config".into());
            return self.dispatch(Err(error()), |_| Err(error()));
        };
        let routes = config.notices(&self.root, &crate::herdr::snapshot());
        let route = routes.ticket(self.ticket.as_deref());
        let address = route
            .address()
            .ok_or_else(|| DeliveryError::Invalid(route.to_string()));
        self.dispatch(address, |target| {
            crate::question::delivery::owner_step(
                target,
                &self.id,
                self.state,
                self.result.as_deref(),
                route.notice_suffix(),
            )
        })
    }
}

#[derive(Debug)]
pub struct StepDisplay {
    pub steps: Vec<OwnerStep>,
    /// File identities only. No state or ticket is inferred from unreadable contents.
    pub unreadable: Vec<String>,
}

#[derive(Debug)]
pub struct Steps {
    // document_root redirects linked readers to main; retain the caller for writes.
    checkout: PathBuf,
    root: PathBuf,
    prefix: String,
}
impl Steps {
    /// Non-recursive watches must cover both directories in the main checkout.
    #[must_use]
    pub fn watch_paths(main: &Path) -> [PathBuf; 2] {
        Records::Steps.dirs(main)
    }

    #[must_use]
    pub fn may_have_records(main: &Path) -> bool {
        Self::watch_paths(main).iter().any(|dir| {
            !matches!(dir.symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
        })
    }
    /// # Errors
    /// Requires a docket checkout with a ticket prefix.
    pub fn open(cwd: &Path) -> Result<Self, RepositoryError> {
        let root = crate::config::document_root(cwd, None)?;
        let prefix = Repository::load(&root)?
            .prefix()
            .ok_or_else(|| invalid(&root, "missing prefix"))?
            .to_owned();
        Ok(Self {
            checkout: cwd.into(),
            root,
            prefix,
        })
    }
    /// # Errors
    /// Rejects closed or unknown tickets, invalid fields and publication failures.
    pub fn create(
        &self,
        ticket: Option<&str>,
        instruction: &str,
        then: &str,
        copy: Option<&str>,
        asker: &str,
    ) -> Result<OwnerStep, RepositoryError> {
        self.create_with_evidence(ticket, instruction, then, copy, asker, vec![])
    }
    /// # Errors
    /// As for `create`, also rejects non-local evidence.
    pub fn create_with_evidence(
        &self,
        ticket: Option<&str>,
        instruction: &str,
        then: &str,
        copy: Option<&str>,
        asker: &str,
        evidence: Vec<String>,
    ) -> Result<OwnerStep, RepositoryError> {
        self.create_with_details(
            ticket,
            instruction,
            then,
            copy,
            asker,
            Extras {
                evidence,
                details: None,
            },
        )
    }
    /// # Errors
    /// Rejects malformed instructions, hidden update preconditions, invalid image origins
    /// and publication failures.
    pub fn create_with_details(
        &self,
        ticket: Option<&str>,
        instruction: &str,
        then: &str,
        copy: Option<&str>,
        asker: &str,
        extras: Extras,
    ) -> Result<OwnerStep, RepositoryError> {
        Repository::with_write_lock(&self.root, || {
            self.create_locked(ticket, instruction, then, copy, asker, extras)
        })
    }
    /// `create_with_details` for a caller that already holds the checkout write lock.
    /// # Errors
    /// The same refusals as `create_with_details`.
    pub(crate) fn create_locked(
        &self,
        ticket: Option<&str>,
        instruction: &str,
        then: &str,
        copy: Option<&str>,
        asker: &str,
        extras: Extras,
    ) -> Result<OwnerStep, RepositoryError> {
        details::label(instruction, "INSTRUCTION").map_err(|e| invalid(&self.root, e))?;
        if let Some(details) = &extras.details {
            details.validate(copy).map_err(|e| invalid(&self.root, e))?;
            details.check_origin(&self.root)?;
        }
        if copy.is_none()
            && extras.details.as_ref().is_none_or(|d| d.actions.is_empty())
            && details::opens_with_update_precondition(instruction)
        {
            return Err(invalid(
                &self.root,
                "This step asks the owner to update something first. Give that as its own --action with --run (another machine) or --copy (this machine), or say in the instruction that nothing needs updating.",
            ));
        }
        Repository::with_common_store_lock(&self.root, |store| {
            let repo = Repository::load_snapshot(&self.root, None, Some(store))?;
            if let Some(id) = ticket
                && repo.get(id).is_none_or(|t| t.status() == Status::Closed)
            {
                return Err(invalid(&self.root, "expected an open ticket"));
            }
            let random = getrandom::u64().map_err(|e| invalid(&self.root, e.to_string()))?;
            let record = OwnerStep {
                id: format!("{}-s-{random:016x}", self.prefix),
                repo: self.prefix.clone(),
                ticket: ticket.map(str::to_owned),
                instruction: instruction.into(),
                then: then.into(),
                copy: copy.map(str::to_owned),
                evidence: extras.evidence,
                details: extras.details,
                result: None,
                asked_by: asker.into(),
                created: jiff::Timestamp::now().to_string(),
                state: State::Open,
                reason: None,
                resolved: None,
                remote_id: None,
            };
            let source = Records::Steps.source(&self.root, &record.id)?;
            if source.try_exists().map_err(|e| io(&source, e))? {
                return Err(invalid(&source, "step already exists"));
            }
            record.publish(&store.join(crate::store_paths::STEPS), None)?;
            Ok(record)
        })
    }
    /// File the step unless the ticket already has an open one with the same
    /// instruction, all under the checkout write lock. A new ask also releases
    /// the ticket's owner hold.
    /// # Errors
    /// The refusals of `create_with_details` or store failures.
    pub fn file_or_reuse(
        &self,
        reuse: crate::ask::Reuse<'_>,
        instruction: &str,
        then: &str,
        copy: Option<&str>,
        asker: &str,
        extras: Extras,
    ) -> Result<crate::ask::Outcome<OwnerStep>, RepositoryError> {
        use crate::ask::{Decision, Existing, Outcome, Wanted, decide};
        let crate::ask::Reuse { ticket, scope } = reuse;
        Repository::with_write_lock_waiting(&self.root, || {
            let waits_on = Repository::load(&self.root)?
                .hold_waits_on(ticket)
                .map(str::to_owned);
            let rows = self.list()?;
            let questions = crate::question::Questions::open(&self.root)?.list()?;
            let decision = decide(
                ticket,
                waits_on.as_deref(),
                &rows,
                &questions,
                &Wanted::Step { instruction },
                scope,
            );
            match decision {
                Decision::Pull(url) => Ok(Outcome::Pull(url)),
                Decision::Conflict { kind, id } => Ok(Outcome::Conflict { kind, id }),
                Decision::Refused(reason) => Ok(Outcome::Refused(reason)),
                Decision::Reuse { existing, release } => {
                    let Existing::Step(id) = existing else {
                        return Err(invalid(&self.root, "matched a question for a step"));
                    };
                    let found = rows.into_iter().find(|s| s.id == id);
                    if release {
                        Repository::release_locked(&self.root, ticket)?;
                    }
                    found
                        .map(Outcome::Reused)
                        .ok_or_else(|| invalid(&self.root, "matched step vanished"))
                }
                Decision::File { release } => {
                    let step =
                        self.create_locked(Some(ticket), instruction, then, copy, asker, extras)?;
                    if release {
                        Repository::release_locked(&self.root, ticket)?;
                    }
                    Ok(Outcome::Filed(step))
                }
            }
        })
    }
    fn read_stored(&self, id: &str) -> Result<OwnerStep, RepositoryError> {
        decode(&Records::Steps.source(&self.root, id)?, &self.prefix)
    }

    fn hold_steps(
        &self,
        repo: &Repository,
        include: impl Fn(&str) -> bool,
    ) -> Result<Vec<OwnerStep>, RepositoryError> {
        let mut rows = Vec::new();
        for (ticket, hold) in &repo.holds.records {
            if hold.waits_on != "owner"
                || repo.go_source(ticket).is_none()
                || !repo.holds.approvals.contains(&hold.approved_at)
            {
                continue;
            }
            let stamp = hold
                .at
                .parse::<jiff::Timestamp>()
                .map_err(|e| invalid(&self.root, e.to_string()))?
                .as_nanosecond();
            let id = format!("{}-s-hold-{ticket}-{stamp}", self.prefix);
            if !include(&id) {
                continue;
            }
            rows.push(OwnerStep {
                id,
                repo: self.prefix.clone(),
                ticket: Some(ticket.clone()),
                instruction: hold.reason.clone(),
                then: format!("Resume {ticket}"),
                copy: None,
                evidence: vec![],
                details: None,
                result: None,
                asked_by: hold.by.clone(),
                created: hold.at.clone(),
                state: State::Open,
                reason: None,
                resolved: None,
                remote_id: None,
            });
        }
        Ok(rows)
    }

    pub(super) fn records(&self, repo: &Repository) -> Result<Vec<OwnerStep>, RepositoryError> {
        let ids = Records::Steps.joined(&self.root)?;
        let mut rows = ids
            .iter()
            .map(|id| self.read_stored(id))
            .collect::<Result<Vec<_>, _>>()?;
        rows.extend(self.hold_steps(repo, |id| !ids.contains(id))?);
        sort_steps(&mut rows);
        Ok(rows)
    }
    /// # Errors
    /// Returns unreadable or invalid records rather than silently dropping requests.
    pub fn list(&self) -> Result<Vec<OwnerStep>, RepositoryError> {
        self.records(&Repository::load(&self.root)?)
    }

    /// Retain a warning for each unreadable file. Use `list` when completeness matters.
    /// # Errors
    /// Returns errors that prevent enumerating records or reading the repository.
    pub fn read_for_display(&self) -> Result<StepDisplay, RepositoryError> {
        let repo = Repository::load(&self.root)?;
        self.read_display(Some(&repo))
    }

    /// Read stored steps for preview. The preview reads legacy holds separately.
    /// # Errors
    /// Returns repository discovery and record enumeration errors.
    pub fn read_for_column_preview(repo: &Repository) -> Result<StepDisplay, RepositoryError> {
        let store = Self {
            checkout: repo.root.clone(),
            root: Repository::main_checkout(&repo.root)?,
            prefix: repo
                .prefix()
                .ok_or_else(|| invalid(&repo.root, "missing prefix"))?
                .to_owned(),
        };
        store.read_display(None)
    }

    fn read_display(&self, repo: Option<&Repository>) -> Result<StepDisplay, RepositoryError> {
        let ids = Records::Steps.joined(&self.root)?;
        let mut display = StepDisplay {
            steps: repo
                .map(|repo| self.hold_steps(repo, |id| !ids.contains(id)))
                .transpose()?
                .unwrap_or_default(),
            unreadable: Vec::new(),
        };
        for id in ids {
            match self.read_stored(&id) {
                Ok(step) => display.steps.push(step),
                Err(_) => display.unreadable.push(id),
            }
        }
        sort_steps(&mut display.steps);
        Ok(display)
    }

    fn record(&self, repo: &Repository, id: &str) -> Result<OwnerStep, RepositoryError> {
        let stored_ids = Records::Steps.joined(&self.root)?;
        if let Some(stored_id) = stored_ids.get(id) {
            return self.read_stored(stored_id);
        }
        self.hold_steps(repo, |candidate| candidate == id)?
            .into_iter()
            .next()
            .ok_or_else(|| invalid(&self.root, "unknown step"))
    }

    /// Read one step, including an active hold step without a saved outcome.
    /// # Errors
    /// Refuses missing or unreadable steps and store enumeration failures.
    pub fn show(&self, id: &str) -> Result<OwnerStep, RepositoryError> {
        self.record(&Repository::load(&self.root)?, id)
    }
    /// # Errors
    /// Rejects unauthorized, stale or repeated transitions. Delivery follows publication.
    pub fn change(
        &self,
        id: &str,
        action: Action<'_>,
        role: Option<Role>,
    ) -> Result<Receipt, RepositoryError> {
        let (record, notice) = self.publish(id, action, role, None, |_| Ok(()))?;
        let result = notice.map(|n| n.attempt());
        Ok(Receipt {
            record,
            delivered: result.as_ref().map(Result::is_ok),
            warning: result.and_then(Result::err).map(DeliveryError::reason),
        })
    }
    /// Publish the exact row reviewed in the window. Delivery runs after the write lock drops.
    /// # Errors
    /// Refuses stale rows, invalid transitions and publication failures.
    pub fn respond(
        &self,
        reviewed: &OwnerStep,
        action: Action<'_>,
        role: Role,
    ) -> Result<(OwnerStep, Option<Notice>), RepositoryError> {
        self.publish(&reviewed.id, action, Some(role), Some(reviewed), |_| Ok(()))
    }
    // The outcome file precedes removal of a matching hold. A crash between
    // those writes cannot be confirmed from the file alone.
    pub(crate) fn remote_outcome(&self, id: &str) -> Result<Option<OwnerStep>, RepositoryError> {
        let repo = Repository::load(&self.root)?;
        Ok(self.records(&repo)?.into_iter().find(|row| {
            row.id == id
                && !row.ticket.as_ref().is_some_and(|ticket| {
                    id.starts_with(&format!("{}-s-hold-", self.prefix))
                        && (repo.unreadable_hold(ticket)
                            || repo
                                .holds
                                .records
                                .get(ticket)
                                .is_some_and(|hold| hold.at == row.created))
                })
        }))
    }
    pub(crate) fn remote_respond(
        &self,
        reviewed: &OwnerStep,
        action: Action<'_>,
        id: &str,
        reserve: impl FnOnce(&OwnerStep) -> std::io::Result<()>,
    ) -> Result<(OwnerStep, Option<Notice>), RepositoryError> {
        self.publish(
            &reviewed.id,
            action,
            Some(Role::Owner),
            Some(reviewed),
            |record| {
                record.remote_id = Some(id.into());
                record.validate(&self.root, &self.prefix)?;
                reserve(record).map_err(|e| io(&self.root, e))
            },
        )
    }
    fn publish(
        &self,
        id: &str,
        action: Action<'_>,
        role: Option<Role>,
        reviewed: Option<&OwnerStep>,
        before_publish: impl FnOnce(&mut OwnerStep) -> Result<(), RepositoryError>,
    ) -> Result<(OwnerStep, Option<Notice>), RepositoryError> {
        let (record, notify) = Repository::with_store(&self.root, |store| {
            let repo = Repository::load_snapshot(&self.root, None, Some(store))?;
            let old = self.record(&repo, id)?;
            if reviewed.is_some_and(|seen| seen != &old) {
                return Err(invalid(&self.root, "step changed; review it again"));
            }
            let event = match action {
                Action::Withdraw(who) if who == old.asked_by => Event::Withdraw,
                Action::Withdraw(_) => Event::NotAsker,
                _ if role != Some(Role::Owner) => Event::NotOwner,
                Action::Done(_) => Event::Complete,
                Action::CannotDo(_) => Event::Decline,
            };
            let next = step(old.state, event).map_err(|e| {
                invalid(
                    &self.root,
                    match e {
                        Refused::Closed => "step already closed",
                        Refused::OwnerOnly => "only the owner may respond (requires --owner)",
                        Refused::AskerOnly => "only the asker may withdraw",
                    },
                )
            })?;
            let mut record = old.clone();
            record.state = next.to;
            record.resolved = Some(jiff::Timestamp::now().to_string());
            if let Action::Done(Some(text)) = action {
                record.result = Some(text.replace("\r\n", "\n"));
            }
            if let Action::CannotDo(reason) = action {
                record.reason = Some(reason.into());
            }
            let dir = store.join(crate::store_paths::STEPS);
            if next.effects.contains(&Effect::Publish) {
                let legacy = id.starts_with(&format!("{}-s-hold-", self.prefix));
                if legacy && !Repository::is_main_checkout(&self.checkout)? {
                    return Err(invalid(
                        &self.checkout,
                        "resolve a hold step in the main checkout",
                    ));
                }
                let source = Records::Steps.source(&self.root, id)?;
                before_publish(&mut record)?;
                record.publish(&dir, (!legacy).then_some((&old, &source)))?;
                if legacy && let Some(ticket) = &old.ticket {
                    let end = match record.state {
                        State::Done | State::CannotDo => HoldEvent::OwnerResolved,
                        State::Withdrawn => HoldEvent::Release,
                        State::Open => HoldEvent::Keep,
                    };
                    Repository::retire_hold(store, ticket, end)?;
                }
            }
            Ok((record, next.effects.contains(&Effect::Notify)))
        })?;
        let notice = notify.then(|| self.notice(&record, None));
        Ok((record, notice))
    }
}

fn sort_steps(rows: &mut [OwnerStep]) {
    rows.sort_by(|a, b| (&a.created, &a.id).cmp(&(&b.created, &b.id)));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_step_bytes_round_trip() {
        let old = r#"{"id":"app-s-123","repo":"app","ticket":null,"instruction":"1. List files 2. Count files","then":"Publish","copy":"ls","evidence":[],"result":null,"asked_by":"t8","created":"2026-01-01T00:00:00Z","state":"open","reason":null,"resolved":null}"#;
        let step = parse(Path::new("app-s-123.json"), "app", old).unwrap();
        assert_eq!(serde_json::to_vec(&step).unwrap(), old.as_bytes());
    }
    fn scratch_store() -> (tempfile::TempDir, Steps) {
        use std::io::Write;
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir(root.join("tickets")).unwrap();
        writeln!(
            fs::File::create_new(root.join("docket.toml")).unwrap(),
            "prefix='app'"
        )
        .unwrap();
        assert!(
            std::process::Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        let store = Steps::open(root).unwrap();
        (temp, store)
    }

    #[test]
    fn creation_refuses_a_hidden_update_precondition() {
        let (_temp, store) = scratch_store();
        let instruction = "On work_mac with docket updated, look at the top bar: repo requests are one menu button and no label is cut off.";
        let create = |instruction, copy, details| {
            store.create_with_details(
                None,
                instruction,
                "Publish",
                copy,
                "t7",
                Extras {
                    details,
                    ..Extras::default()
                },
            )
        };
        create(
            "Open Filters and choose Saved. You should see your last search.",
            None,
            None,
        )
        .unwrap();
        let machine = Details {
            machine: Some("work_mac".into()),
            ..Details::default()
        };
        create(
            instruction,
            None,
            Some(Details {
                actions: vec![Instruction {
                    action: "Update docket on work_mac".into(),
                    run: Some("scripts/mac/install.sh".into()),
                    expect: "docket --version shows the new revision".into(),
                    ..Instruction::default()
                }],
                ..machine.clone()
            }),
        )
        .unwrap();
        create(
            "After installing docket, check the top bar.",
            Some("cargo install docket"),
            None,
        )
        .unwrap();
        create(
            "Open the top bar. After installing docket, check it again.",
            None,
            None,
        )
        .unwrap();
        create(
            "With the updated window open, check the top bar.",
            None,
            None,
        )
        .unwrap();

        for blocked in [
            instruction,
            "After installing docket, check the top bar.",
            "Once you update docket, check the top bar.",
            "With docket upgraded, check the top bar.",
        ] {
            let error = create(blocked, None, Some(machine.clone())).unwrap_err();
            assert!(matches!(
                error,
                RepositoryError::Invalid { reason, .. }
                    if reason == "This step asks the owner to update something first. Give that as its own --action with --run (another machine) or --copy (this machine), or say in the instruction that nothing needs updating."
            ));
        }
        assert_eq!(store.list().unwrap().len(), 5);
    }

    #[test]
    fn legacy_step_with_update_precondition_can_still_be_withdrawn() {
        use std::io::Write;
        let (temp, store) = scratch_store();
        let dir = temp.path().join(".git/docket/steps");
        fs::create_dir_all(&dir).unwrap();
        let id = "app-s-123";
        let old = br#"{"id":"app-s-123","repo":"app","ticket":null,"instruction":"With docket updated, check the top bar","then":"Publish","copy":null,"evidence":[],"result":null,"asked_by":"t8","created":"2026-01-01T00:00:00Z","state":"open","reason":null,"resolved":null}"#;
        fs::File::create_new(dir.join(format!("{id}.json")))
            .unwrap()
            .write_all(old)
            .unwrap();
        assert_eq!(store.show(id).unwrap().state, State::Open);
        let receipt = store.change(id, Action::Withdraw("t8"), None).unwrap();
        assert_eq!(receipt.record.state, State::Withdrawn);
    }

    #[test]
    fn refuses_symlinks_and_stale_or_unauthorized_changes() {
        let (temp, store) = scratch_store();
        let root = temp.path();
        let create = || store.create(None, "Check drive", "Run backup", None, "t7");
        let id = create().unwrap().id;
        assert!(store.change(&id, Action::Done(None), None).is_err());
        assert!(store.change(&id, Action::Withdraw("t8"), None).is_err());
        assert!(
            store
                .change(&id, Action::CannotDo(""), Some(Role::Owner))
                .is_err()
        );
        assert_eq!(store.list().unwrap()[0].state, State::Open);
        store.change(&id, Action::Withdraw("t7"), None).unwrap();
        assert!(
            store
                .change(&id, Action::Done(None), Some(Role::Owner))
                .is_err()
        );
        let steps = root.join(".git/docket/steps");
        fs::rename(&steps, root.join("other")).unwrap();
        std::os::unix::fs::symlink(root.join("other"), steps).unwrap();
        assert!(create().is_err());
        assert!(store.list().is_err());
    }
    #[test]
    fn only_owner_outcomes_notify_once() {
        assert_eq!(TABLE.len(), 8);
        for event in [Event::Complete, Event::Decline, Event::Withdraw] {
            let result = step(State::Open, event).unwrap();
            assert_eq!(
                result.effects.contains(&Effect::Notify),
                event != Event::Withdraw
            );
            for again in [Event::Complete, Event::Decline, Event::Withdraw] {
                assert_eq!(step(result.to, again), Err(Refused::Closed));
            }
        }
        assert_eq!(step(State::Open, Event::NotOwner), Err(Refused::OwnerOnly));
        assert_eq!(step(State::Open, Event::NotAsker), Err(Refused::AskerOnly));
    }
}
