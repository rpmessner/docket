//! Keep routes window-local. Restore undelivered work by subject, not by destination.
use crate::{Shell, model};
use docket_core::{
    pickup::Pickup,
    question::delivery::{DeliveryError, Wake},
};
use gpui::{AppContext, Context};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

pub(super) type Ledger = BTreeMap<PathBuf, Receipts>;

#[derive(Clone)]
pub(super) struct PullSubject {
    pub ticket: Option<String>,
    // Only an approval and merge both observed without scopes use the old holder rule.
    pub legacy_merge: bool,
}
impl PullSubject {
    pub(super) fn new(ticket: Option<String>) -> Self {
        Self {
            ticket,
            legacy_merge: false,
        }
    }
}
#[derive(Clone, Default)]
pub(super) struct Receipts {
    saved: Option<store::Book>,
    capped: Vec<docket_core::owner_ops::notice_book::Subject>,
    replay: round::Replay,
    problem: Option<String>,
    known: std::collections::BTreeSet<String>,
    destinations: BTreeMap<String, String>,
    ids: BTreeMap<String, Entry>,
    unclaimed: BTreeMap<String, jiff::Timestamp>,
}
impl Receipts {
    fn save_result(&mut self, model: Option<&model::Model>, root: &Path) {
        if let Some(repo) = model
            .and_then(|m| m.repos.iter().find(|r| r.root == root))
            .and_then(model::Checkout::readable)
        {
            self.save(repo);
        }
    }

    fn finish(
        &mut self,
        repo: &docket_core::Repository,
        model: &model::Model,
        refresh: bool,
        pulls: &crate::pulls::Feed,
        cx: &Context<Shell>,
    ) -> bool {
        self.observe(model, &repo.root);
        if !self.save(repo) {
            return false;
        }
        if refresh {
            self.resume(repo, model, pulls, BACKOFF, cx);
        }
        true
    }

    fn sync(&mut self, queue: &std::collections::BTreeSet<String>) {
        self.ids.retain(|id, _| queue.contains(id));
        self.destinations.retain(|id, _| queue.contains(id));
        self.unclaimed.retain(|id, _| queue.contains(id));
    }

    fn observe(&mut self, model: &model::Model, root: &Path) {
        self.known = model
            .coordinator(root)
            .into_iter()
            .chain(
                model
                    .scopes
                    .get(root)
                    .into_iter()
                    .flat_map(|scopes| scopes.values())
                    .filter_map(docket_core::coordinator::Route::own_address),
            )
            .map(str::to_owned)
            .collect();
    }

    fn withdraw(&mut self, id: &str, building: bool) {
        self.unclaimed.remove(id);
        if let Some(entry) = self.ids.get_mut(id) {
            entry.advance(Notice::Withdraw);
            if building {
                entry.apply(Response::Retire);
            } else {
                // Releasing the last wait starts a new ready interval.
                self.ids.remove(id);
            }
        }
    }

    fn claimed(&mut self, id: &str, status: docket_core::Status) -> bool {
        if status == docket_core::Status::InProgress
            && let Some(entry) = self.ids.get_mut(id)
            && entry.initial_status != status
        {
            entry.advance(Notice::Withdraw);
            entry.apply(Response::Retire);
            return true;
        }
        false
    }

    fn may_offer_ready(
        &mut self,
        ticket: &docket_core::Ticket,
        pickup: Pickup,
        may_wake: bool,
        building: bool,
    ) -> bool {
        let id = &ticket.id;
        if pickup != Pickup::Unclaimed {
            self.withdraw(id, building);
            return false;
        }
        if self.claimed(id, ticket.status()) {
            return false;
        }
        if may_wake {
            return true;
        }
        if !self
            .ids
            .get(id)
            .is_some_and(|entry| entry.state == Receipt::Uncertain)
        {
            self.withdraw(id, building);
        }
        false
    }

    fn changed(&mut self, id: &str, address: Option<&str>) -> bool {
        let Some(target) = address else { return false };
        if self.destinations.get(id).is_some_and(|a| a == target)
            || self
                .ids
                .get_mut(id)
                .is_some_and(|entry| entry.apply(Response::Redirect) != Some(Action::Rebatch))
        {
            return false;
        }
        self.destinations.insert(id.to_owned(), target.to_owned());
        self.ids.remove(id).is_some() || !self.known.contains(target)
    }
}
mod deferred;
pub(crate) mod far;
mod pending;
pub(super) mod receipt;
mod round;
mod store;
use pending::{Event as Notice, State as Pending};
use receipt::{Effect as Action, Event as Response, State as Receipt};

