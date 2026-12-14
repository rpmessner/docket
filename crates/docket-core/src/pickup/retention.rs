//! One refresh starts at First. The pending state records which observation
//! the second full read must repeat for the same hold.
docket_fsm::machine! {
    states { First, Source, Target, Approval }
    events { Release, SourceClosed, TargetClosed, OwnerResolved, GoRevoked, Keep }
    effects { Recheck, Remove }
    refusals {}
    transitions {
        First | Source | Target | Approval + Release => First / [Remove];
        First | Source | Target | Approval + OwnerResolved => First / [Remove];
        First | Source | Target | Approval + Keep => First;

        First | Target | Approval + SourceClosed => Source / [Recheck];
        First | Source | Approval + TargetClosed => Target / [Recheck];
        First | Source | Target + GoRevoked => Approval / [Recheck];

        Source + SourceClosed => First / [Remove];
        Target + TargetClosed => First / [Remove];
        Approval + GoRevoked => First / [Remove];
    }
    refuse {}
}

pub(crate) fn observe(state: State, event: Event) -> Step {
    match step(state, event) {
        Ok(next) => next,
        Err(never) => match never {},
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, State, TABLE, observe};

    #[test]
    fn only_explicit_actions_or_repeated_end_evidence_remove_a_hold() {
        for row in TABLE {
            let first = observe(State::First, row.event);
            assert_eq!(
                first.effects.contains(&Effect::Remove),
                matches!(row.event, Event::Release | Event::OwnerResolved)
            );
            if first.effects.contains(&Effect::Recheck) {
                for other in TABLE {
                    let second = observe(first.to, other.event);
                    assert_eq!(
                        second.effects.contains(&Effect::Remove),
                        matches!(other.event, Event::Release | Event::OwnerResolved)
                            || row.event == other.event
                    );
                }
            }
        }
    }
}
