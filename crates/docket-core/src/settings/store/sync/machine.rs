//! Observations come from the transport, not from UI guesses. The owner may retry without
//! deciding any question, and a choice is valid only while that question is still open.
docket_fsm::machine! {
    states { LocalOnly, NoRepository, Pending, Offline, Failed, Synced, Disagree }
    events { LocalProject, NoConnection, Unpublished, Unreachable, Broken, UpToDate, Conflict, Retry, Choose }
    effects { Exchange, RecordChoice }
    refusals { NotConnected, NoQuestion }
    transitions {
        LocalOnly | NoRepository | Pending | Offline | Failed | Synced | Disagree + LocalProject => LocalOnly;
        LocalOnly | NoRepository | Pending | Offline | Failed | Synced | Disagree + NoConnection => NoRepository;
        LocalOnly | NoRepository | Pending | Offline | Failed | Synced | Disagree + Unpublished => Pending;
        LocalOnly | NoRepository | Pending | Offline | Failed | Synced | Disagree + Unreachable => Offline;
        LocalOnly | NoRepository | Pending | Offline | Failed | Synced | Disagree + Broken => Failed;
        LocalOnly | NoRepository | Pending | Offline | Failed | Synced | Disagree + UpToDate => Synced;
        LocalOnly | NoRepository | Pending | Offline | Failed | Synced | Disagree + Conflict => Disagree;
        Pending + Retry => Pending / [Exchange];
        Offline + Retry => Offline / [Exchange];
        Failed + Retry => Failed / [Exchange];
        Synced + Retry => Synced / [Exchange];
        Disagree + Retry => Disagree / [Exchange];
        Disagree + Choose => Pending / [RecordChoice, Exchange];
    }
    refuse {
        LocalOnly | NoRepository + Retry => NotConnected;
        LocalOnly | NoRepository | Pending | Offline | Failed | Synced + Choose => NoQuestion;
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, State, TABLE, step};
    use proptest::prelude::*;

    #[test]
    fn only_an_open_question_can_record_a_choice() {
        for row in TABLE {
            if let Ok(next) = &row.result
                && next.effects.contains(&Effect::RecordChoice)
            {
                assert_eq!(row.from, &[State::Disagree]);
                assert_eq!(row.event, Event::Choose);
            }
            for state in row.from {
                assert_eq!(step(*state, Event::UpToDate).unwrap().to, State::Synced);
            }
        }
    }

    proptest! {
        #[test]
        fn retries_and_refusals_never_answer_questions(events in proptest::collection::vec(0..9_usize, 0..100)) {
            let all = [Event::LocalProject, Event::NoConnection, Event::Unpublished, Event::Unreachable,
                Event::Broken, Event::UpToDate, Event::Conflict, Event::Retry, Event::Choose];
            let mut state = State::NoRepository;
            for index in events {
                let event = all[index];
                if let Ok(next) = step(state, event) {
                    prop_assert_eq!(next.effects.contains(&Effect::RecordChoice), event == Event::Choose);
                    state = next.to;
                } else {
                    prop_assert!(matches!(event, Event::Choose | Event::Retry));
                }
            }
        }
    }
}
