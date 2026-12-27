//! `docket capacity report`: the slot-wait report from the wait history. Read
//! only the history file; never Go marks, tickets or Herdr, so it works after
//! close and outside any repository.
use crate::{CliError, args::Args, output, usage};
use docket_core::slots::{
    JobKind,
    history::History,
    report::{self, Report, Selection, Stat},
};
use jiff::Timestamp;
use std::io::{self, Write};

/// Print the report: JSON with seconds, or a small table in minutes.
pub(crate) fn read(args: &Args<'_>) -> Result<(), CliError> {
    let bound = |flag: &str| -> io::Result<Option<Timestamp>> {
        args.options
            .get(flag)
            .map(|value| {
                value
                    .parse()
                    .map_err(|_error| usage(&format!("{flag} requires an RFC 3339 timestamp")))
            })
            .transpose()
    };
    let since = bound("--since")?;
    let until = bound("--until")?;
    if let (Some(since), Some(until)) = (since, until)
        && since >= until
    {
        return Err(usage("--since must be earlier than --until").into());
    }
    let selection = Selection {
        since,
        until,
        by_project: args.options.contains_key("--by-project"),
    };
    let dir = docket_platform::data_dir()?;
    let report = report::report_with(&History::new(&dir).read_replay_passive()?, selection);
    if args.json {
        return output::json(&report).map_err(CliError::Stdout);
    }
    table(&report).map_err(CliError::Stdout)
}

/// Whole seconds as minutes to one decimal, rounded half up, in integers.
fn minutes(secs: i64) -> String {
    let tenths = secs.max(0).saturating_mul(10).saturating_add(30) / 60;
    format!("{}.{}", tenths / 10, tenths % 10)
}

fn job(kind: JobKind) -> &'static str {
    match kind {
        JobKind::New => "new",
        JobKind::DesignRound => "design round",
        JobKind::FixRound => "fix round",
        JobKind::Resume => "resume",
        JobKind::StepUp => "step-up",
        JobKind::AfterPick => "after pick",
        JobKind::SelfBuild => "self",
    }
}

/// `count`, then median and p90 in minutes, or dashes when there are no samples.
fn cells(stat: Option<Stat>) -> (String, String, String) {
    match stat {
        Some(stat) => (
            stat.count.to_string(),
            minutes(stat.median_secs),
            minutes(stat.p90_secs),
        ),
        None => ("0".to_owned(), "-".to_owned(), "-".to_owned()),
    }
}

fn row(
    out: &mut impl Write,
    project: &str,
    job: &str,
    wait: Option<Stat>,
    go_to_start: Option<Stat>,
) -> io::Result<()> {
    let (waits, wait_median, wait_p90) = cells(wait);
    let (starts, start_median, start_p90) = cells(go_to_start);
    writeln!(
        out,
        "{project:<12} {job:<13} {waits:>5} {wait_median:>8} {wait_p90:>8}   \
         {starts:>6} {start_median:>12} {start_p90:>8}"
    )
}

fn table(report: &Report) -> io::Result<()> {
    let mut out = io::stdout().lock();
    if report.rows.is_empty() {
        writeln!(out, "No slot waits in the wait history yet.")?;
    } else {
        writeln!(
            out,
            "{:<12} {:<13} {:>5} {:>8} {:>8}   {:>6} {:>12} {:>8}",
            "Project", "Job", "Waits", "Wait med", "Wait p90", "Starts", "Go→start med", "p90"
        )?;
        for entry in &report.rows {
            row(
                &mut out,
                &entry.project,
                job(entry.job),
                entry.slot_wait,
                entry.go_to_start,
            )?;
        }
        if let Some(projects) = &report.projects {
            writeln!(
                out,
                "\nProject totals (first start: one per ticket with Go in range)"
            )?;
            for entry in projects {
                row(
                    &mut out,
                    &entry.project,
                    "all jobs",
                    entry.slot_wait,
                    entry.go_to_start,
                )?;
                row(
                    &mut out,
                    &entry.project,
                    "first start",
                    None,
                    entry.first_go_to_start,
                )?;
            }
        }
    }
    writeln!(
        out,
        "Idle with work waiting: {} min. Unmeasured (no total recorded yet): {} min.",
        minutes(report.idle.idle_secs),
        minutes(report.idle.unmeasured_secs)
    )?;
    writeln!(
        out,
        "Times in minutes to a tenth; --json gives whole seconds."
    )
}