#[derive(Clone)]
struct Entry {
    state: Receipt,
    pending: Pending,
    // Identity, not a counter: a late reply or timer must not affect a re-approved ID.
    batch: Arc<()>,
    initial_status: docket_core::Status,
    reason: Option<String>,
    delivered: Option<jiff::Zoned>,
}

impl Entry {
    fn new(status: docket_core::Status, batch: &Arc<()>, startup: bool, catch_up: bool) -> Self {
        Self {
            pending: if catch_up || startup {
                Pending::Settled
            } else {
                Pending::Seen
            },
            state: if startup && catch_up {
                Receipt::Baseline
            } else {
                Receipt::Waiting
            },
            batch: Arc::clone(batch),
            initial_status: status,
            reason: None,
            delivered: None,
        }
    }

    fn advance(&mut self, event: Notice) -> bool {
        let Ok(next) = pending::step(self.pending, event) else {
            return false;
        };
        self.pending = next.to;
        next.effects.contains(&pending::Effect::Offer)
    }

    fn apply(&mut self, event: Response) -> Option<Action> {
        let Ok(next) = receipt::step(self.state, event) else {
            return None;
        };
        self.state = next.to;
        next.effects.first().copied()
    }
}

fn subjects(notice: &Wake) -> String {
    match notice {
        Wake::Advisory { pull, .. } | Wake::Approved(pull) => pull.clone(),
        Wake::SentBack(record) => record.pull.clone(),
        Wake::Triage(id, _) | Wake::RemovedGo(id) => id.clone(),
        Wake::Proposal(problem) => problem.id.clone(),
        Wake::Ready(ids) | Wake::NewTickets(ids) => ids.join(" "),
        Wake::Merged(_, n) | Wake::Closed(_, n) => format!("#{n}"),
        Wake::Unparked(project) => project.clone(),
        Wake::Granted { ticket, .. } | Wake::ResultsAccepted { ticket, .. } => ticket.clone(),
    }
}

pub(super) const BACKOFF: &[u64] = &[1, 2, 4];
pub(super) fn response(result: &Result<(), DeliveryError>, retry: bool) -> Response {
    match result {
        Ok(()) => Response::Success,
        Err(DeliveryError::Refused(_)) if retry => Response::Refused,
        Err(DeliveryError::Uncertain(_)) => Response::Ambiguous,
        Err(_) => Response::Failure,
    }
}

docket_fsm::machine! {
    states { Absent, Seen }
    events { Present, Missing }
    effects { Enter, Leave }
    refusals {}
    transitions {
        Absent + Present => Seen / [Enter];
        Seen + Present => Seen;
        Seen + Missing => Absent / [Leave];
        Absent + Missing => Absent;
    }
    refuse {}
}

fn change(before: bool, after: bool) -> Option<Effect> {
    let state = if before { State::Seen } else { State::Absent };
    let event = if after {
        Event::Present
    } else {
        Event::Missing
    };
    let Ok(next) = step(state, event);
    next.effects.first().copied()
}

pub(super) fn queue_sent_back(
    root: &Path,
    pull: String,
    head: String,
    ticket: Option<String>,
) -> bool {
    deferred::queue_sent_back(root, pull, head, ticket)
}

pub(super) fn left_listing(still_listed: bool) -> bool {
    change(true, still_listed) == Some(Effect::Leave)
}

fn overdue(since: jiff::Timestamp, now: jiff::Timestamp, minutes: Option<u64>) -> bool {
    let minutes = minutes.unwrap_or(10);
    let elapsed = now.as_millisecond().saturating_sub(since.as_millisecond());
    minutes == 0 || i128::from(elapsed) > i128::from(minutes.saturating_mul(60_000))
}

pub(crate) struct GoDelivery<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub target: Option<&'a str>,
    pub state: Receipt,
}

fn unclaimed_since(repo: &docket_core::Repository, id: &str, startup: bool) -> jiff::Timestamp {
    if startup
        && let Some(mark) = repo.go_source(id).and_then(docket_core::Ticket::own_go)
        && let Ok(at) = mark.at.parse()
    {
        return at;
    }
    jiff::Timestamp::now()
}

