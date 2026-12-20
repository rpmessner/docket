use crate::slots::Slots;
use crate::{Args, CliError, output, usage};
use docket_core::{
    Repository,
    capacity::{BuildSettings, Capacity, Limits},
    coordinator::Config,
    herdr,
    pickup::Pickup,
    slots::{
        JobKind,
        reading::{Action, Live, Queued, Reading, UNGRANTED},
    },
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    io::{self, Write},
    path::PathBuf,
};

#[cfg(feature = "window")]
pub(super) fn window_allocation(
    path: &std::path::Path,
) -> Option<docket_core::slots::reading::Allocation> {
    let (Ok(limits), Ok(config)) = (Limits::read(path), Config::read()) else {
        return None;
    };
    crate::slots::allocation(&config, &limits)
}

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
    /// Slots no build runs in and no grant holds: total minus running minus
    /// every project's live grants. Unknown until slots are ranked.
    free: Option<usize>,
    /// Every project's running jobs that started without a grant. They count.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    ungranted: Vec<Ungranted<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    slots_paused: Option<String>,
    excluded: Option<Excluded>,
    /// Stored Jev records for open tickets, with the size and model they rank
    /// and launch with. A ticket without one ranks medium on the default builder.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    scores: BTreeMap<String, Scored>,
}

#[derive(Serialize)]
struct Ungranted<'a> {
    ticket: &'a str,
    project: &'a str,
    warning: &'static str,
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
        let (snapshot, facts, slots) = machine.read(repo, &config, &settings, None)?;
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
    let reading = match &slots {
        Slots::Ranked(reading) => Some(reading),
        Slots::Unranked | Slots::Paused(_) | Slots::Refused(_) => None,
    };
    let builds = snapshot.as_ref().map(|s| counted(&s.builds, reading));
    let capacity = limits.capacity(repo.prefix(), repo.repo_limit, builds.as_deref());
    let status = match capacity.remaining {
        _ if parked => "parked",
        Some(0) => "limit reached",
        None if capacity.limit.is_none() => "global limit unset",
        _ => status,
    };
    let prefix = repo.prefix();
    let all_granted: &[Live] = reading.map_or(&[], |r| r.granted.as_slice());
    let granted: Vec<&Live> = all_granted
        .iter()
        .filter(|grant| Some(grant.project.as_str()) == prefix)
        .collect();
    let waiting: Vec<&Queued> = reading
        .iter()
        .flat_map(|r| &r.waiting)
        .filter(|queued| Some(queued.project.as_str()) == prefix)
        .collect();
    let free = free(reading, settings.total, capacity.running);
    let ungranted = ungranted(reading);
    let granted_ids: BTreeSet<&str> = granted.iter().map(|g| g.ticket.as_str()).collect();
    let waiting_ids: BTreeSet<&str> = waiting.iter().map(|w| w.ticket.as_str()).collect();
    let (next, excluded) = if snapshot.is_some() && !parked {
        let (next, counts) = queue(repo, &facts, &granted_ids, &waiting_ids);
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
            free,
            ungranted,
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
            &Notes {
                paused: slots_paused.as_deref(),
                unstarted: all_granted,
                ungranted: &ungranted,
            },
        )
    }
    .map_err(CliError::Stdout)
}

/// Working build terminals' labels plus `--self` builds, which hold their
/// slots with no working terminal: everything counted as running.
pub(super) fn counted(builds: &[String], reading: Option<&Reading>) -> Vec<String> {
    let mut builds = builds.to_vec();
    builds.extend(
        reading
            .iter()
            .flat_map(|r| &r.self_builds)
            .map(|held| held.ticket.clone()),
    );
    builds
}

/// Total minus running builds and every project's live grants, once ranked.
fn free(reading: Option<&Reading>, total: Option<u32>, running: Option<usize>) -> Option<usize> {
    let ((reading, total), running) = reading.zip(total).zip(running)?;
    Some(
        usize::try_from(total)
            .unwrap_or(usize::MAX)
            .saturating_sub(running)
            .saturating_sub(reading.granted.len()),
    )
}

