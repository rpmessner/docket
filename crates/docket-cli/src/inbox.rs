//! A foreground terminal for the needs-you list. It writes only through `write`, after the
//! owner boundary is proved and a separate review and send.
mod approve;
mod data;
mod screen;
mod write;

mod terminal;
use data::{Item, Key, Snapshot};
use docket_platform::terminal::dimensions;
use std::collections::BTreeSet;
use std::{
    io::{self, IsTerminal, Write},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::{Duration, Instant},
};
use terminal::{Input, Mode, Session};

docket_fsm::machine! {
    states { Loading, Queue, Detail, Compose, Review, Saving }
    events {
        Settled, Invalidated, Open, Back, Up, Down, Refresh,
        Edit, Prepare, Confirm, Revoked, Saved, Failed
    }
    effects { Bind, Previous, Next, ScrollUp, ScrollDown, Read, Send, Clear }
    refusals { Inapplicable }
    transitions {
        Loading + Settled => Queue;
        Queue + Settled => Queue;
        Detail + Settled => Detail;
        Compose + Settled => Compose;
        Review + Settled => Review;
        Saving + Settled => Saving;
        Detail | Compose | Review + Invalidated => Queue / [Clear];
        Queue + Open => Detail / [Bind];
        Detail + Back => Queue;
        Compose | Review + Back => Detail / [Clear];
        Queue + Up => Queue / [Previous];
        Queue + Down => Queue / [Next];
        Detail + Up => Detail / [ScrollUp];
        Detail + Down => Detail / [ScrollDown];
        Review + Up => Review / [ScrollUp];
        Review + Down => Review / [ScrollDown];
        Loading + Refresh => Loading / [Read];
        Queue + Refresh => Queue / [Read];
        Detail + Refresh => Detail / [Read];
        Compose + Refresh => Compose / [Read];
        Review + Refresh => Review / [Read];
        Detail + Edit => Compose;
        Detail | Compose + Prepare => Review;
        Review + Confirm => Saving / [Send];
        Review + Revoked => Queue / [Clear, Read];
        Saving + Saved => Queue / [Clear, Read];
        Saving + Failed => Queue / [Clear, Read];
    }
    refuse {
        Loading | Queue + Invalidated => Inapplicable;
        Saving + Invalidated => Inapplicable;
        Loading | Detail | Saving + Open => Inapplicable;
        Compose | Review + Open => Inapplicable;
        Loading | Queue | Saving + Back => Inapplicable;
        Loading | Compose | Saving + Up => Inapplicable;
        Loading | Compose | Saving + Down => Inapplicable;
        Saving + Refresh => Inapplicable;
        Loading | Queue | Compose | Review | Saving + Edit => Inapplicable;
        Loading | Queue | Review | Saving + Prepare => Inapplicable;
        Loading | Queue | Detail | Compose | Saving + Confirm => Inapplicable;
        Loading | Queue | Detail | Compose | Saving + Revoked => Inapplicable;
        Loading | Queue | Detail | Compose | Review + Saved => Inapplicable;
        Loading | Queue | Detail | Compose | Review + Failed => Inapplicable;
    }
}

const PERIOD: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(80);

const DRAFT_LIMIT: usize = 8000;

const MOVED: &str = "Pull request changed. Nothing approved. Review the new head.";
const CHANGED: &str = "Pull request details changed. Nothing approved. Review it again.";

fn pull_head(item: &Item) -> Option<&str> {
    match &item.record {
        data::Record::Pull(details) => Some(&details.head),
        data::Record::Question(_) | data::Record::Step(_) => None,
    }
}

struct View {
    state: State,
    snapshot: Snapshot,
    selected: Option<Key>,
    detail_scroll: usize,
    boundary: Box<dyn write::Boundary>,
    // Owner boundary as last checked for the open item; never trusted for a send.
    writable: bool,
    marks: BTreeSet<usize>,
    draft: Option<write::Draft>,
    text: String,
    intent: Option<write::Intent>,
    job: Option<write::Job>,
    banner: Option<String>,
}

impl View {
    fn new() -> Self {
        Self::with_boundary(Box::<write::Host>::default())
    }

