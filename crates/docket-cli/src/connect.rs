//! Foreman's foreground JSON-lines connection. The ledger, not the pipe or a
//! terminal, is the record of offered work and of messages still owed.
mod actions;
mod ledger;
mod run;

use docket_wire::connect::{FromDocket, FromForeman, RefusalCode, VERSION};
use std::{
    fs::File,
    io::{self, BufRead as _, BufReader, Read as _, Write},
    sync::mpsc::{self, RecvTimeoutError},
    time::{Duration, Instant},
};

pub(crate) use ledger::{Ledger, RunView};

pub(super) fn view(repo: &docket_core::Repository, ticket: &str) -> io::Result<Option<RunView>> {
    let mut view = Ledger::read()?.view(repo, ticket);
    if let Some(run) = &mut view {
        let path = docket_platform::data_dir()?.join("connect.lock");
        let lock = docket_platform::open_private_lock(&path)?;
        run.connected = match lock.try_lock() {
            Ok(()) => false,
            Err(std::fs::TryLockError::WouldBlock) => true,
            Err(std::fs::TryLockError::Error(error)) => return Err(error),
        };
    }
    Ok(view)
}

const POLL: Duration = Duration::from_secs(2);
// Admission and merge verdicts may call the forge. Local answers and Stop
// do not have to wait for that refresh.
const REFRESH: Duration = Duration::from_secs(15);
const LINE_LIMIT: u64 = 1024 * 1024;

pub(super) fn command(args: &crate::Args<'_>) -> io::Result<()> {
    if !args.words.is_empty() {
        return Err(crate::usage("expected docket connect [--schema]"));
    }
    if args.options.contains_key("--schema") {
        return crate::output::json(&docket_wire::connect::schema());
    }
    let mut output = io::stdout().lock();
    let _connection = match connection() {
        Ok(lock) => lock,
        Err(error) => {
            return send(
                &mut output,
                &refusal(None, RefusalCode::Unavailable, error.to_string()),
            );
        }
    };
    let (send_input, input) = mpsc::sync_channel(8);
    // Detached: if stdout closes or hello is refused, the process can exit
    // without waiting for the peer to close its end of stdin.
    std::thread::spawn(move || {
        let mut stdin = BufReader::new(io::stdin().lock());
        loop {
            let mut bytes = Vec::new();
            let frame = stdin
                .by_ref()
                .take(LINE_LIMIT)
                .read_until(b'\n', &mut bytes);
            match frame {
                Ok(0) => break,
                Ok(_) if bytes.ends_with(b"\n") => {
                    if send_input
                        .send(serde_json::from_slice(&bytes).map_err(io::Error::from))
                        .is_err()
                    {
                        break;
                    }
                }
                Ok(_) => {
                    let error = io::Error::new(
                        io::ErrorKind::InvalidData,
                        "oversize or unterminated frame",
                    );
                    drop(send_input.send(Err(error)));
                    break;
                }
                Err(error) => {
                    drop(send_input.send(Err(error)));
                    break;
                }
            }
        }
    });
    match serve(&input, &mut output) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => send(
            &mut output,
            &refusal(None, RefusalCode::Unavailable, error.to_string()),
        ),
    }
}

fn connection() -> io::Result<File> {
    let dir = docket_platform::data_dir()?;
    std::fs::create_dir_all(&dir)?;
    let lock = docket_platform::open_private_lock(&dir.join("connect.lock"))?;
    lock.try_lock().map_err(|error| {
        io::Error::other(format!("Cannot open the foreman connection: {error}"))
    })?;
    Ok(lock)
}

fn serve(
    input: &mpsc::Receiver<io::Result<FromForeman>>,
    output: &mut impl Write,
) -> io::Result<()> {
    let version = match input.recv() {
        Ok(Ok(FromForeman::Hello { version, .. })) => version,
        Ok(_) => {
            return send(
                output,
                &refusal(None, RefusalCode::Invalid, "Send hello first."),
            );
        }
        Err(_) => return Ok(()),
    };
    if version != VERSION {
        return send(
            output,
            &refusal(
                None,
                RefusalCode::NotAllowed,
                format!("Unsupported version {version}; docket speaks {VERSION}."),
            ),
        );
    }
    let mut ledger = Ledger::read()?;
    send(
        output,
        &FromDocket::Hello {
            version,
            runs: ledger.open_runs(),
        },
    )?;
    flush_pending(output, &ledger)?;
    // Give the peer's replay priority over the first admission read.
    let mut polled = Instant::now();
    let mut refreshed: Option<Instant> = None;
    loop {
        match input.recv_timeout(POLL.saturating_sub(polled.elapsed())) {
            Ok(frame) => match frame {
                Ok(frame) => {
                    let active = matches!(frame, FromForeman::Finish { .. })
                        .then(|| ledger.active().count());
                    for reply in ledger.receive(frame)? {
                        send(output, &reply)?;
                    }
                    if active.is_some_and(|before| ledger.active().count() < before) {
                        refreshed = None;
                    }
                }
                Err(error) => send(
                    output,
                    &refusal(None, RefusalCode::Invalid, error.to_string()),
                )?,
            },
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
        if polled.elapsed() >= POLL {
            let refresh = refreshed.is_none_or(|at| at.elapsed() >= REFRESH);
            match ledger.poll(refresh) {
                Ok(diagnostics) => {
                    for diagnostic in diagnostics {
                        send(output, &diagnostic)?;
                    }
                }
                Err(error) => {
                    // A failed write might have renamed the ledger already.
                    ledger = Ledger::read()?;
                    send(
                        output,
                        &refusal(None, RefusalCode::Unavailable, error.to_string()),
                    )?;
                }
            }
            flush_pending(output, &ledger)?;
            polled = Instant::now();
            if refresh {
                refreshed = Some(polled);
            }
        }
    }
}

fn flush_pending(output: &mut impl Write, ledger: &Ledger) -> io::Result<()> {
    for message in ledger.pending() {
        send(output, message)?;
    }
    Ok(())
}

fn send(output: &mut impl Write, message: &FromDocket) -> io::Result<()> {
    serde_json::to_writer(&mut *output, message)?;
    output.write_all(b"\n")?;
    output.flush()
}

fn refusal(id: Option<String>, code: RefusalCode, message: impl Into<String>) -> FromDocket {
    FromDocket::Refusal {
        id,
        code,
        message: message.into(),
    }
}
