//! Only a full ticket + Herdr refresh can confirm a newly observed ready ID.
//! Sent hands ownership to the delivery receipt, including proven refusals.
docket_fsm::machine! {
    states { Seen, Settled, Sent, Dropped }
    events { Refresh, Observe, Dispatch, Withdraw, Refused }
    effects { Offer }
    refusals { NotSettled }
    transitions {
        Seen + Observe => Seen;
        Seen + Refresh => Settled / [Offer];
        Settled + Observe => Settled / [Offer];
        Settled + Refresh => Settled / [Offer];
        Settled + Dispatch => Sent;
        Sent + Refused => Settled;
        Sent + Observe => Sent;
        Sent + Refresh => Sent;
        Dropped + Observe => Dropped;
        Dropped + Refresh => Dropped;
        Seen | Settled | Sent | Dropped + Withdraw => Dropped;
    }
    refuse {
        Seen | Sent | Dropped + Dispatch => NotSettled;
        Seen | Settled | Dropped + Refused => NotSettled;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_confirmed_work_is_offered() {
        for row in TABLE {
            for &state in row.from {
                assert_eq!(
                    step(state, row.event).is_ok_and(|next| next.effects.contains(&Effect::Offer)),
                    matches!(
                        (state, row.event),
                        (State::Seen, Event::Refresh)
                            | (State::Settled, Event::Refresh | Event::Observe)
                    )
                );
            }
        }
    }
}
