use super::{CliError, ExitCode, Questions, Write, io, output, response, usage};
use docket_core::question::State;
use std::{
    thread,
    time::{Duration, Instant},
};

pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<ExitCode, CliError> {
    let (id, timeout) = match args {
        [id] => (id, None),
        [id, flag, value] if flag == "--timeout" => (
            id,
            Some(Duration::from_secs(
                value
                    .parse()
                    .map_err(|_error| usage("timeout must be whole seconds"))?,
            )),
        ),
        _ => return Err(usage("expected wait <id> [--timeout <seconds>]").into()),
    };
    let start = Instant::now();
    // Reopen by name after each sleep: publication replaces the inode. One
    // local file per second, no git, Herdr, directory scan or service per tick.
    let interval = Duration::from_secs(1);
    loop {
        let q = store.show(id)?;
        if matches!(
            q.header.status,
            State::Answered | State::NeedsEvidence | State::Withdrawn
        ) {
            if json {
                output::json(&q).map_err(CliError::Stdout)?;
            } else {
                let mut out = io::stdout().lock();
                writeln!(out, "{}", q.header.status.as_str()).map_err(CliError::Stdout)?;
                if let Some(answer) = q.header.answer {
                    writeln!(out, "{}", response(&answer)).map_err(CliError::Stdout)?;
                }
            }
            return Ok(ExitCode::SUCCESS);
        }
        let delay = timeout.map_or(interval, |limit| {
            limit.saturating_sub(start.elapsed()).min(interval)
        });
        if delay.is_zero() {
            writeln!(io::stderr().lock(), "timed out waiting for {id}")?;
            return Ok(ExitCode::from(124));
        }
        thread::sleep(delay);
    }
}
