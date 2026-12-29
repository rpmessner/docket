//! The handful of VT keys used by inbox. Pasted text is kept only while composing a draft.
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
    /// A letter or digit outside compose text.
    Press(char),
    /// Typed or pasted text while composing.
    Text(String),
    Backspace,
    /// Enter in compose text, never the one that follows a paste.
    Submit,
    Quit,
}

const PASTE_LIMIT: usize = 32 * 1024;

/// Valid text from `bytes`; an incomplete character at the end stays in `bytes` for more input.
fn take_text(bytes: &mut Vec<u8>) -> String {
    let mut text = String::new();
    let mut tail = 0;
    let mut chunks = bytes.utf8_chunks().peekable();
    while let Some(chunk) = chunks.next() {
        text.push_str(chunk.valid());
        if chunks.peek().is_none() {
            tail = chunk.invalid().len();
        }
    }
    let keep = bytes.len().saturating_sub(tail);
    bytes.drain(..keep);
    text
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

/// Whether bytes are keys or text for a draft.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    Keys,
    Text,
}

#[derive(Debug, Default)]
pub(super) struct Keys {
    state: Decoding,
    // Herdr compose sends Enter after bracketed paste. This survives a read or
    // refresh boundary; it is not a time-based guess about the next Enter.
    after_paste: bool,
    pub(super) mode: Mode,
    paste: Vec<u8>,
    typed: Vec<u8>,
}

impl Keys {
    fn byte(&mut self, b: u8) -> Option<Input> {
        match std::mem::take(&mut self.state) {
            Decoding::Key => match b {
                0x1b => self.state = Decoding::Escape(Instant::now()),
                b'\r' | b'\n' if std::mem::take(&mut self.after_paste) => (),
                3 => return Some(Input::Quit),
                _ if self.mode == Mode::Text => match b {
                    b'\r' | b'\n' => return Some(Input::Submit),
                    0x7f | 0x08 => return Some(Input::Backspace),
                    0x20.. => self.typed.push(b),
                    _ => (),
                },
                b'\r' | b'\n' => return Some(Input::Action(Event::Open)),
                b'r' => return Some(Input::Action(Event::Refresh)),
                b if b.is_ascii_alphanumeric() => return Some(Input::Press(char::from(b))),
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
                    // The end marker's own bytes were collected on the way.
                    let keep = self
                        .paste
                        .len()
                        .saturating_sub(PASTE_END.len().saturating_sub(1));
                    self.paste.truncate(keep);
                    let mut paste = std::mem::take(&mut self.paste);
                    let text = take_text(&mut paste);
                    if self.mode == Mode::Text {
                        return Some(Input::Text(text));
                    }
                } else {
                    if self.paste.len() < PASTE_LIMIT.saturating_add(PASTE_END.len()) {
                        self.paste.push(b);
                    }
                    self.state = Decoding::Paste(next);
                }
            }
        }
        None
    }

    fn typed_text(&mut self) -> Option<Input> {
        if self.mode != Mode::Text {
            self.typed.clear();
            return None;
        }
        let text = take_text(&mut self.typed);
        (!text.is_empty()).then_some(Input::Text(text))
    }

    fn feed(&mut self, bytes: &[u8]) -> Vec<Input> {
        let mut inputs = Vec::new();
        for b in bytes {
            // Text typed before a control key reaches the draft first.
            let before = self.typed.len();
            let input = self.byte(*b);
            if input.is_some() && before > 0 {
                inputs.extend(self.typed_text());
            }
            inputs.extend(input);
        }
        inputs.extend(self.typed_text());
        inputs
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
            Some(count) => Ok(self.feed(bytes.get(..count).unwrap_or_default())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Input, Keys, Mode};

    fn feed(keys: &mut Keys, bytes: &[u8]) -> Vec<Input> {
        keys.feed(bytes)
    }

    fn describe(inputs: &[Input]) -> Vec<String> {
        inputs
            .iter()
            .map(|i| match i {
                Input::Text(t) => format!("text:{t:?}"),
                Input::Submit => "submit".into(),
                Input::Backspace => "backspace".into(),
                Input::Press(c) => format!("press:{c}"),
                Input::Action(e) => format!("{e:?}"),
                Input::Quit => "quit".into(),
            })
            .collect()
    }

    #[test]
    fn a_compose_paste_fills_the_draft_and_its_enter_submits_nothing() {
        let mut keys = Keys {
            mode: Mode::Text,
            ..Keys::default()
        };
        let got = feed(&mut keys, b"\x1b[200~s\nsend it\x1b[201~\r");
        assert_eq!(describe(&got), ["text:\"s\\nsend it\""]);
        // Only a later Enter, not part of the paste, asks for the review.
        assert_eq!(describe(&feed(&mut keys, b"\r")), ["submit"]);
    }

    #[test]
    fn typed_text_reaches_the_draft_before_the_control_key_that_follows() {
        let mut keys = Keys {
            mode: Mode::Text,
            ..Keys::default()
        };
        let got = feed(&mut keys, "dr é\x7f\r".as_bytes());
        assert_eq!(describe(&got), ["text:\"dr é\"", "backspace", "submit"]);
    }

    #[test]
    fn outside_compose_letters_are_key_presses_and_pastes_are_dropped() {
        let mut keys = Keys::default();
        let got = feed(&mut keys, b"a\x1b[200~secret\x1b[201~\rr");
        assert_eq!(describe(&got), ["press:a", "Refresh"]);
    }
}
