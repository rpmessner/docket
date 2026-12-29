//! Publish Home from the peer's passive ticket-state and slot-order read, not the viewer's records.
use super::{Readers, Report, Row, roots};
use docket_core::{
    Repository, Status, TicketType,
    coordinator::Config,
    remote::{HomeCard, HomeCause, HomeEpic, HomeRequest, HomeSnapshot, HomeWork},
    ticket_state::{Deck, State},
};
use std::{collections::BTreeMap, io, path::Path};

pub(crate) fn read(store: String, request: HomeRequest) -> io::Result<HomeSnapshot> {
    let config = Config::read()?;
    let mut selected = roots(&config);
    let mut seen = std::collections::BTreeSet::new();
    selected.retain(|root| !config.is_parked(root) && seen.insert(root.clone()));
    let scope = if let Some(key) = &request.project {
        selected.retain(|root| root.to_string_lossy() == key.as_str());
        name(selected.first().ok_or(io::ErrorKind::NotFound)?)
    } else {
        "All projects".into()
    };
    let mut page = HomeSnapshot {
        v: 1,
        store,
        project: request.project,
        scope,
        ..HomeSnapshot::default()
    };
    Readers::default()
        .report(&config, &selected, true, |report, _| {
            project(report, &mut page);
            Ok(())
        })
        .map_err(|error| io::Error::other(error.to_string()))?;
    Ok(page)
}

fn name(root: &Path) -> String {
    root.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn project(report: &Report<'_>, page: &mut HomeSnapshot) {
    page.order_pending = report.slot_order == "unavailable";
    if report.herdr.status != "fresh" {
        page.problems.push("Can't see which builds are running. Herdr isn't answering, so Building and On deck may be wrong.".into());
    }
    if report.slot_history_error.is_some() {
        page.problems.push("Can't read the start order.".into());
    }
    if report
        .projects
        .iter()
        .any(|p| p.error.is_none() && p.github.status != "fresh")
    {
        page.problems
            .push("Can't read pull requests. Approvals and merges may be out of date.".into());
    }
    let mut lanes = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let mut landed = [Vec::new(), Vec::new()];
    let today = jiff::Zoned::now().date();
    let days: Vec<_> = std::iter::once(today)
        .chain(today.yesterday())
        .map(|day| day.to_string())
        .collect();
    for p in &report.projects {
        let Some(repo) = p.repo else {
            page.problems.push(format!(
                "Can't read {}: check the checkout and ticket files.",
                name(p.root)
            ));
            continue;
        };
        for row in &p.tickets {
            let lane = match row.answer.state {
                Some(State::Building) => &mut lanes[0],
                Some(State::FinishingUp) => &mut lanes[1],
                Some(State::OnDeck) => &mut lanes[2],
                Some(State::Stuck) => &mut lanes[3],
                _ => continue,
            };
            lane.push(row);
        }
        page.work.push(work(repo, &p.tickets));
        let order = docket_core::ages::closure_order(
            repo,
            &days.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        for (day, target) in days.iter().zip(&mut landed) {
            target.extend(
                repo.list(Some("closed"), None)
                    .into_iter()
                    .filter(|ticket| {
                        ticket.ticket_type != TicketType::Epic
                            && ticket.closed.as_ref() == Some(day)
                    })
                    .map(|ticket| (order.get(&ticket.id).copied(), ticket.title.clone())),
            );
        }
    }
    for (items, out) in lanes.into_iter().zip([
        &mut page.building,
        &mut page.finishing,
        &mut page.start_order,
        &mut page.stuck,
    ]) {
        let mut items = items;
        items.sort_by_key(|r| (r.answer.deck, std::cmp::Reverse(r.age_seconds), r.id));
        out.extend(items.into_iter().map(card));
    }
    page.blocked_count = report.blocked.count;
    page.blocked = report
        .blocked
        .causes
        .iter()
        .map(|group| HomeCause {
            title: group.label.clone(),
            waiting: group.tickets.len(),
        })
        .collect();
    for (mut items, out) in landed.into_iter().zip(&mut page.landed) {
        items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        out.extend(items.into_iter().map(|(_, title)| title));
    }
}

fn card(row: &Row<'_>) -> HomeCard {
    let reason = row.answer.reason.unwrap_or_default();
    let detail = if let (Some(State::Building), Some(seconds)) = (row.answer.state, row.age_seconds)
    {
        let age = if seconds < 60 {
            "just now".into()
        } else if seconds < 3600 {
            format!("{} min", seconds / 60)
        } else {
            format!("{} h", seconds / 3600)
        };
        format!("{reason} · {age}")
    } else {
        reason.into()
    };
    HomeCard {
        id: row.id.into(),
        title: row.title.into(),
        detail,
        rank: match row.answer.deck {
            Some(Deck::Queued { place }) => Some(place),
            _ => None,
        },
    }
}

fn work(repo: &Repository, rows: &[Row<'_>]) -> HomeWork {
    let mut activity = BTreeMap::<&str, [usize; 6]>::new();
    let mut standalone = Vec::new();
    for row in rows {
        let Some(state) = row.answer.state.filter(|s| *s != State::Done) else {
            continue;
        };
        let Some(ticket) = repo
            .get(row.id)
            .filter(|t| t.ticket_type != TicketType::Epic)
        else {
            continue;
        };
        let mut parents =
            std::iter::successors(ticket.parent.as_deref().and_then(|id| repo.get(id)), |t| {
                repo.get(t.parent.as_deref()?)
            })
            .filter(|t| t.ticket_type == TicketType::Epic)
            .peekable();
        if parents.peek().is_none() {
            let mut entry = card(row);
            entry.detail = if entry.detail.is_empty() || entry.detail == state.label() {
                state.label().into()
            } else {
                format!("{} · {}", state.label(), entry.detail)
            };
            standalone.push(entry);
        }
        for epic in parents {
            let counts = activity.entry(&epic.id).or_default();
            let [building, finishing, stuck, deck, blocked, approval] = counts;
            let count = match state {
                State::Building => building,
                State::FinishingUp => finishing,
                State::Stuck => stuck,
                State::OnDeck => deck,
                State::Blocked => blocked,
                State::NeedsApproval | State::Done => approval,
            };
            *count = count.saturating_add(1);
        }
    }
    let mut epics: Vec<_> = repo
        .list(None, None)
        .into_iter()
        .filter(|t| {
            t.ticket_type == TicketType::Epic && !t.is_backlogged() && t.status() != Status::Closed
        })
        .map(|t| {
            let (closed, total) = repo.epic_counts(&t.id).unwrap_or_default();
            let counts = activity.remove(t.id.as_str()).unwrap_or_default();
            let order = counts.iter().position(|n| *n > 0).unwrap_or(counts.len());
            let summary = counts
                .into_iter()
                .zip([
                    "building",
                    "finishing",
                    "stuck",
                    "on deck",
                    "blocked",
                    "waiting for approval",
                ])
                .filter(|(n, _)| *n > 0)
                .map(|(n, label)| format!("{n} {label}"))
                .collect::<Vec<_>>()
                .join(" · ");
            let activity = if !summary.is_empty() {
                summary
            } else if total == 0 {
                "No tickets yet".into()
            } else if closed == total {
                "All done".into()
            } else {
                "Not started".into()
            };
            (
                order,
                HomeEpic {
                    title: t.title.clone(),
                    closed,
                    total,
                    activity,
                },
            )
        })
        .collect();
    epics.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.title.cmp(&b.1.title)));
    HomeWork {
        project: name(&repo.root),
        epics: epics.into_iter().map(|(_, epic)| epic).collect(),
        standalone,
    }
}
