//! A read-only foreground terminal. The reader has no owner-action executor.
mod data;
mod screen;

mod terminal;
use data::{Item, Key, Snapshot};
use docket_platform::terminal::dimensions;
use std::{
    io::{self, IsTerminal, Write},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::{Duration, Instant},
};
use terminal::{Input, Session};

docket_fsm::machine! {
    states { Loading, Queue, Detail }
    events { Settled, Invalidated, Open, Back, Up, Down, Refresh }
    effects { Bind, Previous, Next, ScrollUp, ScrollDown, Read }
    refusals { Inapplicable }
    transitions {
        Loading + Settled => Queue;
        Queue + Settled => Queue;
        Detail + Settled => Detail;
        Detail + Invalidated => Queue;
        Queue + Open => Detail / [Bind];
        Detail + Back => Queue;
        Queue + Up => Queue / [Previous];
        Queue + Down => Queue / [Next];
        Detail + Up => Detail / [ScrollUp];
        Detail + Down => Detail / [ScrollDown];
        Loading + Refresh => Loading / [Read];
        Queue + Refresh => Queue / [Read];
        Detail + Refresh => Detail / [Read];
    }
    refuse {
        Loading | Queue + Invalidated => Inapplicable;
        Loading | Detail + Open => Inapplicable;
        Loading | Queue + Back => Inapplicable;
        Loading + Up => Inapplicable;
        Loading + Down => Inapplicable;
    }
}

const PERIOD: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(80);

#[derive(Debug)]
struct View {
    state: State,
    snapshot: Snapshot,
    selected: Option<Key>,
    detail_scroll: usize,
}

impl View {
    fn new() -> Self {
        Self {
            state: State::Loading,
            snapshot: Snapshot::default(),
            selected: None,
            detail_scroll: 0,
        }
    }

    fn selected_index(&self) -> Option<usize> {
        let key = self.selected.as_ref()?;
        self.snapshot.items.iter().position(|item| &item.key == key)
    }

    fn selected_item(&self) -> Option<&Item> {
        self.snapshot.items.get(self.selected_index()?)
    }

    fn settle(&mut self, snapshot: Snapshot) -> bool {
        let invalidated = self.state == State::Detail
            && self
                .selected_item()
                .is_some_and(|old| !snapshot.items.iter().any(|current| current == old));
        let changed = self.state == State::Loading || self.snapshot != snapshot;
        if !changed {
            return false;
        }
        self.snapshot = snapshot;
        if self.selected_index().is_none() {
            self.selected = self.snapshot.items.first().map(|item| item.key.clone());
        }
        self.apply(if invalidated {
            Event::Invalidated
        } else {
            Event::Settled
        });
        true
    }

    fn apply(&mut self, event: Event) -> (bool, bool) {
        if event == Event::Open && self.selected.is_none() {
            return (false, false);
        }
        let Ok(next) = step(self.state, event) else {
            return (false, false);
        };
        let before = self.state;
        self.state = next.to;
        let mut draw = before != self.state;
        let mut read = false;
        for effect in next.effects {
            match effect {
                Effect::Bind => {
                    self.detail_scroll = 0;
                    read = self
                        .selected_item()
                        .is_some_and(|item| !item.desktop_only());
                }
                Effect::Previous | Effect::Next => {
                    if let Some(index) = self.selected_index() {
                        let index = if *effect == Effect::Previous {
                            index.saturating_sub(1)
                        } else {
                            index.saturating_add(1)
                        };
                        if let Some(item) = self.snapshot.items.get(index)
                            && self.selected.as_ref() != Some(&item.key)
                        {
                            self.selected = Some(item.key.clone());
                            draw = true;
                        }
                    }
                }
                Effect::ScrollUp => {
                    self.detail_scroll = self.detail_scroll.saturating_sub(1);
                    draw = true;
                }
                Effect::ScrollDown => {
                    self.detail_scroll = self.detail_scroll.saturating_add(1);
                    draw = true;
                }
                Effect::Read => read = true,
            }
        }
        (draw, read)
    }
}

fn read_in_background() -> io::Result<Receiver<Snapshot>> {
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name("inbox-reader".into())
        .spawn(move || {
            drop(sender.send(data::read()));
        })?;
    Ok(receiver)
}

fn publish_status(out: &mut impl Write, status: &str) -> io::Result<()> {
    write!(out, "\x1b]7501;state={status}:app=docket-inbox\x1b\\")?;
    out.flush()
}

pub(super) fn run() -> io::Result<()> {
    if !(io::stdin().is_terminal() && io::stdout().is_terminal()) {
        return Err(io::Error::other(
            "docket inbox needs an interactive terminal",
        ));
    }
    let _session = Session::enter()?;
    let mut out = io::stdout().lock();
    let mut input = terminal::Keys::default();
    let mut size = dimensions()?;
    let mut view = View::new();
    let mut status = "working";
    publish_status(&mut out, status)?;
    screen::draw(&mut out, &mut view, size)?;
    let mut reader = Some(read_in_background()?);
    let mut settled_at = Instant::now();
    let mut read_requested = false;
    loop {
        let mut draw = false;
        if let Some(result) = reader.as_ref().map(Receiver::try_recv) {
            let snapshot = match result {
                Ok(snapshot) => Some(snapshot),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(Snapshot::unavailable()),
            };
            if let Some(snapshot) = snapshot {
                settled_at = Instant::now();
                reader = None;
                let next = snapshot.status();
                if status != next {
                    publish_status(&mut out, next)?;
                    status = next;
                }
                draw = view.settle(snapshot);
            }
        }
        for key in input.poll(if draw { Duration::ZERO } else { POLL })? {
            match key {
                Input::Quit => return Ok(()),
                Input::Action(action) => {
                    let (redraw, read) = view.apply(action);
                    draw |= redraw;
                    read_requested |= read;
                }
            }
        }
        let current_size = dimensions()?;
        if current_size != size {
            size = current_size;
            draw = true;
        }
        if reader.is_none() && (read_requested || settled_at.elapsed() >= PERIOD) {
            reader = Some(read_in_background()?);
            read_requested = false;
        }
        if draw {
            screen::draw(&mut out, &mut view, size)?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, State, step};

    #[test]
    fn startup_settlement_is_required_before_opening() {
        assert!(step(State::Loading, Event::Open).is_err());
        assert_eq!(
            step(State::Loading, Event::Settled).unwrap().to,
            State::Queue
        );
        let opened = step(State::Queue, Event::Open).unwrap();
        assert_eq!(opened.to, State::Detail);
        assert_eq!(opened.effects, &[Effect::Bind]);
    }

    #[test]
    fn detail_ends_only_on_back_or_invalidated_input() {
        let refresh = step(State::Detail, Event::Refresh).unwrap();
        assert_eq!(refresh.to, State::Detail);
        assert_eq!(refresh.effects, &[Effect::Read]);
        assert_eq!(
            step(State::Detail, Event::Settled).unwrap().to,
            State::Detail
        );
        assert_eq!(
            step(State::Detail, Event::Invalidated).unwrap().to,
            State::Queue
        );
        assert_eq!(step(State::Detail, Event::Back).unwrap().to, State::Queue);
        assert!(step(State::Detail, Event::Open).is_err());
    }

    #[test]
    fn arrows_select_in_the_queue_and_scroll_in_detail() {
        assert_eq!(
            step(State::Queue, Event::Down).unwrap().effects,
            &[Effect::Next]
        );
        assert_eq!(
            step(State::Detail, Event::Down).unwrap().effects,
            &[Effect::ScrollDown]
        );
    }
}
