//! Foreman's foreground JSON-lines connection. The ledger, not the pipe or a
//! terminal, is the record of offered work and of messages still owed.
mod actions;
mod ledger;
mod run;

use docket_wire::connect::{DeliveryRefusalReason, FromDocket, FromForeman, RefusalCode, VERSION};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, BufRead as _, Read as _, Write},
    path::Path,
    sync::mpsc::{self, RecvTimeoutError},
    time::{Duration, Instant},
};

pub(crate) use ledger::{Ledger, RunView};

pub(super) fn view(repo: &docket_core::Repository, ticket: &str) -> io::Result<Option<RunView>> {
    let mut view = Ledger::read()?.view(repo, ticket);
    if let Some(run) = &mut view
        && run.is_open()
    {
        run.connected = connected()?;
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
        let mut stdin = io::stdin().lock();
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

#[derive(serde::Serialize)]
struct EndedRun<'a> {
    run: &'a str,
}

pub(super) fn end(args: &crate::Args<'_>) -> Result<(), crate::CliError> {
    let [ticket] = args.words.as_slice() else {
        return Err(crate::usage("give one ticket ID").into());
    };
    let reason = args
        .options
        .get("--reason")
        .map(|reason| reason.trim())
        .filter(|reason| !reason.is_empty())
        .ok_or_else(|| crate::usage("give a nonempty --reason"))?;
    let refused = || crate::usage("End a run from a live owner or coordinator Herdr terminal.");
    let address = std::env::var("HC_TERMINAL_ID").map_err(|_missing_or_invalid| refused())?;
    let snapshot = docket_core::herdr::snapshot()?;
    let role = snapshot.foreman_end_role(&address).ok_or_else(refused)?;
    let root = docket_core::Repository::discover(&std::env::current_dir()?)?;
    let main = docket_core::Repository::main_checkout(&root)?;
    // Probing connected() would race the next hello. Hold the same exclusive
    // lock from before the ledger read until after the atomic write.
    let _connection = connection().map_err(|error| {
        io::Error::other(format!(
            "Cannot end a Foreman run unless disconnected: {error}"
        ))
    })?;
    let run =
        Ledger::read()?.end_disconnected(&main, ticket, &format!("{role} {address}"), reason)?;
    if args.json {
        crate::output::json(&EndedRun { run: &run })?;
    } else {
        writeln!(io::stdout().lock(), "Ended {run} for {ticket}.")?;
    }
    Ok(())
}

pub(super) fn connected() -> io::Result<bool> {
    connected_in(&docket_platform::data_dir()?)
}

pub(super) fn connected_in(data: &Path) -> io::Result<bool> {
    let path = data.join("connect.lock");
    let lock = match File::open(path) {
        Ok(lock) => lock,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    match lock.try_lock_shared() {
        Ok(()) => Ok(false),
        Err(std::fs::TryLockError::WouldBlock) => Ok(true),
        Err(std::fs::TryLockError::Error(error)) => Err(error),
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
    ledger.begin_connection()?;
    let mut output = SessionOutput {
        writer: output,
        line: 0,
        sent: BTreeMap::new(),
    };
    let result = run_session(input, &mut output, &mut ledger, version);
    ledger.notify_disconnect();
    result
}

fn run_session(
    input: &mpsc::Receiver<io::Result<FromForeman>>,
    output: &mut SessionOutput<'_, impl Write>,
    ledger: &mut Ledger,
    version: u32,
) -> io::Result<()> {
    output.send(&FromDocket::Hello {
        version,
        runs: ledger.open_runs(),
    })?;
    output.flush_pending(ledger)?;
    // Give the peer's replay priority over the first admission read.
    let mut polled = Instant::now();
    let mut refreshed: Option<Instant> = None;
    loop {
        match input.recv_timeout(POLL.saturating_sub(polled.elapsed())) {
            Ok(frame) => match frame {
                Ok(frame) => {
                    let active = matches!(
                        frame,
                        FromForeman::Finish { .. } | FromForeman::Refusal { .. }
                    )
                    .then(|| ledger.active().count());
                    // Refusals, like hello and ack, have no ID of their own and are not acknowledged.
                    if let FromForeman::Refusal { id, line, reason } = frame {
                        if id.is_none()
                            && (line == Some(1)
                                || line.is_none()
                                    && reason == DeliveryRefusalReason::UnsupportedVersion)
                        {
                            return ledger.refuse_hello(reason);
                        }
                        if reason != DeliveryRefusalReason::UnsupportedVersion
                            && let Some(id) = output.rejected_id(id.as_deref(), line)
                        {
                            ledger.refuse_delivery(id, reason)?;
                        }
                    } else {
                        for reply in ledger.receive(frame)? {
                            output.send(&reply)?;
                        }
                    }
                    if active.is_some_and(|before| ledger.active().count() < before) {
                        refreshed = None;
                    }
                }
                Err(error) => {
                    output.send(&refusal(None, RefusalCode::Invalid, error.to_string()))?;
                }
            },
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
        if polled.elapsed() >= POLL {
            let refresh = refreshed.is_none_or(|at| at.elapsed() >= REFRESH);
            let legacy = match ledger.poll(refresh) {
                Ok(scheduled) => {
                    for diagnostic in scheduled.diagnostics {
                        output.send(&diagnostic)?;
                    }
                    scheduled.legacy
                }
                Err(error) => {
                    // A failed write might have renamed the ledger already.
                    *ledger = Ledger::read()?;
                    output.send(&refusal(None, RefusalCode::Unavailable, error.to_string()))?;
                    None
                }
            };
            output.flush_pending(ledger)?;
            if let Some((reader, config)) = legacy
                && let Err(error) = crate::slots::Machine::poll_legacy(&reader, &config)
            {
                output.send(&refusal(None, RefusalCode::Unavailable, error.to_string()))?;
            }
            polled = Instant::now();
            if refresh {
                refreshed = Some(polled);
            }
        }
    }
}

struct SessionOutput<'a, W> {
    writer: &'a mut W,
    line: u32,
    sent: BTreeMap<String, BTreeSet<u32>>,
}

impl<W: Write> SessionOutput<'_, W> {
    fn send(&mut self, message: &FromDocket) -> io::Result<()> {
        self.line = self
            .line
            .checked_add(1)
            .ok_or_else(|| io::Error::other("Too many connection lines."))?;
        send(self.writer, message)?;
        if let Some(id) = delivery_id(message) {
            self.sent
                .entry(id.to_owned())
                .or_default()
                .insert(self.line);
        }
        Ok(())
    }

    fn rejected_id<'a>(&'a self, id: Option<&str>, line: Option<u32>) -> Option<&'a str> {
        if let Some(id) = id {
            let (id, lines) = self.sent.get_key_value(id)?;
            return line
                .is_none_or(|line| lines.contains(&line))
                .then_some(id.as_str());
        }
        let line = line?;
        self.sent
            .iter()
            .find_map(|(id, lines)| lines.contains(&line).then_some(id.as_str()))
    }

    fn flush_pending(&mut self, ledger: &Ledger) -> io::Result<()> {
        let pending: BTreeSet<_> = ledger.pending().iter().filter_map(delivery_id).collect();
        self.sent.retain(|id, _| pending.contains(id.as_str()));
        for message in ledger.pending() {
            if ledger.retry_on_reconnect(message)
                && delivery_id(message).is_some_and(|id| self.sent.contains_key(id))
            {
                continue;
            }
            self.send(message)?;
        }
        Ok(())
    }
}

fn delivery_id(message: &FromDocket) -> Option<&str> {
    match message {
        FromDocket::Start { id, .. }
        | FromDocket::Answer { id, .. }
        | FromDocket::Stop { id, .. } => Some(id),
        FromDocket::Hello { .. } | FromDocket::Ack { .. } | FromDocket::Refusal { .. } => None,
    }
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