impl Shell {
    pub(super) fn pickup_warning(&self, root: &Path, id: &str) -> Option<String> {
        let minutes = self.model.as_ref()?.unclaimed_minutes;
        let receipts = self.wakes.get(root)?;
        let since = receipts.unclaimed.get(id)?;
        if !overdue(*since, jiff::Timestamp::now(), minutes) {
            return None;
        }
        let entry = receipts.ids.get(id)?;
        if let (Some(at), Some(address)) = (&entry.delivered, receipts.destinations.get(id)) {
            return Some(format!(
                "Told {address} at {}",
                at.strftime("%Y-%m-%d %H:%M")
            ));
        }
        Some(match entry.state {
            Receipt::Baseline => "No delivery receipt since the window opened".into(),
            Receipt::Uncertain => "Delivery to the coordinator is uncertain".into(),
            Receipt::Retrying | Receipt::Sending | Receipt::Resending => {
                "Contacting the coordinator…".into()
            }
            Receipt::Waiting | Receipt::Delivered | Receipt::Failed | Receipt::Retired => {
                "No coordinator was reachable".into()
            }
        })
    }

    pub(crate) fn go_deliveries<'a>(
        &'a self,
        repo: &'a docket_core::Repository,
    ) -> impl Iterator<Item = GoDelivery<'a>> {
        self.wakes
            .get(&repo.root)
            .into_iter()
            .flat_map(move |receipts| {
                receipts.ids.iter().filter_map(move |(id, entry)| {
                    if !matches!(
                        entry.state,
                        Receipt::Failed | Receipt::Uncertain | Receipt::Resending
                    ) || repo.go_source(id).is_none()
                    {
                        return None;
                    }
                    Some(GoDelivery {
                        id,
                        title: &repo.get(id)?.title,
                        target: receipts.destinations.get(id).map(String::as_str),
                        state: entry.state,
                    })
                })
            })
    }

    pub(crate) fn resend_desk_go(&mut self, root: &Path, id: &str, cx: &mut Context<Self>) {
        let Some(model) = &self.model else { return };
        if self.silent(model, root)
            || self.ranked_slots().is_some()
            || model.incomplete_steps(root)
            || model.incomplete_questions(root)
            || !self.pulls.settled(root)
            || !model
                .queue
                .get(root)
                .is_some_and(|queue| queue.contains(id))
        {
            return;
        }
        let Some(repo) = model
            .repos
            .iter()
            .find(|r| r.root == root)
            .and_then(model::Checkout::readable)
        else {
            return;
        };
        let Some(address) = model.ready_coordinator(repo, id) else {
            return;
        };
        let Some(receipts) = self.wakes.get_mut(root) else {
            return;
        };
        if receipts
            .destinations
            .get(id)
            .is_none_or(|target| target != address)
        {
            return;
        }
        let Some(entry) = receipts.ids.get_mut(id) else {
            return;
        };
        if entry.apply(Response::Resend) != Some(Action::Send) {
            return;
        }
        let batch = Arc::new(());
        entry.batch = Arc::clone(&batch);
        if receipts.save(repo) {
            Self::dispatch(
                root,
                Some(address),
                Wake::Ready(vec![id.to_owned()]),
                None,
                batch,
                &[],
                cx,
            );
        }
        cx.notify();
    }

    fn failed_wake(&self, root: &Path) -> Option<&Entry> {
        self.wakes
            .get(root)?
            .ids
            .values()
            .find(|e| matches!(e.state, Receipt::Failed | Receipt::Uncertain))
    }

    pub(super) fn delivery_trouble(&self, root: &Path) -> bool {
        self.failed_wake(root).is_some() || self.answer_deliveries(root).next().is_some()
    }

    pub(super) fn window_warning(&self, root: &Path) -> Option<String> {
        let model = self.model.as_ref()?;
        let mut warnings = Vec::new();
        let receipts = self.wakes.get(root);
        let name = model::name(root);
        let answers = self.answer_deliveries(root).count();
        // A timed-out send keeps docket-1ph.16's naming sentence (the owner picked it); with
        // several answers, main's one counted sentence covers timed and refused alike.
        if self.undelivered(root).iter().any(|a| a.timed_out) {
            warnings.extend(self.answer_warning(root, self.narrow_window()));
        } else if answers != 0 {
            warnings.push(if answers == 1 {
                "1 answer was not delivered.\nChoose Resend on the Review desk.".to_owned()
            } else {
                format!("{answers} answers were not delivered.\nChoose Resend on the Review desk.")
            });
        }
        if let Some(checkout) = model.repos.iter().find(|r| r.root == root) {
            if self.approval_deliveries(checkout).next().is_some() {
                let desk = if checkout.watched() {
                    "the All projects Review desk"
                } else {
                    "the Review desk"
                };
                warnings.push(format!(
                    "An approval notice was not confirmed.\nChoose Resend on {desk}."
                ));
            }
            if let Some(repo) = checkout.readable() {
                let states: Vec<_> = self
                    .go_deliveries(repo)
                    .map(|notice| notice.state)
                    .collect();
                if states
                    .iter()
                    .any(|state| matches!(state, Receipt::Failed | Receipt::Resending))
                {
                    warnings.push(
                        "A Go notice was not delivered.\nChoose Resend on the Review desk.".into(),
                    );
                }
                if states.contains(&Receipt::Uncertain) {
                    warnings.push("A Go notice may not have reached the coordinator.\nChoose Open decision on the Review desk.".into());
                }
            }
        }
        let pending = receipts.map_or(0, Receipts::waiting_count);
        if let Some(reason) = receipts.and_then(|r| r.problem.as_ref()) {
            warnings.push(format!("Could not save notices for {name}: {reason}"));
        } else if pending > 0 {
            warnings.push(format!(
                "Notices waiting to be sent to the coordinator for {name}: {pending}."
            ));
        } else if warnings.is_empty()
            && let Some(link) = model.routes.get(root)
        {
            if link.route.address().is_some() {
                if receipts.is_some_and(|r| {
                    r.unclaimed
                        .keys()
                        .any(|id| self.pickup_warning(root, id).is_some())
                }) {
                    warnings.push(format!("Approved work in {name} is unclaimed. Open Other decisions in Review desk History."));
                }
            } else if let Some(waiting) =
                docket_core::coordinator::Route::waiting(self.waiting_marks(root), 0)
            {
                if link.state(false) == docket_core::coordinator::link::State::Choose {
                    warnings.push(self.window_coordinator_choice(root));
                } else {
                    let route = &link.route;
                    let waiting = waiting
                        .replace("Go marks waiting:", "Approvals waiting:")
                        .replace(" Go mark", " approval");
                    warnings.push(format!("{route} for {name}. {waiting}."));
                }
            }
        }
        (!warnings.is_empty()).then(|| warnings.join("\n\n"))
    }

    pub(super) fn window_coordinator_choice(&self, root: &Path) -> String {
        let name = model::name(root);
        let mut message = format!("A coordinator has not been chosen for {name}.");
        if self.has_other_decision(root) {
            message.push_str(" In Review desk History, open an approved item under Other decisions and choose a coordinator.");
        }
        message
    }

    fn waiting_marks(&self, root: &Path) -> usize {
        self.wakes.get(root).map_or(0, |r| {
            r.ids
                .iter()
                .filter(|(id, entry)| {
                    entry.state != Receipt::Retired
                        && !self.live.as_ref().is_some_and(|live| live.contains(*id))
                })
                .count()
        })
    }

    // Preserve the diagnostic wording in WindowState.coordinator_warnings for control clients.
    pub(super) fn coordinator_warning(&self, root: &Path) -> Option<String> {
        let model = self.model.as_ref()?;
        if let Some(reason) = self.wakes.get(root).and_then(|r| r.problem.as_ref()) {
            return Some(format!(
                "Could not save notices for {}: {reason}",
                model::name(root)
            ));
        }
        let link = model.routes.get(root)?;
        let route = &link.route;
        let answers = self.failed_answers(root);
        let name = model::name(root);
        let pending = self.wakes.get(root).map_or(0, Receipts::waiting_count);
        if pending > 0 {
            return Some(format!(
                "Coordinator notices waiting for {name}: {pending}."
            ));
        }
        if route.address().is_some() {
            if let Some(entry) = self.failed_wake(root) {
                let reason = entry.reason.as_deref().unwrap_or("no reply");
                return Some(if entry.state == Receipt::Uncertain {
                    format!(
                        "Go marks for {name} may not have reached the coordinator ({reason}). Check for an unsent draft, then run docket capacity."
                    )
                } else {
                    format!(
                        "Could not send Go marks for {name}: {reason}. Run docket capacity in the coordinator terminal."
                    )
                });
            }
            if self.wakes.get(root).is_some_and(|r| {
                r.unclaimed
                    .keys()
                    .any(|id| self.pickup_warning(root, id).is_some())
            }) {
                return Some(format!("Approved work in {name} is unclaimed. Check Go."));
            }
            return self.answer_warning(root, false);
        }
        if let Some(timed) = self.timed_warning(root, false) {
            return Some(timed);
        }
        let waiting = docket_core::coordinator::Route::waiting(self.waiting_marks(root), answers)?;
        if link.state(false) == docket_core::coordinator::link::State::Choose {
            return Some(crate::connection::choice(&name, link, "Go"));
        }
        Some(format!("{route} for {name}. {waiting}."))
    }

    /// One unsettled answer is named by question and terminal; several are counted.
    /// `terse` is for a narrow footer, where the full sentence would be cut off.
    fn answer_warning(&self, root: &Path, terse: bool) -> Option<String> {
        let mut answers = self.undelivered(root);
        match answers.len() {
            0 => None,
            1 => {
                let one = answers.remove(0);
                Some(if one.timed_out && terse {
                    format!("“{}” → {}?", one.title, one.target)
                } else if one.timed_out {
                    format!("“{}” may not have reached {}", one.title, one.target)
                } else {
                    format!(
                        "Answer “{}” not delivered to {}. Choose Resend in Questions.",
                        one.title, one.target
                    )
                })
            }
            n => Some(format!(
                "Answers waiting for {}: {n}. Choose Resend in Questions.",
                model::name(root)
            )),
        }
    }

    /// Without a coordinator address the route text speaks for refused sends;
    /// a timed-out one still gets its question and terminal.
    fn timed_warning(&self, root: &Path, terse: bool) -> Option<String> {
        self.undelivered(root)
            .iter()
            .any(|a| a.timed_out)
            .then(|| self.answer_warning(root, terse))
            .flatten()
    }

    /// Whether the one unsettled answer already names this coordinator, so a
    /// footer prefix with the same name would show it twice.
    pub(super) fn answer_names(&self, root: &Path, name: &str) -> bool {
        let answers = self.undelivered(root);
        let [one] = answers.as_slice() else {
            return false;
        };
        one.target == name
            || one.target.starts_with(&format!("{name} ("))
            || one.target.ends_with(&format!("({name})"))
    }

    pub(super) fn pending_ready(&self) -> bool {
        self.wakes
            .values()
            .any(|r| r.ids.values().any(|e| e.pending == Pending::Seen))
    }

    pub(super) fn wake_ready(&mut self, cx: &Context<Self>) {
        self.collect_ready(false, false, None, cx);
    }

    pub(super) fn resume_sent_back(&mut self, root: &Path, cx: &Context<Self>) {
        let Some(model) = &self.model else { return };
        if self.silent(model, root) {
            return;
        }
        let Some(repo) = model
            .repos
            .iter()
            .find(|r| r.root == root)
            .and_then(model::Checkout::readable)
        else {
            return;
        };
        let receipts = self.wakes.entry(root.to_path_buf()).or_default();
        receipts.reload_other(root);
        receipts.resume(repo, model, &self.pulls, BACKOFF, cx);
    }

    pub(super) fn refresh_ready(&mut self, startup: bool, cx: &Context<Self>) {
        if let Some(model) = &self.model {
            for root in model.queue.keys() {
                if self.silent(model, root)
                    && let Ok(book) = store::load(root)
                {
                    self.wakes
                        .entry(root.clone())
                        .or_default()
                        .observe_capped(root, &book);
                }
            }
        }
        self.collect_ready(startup, true, None, cx);
    }

    /// No ready notice goes to a parked project or to a coordinator that is still starting.
    fn silent(&self, model: &model::Model, root: &Path) -> bool {
        model.parked.contains(root)
            || model
                .routes
                .get(root)
                .is_some_and(|link| self.starting(link))
    }

    fn collect_ready(
        &mut self,
        startup: bool,
        refresh: bool,
        due: Option<(&Arc<()>, &'static [u64])>,
        cx: &Context<Self>,
    ) {
        let Some(model) = &self.model else { return };
        self.wakes
            .retain(|root, _| model.active_projects().any(|(_, r)| &r.root == root));
        for (root, queue) in &model.queue {
            if self.silent(model, root) {
                continue;
            }
            let Some(repo) = model
                .repos
                .iter()
                .find(|r| &r.root == root)
                .and_then(model::Checkout::readable)
            else {
                continue;
            };
            let waits = self.ranked_slots().is_none().then(|| self.slot_waits(repo));
            let receipts = self.wakes.entry(root.clone()).or_default();
            if !receipts.restore(repo, queue, model) {
                continue;
            }
            receipts.sync(queue);
            let mut tokens = BTreeMap::<_, Arc<()>>::new();
            let mut batches = BTreeMap::<_, Vec<String>>::new();
            for id in queue {
                let Some(ticket) = repo.get(id) else { continue };
                let building = docket_core::graph::building(ticket, self.live.as_ref());
                let row = model.pickup(&self.pulls, root, ticket, building, self.terminals.get(id));
                // With slot ranking, only a newly recorded grant may wake the
                // coordinator. Don't paste Ready while the slot read is pending or paused.
                let may_wake = waits.as_ref().is_some_and(|waits| !waits.contains_key(id));
                if !receipts.may_offer_ready(ticket, row.state, may_wake, building) {
                    continue;
                }
                receipts
                    .unclaimed
                    .entry(id.clone())
                    .or_insert_with(|| unclaimed_since(repo, id, startup));
                let address = model.ready_coordinator(repo, id);
                let batch = tokens.entry(address).or_default();
                let startup = startup && !receipts.ids.contains_key(id);
                let catch_up = receipts.changed(id, address);
                let fresh = !receipts.ids.contains_key(id);
                let entry = receipts
                    .ids
                    .entry(id.clone())
                    .or_insert_with(|| Entry::new(ticket.status(), batch, startup, catch_up));
                // Keep startup baselines, but defer a new paste until the first PR read.
                if model.incomplete_steps(root)
                    || model.incomplete_questions(root)
                    || (!self.pulls.settled(root) && address.is_some())
                {
                    // A failed read is not a release. Re-arm refused batches for
                    // the next good snapshot even if their timer fired meanwhile.
                    entry.apply(Response::Offline);
                    continue;
                }
                let offer = entry.advance(if refresh && !fresh {
                    Notice::Refresh
                } else {
                    Notice::Observe
                });
                if address.is_none() {
                    if fresh && !startup {
                        batches
                            .entry((address, false))
                            .or_default()
                            .push(id.clone());
                    }
                    entry.apply(Response::Offline);
                } else if offer && entry.apply(Response::Reachable) == Some(Action::Send) {
                    entry.advance(Notice::Dispatch);
                    entry.batch = Arc::clone(batch);
                    batches
                        .entry((address, false))
                        .or_default()
                        .push(id.clone());
                } else if due.is_some_and(|(token, _)| Arc::ptr_eq(token, &entry.batch))
                    && entry.apply(Response::Due) == Some(Action::Send)
                {
                    entry.advance(Notice::Dispatch);
                    batches.entry((address, true)).or_default().push(id.clone());
                }
            }
            if !receipts.finish(repo, model, refresh, &self.pulls, cx) {
                continue;
            }
            for ((address, retry), ids) in batches {
                let (token, delays) = due
                    .filter(|_| retry)
                    .unwrap_or((tokens.entry(address).or_default(), BACKOFF));
                Self::dispatch(
                    root,
                    address,
                    Wake::Ready(ids),
                    None,
                    Arc::clone(token),
                    delays,
                    cx,
                );
            }
        }
    }

    pub(super) fn wake(root: &Path, address: Option<&str>, notice: Wake, cx: &Context<Self>) {
        Self::dispatch(root, address, notice, None, Arc::new(()), &[], cx);
    }

    pub(super) fn wake_pull(
        root: &Path,
        address: Option<&str>,
        notice: Wake,
        subject: PullSubject,
        cx: &Context<Self>,
    ) {
        Self::dispatch(root, address, notice, Some(subject), Arc::new(()), &[], cx);
    }

    fn attempt_wake(
        notice: &Wake,
        address: Option<&str>,
        live: &docket_core::coordinator::Route,
    ) -> Option<Result<(), DeliveryError>> {
        Some(match live.address() {
            _ if *live == docket_core::coordinator::Route::Parked
                && !matches!(notice, Wake::Proposal(_)) =>
            {
                // A parked route is quiet, not a confirmed advisory delivery.
                if matches!(notice, Wake::Advisory { .. }) {
                    return None;
                }
                Ok(())
            }
            // A replacement never received the approval and isn't owed an update.
            current if matches!(notice, Wake::Merged(..)) && current != address => Ok(()),
            // Ready receipts belong to a specific destination. A changed route
            // gets its own catch-up batch on refresh, never this paste as well.
            Some(a) if !matches!(notice, Wake::Ready(_)) || Some(a) == address => {
                notice.attempt(live)
            }
            _ if address.is_some() => Err(DeliveryError::Refused(
                "Coordinator changed or unavailable".into(),
            )),
            _ => Err(DeliveryError::Invalid("no reachable coordinator".into())),
        })
    }

    fn send_wake(
        config: &docket_core::coordinator::Config,
        checkout: &Path,
        notice: &Wake,
        address: Option<&str>,
        subject: Option<&PullSubject>,
    ) -> Option<Result<(), DeliveryError>> {
        let ticket = subject.and_then(|s| s.ticket.as_deref());
        let snapshot = docket_core::herdr::snapshot();
        let routes = config.notices(checkout, &snapshot);
        let live = match notice {
            Wake::NewTickets(ids) => {
                let mut batches = BTreeMap::<_, Vec<_>>::new();
                for id in ids {
                    batches
                        .entry(routes.ticket(Some(id)).address())
                        .or_default()
                        .push(id.clone());
                }
                let mut result = None;
                for (target, mut batch) in batches {
                    if target.is_some() {
                        docket_core::Repository::filter_decision_notice(
                            checkout, &mut batch, target,
                        );
                    }
                    if let Some(id) = batch.first() {
                        let route = routes.ticket(Some(id));
                        let sent = deferred::attempt(
                            checkout,
                            &Wake::NewTickets(batch),
                            target,
                            route,
                            None,
                        );
                        if !matches!(result, Some(Err(_))) {
                            result = sent;
                        }
                    }
                }
                return result;
            }
            Wake::Ready(ids) => {
                let first = routes.ticket(Some(ids.first()?));
                if address.is_some()
                    && (first.address() != address
                        || !snapshot
                            .as_ref()
                            .is_ok_and(|live| store::confirmed(checkout, ids, live)))
                {
                    return Some(Err(DeliveryError::Refused(
                        "Ready tickets changed or unavailable".into(),
                    )));
                }
                if ids
                    .iter()
                    .any(|id| routes.ticket(Some(id)).address() != first.address())
                {
                    return Some(Err(DeliveryError::Refused(
                        "Coordinator changed or unavailable".into(),
                    )));
                }
                first
            }
            Wake::Merged(..) if !routes.scoped() => {
                if !subject?.legacy_merge {
                    return None;
                }
                return Self::attempt_wake(
                    notice,
                    address,
                    &config.resolve_pull(checkout, &snapshot),
                );
            }
            Wake::Closed(..) | Wake::Advisory { .. } | Wake::SentBack(_) if ticket.is_none() => {
                return deferred::attempt(
                    checkout,
                    notice,
                    address,
                    &config.resolve_pull(checkout, &snapshot),
                    None,
                );
            }
            Wake::Merged(..) => {
                let route = routes.ticket(ticket);
                // The actionable approval recipient merges and takes over retirement if needed.
                let target = route.own_address()?;
                if Some(target) == address || Some(target) == routes.repo.address() {
                    return None;
                }
                return Self::attempt_wake(notice, Some(target), route);
            }
            Wake::Closed(..) | Wake::Advisory { .. } | Wake::SentBack(_) => routes.ticket(ticket),
            Wake::Triage(id, _)
            | Wake::RemovedGo(id)
            | Wake::ResultsAccepted { ticket: id, .. } => routes.ticket(Some(id)),
            Wake::Proposal(problem) => routes.ticket(Some(&problem.id)),
            Wake::Unparked(_) => {
                return routes.repo.address().map(|_| notice.attempt(&routes.repo));
            }
            // Approvals are queued and replayed from the store, never sent here.
            // Grant notices go out from the slot read that wrote the grant.
            Wake::Approved(_) | Wake::Granted { .. } => return None,
        };
        deferred::attempt(checkout, notice, address, live, ticket)
    }

    fn dispatch(
        root: &Path,
        address: Option<&str>,
        notice: Wake,
        subject: Option<PullSubject>,
        token: Arc<()>,
        delays: &'static [u64],
        cx: &Context<Self>,
    ) {
        let address = address.map(str::to_owned);
        let ids = subjects(&notice);
        let root = root.to_owned();
        cx.spawn(async move |this, cx| {
            let Ok(Some(config)) =
                this.update(cx, |s, _| s.model.as_ref().map(|m| m.routing.clone()))
            else {
                return;
            };
            let checkout = root.clone();
            let Some((notice, address, result)) = cx
                .background_spawn(async move {
                    let result = Self::send_wake(
                        &config,
                        &checkout,
                        &notice,
                        address.as_deref(),
                        subject.as_ref(),
                    )?;
                    Some((notice, address, result))
                })
                .await
            else {
                return;
            };
            drop(this.update(cx, |shell, cx| {
                if result.is_err()
                    && !matches!(notice, Wake::Ready(_))
                    && let Some(receipts) = shell.wakes.get_mut(&root)
                {
                    receipts.reload_other(&root);
                    cx.notify();
                }
                if let Wake::Proposal(problem) = notice {
                    shell.proposal_result(root, &problem, &result, cx);
                    return;
                }
                let event = response(&result, !delays.is_empty());
                let reason = result.err().map(DeliveryError::reason);
                if let Wake::Advisory { pull, head, check } = &notice
                    && reason.is_none()
                {
                    shell
                        .pulls
                        .advisory_sent((pull.clone(), head.clone(), check.clone()));
                    cx.notify();
                }
                if let Wake::Ready(batch) = notice
                    && address.is_some()
                {
                    let Some(receipts) = shell.wakes.get_mut(&root) else {
                        return;
                    };
                    let mut action = None;
                    for id in batch {
                        if let Some(item) = receipts
                            .ids
                            .get_mut(&id)
                            .filter(|e| Arc::ptr_eq(&token, &e.batch))
                        {
                            let response = item.apply(event);
                            if response == Some(Action::Schedule) {
                                item.advance(Notice::Refused);
                            }
                            action = response.or(action);
                            if item.state == Receipt::Delivered {
                                item.delivered = Some(jiff::Zoned::now());
                            }
                            item.reason.clone_from(&reason);
                        }
                    }
                    receipts.save_result(shell.model.as_ref(), &root);
                    cx.notify();
                    if action == Some(Action::Clear) {
                        for (id, entry) in &mut receipts.ids {
                            if receipts.destinations.get(id) == address.as_ref()
                                && entry.state == Receipt::Failed
                            {
                                entry.apply(Response::Retire);
                            }
                        }
                    } else if action == Some(Action::Schedule)
                        && let Some((&delay, remaining)) = delays.split_first()
                    {
                        Self::retry(token, delay, remaining, cx);
                        return;
                    }
                }
                if let Some(reason) = reason {
                    shell.wake_failed(&root, ids, reason);
                }
            }));
        })
        .detach();
    }

    fn retry(token: Arc<()>, delay: u64, remaining: &'static [u64], cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(delay))
                .await;
            let started = Instant::now();
            let Ok(Some((config, claimed))) = this.update(cx, |s, _| {
                s.model
                    .as_ref()
                    .map(|m| (m.routing.clone(), m.claimed.clone()))
            }) else {
                return;
            };
            let (global, routes, scopes, builds) = cx
                .background_spawn(async move {
                    let mut snapshot = docket_core::herdr::window_snapshot();
                    claimed.observe(&mut snapshot);
                    (
                        config.global_link(&snapshot),
                        config.links(&snapshot),
                        config.notice_scopes(&snapshot),
                        snapshot,
                    )
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                if shell.installed.is_none_or(|t| t <= started) {
                    if let Some(model) = &mut shell.model {
                        shell.connections.observe(&routes);
                        model.global = global;
                        model.routes = routes;
                        model.scopes = scopes;
                    }
                    shell.check_ended(cx);
                    shell.set_builds(builds);
                }
                shell.collect_ready(false, false, Some((&token, remaining)), cx);
                cx.notify();
            }));
        })
        .detach();
    }

    pub(super) fn wake_failed(&self, root: &Path, ids: String, reason: String) {
        if let Some(log) = &self.journal {
            log.record(
                "window",
                Some(model::name(root)),
                None,
                docket_wire::Detail::WakeFailed { ids, reason },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_only_after_the_threshold() {
        let start = "2026-12-13T01:00:00Z".parse().unwrap();
        let boundary = "2026-12-13T01:10:00Z".parse().unwrap();
        assert!(!overdue(start, boundary, None));
        assert!(overdue(
            start,
            "2026-12-13T01:10:00.001Z".parse().unwrap(),
            None
        ));
        assert!(overdue(start, boundary, Some(9)));
        assert!(!overdue(start, boundary, Some(11)));
    }
    #[test]
    fn only_edges_emit_effects() {
        for row in TABLE {
            for &from in row.from {
                let next = step(from, row.event).expect("membership");
                assert_eq!(next.effects.is_empty(), next.to == from);
                assert_eq!(next.to == State::Seen, row.event == Event::Present);
            }
        }
    }
}
