//! Derive a fresh state from each listing. A record for another head is history.
use super::Pull;
use docket_core::pull::sent_back::{Delivery, Record};

docket_fsm::machine! {
    states { Mergeable, Pending, Draft, Failing, Conflicts, MissingEvidence, Checking, SentBack, Approved, OtherTarget }
    events { Approve, SendBack, Retry }
    effects { SaveApproval, RequestFix }
    refusals { Unavailable }
    transitions {
        Mergeable | Pending | Draft + Approve => Approved / [SaveApproval];
        Failing | Conflicts | MissingEvidence + SendBack => SentBack / [RequestFix];
        SentBack + Retry => SentBack / [RequestFix];
    }
    refuse {
        Failing | Conflicts | MissingEvidence | Checking | SentBack | Approved | OtherTarget + Approve => Unavailable;
        Mergeable | Pending | Draft | Checking | SentBack | Approved | OtherTarget + SendBack => Unavailable;
        Mergeable | Pending | Draft | Failing | Conflicts | MissingEvidence | Checking | Approved | OtherTarget + Retry => Unavailable;
    }
}

impl Pull {
    pub(super) fn decision(&self, approved: bool, off_target: bool) -> State {
        if off_target {
            return State::OtherTarget;
        }
        let mut status = self.status().0;
        if !approved && !matches!(status, State::Failing | State::Conflicts) {
            let local_blocked = self.review.source.is_local()
                && self.evidence.pictures().iter().any(|p| {
                    matches!(
                        p.state,
                        super::design::picture::State::Missing
                            | super::design::picture::State::Replace
                    )
                });
            if !self.review.gaps.is_empty() || local_blocked {
                status = State::MissingEvidence;
            } else if !self.evidence.available() {
                status = State::Checking;
            }
        }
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

    pub(super) fn waiting(&self, approved: bool, off_target: bool) -> bool {
        let state = self.decision(approved, off_target);
        state == State::Checking || action(state, self.sent_back.as_ref()).is_some()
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
                    Event::SendBack => matches!(
                        from,
                        State::Failing | State::Conflicts | State::MissingEvidence
                    ),
                    Event::Retry => from == State::SentBack,
                    Event::Approve => {
                        matches!(from, State::Mergeable | State::Pending | State::Draft)
                    }
                };
                assert_eq!(allowed, row.result.is_ok());
            }
        }
    }

    #[test]
    fn off_target_overrides_approval_and_waiting() {
        let pull = super::super::forge::parse(super::super::tests::SAMPLE.as_bytes())
            .unwrap()
            .pop()
            .unwrap();
        assert_eq!(pull.decision(false, false), State::Mergeable);
        assert_eq!(pull.decision(true, false), State::Approved);
        assert!(pull.waiting(false, false));
        assert!(!pull.waiting(true, false));

        assert_eq!(pull.decision(false, true), State::OtherTarget);
        assert_eq!(pull.decision(true, true), State::OtherTarget);
        assert!(!pull.waiting(false, true));
        assert!(!pull.waiting(true, true));
        assert!(step(State::OtherTarget, Event::Approve).is_err());
        assert!(step(State::OtherTarget, Event::SendBack).is_err());
        assert!(step(State::OtherTarget, Event::Retry).is_err());
    }
}
