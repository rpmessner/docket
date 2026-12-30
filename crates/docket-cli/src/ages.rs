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