/// Every project's running jobs that started without a grant.
fn ungranted(reading: Option<&Reading>) -> Vec<Ungranted<'_>> {
    reading
        .iter()
        .flat_map(|r| &r.ungranted)
        .map(|run| Ungranted {
            ticket: &run.ticket,
            project: &run.project,
            warning: UNGRANTED,
        })
        .collect()
}

/// Lines the text adds after the counts.
struct Notes<'a> {
    paused: Option<&'a str>,
    /// Every project's live grants, not started.
    unstarted: &'a [Live],
    ungranted: &'a [Ungranted<'a>],
}

/// `slot ask`, `slot self` and `slot release`: a coordinator's action, applied
/// in one ranked read under the machine lock.
pub(super) fn slot(args: &Args<'_>) -> Result<(), CliError> {
    let repo = Repository::load(&Repository::discover(&env::current_dir()?)?)?;
    let ticket = *args
        .words
        .first()
        .ok_or_else(|| usage("give a ticket ID"))?;
    if repo.get(ticket).is_none() {
        return Err(usage(&format!("{ticket} is not a ticket in this checkout")).into());
    }
    let action = match args.cmd.path {
        "slot ask" => {
            let job = args
                .words
                .get(1)
                .and_then(|word| JobKind::finishing_named(word))
                .ok_or_else(|| usage("ask for fix_round, resume, step_up or after_pick"))?;
            Action::Ask { ticket, job }
        }
        "slot self" => Action::TakeSelf { ticket },
        _ => Action::Release { ticket },
    };
    let limits = Limits::read(&docket_platform::window_config()?)?;
    if limits.global.is_none() {
        return Err(
            usage("No total is set, so docket grants no slots. Start work as before.").into(),
        );
    }
    let config = Config::read()?;
    let machine = crate::slots::Machine::load(&repo, &config)?;
    let settings = BuildSettings::new(&limits, &config, machine.caps(&repo));
    let (_snapshot, _facts, slots) = machine.read(&repo, &config, &settings, Some(action))?;
    let reading = match slots {
        Slots::Ranked(reading) => reading,
        Slots::Refused(refusal) => return Err(usage(&refusal.message(ticket)).into()),
        Slots::Paused(reason) => {
            return Err(
                io::Error::other(format!("Slots paused: history not saved ({reason})")).into(),
            );
        }
        Slots::Unranked => {
            return Err(io::Error::other(UNRANKED).into());
        }
    };
    let job = reading
        .lines
        .iter()
        .rev()
        .find(|line| line.ticket == ticket)
        .map_or(JobKind::New, |line| line.job);
    let granted = reading.granted.iter().find(|grant| grant.ticket == ticket);
    let waiting = reading
        .waiting
        .iter()
        .find(|queued| queued.ticket == ticket);
    if args.json {
        #[derive(Serialize)]
        struct Done<'a> {
            ticket: &'a str,
            job: JobKind,
            state: &'static str,
            granted: Option<&'a Live>,
            waiting: Option<&'a Queued>,
        }
        let state = match action {
            Action::Ask { .. } if granted.is_some() => "granted",
            Action::Ask { .. } => "waiting",
            Action::TakeSelf { .. } => "running",
            Action::Release { .. } => "freed",
        };
        output::json(&Done {
            ticket,
            job,
            state,
            granted,
            waiting,
        })
    } else {
        writeln!(
            io::stdout().lock(),
            "{}",
            said(action, job, granted, waiting)
        )
    }
    .map_err(CliError::Stdout)
}

const UNRANKED: &str = "Herdr unavailable: slots can't be ranked now. Try again.";

/// What a slot action did, as one line.
fn said(
    action: Action<'_>,
    job: JobKind,
    granted: Option<&Live>,
    waiting: Option<&Queued>,
) -> String {
    match action {
        Action::Ask { ticket, .. } => match (granted, waiting) {
            (Some(grant), _) => format!(
                "Slot granted: {ticket}, {}. Start it by {}.",
                job_words(job),
                grant.expires
            ),
            (None, Some(queued)) => format!(
                "{ticket}, {}: waiting for a slot, place {} in line.",
                job_words(job),
                queued.place
            ),
            (None, None) => format!("{ticket}, {}: waiting for a slot.", job_words(job)),
        },
        Action::TakeSelf { ticket } => format!(
            "{ticket}: --self build running. It holds its slot until slot release, review or close."
        ),
        Action::Release { ticket } => format!("{ticket}: slot freed."),
    }
}

