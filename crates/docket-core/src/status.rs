//! Foreman permits every pair, including closing a closed ticket and reopening an open one.
use jiff::{Timestamp, tz::TimeZone};

docket_fsm::machine! {
    states { Open, InProgress, Closed, Deferred }
    events { Reopen, Start, Close, Defer }
    effects { ClearClosure, StampIfMissing, ClearGo, Park }
    refusals {}
    transitions {
        Open | InProgress | Closed + Reopen => Open / [ClearClosure];
        Deferred + Reopen => Open / [ClearClosure, ClearGo];
        Open | InProgress | Closed + Start => InProgress / [ClearClosure];
        Deferred + Start => InProgress / [ClearClosure, ClearGo];
        Open | InProgress | Closed | Deferred + Close => Closed / [StampIfMissing, ClearGo];
        Open | InProgress | Closed | Deferred + Defer => Deferred / [ClearClosure, Park];
    }
    refuse {}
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
                if event == Event::Close || (from == State::Deferred && event != Event::Defer) {
                    assert_eq!(next.effects, [effect, Effect::ClearGo]);
                } else if event == Event::Defer {
                    assert_eq!(next.effects, [effect, Effect::Park]);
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
