//! Only an explicit click can publish. A stale epic click after cancellation
//! must not turn into a direct approval.
docket_fsm::machine! {
    states { Listing, Choosing }
    events { Matched, Unmatched, PickEpic, Cancel }
    effects { Publish, ShowChooser, Dismiss }
    refusals { NotChoosing }
    transitions {
        Listing | Choosing + Matched => Listing / [Dismiss, Publish];
        Listing | Choosing + Unmatched => Choosing / [ShowChooser];
        Choosing + PickEpic => Listing / [Dismiss, Publish];
        Listing | Choosing + Cancel => Listing / [Dismiss];
    }
    refuse { Listing + PickEpic => NotChoosing; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn choosing_or_cancelling_never_publishes() {
        for row in TABLE {
            for &from in row.from {
                let publish =
                    step(from, row.event).is_ok_and(|s| s.effects.contains(&Effect::Publish));
                assert_eq!(
                    publish,
                    row.event == Event::Matched
                        || (from == State::Choosing && row.event == Event::PickEpic)
                );
            }
        }
    }
}
