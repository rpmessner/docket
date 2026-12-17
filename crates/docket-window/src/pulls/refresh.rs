//! One reader per checkout. Only publication needs a read newer than a running one.
use super::{Duration, Instant, Pull, Remote, forge};
use jiff::Timestamp;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicI64, Ordering},
};

// All local listings in this window spend the same GitHub quota. Keep only
// the deadline, never gh's stderr. Concurrent failures cannot shorten it.
#[derive(Default)]
pub(super) struct RateLimit {
    deadline: AtomicI64,
    probe: Mutex<()>,
}

impl RateLimit {
    fn active(&self, now: Timestamp) -> Option<Timestamp> {
        let Ok(reset) = Timestamp::from_second(self.deadline.load(Ordering::Relaxed)) else {
            return None;
        };
        (reset > now).then_some(reset)
    }

    pub(super) fn paused(&self) -> bool {
        self.active(Timestamp::now()).is_some()
    }

    pub(super) fn observe(&self, stderr: &[u8], lookup: impl FnOnce() -> Option<i64>) -> bool {
        let Ok(reason) = std::str::from_utf8(stderr) else {
            return false;
        };
        let reason = reason.to_ascii_lowercase();
        let secondary = reason.contains("secondary rate limit");
        if !secondary
            && !reason.contains("api rate limit exceeded")
            && !reason.contains("api rate limit already exceeded")
        {
            return false;
        }
        // Only background readers take this lock. If several listings fail at
        // startup, just one asks for the reset, and the UI never waits for gh.
        let _probe = self
            .probe
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if self.paused() {
            return true;
        }
        // The primary reset is unrelated to a secondary throttle. GitHub
        // recommends waiting at least a minute when Retry-After is absent.
        let reset = if secondary { None } else { lookup() };
        let now = Timestamp::now().as_second();
        let until = reset
            .filter(|&s| s > now && s <= now.saturating_add(3600))
            .unwrap_or_else(|| now.saturating_add(120));
        self.deadline.store(until, Ordering::Relaxed);
        true
    }
}

docket_fsm::machine! {
    states { Idle, Reading, FollowUp, Limited }
    events { Request, Published, Finished, Superseded, Throttled }
    effects { Fetch }
    refusals { NotReading }
    transitions {
        Idle | Limited + Request => Reading / [Fetch];
        Idle | Limited + Published => Reading / [Fetch];
        Reading | FollowUp + Throttled => Limited / [];
        Reading + Request => Reading / [];
        Reading + Published => FollowUp / [];
        FollowUp + Request => FollowUp;
        FollowUp + Published => FollowUp;
        Reading + Finished => Idle / [];
        FollowUp + Finished => Reading / [Fetch];
        Reading | FollowUp + Superseded => Idle / [];
    }
    refuse {
        Idle | Limited + Finished => NotReading;
        Idle | Limited + Superseded => NotReading;
        Idle | Limited + Throttled => NotReading;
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
    link: Option<docket_core::CodeLink>,
    pub(super) generation: Arc<()>,
    pub(super) approvals: std::collections::BTreeMap<String, super::approval::Saved>,
    state: State,
    started: Instant,
    read: Option<Instant>,
    delay: Duration,
    pub(super) limit: Arc<RateLimit>,
    pub(super) error: Option<String>,
    pub(super) rows: Option<Vec<Pull>>,
    pub(super) holders: std::collections::BTreeMap<String, String>,
}
const PERIOD: Duration = Duration::from_secs(60);
impl Cache {
    #[cfg(test)]
    pub(super) fn new(now: Instant) -> Self {
        Self::with_limit(now, Arc::default())
    }
    pub(super) fn with_limit(now: Instant, limit: Arc<RateLimit>) -> Self {
        Self {
            remote: Remote::Missing,
            watched: false,
            link: None,
            generation: Arc::new(()),
            approvals: std::collections::BTreeMap::new(),
            state: State::Idle,
            started: now,
            read: None,
            delay: Duration::ZERO,
            limit,
            error: None,
            rows: None,
            holders: std::collections::BTreeMap::new(),
        }
    }
    // A checkout can change upstream while its old reader is still running.
    // Replace the displayed data immediately, not the single-flight guard.
    pub(super) fn retarget(
        &mut self,
        remote: &Remote,
        watched: bool,
        link: Option<&docket_core::CodeLink>,
    ) {
        if &self.remote != remote || self.watched != watched || self.link.as_ref() != link {
            *self = Self {
                remote: remote.clone(),
                link: link.cloned(),
                watched,
                state: self.state,
                ..Self::with_limit(self.started, Arc::clone(&self.limit))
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
        matches!(self.state, State::Reading | State::FollowUp)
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
        self.request_at(trigger, now, Timestamp::now())
    }
    pub(super) fn request_at(&mut self, trigger: Trigger, now: Instant, wall: Timestamp) -> bool {
        if self.limit.active(wall).is_some() {
            return false;
        }
        let elapsed = now.saturating_duration_since(self.started);
        let wait = match trigger {
            _ if self.state == State::Limited => Duration::ZERO,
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
                for row in self.rows.iter_mut().flatten() {
                    if !row.review.tickets.is_empty() {
                        row.evidence =
                            super::design::Evidence::Failed("pull request data is stale".into());
                    }
                }
                if error == forge::LIMITED
                    && let Some(reset) = self.limit.active(Timestamp::now())
                {
                    let local = reset.to_zoned(jiff::tz::TimeZone::system());
                    self.error = Some(format!(
                        "GitHub rate limit reached. Pull requests refresh again at {}.",
                        local.strftime("%H:%M")
                    ));
                    return self.advance(Event::Throttled, now);
                }
                self.error = Some(error.into());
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
