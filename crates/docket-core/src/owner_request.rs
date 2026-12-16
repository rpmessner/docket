//! A message is a source of work approval, never an owner credential.
use crate::{Status, Ticket};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

docket_fsm::machine! {
    states { NotFiled, Waiting, Ready, Locked, Parked, OwnerApproved }
    events { File, Elapse, Lock, Undo, Approve }
    effects { Record, EnablePickup, Park, Grant }
    refusals { Existing, Inactive, Unsafe }
    transitions {
        NotFiled + File => Waiting / [Record];
        Waiting + Elapse => Ready / [EnablePickup];
        Waiting | Ready + Lock => Locked;
        Waiting | Ready + Undo => Parked / [Park];
        Parked + Approve => OwnerApproved / [Grant];
    }
    refuse {
        Waiting | Ready | Locked | Parked | OwnerApproved + File => Existing;
        NotFiled | Ready | Locked | Parked | OwnerApproved + Elapse => Inactive;
        NotFiled | Locked | Parked | OwnerApproved + Lock => Inactive;
        Locked + Undo => Unsafe;
        NotFiled | Parked | OwnerApproved + Undo => Inactive;
        NotFiled | Waiting | Ready | Locked | OwnerApproved + Approve => Inactive;
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub id: String,
    pub quote: String,
    pub terminal: String,
    pub at: String,
}

impl Request {
    #[must_use]
    pub fn seconds_left(&self, now: Timestamp) -> u64 {
        let Ok(at) = self.at.parse::<Timestamp>() else {
            return 30;
        };
        let elapsed = now.duration_since(at).as_secs().unsigned_abs();
        if now < at {
            return 30;
        }
        30_u64.saturating_sub(elapsed)
    }

    pub(crate) fn phase(&self, now: Timestamp) -> State {
        if self.seconds_left(now) > 0 {
            return State::Waiting;
        }
        step(State::Waiting, Event::Elapse).map_or(State::Waiting, |next| next.to)
    }

    #[must_use]
    pub fn state(&self, now: Timestamp, status: Status, live: Option<bool>) -> State {
        let phase = self.phase(now);
        if live == Some(false) && status != Status::InProgress {
            return phase;
        }
        step(phase, Event::Lock).map_or(State::Locked, |next| next.to)
    }
}

impl Ticket {
    #[must_use]
    pub fn owner_request(&self) -> Option<&Request> {
        self.own_go()?.request.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pickup_waits_a_full_thirty_seconds() {
        use crate::{
            pickup::Pickup,
            ticket::{GoMark, Source},
        };
        let mut ticket = crate::parse(include_str!("../tests/fixtures/complete.ticket")).unwrap();
        let at = "2026-12-16T15:42:00.1Z".to_owned();
        let request = Request {
            id: ticket.id.clone(),
            quote: "Fix search".into(),
            terminal: "t84".into(),
            at: at.clone(),
        };
        ticket.load_mark(GoMark {
            by: Source::OwnerRequest,
            at,
            request: Some(request),
        });
        for (time, expected) in [
            ("2026-12-16T15:42:00Z", 30),
            ("2026-12-16T15:42:30.099999999Z", 1),
            ("2026-12-16T15:42:30.1Z", 0),
        ] {
            let now = time.parse().unwrap();
            assert_eq!(ticket.owner_request().unwrap().seconds_left(now), expected);
            assert_eq!(
                Pickup::Unclaimed.at(&ticket, now),
                if expected == 0 {
                    Pickup::Unclaimed
                } else {
                    Pickup::WaitingForUndo
                }
            );
            for state in [
                Pickup::Building,
                Pickup::Held,
                Pickup::NeedsDesign,
                Pickup::WaitingForSlot,
            ] {
                assert_eq!(state.at(&ticket, now), state);
            }
        }
    }

    #[test]
    fn only_the_declared_edges() {
        use Event::{Approve, Elapse, File, Lock, Undo};
        use State::{Locked, NotFiled, OwnerApproved, Parked, Ready, Waiting};
        let allowed = [
            (NotFiled, File, Waiting),
            (Waiting, Elapse, Ready),
            (Waiting, Lock, Locked),
            (Ready, Lock, Locked),
            (Waiting, Undo, Parked),
            (Ready, Undo, Parked),
            (Parked, Approve, OwnerApproved),
        ];
        let mut count = 0_usize;
        for row in TABLE {
            for &from in row.from {
                count = count.saturating_add(1);
                let want = allowed
                    .iter()
                    .find(|&&(s, e, _)| (s, e) == (from, row.event))
                    .map(|edge| edge.2);
                assert_eq!(step(from, row.event), row.result);
                assert_eq!(row.result.map_or(None, |s| Some(s.to)), want);
            }
        }
        assert_eq!(count, 30);
    }
}
