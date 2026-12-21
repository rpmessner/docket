//! The handful of VT keys used by inbox. Paste is consumed without storing its contents.
use super::Event;
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    termios::{self, OptionalActions, Termios},
};
use std::{
    io::{self, Write},
    time::{Duration, Instant},
};

const ESCAPE_DELAY: Duration = Duration::from_millis(50);
const PASTE_END: &[u8] = b"\x1b[201~";

#[derive(Debug)]
pub(super) struct Session(Termios);
impl Session {
    pub(super) fn enter() -> io::Result<Self> {
        let stdin = io::stdin();
        let original = termios::tcgetattr(&stdin)?;
        let mut raw = original.clone();
        raw.make_raw();
        termios::tcsetattr(&stdin, OptionalActions::Flush, &raw)?;
        let session = Self(original);
        control(b"\x1b[?1049h\x1b[?25l\x1b[?2004h")?;
        Ok(session)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        drop(control(b"\x1b[?2004l\x1b[?25h\x1b[?1049l"));
        if let Err(error) = termios::tcsetattr(io::stdin(), OptionalActions::Flush, &self.0) {
            drop(writeln!(
                io::stderr().lock(),
                "Could not restore terminal mode: {error}"
            ));
        }
    }
}

fn control(bytes: &[u8]) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(bytes)?;
    out.flush()
}

pub(super) fn size() -> io::Result<(u16, u16)> {
    let size = termios::tcgetwinsize(io::stdout())?;
    Ok((size.ws_col, size.ws_row))
}

#[derive(Debug)]
pub(super) enum Input {
    Action(Event),
    Quit,
}

#[derive(Debug, Default)]
enum Decoding {
    #[default]
    Key,
    Escape(Instant),
    Csi(Vec<u8>),
    Ss3,
    Paste(usize),
}

#[derive(Debug, Default)]
pub(super) struct Keys {
    state: Decoding,
    // Herdr compose sends Enter after bracketed paste. This survives a read or
    // refresh boundary; it is not a time-based guess about the next Enter.
    after_paste: bool,
}

impl Keys {
    fn byte(&mut self, b: u8) -> Option<Input> {
        match std::mem::take(&mut self.state) {
            Decoding::Key => match b {
                0x1b => self.state = Decoding::Escape(Instant::now()),
                b'\r' | b'\n' if std::mem::take(&mut self.after_paste) => (),
                b'\r' | b'\n' => return Some(Input::Action(Event::Open)),
                b'r' => return Some(Input::Action(Event::Refresh)),
                3 => return Some(Input::Quit),
                _ => (),
            },
            Decoding::Escape(_) => match b {
                b'[' => self.state = Decoding::Csi(Vec::new()),
                b'O' => self.state = Decoding::Ss3,
                0x1b => {
                    self.state = Decoding::Escape(Instant::now());
                    return Some(Input::Action(Event::Back));
                }
                _ => (),
            },
            Decoding::Csi(mut params) => {
                if (0x40..=0x7e).contains(&b) {
                    match (params.as_slice(), b) {
                        (b"200", b'~') => self.state = Decoding::Paste(0),
                        (b"", b'A') => return Some(Input::Action(Event::Up)),
                        (b"", b'B') => return Some(Input::Action(Event::Down)),
                        _ => (),
                    }
                } else {
                    if params.len() < 8 {
                        params.push(b);
                    }
                    self.state = Decoding::Csi(params);
                }
            }
            Decoding::Ss3 => match b {
                b'A' => return Some(Input::Action(Event::Up)),
                b'B' => return Some(Input::Action(Event::Down)),
                _ => (),
            },
            Decoding::Paste(matched) => {
                let next = if PASTE_END.get(matched) == Some(&b) {
                    matched.saturating_add(1)
                } else {
                    usize::from(b == 0x1b)
                };
                if next == PASTE_END.len() {
                    self.after_paste = true;
                } else {
                    self.state = Decoding::Paste(next);
                }
            }
        }
        None
    }

    pub(super) fn poll(&mut self, wait: Duration) -> io::Result<Vec<Input>> {
        let wait = if let Decoding::Escape(since) = self.state {
            wait.min(ESCAPE_DELAY.saturating_sub(since.elapsed()))
        } else {
            wait
        };
        let stdin = io::stdin();
        let mut fds = [PollFd::new(&stdin, PollFlags::IN)];
        let timeout = Timespec {
            tv_sec: i64::try_from(wait.as_secs()).map_err(io::Error::other)?,
            tv_nsec: wait.subsec_nanos().into(),
        };
        match poll(&mut fds, Some(&timeout)) {
            Ok(0) | Err(rustix::io::Errno::INTR) => {
                if matches!(self.state, Decoding::Escape(since) if since.elapsed() >= ESCAPE_DELAY)
                {
                    self.state = Decoding::Key;
                    return Ok(vec![Input::Action(Event::Back)]);
                }
                Ok(Vec::new())
            }
            Ok(_) => {
                let mut bytes = [0; 1024];
                // Read the descriptor directly: std::io::Stdin can retain bytes
                // in its buffer after the descriptor stops polling as readable.
                let count = rustix::io::read(&stdin, &mut bytes)?;
                if count == 0 {
                    return Ok(vec![Input::Quit]);
                }
                Ok(bytes
                    .into_iter()
                    .take(count)
                    .filter_map(|b| self.byte(b))
                    .collect())
            }
            Err(error) => Err(error.into()),
        }
    }
}
