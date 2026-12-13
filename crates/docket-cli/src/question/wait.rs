use super::{Action, CliError, ExitCode, Questions, Write, io, output, usage};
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
                output::json(&q)?;
            } else {
                let mut out = io::stdout().lock();
                writeln!(out, "{}", q.header.status.as_str())?;
                if let Some(answer) = q.header.answer {
                    match answer {
                        Action::Write(text) => writeln!(out, "{text}")?,
                        Action::Pick(items) => writeln!(out, "{}", items.join(", "))?,
                        Action::Accept => writeln!(out, "accepted")?,
                        Action::SetAside
                        | Action::AddEvidence(_)
                        | Action::RequestEvidence
                        | Action::Reopen
                        | Action::Withdraw => return Err(usage("invalid recorded answer").into()),
                    }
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
