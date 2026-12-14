//! One refresh starts at First. The pending state records which observation
//! the second full read must repeat for the same hold.
docket_fsm::machine! {
    states { First, Source, Target, Owner, Approval }
    events { Release, SourceClosed, TargetClosed, OwnerResolved, GoRevoked, Keep }
    effects { Recheck, Remove }
    refusals {}
    transitions {
        First | Source | Target | Owner | Approval + Release => First / [Remove];
        First | Source | Target | Owner | Approval + Keep => First;

        First | Target | Owner | Approval + SourceClosed => Source / [Recheck];
        First | Source | Owner | Approval + TargetClosed => Target / [Recheck];
        First | Source | Target | Approval + OwnerResolved => Owner / [Recheck];
        First | Source | Target | Owner + GoRevoked => Approval / [Recheck];

        Source + SourceClosed => First / [Remove];
        Target + TargetClosed => First / [Remove];
        Owner + OwnerResolved => First / [Remove];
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
    fn only_release_or_repeated_end_evidence_removes_a_hold() {
        for row in TABLE {
            let first = observe(State::First, row.event);
            assert_eq!(
                first.effects.contains(&Effect::Remove),
                row.event == Event::Release
            );
            if first.effects.contains(&Effect::Recheck) {
                for other in TABLE {
                    let second = observe(first.to, other.event);
                    assert_eq!(
                        second.effects.contains(&Effect::Remove),
                        other.event == Event::Release || row.event == other.event
                    );
                }
            }
        }
    }
}
