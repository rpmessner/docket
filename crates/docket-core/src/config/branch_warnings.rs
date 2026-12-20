use super::{BranchPolicy, Branches};
use crate::{Repository, Status, TicketType, valid_id};
use jiff::{SignedDuration, Timestamp, civil::Date, tz::TimeZone};
use std::path::Path;

pub(super) const END_HELP: &str = "work_branch_until must be a YYYY-MM-DD date or epic-close";
const THREE_DAYS: SignedDuration = SignedDuration::from_hours(72);

fn end_date(value: &str) -> Option<Date> {
    let Ok(date) = value.parse::<Date>() else {
        return None;
    };
    (date.to_string() == value).then_some(date)
}

impl BranchPolicy {
    pub(crate) fn problem(&self, work: Option<&str>) -> Option<&'static str> {
        if work.is_some_and(|work| self.release_branches.iter().any(|release| release == work)) {
            return Some("the work branch must not appear in release_branches");
        }
        if self
            .work_branch_epic
            .as_deref()
            .is_some_and(|id| !valid_id(id))
        {
            return Some("work_branch_epic must be a ticket ID");
        }
        if self
            .work_branch_until
            .as_deref()
            .is_some_and(|value| value != "epic-close" && end_date(value).is_none())
        {
            return Some(END_HELP);
        }
        None
    }
}

impl Branches {
    /// Advisory only. Read ticket status and cached origin refs, without fetching.
    #[must_use]
    pub fn warnings_at(&self, ticket_root: &Path, now: Timestamp) -> Vec<String> {
        let work = &self.work_branch;
        let main = &self.default_branch;
        if work == main || self.policy.release_branches.contains(work) {
            return Vec::new();
        }

        let epic = self
            .policy
            .work_branch_epic
            .as_deref()
            .filter(|id| valid_id(id));
        let until = self.policy.work_branch_until.as_deref();
        let date = until.and_then(end_date);
        let mut warnings = Vec::new();
        if epic.is_none() || (date.is_none() && until != Some("epic-close")) {
            warnings.push(format!("work branch {work} has no epic and end condition: set work_branch_epic and work_branch_until in docket.toml"));
        }
        let end = if let Some(epic) = epic.filter(|id| self.epic_closed(ticket_root, id)) {
            Some(format!("{epic} closed"))
        } else {
            date.filter(|date| *date <= now.to_zoned(TimeZone::UTC).date())
                .map(|date| format!("{date} reached"))
        };
        if let Some(end) = end {
            warnings.push(format!(
                "work branch {work} ended ({end}): open the pull request into {main} today"
            ));
            return warnings;
        }

        if behind_main(
            self.code_repo.as_deref().unwrap_or(ticket_root),
            main,
            work,
            now,
        ) {
            warnings.push(format!(
                "work branch {work} is 3 days behind {main}: merge {main} into it"
            ));
        }
        warnings
    }

    fn epic_closed(&self, root: &Path, id: &str) -> bool {
        let closed = |text: &str| {
            crate::parse(text).is_ok_and(|ticket| {
                ticket.id == id
                    && ticket.ticket_type == TicketType::Epic
                    && ticket.status() == Status::Closed
            })
        };
        let relative = format!("tickets/{id}.md");
        if crate::repository::read_record(&root.join(&relative)).is_ok_and(|text| closed(&text)) {
            return true;
        }
        // The ticket may already be closed on the work branch but not in this checkout.
        // Linked project's code branch does not hold its tickets.
        self.code_repo.is_none()
            && Repository::checkout_git(root)
                .args([
                    "cat-file",
                    "blob",
                    &format!("refs/remotes/origin/{}:{relative}", self.work_branch),
                ])
                .output()
                .is_ok_and(|out| {
                    out.status.success() && std::str::from_utf8(&out.stdout).is_ok_and(closed)
                })
    }
}

fn behind_main(root: &Path, main: &str, work: &str, now: Timestamp) -> bool {
    // Walk main's first parents only, but exclude commits reachable via any parent on work.
    let Ok(out) = Repository::checkout_git(root)
        .args([
            "--no-replace-objects",
            "rev-list",
            "--first-parent",
            "--timestamp",
        ])
        .arg(format!("refs/remotes/origin/{main}"))
        .arg(format!("^refs/remotes/origin/{work}"))
        .arg("--")
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let Ok(log) = std::str::from_utf8(&out.stdout) else {
        return false;
    };
    let Some((seconds, _)) = log.lines().last().and_then(|line| line.split_once(' ')) else {
        return false;
    };
    let Ok(seconds) = seconds.parse() else {
        return false;
    };
    Timestamp::from_second(seconds).is_ok_and(|oldest| now.duration_since(oldest) > THREE_DAYS)
}
