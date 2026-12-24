//! One receipt per ready ID and destination. Only proven non-delivery arms a timer.
docket_fsm::machine! {
    states { Waiting, Baseline, Sending, Retrying, Delivered, Failed, Resending, Uncertain, Retired }
    events { Reachable, Offline, Success, Failure, Ambiguous, Refused, Due, Retire, Redirect, Resend }
    effects { Send, Schedule, Clear, Rebatch }
    refusals { NotSending, NotDue, KeepReceipt, NotFailed }
    transitions {
        Waiting | Baseline | Retrying | Delivered | Failed + Redirect => Waiting / [Rebatch];
        Waiting + Reachable => Sending / [Send];
        Baseline + Reachable => Baseline;
        Sending + Reachable => Sending;
        Resending + Reachable => Resending;
        Retrying + Reachable => Retrying;
        Delivered + Reachable => Delivered;
        Failed + Reachable => Failed;
        Uncertain + Reachable => Uncertain;
        Retired + Reachable => Retired;
        Sending + Success => Delivered / [Clear];
        Resending + Success => Delivered;
        Sending | Resending + Failure => Failed;
        Sending | Resending + Ambiguous => Uncertain;
        Sending + Refused => Retrying / [Schedule];
        Retrying + Due => Sending / [Send];
        Retrying + Offline => Waiting;
        Failed + Resend => Resending / [Send];
        Waiting | Baseline | Sending | Retrying | Delivered | Failed | Resending | Uncertain | Retired + Retire => Retired;
    }
    refuse {
        Sending | Resending | Uncertain | Retired + Redirect => KeepReceipt;
        Waiting | Baseline | Sending | Delivered | Failed | Resending | Uncertain | Retired + Offline => KeepReceipt;
        Waiting | Baseline | Retrying | Delivered | Failed | Uncertain | Retired + Success => NotSending;
        Waiting | Baseline | Retrying | Delivered | Failed | Uncertain | Retired + Failure => NotSending;
        Waiting | Baseline | Retrying | Delivered | Failed | Uncertain | Retired + Ambiguous => NotSending;
        Waiting | Baseline | Retrying | Delivered | Failed | Resending | Uncertain | Retired + Refused => NotSending;
        Waiting | Baseline | Sending | Delivered | Failed | Resending | Uncertain | Retired + Due => NotDue;
        Waiting | Baseline | Sending | Retrying | Delivered | Resending | Uncertain | Retired + Resend => NotFailed;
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
                        (State::Waiting, Event::Reachable)
                            | (State::Retrying, Event::Due)
                            | (State::Failed, Event::Resend)
                    )
                );
            }
        }
    }
}
