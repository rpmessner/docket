use crate::slots::Slots;
use crate::{Args, CliError, output, usage};
use docket_core::{
    Repository,
    capacity::{BuildSettings, Capacity, Limits},
    coordinator::Config,
    herdr,
    pickup::Pickup,
    slots::reading::{Live, Queued},
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    io::{self, Write},
    path::PathBuf,
};

/// The total, guaranteed and shared builds. Only for a set total.
fn total_line(total: u32, guaranteed: usize, shared: u32) -> String {
    let crowded = usize::try_from(total).unwrap_or(usize::MAX) < guaranteed;
    let note = if crowded {
        format!(" Unparked projects ({guaranteed}) share {total} slots.")
    } else {
        String::new()
    };
    format!("Builds: {total} in total · {guaranteed} guaranteed · {shared} shared.{note}")
}

#[derive(Serialize)]
struct Report<'a> {
    #[serde(flatten)]
    capacity: Capacity,
    total: Option<u32>,
    guaranteed: usize,
    shared: Option<u32>,
    status: &'static str,
    /// This project's live grants that have no build terminal yet: start these.
    next: Vec<&'a str>,
    /// This project's live grants, with job, slot and expiry.
    granted: Vec<&'a Live>,
    /// This project's waiting jobs, with their place in the machine's line and who is ahead.
    waiting: Vec<&'a Queued>,
    #[serde(skip_serializing_if = "Option::is_none")]
    slots_paused: Option<String>,
    excluded: Option<Excluded>,
    /// Stored Jev records for open tickets, with the size and model they rank
    /// and launch with. A ticket without one ranks medium on the default builder.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    scores: BTreeMap<String, Scored>,
}

#[derive(Serialize)]
struct Scored {
    size: docket_core::slots::Size,
    model: Option<docket_core::jev::Model>,
    #[serde(flatten)]
    record: docket_core::jev::JevScore,
}

/// Only stored records: reading capacity never scores. Unreadable records rank
/// as missing here; `docket score` reports them.
fn scores(repo: &Repository) -> BTreeMap<String, Scored> {
    let open = |id: &String| {
        repo.get(id)
            .is_some_and(|t| t.status() == docket_core::Status::Open)
    };
    let Ok(records) = docket_core::jev::load(&repo.root) else {
        return BTreeMap::new();
    };
    records
        .into_iter()
        .filter(|(id, _)| open(id))
        .map(|(id, record)| {
            let scored = Scored {
                size: record.size(),
                model: record.model(),
                record,
            };
            (id, scored)
        })
        .collect()
}

#[derive(Default, Serialize)]
struct Excluded {
    held: usize,
    needs_design: usize,
    in_review: usize,
    waiting_on_you: usize,
    waiting_for_slot: usize,
    building: usize,
    #[serde(flatten)]
    stopped: BTreeMap<&'static str, usize>,
}

pub(super) fn read(repo: &Repository, json: bool) -> Result<(), CliError> {
    let limits = Limits::read(&docket_platform::window_config()?)?;
    let config = Config::read()?;
    let parked = config.is_parked(&repo.root);
    // An unset total keeps the no-limit path: nothing is ranked or granted.
    let (snapshot, facts, slots, settings) = if limits.global.is_some() {
        let machine = crate::slots::Machine::load(repo, &config)?;
        let settings = BuildSettings::new(&limits, &config, machine.caps(repo));
        let (snapshot, facts, slots) = machine.read(repo, &config, &settings)?;
        (snapshot, facts, slots, settings)
    } else {
        let caps = repo
            .repo_limit
            .map(|limit| (repo.root.clone(), limit))
            .into_iter()
            .collect::<BTreeMap<PathBuf, u32>>();
        let settings = BuildSettings::new(&limits, &config, caps);
        let snapshot = herdr::snapshot().into_iter().next();
        let mut facts = output::Facts::read(repo, None)?;
        if let Some(observed) = snapshot.as_ref() {
            facts.observe(repo, observed);
        }
        (snapshot, facts, Slots::Unranked, settings)
    };
    let status = if snapshot.is_some() {
        "available"
    } else {
        "running count unknown"
    };
    let builds = snapshot.as_ref().map(|s| s.builds.as_slice());
    let capacity = limits.capacity(repo.prefix(), repo.repo_limit, builds);
    let status = match capacity.remaining {
        _ if parked => "parked",
        Some(0) => "limit reached",
        None if capacity.limit.is_none() => "global limit unset",
        _ => status,
    };
    let prefix = repo.prefix();
    let (granted, waiting) = match &slots {
        Slots::Ranked(reading) => (
            reading
                .granted
                .iter()
                .filter(|grant| Some(grant.project.as_str()) == prefix)
                .collect(),
            reading
                .waiting
                .iter()
                .filter(|queued| Some(queued.project.as_str()) == prefix)
                .collect(),
        ),
        Slots::Unranked | Slots::Paused(_) => (Vec::new(), Vec::new()),
    };
    let granted_ids: BTreeSet<&str> = granted.iter().map(|g| g.ticket.as_str()).collect();
    let (next, excluded) = if snapshot.is_some() && !parked {
        let (next, counts) = queue(repo, &facts, &granted_ids);
        (next, Some(counts))
    } else {
        (Vec::new(), None)
    };
    let slots_paused = slots.paused();
    if json {
        output::json(&Report {
            capacity,
            total: settings.total,
            guaranteed: settings.guaranteed(),
            shared: settings.shared(),
            status,
            next,
            granted,
            waiting,
            slots_paused,
            excluded,
            scores: scores(repo),
        })
    } else {
        text(
            &mut io::stdout().lock(),
            &capacity,
            &settings,
            parked,
            &next,
            slots_paused.as_deref(),
        )
    }
    .map_err(CliError::Stdout)
}

