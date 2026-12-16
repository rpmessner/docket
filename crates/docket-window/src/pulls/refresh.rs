//! One reader per checkout. Only publication needs a read newer than a running one.
use super::{Duration, Instant, Pull, Remote, forge};

docket_fsm::machine! {
    states { Idle, Reading, FollowUp }
    events { Request, Published, Finished, Superseded }
    effects { Fetch }
    refusals { NotReading }
    transitions {
        Idle + Request => Reading / [Fetch];
        Idle + Published => Reading / [Fetch];
        Reading + Request => Reading / [];
        Reading + Published => FollowUp / [];
        FollowUp + Request => FollowUp;
        FollowUp + Published => FollowUp;
        Reading + Finished => Idle / [];
        FollowUp + Finished => Reading / [Fetch];
        Reading | FollowUp + Superseded => Idle / [];
    }
    refuse {
        Idle + Finished => NotReading;
        Idle + Superseded => NotReading;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Trigger {
    Startup,
    Enter,
    Switch,
    Activate,
    Tick,
    Manual,
    Approved,
}

#[derive(Clone)]
pub(super) struct Cache {
    pub(super) remote: Remote,
    pub(super) watched: bool,
    pub(super) approvals: std::collections::BTreeMap<String, super::approval::Saved>,
    state: State,
    started: Instant,
    read: Option<Instant>,
    delay: Duration,
    pub(super) error: Option<&'static str>,
    pub(super) rows: Option<Vec<Pull>>,
    pub(super) holders: std::collections::BTreeMap<String, String>,
}
const PERIOD: Duration = Duration::from_secs(60);
impl Cache {
    pub(super) fn new(now: Instant) -> Self {
        Self {
            remote: Remote::Missing,
            watched: false,
            approvals: std::collections::BTreeMap::new(),
            state: State::Idle,
            started: now,
            read: None,
            delay: Duration::ZERO,
            error: None,
            rows: None,
            holders: std::collections::BTreeMap::new(),
        }
    }
    // A checkout can change upstream while its old reader is still running.
    // Replace the displayed data immediately, not the single-flight guard.
    pub(super) fn retarget(&mut self, remote: &Remote, watched: bool) {
        if &self.remote != remote || self.watched != watched {
            *self = Self {
                remote: remote.clone(),
                watched,
                state: self.state,
                ..Self::new(self.started)
            };
        }
    }
    pub(super) fn approved(&self, p: &Pull) -> bool {
        matches!(self.approvals.get(&p.url), Some(super::approval::Saved::Receipt(head)) if *head == p.head_ref_oid)
    }
    pub(super) fn discard(&mut self, now: Instant) -> bool {
        self.advance(Event::Superseded, now);
        self.remote.repo().is_some() && self.request(Trigger::Startup, now)
    }
    pub(super) fn heading(&self) -> (String, Option<String>) {
        forge::heading(&self.remote)
    }
    pub(super) fn busy(&self) -> bool {
        self.state != State::Idle
    }
    pub(super) fn age(&self, now: Instant) -> Option<String> {
        let seconds = now.saturating_duration_since(self.read?).as_secs();
        Some(format!("read {} ago", crate::view::elapsed_label(seconds)))
    }
    fn advance(&mut self, event: Event, now: Instant) -> bool {
        let Ok(next) = step(self.state, event) else {
            return false;
        };
        self.state = next.to;
        let fetch = next.effects.contains(&Effect::Fetch);
        if fetch {
            self.started = now;
        }
        fetch
    }
    pub(super) fn request(&mut self, trigger: Trigger, now: Instant) -> bool {
        let elapsed = now.saturating_duration_since(self.started);
        let wait = match trigger {
            Trigger::Manual | Trigger::Approved => Duration::ZERO,
            _ if self.error.is_some() => self.delay,
            Trigger::Tick => PERIOD,
            Trigger::Activate => Duration::from_secs(10),
            Trigger::Startup if self.read.is_some() => return false,
            Trigger::Startup | Trigger::Enter | Trigger::Switch => Duration::ZERO,
        };
        if elapsed < wait {
            return false;
        }
        self.advance(
            if trigger == Trigger::Approved {
                Event::Published
            } else {
                Event::Request
            },
            now,
        )
    }
    pub(super) fn finish(&mut self, result: forge::Listing, now: Instant) -> bool {
        match result {
            Ok(rows) => {
                self.rows = Some(rows);
                self.read = Some(now);
                self.error = None;
                self.delay = Duration::ZERO;
            }
            Err(error) => {
                self.error = Some(error);
                for row in self.rows.iter_mut().flatten() {
                    if !row.review.tickets.is_empty() {
                        row.evidence =
                            super::design::Evidence::Failed("pull request data is stale".into());
                    }
                }
                self.delay = self
                    .delay
                    .max(PERIOD)
                    .saturating_mul(2)
                    .min(Duration::from_secs(480));
            }
        }
        self.advance(Event::Finished, now)
    }
}