    fn with_boundary(boundary: Box<dyn write::Boundary>) -> Self {
        Self {
            state: State::Loading,
            snapshot: Snapshot::default(),
            selected: None,
            detail_scroll: 0,
            boundary,
            writable: false,
            marks: BTreeSet::new(),
            draft: None,
            text: String::new(),
            intent: None,
            job: None,
            banner: None,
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
        if self.state == State::Saving {
            // The in-flight write keeps the record it was sent against.
            return false;
        }
        let invalidated = matches!(self.state, State::Detail | State::Compose | State::Review)
            && self
                .selected_item()
                .is_some_and(|old| !snapshot.items.iter().any(|current| current == old));
        let changed = self.state == State::Loading || self.snapshot != snapshot;
        if !changed {
            return false;
        }
        // Claim the head moved only when it did; any other changed input needs a fresh look.
        let note = (invalidated
            && self.state == State::Review
            && self.intent == Some(write::Intent::Approve))
        .then(|| {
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
        self.apply(if invalidated {
            Event::Invalidated
        } else {
            Event::Settled
        });
        if note.is_some() {
            self.banner = note.map(str::to_owned);
        }
        true
    }

    fn clear_write(&mut self) {
        self.marks.clear();
        self.draft = None;
        self.text.clear();
        self.intent = None;
        self.job = None;
    }

    fn check_boundary(&mut self) -> bool {
        self.writable = self
            .selected_item()
            .is_some_and(|item| self.boundary.proved(item.root()));
        self.writable
    }

    /// A key press in the open item or its review. Letters and digits never reach a write
    /// without the owner boundary, a prepared review, and then the separate send key.
    fn press(&mut self, key: char) -> (bool, bool) {
        match self.state {
            State::Detail => self.press_detail(key),
            State::Review
                if self
                    .intent
                    .as_ref()
                    .is_some_and(|intent| intent.confirm_key() == key) =>
            {
                self.confirm()
            }
            State::Loading | State::Queue | State::Compose | State::Review | State::Saving => {
                (false, false)
            }
        }
    }

    fn press_detail(&mut self, key: char) -> (bool, bool) {
        let plan = self
            .selected_item()
            .and_then(|item| write::plan(item, key))
            .or_else(|| self.marked_plan(key));
        let Some(plan) = plan else {
            return (false, false);
        };
        self.banner = None;
        if !self.check_boundary() {
            self.banner = Some("Owner access required".into());
            return (true, false);
        }
        match plan {
            write::Plan::Mark(index) => {
                if !self.marks.remove(&index) {
                    self.marks.insert(index);
                }
                (true, false)
            }
            write::Plan::Compose(draft) => {
                self.draft = Some(draft);
                self.text.clear();
                self.apply(Event::Edit)
            }
            write::Plan::Send(intent) => self.prepare(intent),
        }
    }

    // `p` reviews the marked options of a multi-choice question.
    fn marked_plan(&self, key: char) -> Option<write::Plan> {
        let item = self.selected_item()?;
        let data::Record::Question(q) = &item.record else {
            return None;
        };
        let picked = write::marked(q, &self.marks);
        (key == 'p' && q.header.kind == docket_core::question::Kind::Multi && !picked.is_empty())
            .then_some(write::Plan::Send(write::Intent::Pick(picked)))
    }

    fn prepare(&mut self, intent: write::Intent) -> (bool, bool) {
        self.intent = Some(intent);
        self.detail_scroll = 0;
        let result = self.apply(Event::Prepare);
        if self.state != State::Review {
            self.intent = None;
        }
        result
    }

    /// Enter in the compose text, a separate key from the paste that filled it.
    fn submit(&mut self) -> (bool, bool) {
        let Some(draft) = self.draft.filter(|_| self.state == State::Compose) else {
            return (false, false);
        };
        if !self.check_boundary() {
            self.banner = Some("Owner access required".into());
            self.apply(Event::Back);
            return (true, false);
        }
        match draft.intent(&self.text) {
            Ok(intent) => self.prepare(intent),
            Err(reason) => {
                self.banner = Some(reason.into());
                (true, false)
            }
        }
    }

    /// Text typed or pasted into the draft. Controls other than newlines never enter it.
    fn type_text(&mut self, text: &str) -> bool {
        if self.state != State::Compose {
            return false;
        }
        for c in text.chars() {
            let c = if c == '\r' { '\n' } else { c };
            if self.text.chars().count() < DRAFT_LIMIT && (c == '\n' || !c.is_control()) {
                self.text.push(c);
            }
        }
        self.banner = None;
        true
    }

    fn backspace(&mut self) -> bool {
        self.state == State::Compose && self.text.pop().is_some()
    }

    fn confirm(&mut self) -> (bool, bool) {
        let job = self
            .intent
            .clone()
            .zip(self.selected_item())
            .and_then(|(intent, item)| write::Job::new(item, intent));
        let Some(job) = job else {
            return (false, false);
        };
        if !self.check_boundary() {
            let result = self.apply(Event::Revoked);
            self.banner = Some("Owner access required".into());
            return result;
        }
        self.job = Some(job);
        let result = self.apply(Event::Confirm);
        if self.state != State::Saving {
            self.job = None;
        }
        result
    }

    fn finish(&mut self, done: &write::Done) -> (bool, bool) {
        let saved = self
            .intent
            .as_ref()
            .map_or("Saved", write::Intent::saved_label);
        let (event, banner) = match done {
            write::Done::Saved(write::Notice::NotDelivered) => {
                (Event::Saved, format!("{saved}; notice not delivered"))
            }
            write::Done::Saved(_) => (Event::Saved, saved.to_owned()),
            write::Done::Moved => (Event::Failed, MOVED.to_owned()),
            write::Done::Refused(reason) if self.intent == Some(write::Intent::Approve) => {
                (Event::Failed, format!("Nothing approved. {reason}"))
            }
            write::Done::Refused(reason) => (Event::Failed, format!("Not saved: {reason}")),
            write::Done::Unknown => (
                Event::Failed,
                "Check the record before trying again".to_owned(),
            ),
        };
        let result = self.apply(event);
        self.banner = Some(banner);
        result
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
                    self.banner = None;
                    self.clear_write();
                    self.check_boundary();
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
                // The loop takes the job set by `confirm`; nothing else sends.
                Effect::Send => draw = true,
                Effect::Clear => self.clear_write(),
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

fn write_in_background(job: write::Job) -> io::Result<Receiver<write::Done>> {
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name("inbox-writer".into())
        .spawn(move || {
            drop(sender.send(write::execute(&job)));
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
    let mut saving: Option<Receiver<write::Done>> = None;
    loop {
        let mut draw = false;
        if let Some(result) = saving.as_ref().map(Receiver::try_recv) {
            let done = match result {
                Ok(done) => Some(done),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(write::Done::Unknown),
            };
            if let Some(done) = done {
                saving = None;
                // A read begun before the save would show the record as it was.
                reader = None;
                let (redraw, read) = view.finish(&done);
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
        input.mode = if view.state == State::Compose {
            Mode::Text
        } else {
            Mode::Keys
        };
        for key in input.poll(if draw { Duration::ZERO } else { POLL })? {
            let before = view.state;
            let (redraw, read) = match key {
                Input::Quit => return Ok(()),
                Input::Action(action) => view.apply(action),
                Input::Press(c) => view.press(c),
                Input::Text(text) => (view.type_text(&text), false),
                Input::Backspace => (view.backspace(), false),
                Input::Submit => view.submit(),
            };
            draw |= redraw;
            read_requested |= read;
            // Keys that arrived with the one opening a review were not answers to it.
            if before != State::Review && view.state == State::Review {
                break;
            }
            // At most one send: `confirm` set the job only on the move into Saving.
            if saving.is_none()
                && let Some(job) = view.job.take()
            {
                saving = Some(write_in_background(job)?);
            }
        }
        let current_size = dimensions()?;
        if current_size != size {
            size = current_size;
            draw = true;
        }
        if reader.is_none()
            && view.state != State::Saving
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
mod scenarios;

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
