//! One reader per checkout. Only publication needs a read newer than a running one.
use super::throttle::RateLimit;
use super::{Duration, Instant, Pull, Remote, forge};
use docket_core::pull::rules::Rules;
use jiff::Timestamp;
use std::sync::Arc;

docket_fsm::machine! {
    states { Idle, Reading, FollowUp, Limited }
    events { Request, Manual, Published, Finished, Superseded, Throttled }
    effects { Fetch, BypassPause }
    refusals { NotReading }
    transitions {
        Idle | Limited + Request => Reading / [Fetch];
        Idle | Limited + Manual => Reading / [Fetch, BypassPause];
        Reading + Manual => Reading / [];
        FollowUp + Manual => FollowUp;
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
    /// The slow tick for a repo nothing on screen or waiting needs fresh.
    Idle,
    Manual,
    Approved,
}

#[derive(Clone)]
pub(super) struct Cache {
    pub(super) remote: Remote,
    pub(super) watched: bool,
    link: Option<docket_core::CodeLink>,
    // Linked rules come from the link; others from each listing read.
    pub(super) rules: Rules,
    pub(super) generation: Arc<()>,
    pub(super) approvals: std::collections::BTreeMap<String, super::approval::Saved>,
    pub(super) recorded: docket_core::pull::recorded::Recorded,
    state: State,
    pub(super) manual: bool,
    started: Instant,
    read: Option<Instant>,
    delay: Duration,
    pub(super) limit: Arc<RateLimit>,
    pub(super) error: Option<String>,
    pub(super) rows: Option<Vec<Pull>>,
    pub(super) collision_roster: Option<docket_core::slots::collision::PullRoster>,
    // Keep withdrawn rows for the existing merge/close wake checks. The flag
    // marks a withdrawal newer than the running listing.
    retired: Vec<(Pull, bool)>,
    pub(super) holders: std::collections::BTreeMap<String, String>,
}
const PERIOD: Duration = Duration::from_secs(60);
/// A repo whose pull requests nobody looks at and no reader waits on.
pub(super) const IDLE_PERIOD: Duration = Duration::from_secs(300);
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
            rules: Rules::Open,
            generation: Arc::new(()),
            approvals: std::collections::BTreeMap::new(),
            recorded: docket_core::pull::recorded::Recorded::default(),
            state: State::Idle,
            manual: false,
            started: now,
            read: None,
            delay: Duration::ZERO,
            limit,
            error: None,
            rows: None,
            collision_roster: None,
            retired: Vec::new(),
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
                rules: link.map_or(Rules::Open, |link| Rules::linked(link.branch.clone())),
                watched,
                state: self.state,
                ..Self::with_limit(self.started, Arc::clone(&self.limit))
            };
        }
    }
    pub(super) fn retire(&mut self, url: &str) {
        self.collision_roster = None;
        if let Some(rows) = &mut self.rows
            && let Some(index) = rows.iter().position(|row| row.url == url)
        {
            self.retired.push((rows.remove(index), true));
        }
    }
    pub(super) fn previous(&self) -> impl Iterator<Item = &Pull> {
        self.rows
            .iter()
            .flatten()
            .chain(self.retired.iter().map(|(row, _)| row))
    }
    /// Recorded and target rules apply: the work branch is not the default branch.
    /// An unresolved work branch shows cards as before; Approve reports the error.
    pub(super) fn restricted(&self) -> bool {
        self.rules.work_branch().is_some()
    }
    pub(super) fn off_target(&self, p: &Pull) -> bool {
        self.rules
            .work_branch()
            .is_some_and(|branch| branch != p.base_ref_name)
    }
    pub(super) fn is_recorded(&self, p: &Pull) -> bool {
        !self.restricted() || self.recorded.recognizes_pull(&p.url, &p.head_ref_name)
    }
    fn direct_parent<'a>(&'a self, p: &Pull) -> Option<&'a Pull> {
        if !self.restricted() || !self.is_recorded(p) || !self.off_target(p) {
            return None;
        }
        self.rows.as_ref()?.iter().find(|q| {
            q.number != p.number && self.is_recorded(q) && q.head_ref_name == p.base_ref_name
        })
    }
    pub(super) fn stacked_parent<'a>(&'a self, p: &Pull) -> Option<&'a Pull> {
        let parent = self.direct_parent(p)?;
        let mut seen = std::collections::BTreeSet::from([p.number]);
        let mut current = parent;
        while seen.insert(current.number) {
            let Some(next) = self.direct_parent(current) else {
                return Some(parent);
            };
            current = next;
        }
        None
    }
    pub(super) fn is_stacked(&self, p: &Pull) -> bool {
        self.stacked_parent(p).is_some()
            || (self.restricted()
                && self.is_recorded(p)
                && self.off_target(p)
                && self.recorded.recognizes_target(&p.base_ref_name))
    }
    pub(super) fn scope(&self, p: &Pull) -> super::decision::Scope {
        if p.explanation.release_target {
            return super::decision::Scope::Release;
        }
        if !self.restricted() {
            return super::decision::Scope::Allowed;
        }
        if !self.is_recorded(p) {
            return super::decision::Scope::Unrecorded;
        }
        if self.is_stacked(p) {
            return super::decision::Scope::Stacked;
        }
        if self.off_target(p) {
            return super::decision::Scope::OtherTarget;
        }
        super::decision::Scope::Allowed
    }
    pub(super) fn approved(&self, p: &Pull) -> bool {
        self.scope(p) == super::decision::Scope::Allowed
            && matches!(self.approvals.get(&p.url), Some(super::approval::Saved::Receipt(head)) if *head == p.head_ref_oid)
    }
    pub(super) fn decision(&self, p: &Pull) -> super::decision::State {
        p.decision(self.approved(p), self.scope(p))
    }
    pub(super) fn waiting(&self, p: &Pull) -> bool {
        p.waiting(self.approved(p), self.scope(p))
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
    pub(super) fn last_read(&self) -> Option<Instant> {
        self.read
    }
    pub(super) fn age(&self, now: Instant) -> Option<String> {
        let seconds = now.saturating_duration_since(self.last_read()?).as_secs();
        Some(format!("read {} ago", crate::view::elapsed_label(seconds)))
    }
    fn advance(&mut self, event: Event, now: Instant) -> bool {
        let Ok(next) = step(self.state, event) else {
            return false;
        };
        self.state = next.to;
        let fetch = next.effects.contains(&Effect::Fetch);
        if fetch {
            for (_, newer) in &mut self.retired {
                *newer = false;
            }
            self.manual = next.effects.contains(&Effect::BypassPause);
            self.started = now;
        }
        fetch
    }
    pub(super) fn request(&mut self, trigger: Trigger, now: Instant) -> bool {
        self.request_at(trigger, now, Timestamp::now())
    }
    pub(super) fn request_at(&mut self, trigger: Trigger, now: Instant, wall: Timestamp) -> bool {
        if trigger != Trigger::Manual && self.limit.active(wall) {
            return false;
        }
        let elapsed = now.saturating_duration_since(self.started);
        let wait = match trigger {
            _ if self.state == State::Limited => Duration::ZERO,
            Trigger::Manual | Trigger::Approved => Duration::ZERO,
            Trigger::Idle if self.error.is_some() => self.delay.max(IDLE_PERIOD),
            _ if self.error.is_some() => self.delay,
            Trigger::Idle => IDLE_PERIOD,
            Trigger::Tick => PERIOD,
            Trigger::Activate => Duration::from_secs(10),
            Trigger::Startup if self.read.is_some() => return false,
            Trigger::Startup | Trigger::Enter | Trigger::Switch => Duration::ZERO,
        };
        if elapsed < wait {
            return false;
        }
        let event = match trigger {
            Trigger::Manual => Event::Manual,
            Trigger::Approved => Event::Published,
            Trigger::Startup
            | Trigger::Enter
            | Trigger::Switch
            | Trigger::Activate
            | Trigger::Tick
            | Trigger::Idle => Event::Request,
        };
        self.advance(event, now)
    }
    pub(super) fn finish(&mut self, result: forge::Listing, now: Instant) -> bool {
        match result {
            Ok(mut rows) => {
                self.collision_roster = if self.retired.iter().any(|(_, newer)| *newer) {
                    None
                } else {
                    let elapsed =
                        jiff::SignedDuration::try_from(now.saturating_duration_since(self.started));
                    self.remote.repo().zip(elapsed.into_iter().next()).and_then(
                        |(repo, elapsed)| {
                            Some(docket_core::slots::collision::PullRoster {
                                repo: repo.slug().to_ascii_lowercase(),
                                at: Timestamp::now().checked_sub(elapsed).into_iter().next()?,
                                open: rows
                                    .iter()
                                    .map(Pull::collision_pin)
                                    .collect::<Option<_>>()?,
                                files: rows
                                    .iter()
                                    .filter_map(|row| {
                                        Some((row.number, row.collision_files.clone()?))
                                    })
                                    .collect(),
                            })
                        },
                    )
                };
                self.retired
                    .retain(|(old, newer)| *newer && rows.iter().any(|row| row.url == old.url));
                rows.retain(|row| !self.retired.iter().any(|(old, _)| old.url == row.url));
                self.rows = Some(rows);
                self.read = Some(now);
                self.error = None;
                self.delay = Duration::ZERO;
            }
            Err(error) => {
                self.collision_roster = None;
                for row in self.rows.iter_mut().flatten() {
                    if !row.review.tickets.is_empty() {
                        row.evidence =
                            super::design::Evidence::Failed("pull request data is stale".into());
                    }
                }
                if error == forge::LIMITED {
                    self.error = Some(self.limit.reset().map_or_else(
                        || error.into(),
                        |reset| {
                            let local = reset.to_zoned(jiff::tz::TimeZone::system());
                            format!(
                                "GitHub rate limit reached. Pull requests refresh again at {}.",
                                local.strftime("%H:%M")
                            )
                        },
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