/// This project's grants to start now and what keeps the rest of its Go queue.
fn queue<'a>(
    repo: &'a Repository,
    facts: &output::Facts,
    granted: &BTreeSet<&str>,
) -> (Vec<&'a str>, Excluded) {
    let mut next = Vec::new();
    let mut counts = Excluded::default();
    // Apply liveness at pickup, not readiness, so otherwise ready builds get counted.
    for ticket in repo.ready_go_with_live(None, None, Some(&BTreeSet::new())) {
        let count = match facts.base_pickup(ticket) {
            stopped @ (Pickup::TurnEnded | Pickup::BuildBlocked | Pickup::BuildError) => {
                counts.stopped.entry(stopped.key()).or_default()
            }
            Pickup::Held | Pickup::WaitingForUndo => &mut counts.held,
            Pickup::NeedsDesign => &mut counts.needs_design,
            Pickup::InReview => &mut counts.in_review,
            Pickup::WaitingOnYou => &mut counts.waiting_on_you,
            Pickup::Building => &mut counts.building,
            // A startable ticket starts only with a live grant.
            Pickup::Unclaimed | Pickup::WaitingForSlot if granted.contains(ticket.id.as_str()) => {
                next.push(ticket.id.as_str());
                continue;
            }
            Pickup::Unclaimed | Pickup::WaitingForSlot => &mut counts.waiting_for_slot,
            Pickup::Map => continue,
        };
        *count = count.saturating_add(1);
    }
    (next, counts)
}

fn text(
    out: &mut impl Write,
    capacity: &Capacity,
    slots: &BuildSettings,
    parked: bool,
    next: &[&str],
    paused: Option<&str>,
) -> io::Result<()> {
    let count = |value: Option<usize>| value.map_or_else(|| "unknown".into(), |n| n.to_string());
    let limit =
        |value: Option<u32>| value.map_or_else(|| "no limit configured".into(), |n| n.to_string());
    if let Some(total) = slots.total {
        writeln!(
            out,
            "{}",
            total_line(
                total,
                slots.guaranteed(),
                slots.shared().unwrap_or_default()
            )
        )?;
        writeln!(
            out,
            "In use: {} of {total}. Repo: {} / {}.",
            count(capacity.running),
            count(capacity.repo_running),
            limit(capacity.repo_limit)
        )?;
    } else {
        writeln!(
            out,
            "Builds: {} / {}. Repo: {} / {}.",
            count(capacity.running),
            limit(capacity.limit),
            count(capacity.repo_running),
            limit(capacity.repo_limit)
        )?;
        writeln!(out, "Waiting for the owner to set the global build limit.")?;
    }
    if let Some(ids) = capacity.ids.as_ref() {
        writeln!(out, "Running: {}", ids.join(", "))?;
        writeln!(
            out,
            "Remaining: {}",
            capacity
                .remaining
                .map_or_else(|| "global limit unset".into(), |n| n.to_string())
        )?;
    } else {
        writeln!(
            out,
            "Herdr unavailable. Remaining slots unknown; wait before dispatch."
        )?;
    }
    if let Some(paused) = paused {
        writeln!(out, "{paused}.")?;
    }
    if parked {
        writeln!(out, "Project parked. Do not start new builds.")
    } else {
        writeln!(out, "Next: {}", next.join(", "))
    }
}

