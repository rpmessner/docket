//! Foreman permits every pair, including closing a closed ticket and reopening an open one.
use jiff::{Timestamp, tz::TimeZone};

docket_fsm::machine! {
    states { Open, InProgress, Closed, Deferred }
    events { Reopen, Start, Close, Defer }
    effects { ClearClosure, StampIfMissing, ClearGo }
    refusals {}
    transitions {
        Open | InProgress | Closed | Deferred + Reopen => Open / [ClearClosure];
        Open | InProgress | Closed | Deferred + Start => InProgress / [ClearClosure];
        Open | InProgress | Closed | Deferred + Close => Closed / [StampIfMissing, ClearGo];
        Open | InProgress | Closed | Deferred + Defer => Deferred / [ClearClosure];
    }
    refuse {}
}

impl crate::Ticket {
    pub fn transition(&mut self, event: Event, date: &str) {
        let next = match step(self.status, event) {
            Ok(next) => next,
            Err(never) => match never {},
        };
        self.status = next.to;
        for effect in next.effects {
            match effect {
                Effect::ClearClosure => {
                    self.closed = None;
                    self.close_reason = None;
                }
                Effect::ClearGo => self.go = None,
                Effect::StampIfMissing => {
                    self.closed.get_or_insert_with(|| date.to_owned());
                }
            }
        }
    }
}

#[must_use]
pub fn today() -> String {
    date_at(Timestamp::now(), TimeZone::system())
}

fn date_at(now: Timestamp, zone: TimeZone) -> String {
    now.to_zoned(zone).date().to_string()
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, State, TABLE, TimeZone, Timestamp, date_at, step};

    #[test]
    fn every_status_can_be_set_from_every_state() {
        for from in [
            State::Open,
            State::Closed,
            State::InProgress,
            State::Deferred,
        ] {
            for (event, to, effect) in [
                (Event::Reopen, State::Open, Effect::ClearClosure),
                (Event::Start, State::InProgress, Effect::ClearClosure),
                (Event::Close, State::Closed, Effect::StampIfMissing),
                (Event::Defer, State::Deferred, Effect::ClearClosure),
            ] {
                let result = step(from, event);
                let next = result.expect("all status changes allowed");
                assert_eq!(next.to, to);
                if event == Event::Close {
                    assert_eq!(next.effects, [effect, Effect::ClearGo]);
                } else {
                    assert_eq!(next.effects, [effect]);
                }
                assert!(TABLE.iter().any(|row| row.from.contains(&from)
                    && row.event == event
                    && row.result == result));
            }
        }
    }

    #[test]
    fn local_day_can_lag_utc_after_midnight() {
        let now: Timestamp = "2026-12-13T01:00:00Z".parse().expect("instant");
        assert_eq!(now.to_zoned(TimeZone::UTC).date().to_string(), "2026-12-13");
        assert_eq!(
            date_at(now, TimeZone::fixed(jiff::tz::offset(-5))),
            "2026-12-12"
        );
    }
}
