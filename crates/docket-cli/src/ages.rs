use crate::{Args, CliError, output, usage};
use docket_core::{
    Repository,
    ages::{Age, IdleBasis},
    status,
};
use std::{
    cmp::Reverse,
    io::{self, Write},
};

pub(super) fn run(repo: &Repository, args: &Args<'_>) -> Result<(), CliError> {
    let over = args
        .options
        .get("--idle-over")
        .map(|value| value.parse::<u32>())
        .transpose()
        .map_err(|_error| usage("--idle-over needs a nonnegative whole number"))?;
    let today = args
        .options
        .get("--today")
        .map_or_else(status::today, |day| (*day).to_owned());
    let mut rows = repo
        .ages_with_live(
            &today,
            args.options.get("--status").copied(),
            args.options.get("--type").copied(),
            output::live_labels(repo)?.as_ref(),
        )
        .map_err(|error| usage(&error.to_string()))?;
    if let Some(limit) = over {
        rows.retain(|row| {
            row.idle_days
                .is_some_and(|days| i64::from(days) > i64::from(limit))
        });
    }
    if args.cmd.path == "ages" {
        rows.sort_by_key(|row| (Reverse(row.idle_days), row.ticket.priority));
    }
    if args.json {
        output::json(&rows)
    } else {
        table(&rows)
    }
    .map_err(CliError::Stdout)
}

pub(super) fn triage(root: &std::path::Path, args: &Args<'_>) -> Result<(), CliError> {
    use docket_core::Triage;
    let repo = Repository::load(root)?;
    if repo.board_active() {
        return Err(usage("this project uses the board; move the card instead").into());
    }
    if args.options.contains_key("--backlog") {
        if !args.words.is_empty() || args.options.len() != 1 {
            return Err(usage("use triage --backlog alone").into());
        }
        return output::json(&repo.backlog()).map_err(CliError::Stdout);
    }
    if args.options.contains_key("--list") {
        if !args.words.is_empty() || args.options.len() != 1 {
            return Err(usage("use triage --list alone").into());
        }
        let today = status::today();
        let mut ages = repo
            .ages_with_live(&today, None, None, output::live_labels(&repo)?.as_ref())
            .map_err(|error| usage(&error.to_string()))?;
        docket_core::ages::triage_order(&today, &mut ages);
        return output::json(&ages).map_err(CliError::Stdout);
    }
    if !args.options.contains_key("--owner") {
        return Err(usage("triage requires --owner").into());
    }
    let [id, name] = args.words.as_slice() else {
        return Err(usage("triage requires a ticket and action").into());
    };
    let reason = args.options.get("--reason").copied().unwrap_or_default();
    if *name == "bring-back-epic" {
        if !reason.is_empty() {
            return Err(usage("only park accepts --reason").into());
        }
        let result = Repository::bring_back_epic(root, id, None, docket_core::Role::Owner)?;
        return output::json(&result).map_err(CliError::Stdout);
    }
    let action = [
        Triage::StillWanted,
        Triage::Park,
        Triage::BringBack,
        Triage::CloseStale,
    ]
    .into_iter()
    .find(|a| a.name() == *name)
    .ok_or_else(|| {
        usage("expected still-wanted, park, bring-back, bring-back-epic or close-stale")
    })?;
    let (ticket, _) =
        Repository::record_triage(root, id, action, reason, None, docket_core::Role::Owner)?;
    output::json(&ticket).map_err(CliError::Stdout)
}

fn table(rows: &[Age<'_>]) -> io::Result<()> {
    let mut out = io::stdout().lock();
    if rows.is_empty() {
        return writeln!(out, "No matching tickets.");
    }
    let width = rows
        .iter()
        .map(|row| row.ticket.id.len())
        .max()
        .unwrap_or(2);
    writeln!(
        out,
        "{:<width$}  {:<11}  IDLE   AGE  LAST COMMIT  EFFECTIVE  BASIS    TITLE",
        "ID", "STATUS"
    )?;
    for row in rows {
        let idle = row
            .idle_days
            .map_or_else(|| "-".into(), |days| days.to_string());
        let effective = row
            .effective_idle_days
            .map_or_else(|| "-".into(), |days| days.to_string());
        let basis = match row.idle_basis {
            Some(IdleBasis::Commit) => "commit",
            Some(IdleBasis::Note) => "note",
            Some(IdleBasis::Created) => "created",
            None => "-",
        };
        writeln!(
            out,
            "{:<width$}  {:<11}  {idle:>4}  {:>4}  {:<11}  {effective:>9}  {basis:<7}  {}",
            row.ticket.id,
            row.ticket.status().label(),
            row.age_days,
            row.last_commit.as_deref().unwrap_or("-"),
            row.ticket.title
        )?;
    }
    Ok(())
}
