//! A foreground terminal. Reading never writes. The one writer is `approve`, which runs
//! only after the owner boundary is proved and a separate confirmation.
mod approve;
mod data;
mod screen;

mod terminal;
use approve::{Outcome, Owner, Pin};
use data::{Item, Key, Record, Snapshot};
use docket_platform::terminal::dimensions;
use std::{
    io::{self, IsTerminal, Write},
    sync::{
        Arc,
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
    time::{Duration, Instant},
};
use terminal::{Input, Session};

docket_fsm::machine! {
    states { Loading, Queue, Detail, Review, Saving }
    events { Settled, Invalidated, Open, Back, Up, Down, Refresh, Prepare, Confirm, Saved, Refused }
    effects { Bind, Previous, Next, ScrollUp, ScrollDown, Read, Pin, Save }
    refusals { Inapplicable }
    transitions {
        Loading + Settled => Queue;
        Queue + Settled => Queue;
        Detail + Settled => Detail;
        Review + Settled => Review;
        Saving + Settled => Saving;
        Detail | Review + Invalidated => Queue;
        Saving + Invalidated => Saving;
        Queue + Open => Detail / [Bind];
        Detail + Back => Queue;
        Review + Back => Detail;
        Queue + Up => Queue / [Previous];
        Queue + Down => Queue / [Next];
        Detail + Up => Detail / [ScrollUp];
        Detail + Down => Detail / [ScrollDown];
        Review + Up => Review / [ScrollUp];
        Review + Down => Review / [ScrollDown];
        Loading + Refresh => Loading / [Read];
        Queue + Refresh => Queue / [Read];
        Detail + Refresh => Detail / [Read];
        Review + Refresh => Review / [Read];
        Detail + Prepare => Review / [Pin];
        Review + Confirm => Saving / [Save];
        Saving + Saved => Queue / [Read];
        Review | Saving + Refused => Queue / [Read];
    }
    refuse {
        Loading | Queue + Invalidated => Inapplicable;
        Loading | Detail | Review | Saving + Open => Inapplicable;
        Loading | Queue + Back => Inapplicable;
        Saving + Back => Inapplicable;
        Loading + Up => Inapplicable;
        Loading + Down => Inapplicable;
        Saving + Up => Inapplicable;
        Saving + Down => Inapplicable;
        Saving + Refresh => Inapplicable;
        Loading | Queue | Review | Saving + Prepare => Inapplicable;
        Loading | Queue | Detail | Saving + Confirm => Inapplicable;
        Loading | Queue | Detail | Review + Saved => Inapplicable;
        Loading | Queue | Detail + Refused => Inapplicable;
    }
}

const PERIOD: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(80);

const MOVED: &str = "Pull request changed. Nothing approved. Review the new head.";
const CHANGED: &str = "Pull request details changed. Nothing approved. Review it again.";

fn pull_head(item: &Item) -> Option<&str> {
    match &item.record {
        Record::Pull(details) => Some(&details.head),
        Record::Question(_) | Record::Step(_) => None,
    }
}

struct View {
    state: State,
    snapshot: Snapshot,
    selected: Option<Key>,
    detail_scroll: usize,
    owner: Arc<dyn Owner>,
    /// Whether the owner boundary held when the open pull was bound or last prepared.
    can_approve: bool,
    /// The reviewed pull, held only while confirmation is pending.
    pin: Option<Pin>,
    /// The pull handed to the writer; taken once by `take_save`.
    save: Option<Pin>,
    /// The last result, left above the list until the next action.
    notice: Option<(String, bool)>,
}

impl View {
    fn new(owner: Arc<dyn Owner>) -> Self {
        Self {
            state: State::Loading,
            snapshot: Snapshot::default(),
            selected: None,
            detail_scroll: 0,
            owner,
            can_approve: false,
            pin: None,
            save: None,
            notice: None,
        }
    }

    fn take_save(&mut self) -> Option<Pin> {
        self.save.take()
    }

    fn say(&mut self, text: &str, warn: bool) {
        self.notice = Some((text.to_owned(), warn));
    }

    /// Show a finished save and reread. Only a save in flight accepts a result.
    fn finish(&mut self, outcome: &Outcome) -> (bool, bool) {
        let text = outcome.text();
        self.say(&text, !outcome.saved());
        let event = if outcome.saved() {
            Event::Saved
        } else {
            Event::Refused
        };
        let (_, read) = self.apply(event);
        (true, read)
    }

    fn approvable(&self) -> Option<&Item> {
        self.selected_item()
            .filter(|item| matches!(item.record, Record::Pull(_)))
    }

    fn selected_index(&self) -> Option<usize> {
        let key = self.selected.as_ref()?;
        self.snapshot.items.iter().position(|item| &item.key == key)
    }

    fn selected_item(&self) -> Option<&Item> {
        self.snapshot.items.get(self.selected_index()?)
    }

    fn settle(&mut self, snapshot: Snapshot) -> bool {
        let was_reviewing = self.state == State::Review;
        let invalidated = matches!(self.state, State::Detail | State::Review)
            && self
                .selected_item()
                .is_some_and(|old| !snapshot.items.iter().any(|current| current == old));
        let changed = self.state == State::Loading || self.snapshot != snapshot;
        if !changed {
            return false;
        }
        // Claim the head moved only when it did; any other changed input needs a fresh look.
        let note = (invalidated && was_reviewing).then(|| {
            let now = self.selected.as_ref().and_then(|key| {
                snapshot
                    .items
                    .iter()
                    .find(|item| &item.key == key)
                    .and_then(pull_head)
            });
            if self.selected_item().and_then(pull_head) == now {
                CHANGED
            } else {
                MOVED
            }
        });
        self.snapshot = snapshot;
        if self.selected_index().is_none() {
            self.selected = self.snapshot.items.first().map(|item| item.key.clone());
        }
        if let Some(text) = note {
            self.say(text, true);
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
        if matches!(event, Event::Open | Event::Prepare | Event::Confirm) {
            self.notice = None;
        }
        if event == Event::Prepare && self.state == State::Detail {
            // Only a pull request, and only where the boundary holds, reaches Review.
            let Some(item) = self.approvable() else {
                return (false, false);
            };
            if !self.owner.proved(item.root()) {
                self.can_approve = false;
                self.say("Owner access required. Nothing approved.", true);
                return (true, false);
            }
        }
        if event == Event::Confirm
            && self.state == State::Review
            && !self
                .pin
                .as_ref()
                .is_some_and(|pin| self.owner.proved(&pin.root))
        {
            self.can_approve = false;
            self.say("Owner access required. Nothing approved.", true);
            return self.apply(Event::Refused);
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
                    self.can_approve = self
                        .approvable()
                        .is_some_and(|item| self.owner.proved(item.root()));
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
                Effect::Pin => {
                    self.detail_scroll = 0;
                    self.pin = self.approvable().and_then(|item| {
                        if let Record::Pull(details) = &item.record {
                            Some(Pin {
                                root: item.root().to_owned(),
                                details: (**details).clone(),
                            })
                        } else {
                            None
                        }
                    });
                    draw = true;
                }
                Effect::Save => {
                    self.save = self.pin.take();
                    draw = true;
                }
            }
        }
        if self.state != State::Review {
            self.pin = None;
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

fn save_in_background(pin: Pin, owner: Arc<dyn Owner>) -> io::Result<Receiver<Outcome>> {
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name("inbox-approve".into())
        .spawn(move || {
            drop(sender.send(approve::save(&pin, owner.as_ref(), None)));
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
    let owner: Arc<dyn Owner> = Arc::new(approve::Deployment);
    let mut view = View::new(Arc::clone(&owner));
    let mut status = "working";
    publish_status(&mut out, status)?;
    screen::draw(&mut out, &mut view, size)?;
    let mut reader = Some(read_in_background()?);
    let mut settled_at = Instant::now();
    let mut read_requested = false;
    let mut saving: Option<Receiver<Outcome>> = None;
    loop {
        let mut draw = false;
        if let Some(result) = saving.as_ref().map(Receiver::try_recv) {
            let outcome = match result {
                Ok(outcome) => Some(outcome),
                Err(TryRecvError::Empty) => None,
                // The writer died: never retry. The reread shows what is on record.
                Err(TryRecvError::Disconnected) => Some(Outcome::Refused(
                    "Check the record before trying again.".into(),
                )),
            };
            if let Some(outcome) = outcome {
                saving = None;
                let (redraw, read) = view.finish(&outcome);
                draw |= redraw;
                read_requested |= read;
            }
        }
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
                    let before = view.state;
                    let (redraw, read) = view.apply(action);
                    draw |= redraw;
                    read_requested |= read;
                    if let Some(pin) = view.take_save() {
                        saving = Some(save_in_background(pin, Arc::clone(&owner))?);
                    }
                    // Keys that arrived with the one that opened Review were not
                    // answers to what it shows. Confirmation needs a later key.
                    if before != State::Review && view.state == State::Review {
                        break;
                    }
                }
            }
        }
        let current_size = dimensions()?;
        if current_size != size {
            size = current_size;
            draw = true;
        }
        if reader.is_none()
            && saving.is_none()
            && (read_requested || settled_at.elapsed() >= PERIOD)
        {
            reader = Some(read_in_background()?);
            read_requested = false;
        }
        if draw {
            screen::draw(&mut out, &mut view, size)?;
        }
    }
}

#[cfg(test)]
mod approve_tests;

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
