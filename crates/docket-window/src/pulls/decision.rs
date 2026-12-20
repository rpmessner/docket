//! Derive a fresh state from each listing. A record for another head is history.
use super::Pull;
use docket_core::pull::sent_back::{Delivery, Record};

docket_fsm::machine! {
    states { Mergeable, Pending, Draft, Failing, Conflicts, MissingEvidence, Checking, SentBack, Approved, OtherTarget, Release, Unrecorded, Stacked }
    events { Approve, SendBack, Retry }
    effects { SaveApproval, RequestFix }
    refusals { Unavailable }
    transitions {
        Mergeable | Pending | Draft + Approve => Approved / [SaveApproval];
        Failing | Conflicts | MissingEvidence + SendBack => SentBack / [RequestFix];
        SentBack + Retry => SentBack / [RequestFix];
    }
    refuse {
        Failing | Conflicts | MissingEvidence | Checking | SentBack | Approved | OtherTarget | Release | Unrecorded | Stacked + Approve => Unavailable;
        Mergeable | Pending | Draft | Checking | SentBack | Approved | OtherTarget | Release | Unrecorded | Stacked + SendBack => Unavailable;
        Mergeable | Pending | Draft | Failing | Conflicts | MissingEvidence | Checking | Approved | OtherTarget | Release | Unrecorded | Stacked + Retry => Unavailable;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Scope {
    #[default]
    Allowed,
    Unrecorded,
    Stacked,
    OtherTarget,
    Release,
}

impl Pull {
    pub(super) fn decision(&self, approved: bool, scope: Scope) -> State {
        match scope {
            Scope::Unrecorded => return State::Unrecorded,
            Scope::Stacked => return State::Stacked,
            Scope::OtherTarget => return State::OtherTarget,
            Scope::Release => return State::Release,
            Scope::Allowed => {}
        }
        if self.carried_from.is_some() {
            return State::Approved;
        }
        let mut status = self.status().0;
        if !approved && !matches!(status, State::Failing | State::Conflicts) {
            // Failures only the owner or coordinator can fix. Pictures still
            // Checking, Trying or Setup wait instead.
            let picture_blocked = self.evidence.pictures().iter().any(|p| {
                matches!(
                    p.state,
                    super::design::picture::State::Missing
                        | super::design::picture::State::Replace
                        | super::design::picture::State::Retry
                )
            });
            if !self.review.gaps.is_empty() || picture_blocked {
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

    pub(super) fn waiting(&self, approved: bool, scope: Scope) -> bool {
        let state = self.decision(approved, scope);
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
    use super::{Event, Scope, State, TABLE, step};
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
        assert_eq!(pull.decision(false, Scope::Allowed), State::Mergeable);
        assert_eq!(pull.decision(true, Scope::Allowed), State::Approved);
        assert!(pull.waiting(false, Scope::Allowed));
        assert!(!pull.waiting(true, Scope::Allowed));

        assert_eq!(pull.decision(false, Scope::OtherTarget), State::OtherTarget);
        assert_eq!(pull.decision(true, Scope::OtherTarget), State::OtherTarget);
        assert!(!pull.waiting(false, Scope::OtherTarget));
        assert!(!pull.waiting(true, Scope::OtherTarget));
        assert!(step(State::OtherTarget, Event::Approve).is_err());
        assert!(step(State::OtherTarget, Event::SendBack).is_err());
        assert!(step(State::OtherTarget, Event::Retry).is_err());
    }

    #[test]
    fn owner_cannot_fix_a_picture_failure_so_send_back_is_offered() {
        use super::super::design::Evidence;
        use docket_core::design_review::Capture;
        let capture = Capture {
            key: "album".into(),
            side: "After",
            url: "https://example.org/After.png".into(),
        };
        let with = |evidence: Evidence| {
            let mut pull = super::super::forge::parse(super::super::tests::SAMPLE.as_bytes())
                .unwrap()
                .pop()
                .unwrap();
            pull.evidence = evidence;
            pull
        };
        // Outside the picture viewer: a coordinator fix is needed, not a wait.
        let pull = with(Evidence::outside_fixture(&capture));
        assert_eq!(pull.decision(false, Scope::Allowed), State::MissingEvidence);
        assert!(pull.waiting(false, Scope::Allowed));
        assert!(step(State::MissingEvidence, Event::Approve).is_err());
        assert!(step(State::MissingEvidence, Event::SendBack).is_ok());
        // Download failed: Send back is offered until a retry is in flight.
        let pull = with(Evidence::download_fixture(&capture, false));
        assert_eq!(pull.decision(false, Scope::Allowed), State::MissingEvidence);
        // A retry in flight is still loading: wait, no Send back.
        let pull = with(Evidence::download_fixture(&capture, true));
        assert_eq!(pull.decision(false, Scope::Allowed), State::Checking);
        assert!(pull.waiting(false, Scope::Allowed));
        assert!(super::action(State::Checking, None).is_none());
    }

    #[test]
    fn unrecorded_and_stacked_override_approval_and_waiting() {
        let pull = super::super::forge::parse(super::super::tests::SAMPLE.as_bytes())
            .unwrap()
            .pop()
            .unwrap();
        for (scope, expected) in [
            (Scope::Unrecorded, State::Unrecorded),
            (Scope::Stacked, State::Stacked),
        ] {
            assert_eq!(pull.decision(false, scope), expected);
            assert_eq!(pull.decision(true, scope), expected);
            assert!(!pull.waiting(false, scope));
            assert!(!pull.waiting(true, scope));
            assert!(step(expected, Event::Approve).is_err());
            assert!(step(expected, Event::SendBack).is_err());
            assert!(step(expected, Event::Retry).is_err());
        }
    }
}
