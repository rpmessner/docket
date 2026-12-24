//! The handful of VT keys used by inbox. Paste is consumed without storing its contents.
use super::Event;
use docket_platform::terminal::{RawMode, read_ready};
use std::{
    io::{self, Write},
    time::{Duration, Instant},
};

const ESCAPE_DELAY: Duration = Duration::from_millis(50);
const PASTE_END: &[u8] = b"\x1b[201~";

#[derive(Debug)]
pub(super) struct Session {
    _mode: RawMode,
}
impl Session {
    pub(super) fn enter() -> io::Result<Self> {
        let session = Self {
            _mode: RawMode::enter()?,
        };
        control(b"\x1b[?1049h\x1b[?25l\x1b[?2004h")?;
        Ok(session)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        drop(control(b"\x1b[?2004l\x1b[?25h\x1b[?1049l"));
    }
}

fn control(bytes: &[u8]) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(bytes)?;
    out.flush()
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
                // Lowercase opens the review; only a deliberate capital confirms it.
                b'a' => return Some(Input::Action(Event::Prepare)),
                b'A' => return Some(Input::Action(Event::Confirm)),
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
        let mut bytes = [0; 1024];
        match read_ready(&mut bytes, wait)? {
            None => {
                if matches!(self.state, Decoding::Escape(since) if since.elapsed() >= ESCAPE_DELAY)
                {
                    self.state = Decoding::Key;
                    return Ok(vec![Input::Action(Event::Back)]);
                }
                Ok(Vec::new())
            }
            Some(0) => Ok(vec![Input::Quit]),
            Some(count) => Ok(bytes
                .into_iter()
                .take(count)
                .filter_map(|b| self.byte(b))
                .collect()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Event, Input, Keys};

    fn events(keys: &mut Keys, bytes: &[u8]) -> Vec<Event> {
        bytes
            .iter()
            .filter_map(|b| match keys.byte(*b) {
                Some(Input::Action(event)) => Some(event),
                Some(Input::Quit) | None => None,
            })
            .collect()
    }

    #[test]
    fn only_lowercase_a_prepares_and_only_capital_a_confirms() {
        let mut keys = Keys::default();
        assert_eq!(events(&mut keys, b"a"), [Event::Prepare]);
        assert_eq!(events(&mut keys, b"A"), [Event::Confirm]);
        assert_eq!(events(&mut keys, b"\r"), [Event::Open]);
    }

    #[test]
    fn composed_text_and_its_enter_never_prepare_or_confirm() {
        let mut keys = Keys::default();
        let sent = events(&mut keys, b"\x1b[200~aA text\nA\x1b[201~\r");
        assert!(sent.is_empty(), "{sent:?}");
    }
}
