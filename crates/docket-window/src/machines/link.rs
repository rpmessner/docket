// Refresh means Herdr has just confirmed this identity. Retry while down
// requests discovery only. A superseded generation never enters the table.
docket_fsm::machine! {
    states { Offline, Refreshing, Connected, Stale, Missing }
    events { Lost, Unconfirmed, Refresh, Received, Failed, Incompatible, Wake }
    effects { Invalidate, Fetch, Install, Schedule, Recheck }
    refusals { Obsolete }
    transitions {
        Offline | Refreshing | Connected | Stale | Missing + Lost => Offline / [Invalidate];
        Offline | Connected | Stale | Missing + Refresh => Refreshing / [Fetch];
        Refreshing + Refresh => Refreshing / [];
        Refreshing + Received => Connected / [Install, Schedule];
        Refreshing + Failed => Stale / [Schedule];
        Refreshing + Incompatible => Missing / [Schedule];
        Refreshing + Unconfirmed => Offline / [Invalidate, Schedule];
        Connected + Wake => Stale / [Recheck];
        Offline + Wake => Offline / [Recheck];
        Refreshing + Wake => Refreshing;
        Missing + Wake => Missing / [Recheck];
        Stale + Wake => Stale / [Recheck];
    }
    refuse {
        Offline | Connected | Stale | Missing + Received => Obsolete;
        Offline | Connected | Stale | Missing + Failed => Obsolete;
        Offline | Connected | Stale | Missing + Unconfirmed => Obsolete;
        Offline | Connected | Stale | Missing + Incompatible => Obsolete;
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, State, TABLE, step};
    #[test]
    fn every_pair_has_one_rule_and_only_current_reads_install() {
        for state in [
            State::Offline,
            State::Refreshing,
            State::Connected,
            State::Stale,
            State::Missing,
        ] {
            for event in [
                Event::Lost,
                Event::Unconfirmed,
                Event::Refresh,
                Event::Received,
                Event::Failed,
                Event::Incompatible,
                Event::Wake,
            ] {
                let rows: Vec<_> = TABLE
                    .iter()
                    .filter(|r| r.from.contains(&state) && r.event == event)
                    .collect();
                assert_eq!(rows.len(), 1);
                let result = step(state, event);
                assert_eq!(rows.first().map(|r| r.result), Some(result));
                assert_eq!(
                    result.is_ok_and(|s| s.effects.contains(&Effect::Install)),
                    state == State::Refreshing && event == Event::Received
                );
                if event == Event::Lost {
                    assert!(result.is_ok_and(|s| s.to == State::Offline));
                }
                if event == Event::Refresh {
                    assert!(result.is_ok_and(|s| s.to == State::Refreshing
                        && s.effects.contains(&Effect::Fetch) == (state != State::Refreshing)));
                }
            }
        }
    }
}