/// A job kind as a coordinator reads it.
const fn job_words(job: JobKind) -> &'static str {
    match job {
        JobKind::New => "new start",
        JobKind::DesignRound => "design round",
        JobKind::FixRound => "fix round",
        JobKind::Resume => "resume",
        JobKind::StepUp => "model step-up",
        JobKind::AfterPick => "build after the pick",
        JobKind::SelfBuild => "--self build",
    }
}

/// This project's grants to start now and what keeps the rest of its Go queue.
fn queue<'a>(
    repo: &'a Repository,
    facts: &output::Facts,
    granted: &BTreeSet<&str>,
    waiting: &BTreeSet<&str>,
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
            // A design round with no terminal starts like a new start.
            Pickup::NeedsDesign
                if granted.contains(ticket.id.as_str()) && !facts.terminal(ticket) =>
            {
                next.push(ticket.id.as_str());
                continue;
            }
            Pickup::NeedsDesign if waiting.contains(ticket.id.as_str()) => {
                &mut counts.waiting_for_slot
            }
            Pickup::NeedsDesign => &mut counts.needs_design,
            Pickup::InReview => &mut counts.in_review,
            Pickup::WaitingOnYou => &mut counts.waiting_on_you,
            Pickup::Building => &mut counts.building,
            // A startable ticket starts only with a live grant.
            Pickup::Unclaimed | Pickup::WaitingForSlot if granted.contains(ticket.id.as_str()) => {
                next.push(ticket.id.as_str());
                continue;
            }
            Pickup::Unclaimed | Pickup::WaitingForSlot | Pickup::Granted => {
                &mut counts.waiting_for_slot
            }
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
    notes: &Notes<'_>,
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
    if !notes.unstarted.is_empty() {
        let grants: Vec<String> = notes
            .unstarted
            .iter()
            .map(|grant| format!("{} ({})", grant.ticket, grant.project))
            .collect();
        writeln!(out, "Granted, not started: {}.", grants.join(", "))?;
    }
    if !notes.ungranted.is_empty() {
        let runs: Vec<String> = notes
            .ungranted
            .iter()
            .map(|run| format!("{} ({})", run.ticket, run.project))
            .collect();
        writeln!(out, "{UNGRANTED}: {}.", runs.join(", "))?;
    }
    if let Some(paused) = notes.paused {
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
    use super::{Notes, Ungranted, text, total_line};
    use docket_core::{
        capacity::{BuildSettings, Capacity},
        slots::{JobKind, Slot, reading::Live},
    };

    #[test]
    fn the_text_names_every_unstarted_grant_and_warns_of_ungranted_starts() {
        let capacity = Capacity {
            limit: Some(2),
            running: Some(2),
            ids: Some(vec!["other-1".into(), "other-2".into()]),
            repo_limit: None,
            repo_running: Some(0),
            remaining: Some(0),
        };
        let settings = BuildSettings {
            total: Some(2),
            ..BuildSettings::default()
        };
        let at: jiff::Timestamp = "2026-12-19T10:00:00Z".parse().unwrap();
        let grant = Live {
            ticket: "pear-1".into(),
            project: "pear".into(),
            job: JobKind::New,
            slot: Slot::Guaranteed,
            at,
            expires: at,
        };
        let runs = [Ungranted {
            ticket: "other-1",
            project: "other",
            warning: super::UNGRANTED,
        }];
        let mut out = Vec::new();
        text(
            &mut out,
            &capacity,
            &settings,
            false,
            &[],
            &Notes {
                paused: None,
                unstarted: std::slice::from_ref(&grant),
                ungranted: &runs,
            },
        )
        .unwrap();
        let shown = String::from_utf8(out).unwrap();
        assert!(
            shown.contains(
                "Remaining: 0\nGranted, not started: pear-1 (pear).\nStarted without a slot grant: other-1 (other).\nNext: \n"
            ),
            "{shown}"
        );
    }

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
            &Notes {
                paused: Some("Slots paused: history not saved (Permission denied)"),
                unstarted: &[],
                ungranted: &[],
            },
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
