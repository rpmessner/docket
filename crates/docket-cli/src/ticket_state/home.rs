//! The window's owned page comes from the same passive observation as `ticket state`.
use super::{Readers, Report};
use docket_core::{
    herdr::Snapshot,
    ticket_state::{
        Pull, Stage,
        blocked::{self, Target, TicketRef},
    },
};
use docket_window::home::{Card, Group, Link, Page, Reader, Ticket};
use std::{io, path::Path};

pub(crate) fn reader() -> Reader {
    let mut readers = Readers::default();
    Box::new(move |config, roots| {
        let mut page = Page::default();
        readers
            .report(config, roots, true, |report, snapshot| {
                page = read(report, snapshot);
                Ok(())
            })
            .map_err(|error| io::Error::other(error.to_string()))?;
        Ok(page)
    })
}

pub(super) fn finishing_order(pull: Pull<'_>, stage: Option<Stage>) -> u8 {
    if matches!(pull, Pull::Ready { .. }) {
        return 0;
    }
    match stage {
        Some(Stage::End) => 1,
        Some(Stage::Integrate) => 2,
        Some(Stage::MergeApproval) => 3,
        Some(Stage::Publish) => 4,
        Some(Stage::TryIt) => 5,
        Some(Stage::Review) => 6,
        _ => 7,
    }
}

fn read(report: &Report<'_>, snapshot: Option<&Snapshot>) -> Page {
    let terminals = snapshot.map_or_else(
        std::collections::BTreeMap::new,
        Snapshot::live_build_shortcuts,
    );
    let mut page = Page {
        has_tickets: report.has_tickets,
        has_readable_project: report.projects.is_empty()
            || report
                .projects
                .iter()
                .any(|project| project.error.is_none()),
        free_slots: report.free_slots,
        order_pending: report.slot_order == "unavailable",
        blocked: report.blocked.causes.iter().map(group).collect(),
        ..Page::default()
    };
    if report.herdr.status != "fresh" {
        page.problems.push(with_last("Can't see which builds are running. Herdr isn't answering, so Building and On deck may be wrong.", report.herdr.age_seconds));
    }
    if let Some(error) = &report.slot_history_error {
        page.problems
            .push(format!("Can't read the start order: {error}."));
    }
    let mut failed_pulls = report
        .projects
        .iter()
        .filter(|project| {
            project.error.is_none() && matches!(project.github.status, "unavailable" | "last")
        })
        .map(|project| project.github.age_seconds);
    if let Some(first) = failed_pulls.next() {
        let oldest =
            first.and_then(|age| failed_pulls.try_fold(age, |old, read| Some(old.max(read?))));
        page.problems.push(with_last(
            "Can't read pull requests. Approvals and merges may be out of date.",
            oldest,
        ));
    }
    for project in &report.projects {
        let name = name(project.root);
        if let Some(error) = project.error {
            let local = format!("{}/", project.root.display());
            let reason = error.strip_prefix(&local).unwrap_or(error);
            page.problems.push(format!("Can't read {name}: {reason}."));
            continue;
        }
        page.problems.extend(
            project
                .warnings
                .iter()
                .map(|warning| format!("{name}: {warning}.")),
        );
        page.cards.extend(project.tickets.iter().filter_map(|row| {
            Some(Card {
                ticket: ticket(Some(project.root), row.id),
                title: row.title.into(),
                state: row.answer.state?,
                reason: row.answer.reason.map(str::to_owned),
                age: row.age_seconds,
                round: row.answer.round,
                conflict: row.answer.conflict,
                deck: row.answer.deck,
                finishing_order: row.finishing_order,
                terminal: terminals.get(row.id).cloned(),
            })
        }));
    }
    page
}

fn with_last(message: &str, age_seconds: Option<i64>) -> String {
    match age_seconds {
        Some(age) if age < 60 => format!("{message} Last read just now."),
        Some(age) if age < 3600 => format!("{message} Last read {} min ago.", age / 60),
        Some(age) => format!("{message} Last read {} h ago.", age / 3600),
        None => message.to_owned(),
    }
}

fn name(root: &Path) -> String {
    root.file_name().map_or_else(
        || root.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

fn group(group: &blocked::Group<'_>) -> Group {
    let link = match group.target {
        Target::Ticket { ticket } | Target::Owner { ticket, .. } => {
            Some(Link::Ticket(reference(ticket)))
        }
        Target::Planning { map } => Some(Link::Ticket(reference(map))),
        Target::Question { ask } => Some(Link::Question(reference(ask))),
        Target::Step { ask } => Some(Link::Step(reference(ask))),
        Target::Pull { project, url } => Some(Link::Pull(ticket(project, url))),
        Target::Cycle { .. } | Target::Date { .. } | Target::Other { .. } => None,
    };
    Group {
        category: group.category,
        label: group.label.clone(),
        link,
        state: group.state,
        tickets: group.tickets.iter().copied().map(reference).collect(),
    }
}

fn reference(row: TicketRef<'_>) -> Ticket {
    ticket(row.project, row.id)
}

fn ticket(root: Option<&Path>, id: &str) -> Ticket {
    Ticket {
        root: root.map(Path::to_owned),
        id: id.to_owned(),
    }
}
