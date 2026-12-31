//! Read the old common-directory format once, without retiring or editing it.
use super::{Repository, RepositoryError, directory, invalid, io, read, valid_id};
use crate::legacy_hold::{Hold, HoldKind, Recheck};
use std::{fs, path::Path};

fn line(text: &str) -> bool {
    !text.trim().is_empty() && !text.contains(char::is_control)
}

impl Hold {
    fn valid(&self, id: &str) -> bool {
        let Some(target) = HoldKind::parse(&self.waits_on) else {
            return false;
        };
        let recheck_ok = match target {
            HoldKind::Until(at) => self.recheck.as_ref().is_some_and(|r| {
                r.command.is_none() && r.reset_at.as_deref() == Some(at.to_string().as_str())
            }),
            HoldKind::Condition(_) => self.recheck.as_ref().is_some_and(Recheck::valid),
            HoldKind::Owner
            | HoldKind::Instruction
            | HoldKind::Rescope
            | HoldKind::Ticket
            | HoldKind::Ask
            | HoldKind::Pull
            | HoldKind::Machine(_)
            | HoldKind::ParkedRepo(_) => self.recheck.is_none(),
        };
        self.ask_text.is_none()
            && self.owner.is_none()
            && self.clearable.is_none()
            && recheck_ok
            && line(&self.reason)
            && line(&self.by)
            && self.waits_on != id
            && [&self.at, &self.approved_at]
                .iter()
                .all(|s| s.ends_with('Z') && s.parse::<jiff::Timestamp>().is_ok())
    }
}

// Old clients stored a rescope fallback for machine waits. The metadata only
// belongs to this record when its timestamp matches exactly.
#[derive(serde::Deserialize)]
struct MachineWait {
    at: String,
    name: String,
}

fn read_hold(path: &Path, id: &str) -> Result<Hold, RepositoryError> {
    let hold: Hold =
        serde_json::from_str(&read(path)?).map_err(|e| invalid(path, e.to_string()))?;
    if !hold.valid(id) {
        return Err(invalid(path, "invalid hold"));
    }
    Ok(hold)
}

impl Repository {
    pub(super) fn read_holds(&mut self, dir: &Path) -> Result<(), RepositoryError> {
        if !directory(dir)? {
            return Ok(());
        }
        let machines = dir
            .parent()
            .map(|store| store.join("hold-machine"))
            .filter(|path| matches!(directory(path), Ok(true)));
        for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
            let path = entry.map_err(|e| io(dir, e))?.path();
            let id = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if id.starts_with(".tmp") {
                continue;
            }
            if !valid_id(id) {
                return Err(invalid(&path, "invalid hold ticket id"));
            }
            let Ok(mut hold) = read_hold(&path, id) else {
                continue;
            };
            if hold.waits_on == "rescope"
                && let Some(machines) = &machines
                && let Ok(text) = read(&machines.join(id))
                && let Ok(wait) = serde_json::from_str::<MachineWait>(&text)
                && wait.at == hold.at
                && crate::herdr::valid_machine_name(&wait.name)
            {
                hold.waits_on = format!("machine:{}", wait.name);
            }
            self.holds.records.insert(id.to_owned(), hold);
        }
        Ok(())
    }
}
