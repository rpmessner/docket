//! `docket capacity report`: the slot-wait report from the wait history. Read
//! only the history file; never Go marks, tickets or Herdr, so it works after
//! close and outside any repository.
use crate::{CliError, output};
use docket_core::slots::{
    JobKind,
    history::History,
    report::{self, Report, Stat},
};
use std::io::{self, Write};

/// Print the report: JSON with seconds, or a small table in minutes.
pub(crate) fn read(json: bool) -> Result<(), CliError> {
    let dir = docket_platform::data_dir()?;
    let report = report::report(&History::new(&dir).read_replay()?);
    if json {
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
        for row in &report.rows {
            let (waits, wait_median, wait_p90) = cells(row.slot_wait);
            let (starts, start_median, start_p90) = cells(row.go_to_start);
            writeln!(
                out,
                "{:<12} {:<13} {:>5} {:>8} {:>8}   {:>6} {:>12} {:>8}",
                row.project,
                job(row.job),
                waits,
                wait_median,
                wait_p90,
                starts,
                start_median,
                start_p90
            )?;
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
