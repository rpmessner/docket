use docket_core::remote::{Args, Outcome, Overview, PullOutcome, Receipt, Request, random_id};
use std::collections::BTreeMap;

docket_fsm::machine! {
    states { New, Waiting, Sending, Done }
    events { Observed, Routed, Changed, Finished }
    effects { Alert, Send }
    refusals { Obsolete }
    transitions {
        New + Observed => Waiting / [Alert];
        Waiting + Routed => Sending / [Send];
        Sending + Changed => Waiting / [];
        Sending + Finished => Done / [];
    }
    refuse {
        Waiting | Sending | Done + Observed => Obsolete;
        New | Sending | Done + Routed => Obsolete;
        New | Waiting | Done + Changed => Obsolete;
        New | Waiting | Done + Finished => Obsolete;
    }
}

#[derive(Clone, Default)]
pub(super) struct Track {
    projects: BTreeMap<(String, String), History>,
}

#[derive(Clone)]
struct History {
    since: i64,
    // closedAt distinguishes a second close after a reopen. Keep seen events
    // even when they fall out of the bounded GitHub listing and return later.
    events: BTreeMap<(String, i64), State>,
    pending: BTreeMap<String, (String, i64)>,
}

impl Track {
    pub(super) fn lookup(&self) -> impl Iterator<Item = String> + '_ {
        self.projects
            .values()
            .flat_map(|h| h.pending.keys().cloned())
    }

    pub(super) fn finish(&mut self, receipt: &Receipt) {
        for ((store, _), history) in &mut self.projects {
            if store == &receipt.store
                && let Some(key) = history.pending.remove(&receipt.id)
                && let Some(state) = history.events.get_mut(&key)
            {
                let result = if let Outcome::Duplicate { original } = &receipt.outcome {
                    &original.outcome
                } else {
                    &receipt.outcome
                };
                // Only a failed preflight proves there was no paste.
                let event = if matches!(result, Outcome::Changed { .. }) {
                    Event::Changed
                } else {
                    Event::Finished
                };
                if let Ok(change) = step(*state, event) {
                    *state = change.to;
                }
            }
        }
    }

    pub(super) fn observe(
        &mut self,
        data: &Overview,
        mut alert: impl FnMut(&PullOutcome),
    ) -> Vec<Request> {
        for receipt in &data.receipts {
            self.finish(receipt);
        }
        let mut sends = Vec::new();
        let Ok(start) = data.as_of.parse::<jiff::Timestamp>() else {
            return sends;
        };
        for p in &data.projects {
            let Some(rows) = p
                .sections
                .outcomes
                .as_ref()
                .filter(|s| s.error.is_none())
                .and_then(|s| s.rows.as_ref())
            else {
                continue;
            };
            let history = self
                .projects
                .entry((data.store.clone(), p.key.clone()))
                .or_insert_with(|| History {
                    since: start.as_second(),
                    events: rows
                        .iter()
                        .map(|row| ((row.url.clone(), row.closed_at), State::Done))
                        .collect(),
                    pending: BTreeMap::new(),
                });
            for row in rows {
                if row.closed_at < history.since {
                    continue;
                }
                let key = (row.url.clone(), row.closed_at);
                let state = history.events.entry(key.clone()).or_insert(State::New);
                if let Ok(change) = step(*state, Event::Observed) {
                    *state = change.to;
                    if change.effects.contains(&Effect::Alert)
                        && p.sections.outcome_notifications == Some(true)
                    {
                        alert(row);
                    }
                }
                let Some(version) = &row.version else {
                    continue;
                };
                let Ok(change) = step(*state, Event::Routed) else {
                    continue;
                };
                if !change.effects.contains(&Effect::Send) {
                    continue;
                }
                let Ok(id) = random_id() else { continue };
                *state = change.to;
                history.pending.insert(id.clone(), key);
                sends.push(Request {
                    v: 1,
                    id,
                    store: data.store.clone(),
                    project: p.key.clone(),
                    version: version.clone(),
                    op: row.op.clone(),
                    target: row.url.clone(),
                    args: Args::OutcomeUrl {
                        url: row.url.clone(),
                    },
                });
            }
        }
        sends
    }
}

#[cfg(test)]
mod tests {
    use super::{Event, State, TABLE};
    #[test]
    fn only_a_preflight_change_allows_another_send() {
        for row in TABLE
            .iter()
            .filter(|row| row.from.contains(&State::Sending))
        {
            assert_eq!(
                row.result.is_ok_and(|change| change.to == State::Waiting),
                row.event == Event::Changed
            );
        }
    }
}
