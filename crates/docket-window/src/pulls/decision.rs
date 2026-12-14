//! Derive a fresh state from each listing. A record for another head is history.
use super::Pull;
use docket_core::pull::sent_back::{Delivery, Record};

docket_fsm::machine! {
    states { Mergeable, Pending, Draft, Failing, Conflicts, SentBack, Approved }
    events { Approve, SendBack, Retry }
    effects { SaveApproval, RequestFix }
    refusals { Unavailable }
    transitions {
        Mergeable | Pending | Draft + Approve => Approved / [SaveApproval];
        Failing | Conflicts + SendBack => SentBack / [RequestFix];
        SentBack + Retry => SentBack / [RequestFix];
    }
    refuse {
        Failing | Conflicts | SentBack | Approved + Approve => Unavailable;
        Mergeable | Pending | Draft | SentBack | Approved + SendBack => Unavailable;
        Mergeable | Pending | Draft | Failing | Conflicts | Approved + Retry => Unavailable;
    }
}

impl Pull {
    pub(super) fn decision(&self, approved: bool) -> State {
        let status = self.status().0;
        if step(status, Event::SendBack).is_ok() {
            if self
                .sent_back
                .as_ref()
                .is_some_and(|r| r.pull == self.url && r.head == self.head_ref_oid)
            {
                State::SentBack
            } else {
                status
            }
        } else if approved {
            State::Approved
        } else {
            status
        }
    }

    pub(super) fn waiting(&self, approved: bool) -> bool {
        action(self.decision(approved), self.sent_back.as_ref()).is_some()
    }
}

pub(super) fn action(state: State, record: Option<&Record>) -> Option<Event> {
    [Event::SendBack, Event::Retry, Event::Approve]
        .into_iter()
        .find(|event| {
            step(state, *event).is_ok()
                && (*event != Event::Retry
                    || record.is_some_and(|r| !matches!(r.delivery, Delivery::Sent(_))))
        })
}

#[cfg(test)]
mod tests {
    use super::{Event, State, TABLE, step};
    #[test]
    fn only_blockers_can_request_a_fix() {
        for row in TABLE {
            for &from in row.from {
                assert_eq!(step(from, row.event), row.result);
                let allowed = match row.event {
                    Event::SendBack => matches!(from, State::Failing | State::Conflicts),
                    Event::Retry => from == State::SentBack,
                    Event::Approve => {
                        matches!(from, State::Mergeable | State::Pending | State::Draft)
                    }
                };
                assert_eq!(allowed, row.result.is_ok());
            }
        }
    }
}
