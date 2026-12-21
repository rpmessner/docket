//! The question snapshot arrives before the independent pull reads. New
//! questions need not wait for the last checkout to finish its first read.
use crate::{Shell, State as Screen, model::name};
use docket_core::question::{Question, State as Status};
use docket_platform::Notification;
use gpui::prelude::*;
use std::{
    collections::BTreeSet,
    io::{self, Write},
    path::Path,
    sync::Arc,
};

docket_fsm::machine! {
    states { First, Loading, Live }
    events { Question, Pull, Pending, Settled, Suppressed, Unreadable, NewTickets }
    effects { Count, Send, Summarize }
    refusals {}
    transitions {
        First + NewTickets => First;
        Loading + NewTickets => Loading / [Send];
        Live + NewTickets => Live / [Send];
        First + Unreadable => First;
        Loading + Unreadable => Loading / [Send];
        Live + Unreadable => Live / [Send];
        First + Question => First / [Count];
        Loading + Question => Loading / [Send];
        Live + Question => Live / [Send];
        First + Pull => First / [Count];
        Loading + Pull => Loading / [Count];
        Live + Pull => Live / [Send];
        First | Loading + Pending => Loading;
        First | Loading + Settled => Live / [Summarize];
        Live + Pending => Live;
        Live + Settled => Live;
        First + Suppressed => First;
        Loading + Suppressed => Loading;
        Live + Suppressed => Live;
    }
    refuse {}
}

// Independent of startup: denial must not stop badge tracking or coordinator wakes.
mod permission {
    docket_fsm::machine! {
        states { Enabled, Denied }
        events { Dispatch, Denial }
        effects { Deliver, Warn }
        refusals {}
        transitions {
            Enabled + Dispatch => Enabled / [Deliver];
            Enabled + Denial => Denied / [Warn];
            Denied + Dispatch => Denied;
            Denied + Denial => Denied;
        }
        refuse {}
    }
}

type Delivery = std::pin::Pin<Box<dyn Future<Output = io::Result<()>> + Send>>;
type Backend = dyn Fn(Notification) -> Delivery + Send + Sync;

pub(super) struct Alerts {
    phase: State,
    seen: BTreeSet<String>,
    startup: BTreeSet<String>,
    send: Arc<Backend>,
    permission: permission::State,
}

// Evidence and reopening create a new open revision of the same question.
fn question_key(q: &Question) -> String {
    format!("{}:{}", q.header.id, q.history.len())
}

impl Alerts {
    pub(super) fn new(
        send: impl Fn(&Notification) -> io::Result<()> + Send + Sync + 'static,
    ) -> Self {
        Self::with_backend(move |notice| Box::pin(std::future::ready(send(&notice))))
    }

    pub(super) fn desktop() -> Self {
        Self::with_backend(|mut notice| {
            Box::pin(async move {
                notice.title = format!("Local · {}", notice.title);
                notice.deliver().await
            })
        })
    }

    fn with_backend(send: impl Fn(Notification) -> Delivery + Send + Sync + 'static) -> Self {
        Self {
            permission: permission::State::Enabled,
            phase: State::First,
            seen: BTreeSet::new(),
            startup: BTreeSet::new(),
            send: Arc::new(send),
        }
    }

    pub(super) fn published(&mut self, before: &Question, after: &Question) {
        if after.header.status == Status::Open {
            self.seen.insert(question_key(after));
            // Reopening a confirmation can also put its pull back on the badge.
            for url in &before.evidence {
                if before.accepted_pull(url) {
                    self.seen.insert(url.clone());
                }
            }
        }
    }

    fn observe(
        &mut self,
        event: Event,
        key: String,
        root: &Path,
        body: impl FnOnce() -> String,
        cx: &Context<Shell>,
    ) {
        if !self.seen.insert(key.clone()) {
            return;
        }
        let Ok(next) = step(self.phase, event);
        if next.effects.contains(&Effect::Count) {
            self.startup.insert(key);
        } else if next.effects.contains(&Effect::Send) {
            self.dispatch(
                Notification {
                    key,
                    title: format!("docket · {}", name(root)),
                    body: body(),
                },
                cx,
            );
        }
    }

