//! One receipt lives until the ID leaves the queue or the destination changes.
//! Do not retry a failed paste on a timer: even a timeout can mean it arrived.
docket_fsm::machine! {
    states { Waiting, Baseline, Sending, Delivered, Failed }
    events { Reachable, Success, Failure }
    effects { Send }
    refusals { NotSending }
    transitions {
        Waiting + Reachable => Sending / [Send];
        Baseline + Reachable => Baseline;
        Sending + Reachable => Sending;
        Delivered + Reachable => Delivered;
        Failed + Reachable => Failed;
        Sending + Success => Delivered / [];
        Sending + Failure => Failed / [];
    }
    refuse {
        Waiting | Baseline | Delivered | Failed + Success => NotSending;
        Waiting | Baseline | Delivered | Failed + Failure => NotSending;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_waiting_ids_start_a_paste() {
        for row in TABLE {
            for &state in row.from {
                let send =
                    step(state, row.event).is_ok_and(|next| next.effects.contains(&Effect::Send));
                assert_eq!(
                    send,
                    state == State::Waiting && row.event == Event::Reachable
                );
            }
        }
    }
}
