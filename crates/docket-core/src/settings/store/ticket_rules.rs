//! Ticket records share the existing guarded settings folder. Agents can add stricter bounds
//! through the checked write path, but cannot edit the files or erase an existing bound.
use super::{Effective, Error, Store, read_json, write_json};
use crate::{
    Repository,
    rules::{
        Settings,
        exception::{Actor, Choice, Exception, Field},
    },
    settings::{Direction, format::FORMAT},
};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TicketRules(Vec<Exception>);

impl TicketRules {
    #[must_use]
    pub fn entries(&self) -> &[Exception] {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleChange {
    Set(Choice),
    Clear(Field),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RulePreview {
    pub ticket: String,
    pub field: Field,
    pub project_value: Choice,
    pub before: Choice,
    pub after: Choice,
    pub direction: Direction,
    pub by: Actor,
    #[serde(skip)]
    project: String,
    #[serde(skip)]
    change: RuleChange,
    #[serde(skip)]
    base: TicketRules,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    format: u32,
    project: String,
    ticket: String,
    rules: TicketRules,
}

fn invalid(message: &str) -> Error {
    Error::Invalid(message.to_owned())
}

impl Store {
    /// The guarded settings store for a checkout, only when it follows settings.
    #[must_use]
    pub fn following(checkout: &Path) -> Option<Self> {
        let Ok(main) = Repository::main_checkout(checkout) else {
            return None;
        };
        let project = crate::config::project_merge_settings(&main)?;
        let Ok(store) = Self::open(&project.key) else {
            return None;
        };
        if !store.follows() {
            return None;
        }
        Some(if let Some(dir) = docket_platform::registry_dir() {
            store.for_checkout(&main, &dir)
        } else {
            store
        })
    }

    fn ticket_rules_path(&self, ticket: &str) -> Result<PathBuf, Error> {
        if !crate::ticket::valid_id(ticket) {
            return Err(invalid("Not a ticket ID."));
        }
        Ok(self.dir.join("ticket-rules").join(format!("{ticket}.json")))
    }

    /// Read the ticket's exceptions. An unreadable or invalid record is not an empty record.
    /// # Errors
    /// Invalid ticket name, unknown format, or unreadable file.
    pub fn ticket_rules(&self, ticket: &str) -> Result<TicketRules, Error> {
        let path = self.ticket_rules_path(ticket)?;
        let Some(file) = read_json::<File>(&path)? else {
            return Ok(TicketRules::default());
        };
        let entries = file.rules.entries();
        if file.format != FORMAT
            || file.project != self.project
            || file.ticket != ticket
            || Field::ALL
                .into_iter()
                .any(|field| entries.iter().filter(|e| e.choice.field() == field).count() > 1)
            || entries
                .iter()
                .any(|e| e.direction == Direction::Looser && e.by != Actor::Owner)
        {
            return Err(Error::Unreadable("invalid ticket rules record".to_owned()));
        }
        Ok(file.rules)
    }

    /// Preview a ticket rule change without writing it.
    /// # Errors
    /// Refuses an unavailable setting or a change the actor cannot make.
    pub fn preview_ticket_rule(
        &self,
        ticket: &str,
        change: RuleChange,
        by: Actor,
        now: Timestamp,
    ) -> Result<RulePreview, Error> {
        if !self.follows() {
            return Err(invalid("This project does not follow project settings."));
        }
        let Some(Effective::Current(values)) = self.effective(now) else {
            return Err(Error::Unreadable(
                "ticket rules cannot be changed".to_owned(),
            ));
        };
        let project = values.settings();
        let base = self.ticket_rules(ticket)?;
        preview(self, ticket, project, base, change, by)
    }

    /// Save exactly the previewed change. A competing edit invalidates the preview.
    /// # Errors
    /// Stale preview, role refusal, or write failure.
    pub fn save_ticket_rule(
        &self,
        preview: &RulePreview,
        now: Timestamp,
    ) -> Result<TicketRules, Error> {
        let path = self.ticket_rules_path(&preview.ticket)?;
        let dir = path
            .parent()
            .ok_or_else(|| invalid("Ticket rules need a folder."))?;
        fs::create_dir_all(dir)?;
        let lock = fs::File::open(dir)?;
        lock.lock()?;
        let current = self.preview_ticket_rule(&preview.ticket, preview.change, preview.by, now)?;
        if &current != preview {
            return Err(invalid(
                "These ticket rules changed. Review the change again.",
            ));
        }
        let mut rules = current.base;
        rules.0.retain(|e| e.choice.field() != preview.field);
        if let RuleChange::Set(choice) = preview.change {
            let direction = if choice.rank() > preview.project_value.rank() {
                Direction::Stricter
            } else {
                Direction::Looser
            };
            rules.0.push(Exception {
                choice,
                direction,
                by: preview.by,
            });
        }
        rules.0.sort_by_key(|e| e.choice.field());
        let file = File {
            format: FORMAT,
            project: self.project.clone(),
            ticket: preview.ticket.clone(),
            rules,
        };
        write_json(&path, &file, true)?;
        Ok(file.rules)
    }
}

fn preview(
    store: &Store,
    ticket: &str,
    project: Settings,
    base: TicketRules,
    change: RuleChange,
    by: Actor,
) -> Result<RulePreview, Error> {
    let field = match change {
        RuleChange::Set(choice) => choice.field(),
        RuleChange::Clear(field) => field,
    };
    let old = base.entries().iter().find(|e| e.choice.field() == field);
    let project_value = field.value(project);
    let before = field.value(crate::rules::exception::effective(project, base.entries()));
    let after = match change {
        RuleChange::Set(choice) if choice == project_value => {
            return Err(invalid("Choose a different rule or use the project rule."));
        }
        RuleChange::Set(choice) => choice,
        RuleChange::Clear(_) if old.is_none() => {
            return Err(invalid("This ticket already uses the project rule."));
        }
        RuleChange::Clear(_) => project_value,
    };
    if by == Actor::Agent
        && (matches!(change, RuleChange::Clear(_))
            || after.rank() < project_value.rank()
            || after.rank() < before.rank())
    {
        return Err(invalid("Only the owner can make this rule looser."));
    }
    let direction = if after.rank() < before.rank() {
        Direction::Looser
    } else {
        Direction::Stricter
    };
    Ok(RulePreview {
        ticket: ticket.to_owned(),
        field,
        project_value,
        before,
        after,
        direction,
        by,
        project: store.project.clone(),
        change,
        base,
    })
}

#[cfg(test)]
mod tests;