    pub(super) fn far_ready(
        &self,
        machine: &str,
        req: &docket_core::remote::Request,
        cx: &Context<Shell>,
    ) {
        if let docket_core::remote::Args::Ready { ids } = &req.args {
            self.dispatch(
                Notification {
                    key: format!("far-ready:{}:{}", req.store, req.id),
                    title: format!("docket · {machine}"),
                    body: format!("Ready: {}", ids.join(" ")),
                },
                cx,
            );
        }
    }
    pub(super) fn far_outcome(
        &self,
        machine: &str,
        row: &docket_core::remote::PullOutcome,
        cx: &Context<Shell>,
    ) {
        let body = match row.op.as_str() {
            "merged" => format!("Merged: {}", row.url),
            "closed" => format!("Closed: {}", row.url),
            _ => return,
        };
        self.dispatch(
            Notification {
                key: format!("far-pull:{machine}:{}:{}", row.url, row.closed_at),
                title: format!("docket · {machine}"),
                body,
            },
            cx,
        );
    }
    pub(super) fn far_ended(
        &mut self,
        machine: &str,
        identity: &str,
        data: &docket_core::remote::Overview,
        cx: &Context<Shell>,
    ) {
        let projects = data
            .projects
            .iter()
            .filter_map(|p| p.coordinator.as_ref().map(|c| (p.name.as_str(), c)));
        for (project, c) in projects.chain(data.global.iter().map(|c| ("Global", c))) {
            if let docket_core::remote::Presence::Ended { ended } = &c.presence {
                let key = format!("far-ended:{identity}:{}", ended.address);
                if self.seen.insert(key.clone()) {
                    self.dispatch(
                        Notification {
                            key,
                            title: format!("docket · {machine}"),
                            body: format!("{project}: coordinator ended"),
                        },
                        cx,
                    );
                }
            }
        }
    }

    fn dispatch(&self, notice: Notification, cx: &Context<Shell>) {
        let Ok(next) = permission::step(self.permission, permission::Event::Dispatch);
        if !next.effects.contains(&permission::Effect::Deliver) {
            return;
        }
        let send = Arc::clone(&self.send);
        let delivery = cx.background_spawn(async move { send(notice).await });
        cx.spawn(async move |this, cx| {
            let Err(error) = delivery.await else { return };
            if error.kind() == io::ErrorKind::PermissionDenied {
                drop(this.update(cx, |shell, cx| {
                    let Ok(next) =
                        permission::step(shell.alerts.permission, permission::Event::Denial);
                    shell.alerts.permission = next.to;
                    if next.effects.contains(&permission::Effect::Warn)
                        && let Some(model) = &mut shell.model
                    {
                        model
                            .notices
                            .push("Desktop notification permission denied.".into());
                        cx.notify();
                    }
                }));
            } else {
                drop(writeln!(
                    io::stderr(),
                    "docket desktop notification failed: {error}"
                ));
            }
        })
        .detach();
    }

    fn finish(&mut self, settled: bool, questions: usize, pulls: usize, cx: &Context<Shell>) {
        let Ok(next) = step(
            self.phase,
            if settled {
                Event::Settled
            } else {
                Event::Pending
            },
        );
        self.phase = next.to;
        if next.effects.contains(&Effect::Summarize) && (questions != 0 || pulls != 0) {
            let plural = |n| if n == 1 { "" } else { "s" };
            self.dispatch(
                Notification {
                    key: "startup".into(),
                    title: "docket".into(),
                    body: format!(
                        "{questions} question{}, {pulls} pull request{} waiting",
                        plural(questions),
                        plural(pulls)
                    ),
                },
                cx,
            );
        }
        if settled {
            self.startup.clear();
        }
    }
}

impl Shell {
    pub(super) fn update_health(&mut self, model: &mut crate::Model, cx: &Context<Self>) {
        use crate::model::Health;
        for (index, repo) in model.repos.iter_mut().enumerate() {
            if model.parked.contains(&repo.root) {
                continue;
            }
            let key = format!("unreadable:{}", repo.root.display());
            let Health::Unreadable { since, reason } = &mut repo.health else {
                self.alerts.seen.remove(&key);
                continue;
            };
            let previous = self
                .model
                .as_ref()
                .and_then(|old| old.repos.iter().find(|r| r.root == repo.root));
            match previous.map(|r| &r.health) {
                Some(Health::Unreadable { since: start, .. }) => since.clone_from(start),
                Some(Health::Readable(_))
                    if model.notifications != Some(false)
                        && !(self.active && index == self.repo) =>
                {
                    self.alerts.observe(
                        Event::Unreadable,
                        key,
                        &repo.root,
                        || format!("Repo unreadable. {reason}. Run docket check for details."),
                        cx,
                    );
                }
                _ => (),
            }
        }
    }