pub(super) fn set(args: &Args<'_>) -> Result<(), CliError> {
    if !args.options.contains_key("--owner") {
        return Err(usage("Only the owner may change build limits. Use --owner.").into());
    }
    let value = match (args.words.as_slice(), args.options.contains_key("--clear")) {
        ([], true) => None,
        ([number], false) => Some(
            number
                .parse::<u32>()
                .map_err(|_error| usage("expected a nonnegative integer"))?,
        ),
        _ => return Err(usage("give one limit or --clear").into()),
    };
    let prefix = if args.options.contains_key("--repo") {
        let mut repo = Repository::load(&Repository::discover(&env::current_dir()?)?)?;
        let prefix = repo
            .prefix()
            .ok_or_else(|| usage("no unique repo prefix"))?
            .to_owned();
        repo.set_repo_limit(value, Some(docket_core::Role::Owner))?;
        Some(prefix)
    } else {
        Limits::set_global(&docket_platform::window_config()?, value)?;
        None
    };
    let label = prefix.as_deref().map_or_else(
        || "Total builds".to_owned(),
        |p| format!("Build limit ({p})"),
    );
    if args.json {
        #[derive(Serialize)]
        struct Updated {
            prefix: Option<String>,
            limit: Option<u32>,
        }
        output::json(&Updated {
            prefix,
            limit: value,
        })
    } else {
        writeln!(
            io::stdout().lock(),
            "{label}: {}",
            value.map_or_else(|| "no limit configured".into(), |n| n.to_string())
        )
    }
    .map_err(CliError::Stdout)
}

/// The owner's project order, top first. Each word must be a project in the owner's docket config.
pub(super) fn order(args: &Args<'_>) -> Result<(), CliError> {
    if !args.options.contains_key("--owner") {
        return Err(usage("Only the owner may change project order. Use --owner.").into());
    }
    let order = if args.options.contains_key("--clear") {
        if !args.words.is_empty() {
            return Err(usage("give project roots or --clear, not both").into());
        }
        Vec::new()
    } else {
        let config = Config::read()?;
        let mut order = Vec::new();
        for word in &args.words {
            let wanted = docket_platform::expand_home(PathBuf::from(word));
            let Some(root) = config
                .repos
                .iter()
                .find(|root| docket_platform::expand_home((*root).clone()) == wanted)
            else {
                return Err(
                    usage(&format!("{word} is not a project in your docket config")).into(),
                );
            };
            order.push(root.clone());
        }
        order
    };
    let limits = Limits::set_order(&docket_platform::window_config()?, &order)?;
    if args.json {
        #[derive(Serialize)]
        struct Ordered<'a> {
            order: &'a [PathBuf],
        }
        output::json(&Ordered {
            order: &limits.order,
        })
    } else if limits.order.is_empty() {
        writeln!(io::stdout().lock(), "Project order cleared.")
    } else {
        let names: Vec<_> = limits
            .order
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        writeln!(io::stdout().lock(), "Project order: {}", names.join(", "))
    }
    .map_err(CliError::Stdout)
}

#[cfg(test)]
mod tests {
    use super::{text, total_line};
    use docket_core::capacity::{BuildSettings, Capacity};

    #[test]
    fn a_history_that_was_not_saved_pauses_slots_in_the_text() {
        let capacity = Capacity {
            limit: Some(8),
            running: Some(0),
            ids: Some(Vec::new()),
            repo_limit: None,
            repo_running: Some(0),
            remaining: Some(8),
        };
        let settings = BuildSettings {
            total: Some(8),
            ..BuildSettings::default()
        };
        let mut out = Vec::new();
        text(
            &mut out,
            &capacity,
            &settings,
            false,
            &[],
            Some("Slots paused: history not saved (Permission denied)"),
        )
        .unwrap();
        let shown = String::from_utf8(out).unwrap();
        assert!(
            shown.contains("Slots paused: history not saved (Permission denied).\nNext: \n"),
            "{shown}"
        );
    }

    #[test]
    fn total_guaranteed_and_shared_read_as_one_line() {
        assert_eq!(
            total_line(8, 3, 5),
            "Builds: 8 in total · 3 guaranteed · 5 shared."
        );
    }

    #[test]
    fn more_unparked_than_total_say_the_projects_share_the_total() {
        assert_eq!(
            total_line(3, 4, 0),
            "Builds: 3 in total · 4 guaranteed · 0 shared. Unparked projects (4) share 3 slots."
        );
    }
}
