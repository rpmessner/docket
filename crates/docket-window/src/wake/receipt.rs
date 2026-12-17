//! One receipt per ready ID and destination. Only proven non-delivery arms a timer.
docket_fsm::machine! {
    states { Waiting, Baseline, Sending, Retrying, Delivered, Failed, Uncertain, Retired }
    events { Reachable, Offline, Success, Failure, Ambiguous, Refused, Due, Retire, Redirect }
    effects { Send, Schedule, Clear, Rebatch }
    refusals { NotSending, NotDue, KeepReceipt }
    transitions {
        Waiting | Baseline | Retrying | Delivered | Failed + Redirect => Waiting / [Rebatch];
        Waiting + Reachable => Sending / [Send];
        Baseline + Reachable => Baseline;
        Sending + Reachable => Sending;
        Retrying + Reachable => Retrying;
        Delivered + Reachable => Delivered;
        Failed + Reachable => Failed;
        Uncertain + Reachable => Uncertain;
        Retired + Reachable => Retired;
        Sending + Success => Delivered / [Clear];
        Sending + Failure => Failed;
        Sending + Ambiguous => Uncertain;
        Sending + Refused => Retrying / [Schedule];
        Retrying + Due => Sending / [Send];
        Retrying + Offline => Waiting;
        Waiting | Baseline | Sending | Retrying | Delivered | Failed | Uncertain | Retired + Retire => Retired;
    }
    refuse {
        Sending | Uncertain | Retired + Redirect => KeepReceipt;
        Waiting | Baseline | Sending | Delivered | Failed | Uncertain | Retired + Offline => KeepReceipt;
        Waiting | Baseline | Retrying | Delivered | Failed | Uncertain | Retired + Success => NotSending;
        Waiting | Baseline | Retrying | Delivered | Failed | Uncertain | Retired + Failure => NotSending;
        Waiting | Baseline | Retrying | Delivered | Failed | Uncertain | Retired + Ambiguous => NotSending;
        Waiting | Baseline | Retrying | Delivered | Failed | Uncertain | Retired + Refused => NotSending;
        Waiting | Baseline | Sending | Delivered | Failed | Uncertain | Retired + Due => NotDue;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_new_or_due_ids_start_a_paste() {
        for row in TABLE {
            for &state in row.from {
                let send =
                    step(state, row.event).is_ok_and(|next| next.effects.contains(&Effect::Send));
                assert_eq!(
                    send,
                    matches!(
                        (state, row.event),
                        (State::Waiting, Event::Reachable) | (State::Retrying, Event::Due)
                    )
                );
            }
        }
    }
}