    pub(super) fn check_ended(&mut self, cx: &Context<Self>) {
        let Some(model) = &self.model else { return };
        if model.notifications == Some(false) {
            return;
        }
        for (root, link) in &model.routes {
            if let Some(ended) = &link.ended {
                let key = format!("coordinator-ended:{}", ended.address);
                if self.alerts.seen.insert(key.clone()) {
                    self.alerts.dispatch(
                        Notification {
                            key,
                            title: "docket".into(),
                            body: format!("{}: coordinator ended", name(root)),
                        },
                        cx,
                    );
                }
            }
        }
    }

    pub(super) fn check_alerts(&mut self, cx: &Context<Self>) {
        self.check_ended(cx);
        let Some(model) = &self.model else { return };
        let mut settled = true;
        let mut questions = BTreeSet::new();
        let mut pulls = BTreeSet::new();
        for (index, repo) in model.active_projects() {
            if !repo.lists_pulls() {
                continue;
            }
            let visible = self.decisions_visible();
            let event = |screen, item| {
                if model.notifications == Some(false)
                    || (self.active
                        && index == self.repo
                        && visible
                        && self.desk.decision == screen)
                {
                    Event::Suppressed
                } else {
                    item
                }
            };
            let root = &repo.root;
            if let Some(project) = repo.readable() {
                let ids: Vec<_> = project
                    .new_tickets()
                    .into_iter()
                    .filter(|t| {
                        self.alerts
                            .seen
                            .insert(format!("new:{}:{}", root.display(), t.id))
                    })
                    .map(|t| t.id.clone())
                    .collect();
                let Ok(next) = step(self.alerts.phase, Event::NewTickets);
                if !ids.is_empty() && next.effects.contains(&Effect::Send) {
                    if event(Screen::Go, Event::NewTickets) != Event::Suppressed {
                        self.alerts.dispatch(
                            Notification {
                                key: format!("new:{}", root.display()),
                                title: format!("docket · {}", name(root)),
                                body: if ids.len() == 1 {
                                    format!(
                                        "{} needs your decision in Work approvals",
                                        ids.join(" ")
                                    )
                                } else {
                                    format!(
                                        "{} new tickets need your decision in Work approvals",
                                        ids.len()
                                    )
                                },
                            },
                            cx,
                        );
                    }
                    Self::wake(
                        root,
                        model.coordinator(root),
                        docket_core::question::delivery::Wake::NewTickets(ids),
                        cx,
                    );
                }
            }
            let records = model.questions.get(root).map_or(&[][..], Vec::as_slice);
            let question = event(Screen::Questions, Event::Question);
            for q in records.iter().filter(|q| q.header.status == Status::Open) {
                let key = question_key(q);
                self.alerts
                    .observe(question, key.clone(), root, || q.header.title.clone(), cx);
                if question == Event::Question && self.alerts.startup.contains(&key) {
                    questions.insert(key);
                }
            }
            settled &= self.pulls.settled(root);
            let pull = event(Screen::Pulls, Event::Pull);
            if let Some(rows) = self.pulls.waiting(root, records) {
                for (url, number, text, key) in rows {
                    self.alerts.observe(
                        pull,
                        key.clone(),
                        root,
                        || format!("#{number} {text}"),
                        cx,
                    );
                    if pull == Event::Pull && self.alerts.startup.contains(&key) {
                        pulls.insert(url);
                    }
                }
            }
        }
        self.alerts
            .finish(settled, questions.len(), pulls.len(), cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn denial_silences_later_dispatches_and_in_flight_denials() {
        for row in permission::TABLE {
            for &state in row.from {
                let Ok(next) = permission::step(state, row.event);
                if state == permission::State::Denied {
                    assert_eq!(next.to, state);
                    assert_eq!(next.effects, []);
                }
            }
        }
    }

    #[test]
    fn only_initial_settlement_can_summarize() {
        for row in TABLE {
            for &state in row.from {
                let Ok(next) = step(state, row.event);
                assert_eq!(
                    next.effects.contains(&Effect::Summarize),
                    state != State::Live && row.event == Event::Settled
                );
            }
        }
    }
}
