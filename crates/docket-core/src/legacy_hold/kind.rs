//! Hold kind ownership and timed recheck state machine.
//! Every hold kind declares its ownership, claim fallback and recheck policy here.

docket_fsm::machine! {
    states { Unheld, CoordinatorHeld, ConditionHeld, ConditionClearable, OwnerHeld }
    events {
        Owner,
        Ask,
        Rescope,
        Instruction,
        Ticket,
        Pull,
        Condition,
        Until,
        ParkedRepo,
        ResetPassed,
        ResetPending,
        Release,
    }
    effects {
        OwnerWait,
        CoordinatorWait,
        PreservesClaim,
        RequireRecheck,
        ReportClearable,
    }
    refusals { AlreadyHeld, NotCondition }
    transitions {
        Unheld + Owner => OwnerHeld / [OwnerWait];
        Unheld + Ask => OwnerHeld / [OwnerWait];
        Unheld + Rescope => CoordinatorHeld / [CoordinatorWait, PreservesClaim];
        Unheld + Instruction => CoordinatorHeld / [CoordinatorWait, PreservesClaim];
        Unheld + Ticket => CoordinatorHeld / [CoordinatorWait, PreservesClaim];
        Unheld + Pull => CoordinatorHeld / [CoordinatorWait, PreservesClaim];
        Unheld + Condition => ConditionHeld / [CoordinatorWait, RequireRecheck];
        Unheld + Until => ConditionHeld / [CoordinatorWait, RequireRecheck];
        Unheld + ParkedRepo => CoordinatorHeld / [CoordinatorWait, PreservesClaim];

        ConditionHeld + ResetPassed => ConditionClearable / [CoordinatorWait, ReportClearable];
        ConditionHeld + ResetPending => ConditionHeld / [CoordinatorWait];
        ConditionClearable + ResetPassed => ConditionClearable / [CoordinatorWait, ReportClearable];
        ConditionClearable + ResetPending => ConditionHeld / [CoordinatorWait];

        Unheld | CoordinatorHeld | ConditionHeld | ConditionClearable | OwnerHeld + Release => Unheld;
    }
    refuse {
        CoordinatorHeld | ConditionHeld | ConditionClearable | OwnerHeld + Owner => AlreadyHeld;
        CoordinatorHeld | ConditionHeld | ConditionClearable | OwnerHeld + Ask => AlreadyHeld;
        CoordinatorHeld | ConditionHeld | ConditionClearable | OwnerHeld + Rescope => AlreadyHeld;
        CoordinatorHeld | ConditionHeld | ConditionClearable | OwnerHeld + Instruction => AlreadyHeld;
        CoordinatorHeld | ConditionHeld | ConditionClearable | OwnerHeld + Ticket => AlreadyHeld;
        CoordinatorHeld | ConditionHeld | ConditionClearable | OwnerHeld + Pull => AlreadyHeld;
        CoordinatorHeld | ConditionHeld | ConditionClearable | OwnerHeld + Condition => AlreadyHeld;
        CoordinatorHeld | ConditionHeld | ConditionClearable | OwnerHeld + Until => AlreadyHeld;
        CoordinatorHeld | ConditionHeld | ConditionClearable | OwnerHeld + ParkedRepo => AlreadyHeld;

        Unheld | CoordinatorHeld | OwnerHeld + ResetPassed => NotCondition;
        Unheld | CoordinatorHeld | OwnerHeld + ResetPending => NotCondition;
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, State, TABLE, step};

    #[test]
    fn every_hold_kind_transition_is_declared_and_only_recheck_holds_become_clearable() {
        for row in TABLE {
            for &from in row.from {
                assert_eq!(step(from, row.event), row.result);
                match (from, row.event) {
                    (State::Unheld, Event::Owner | Event::Ask) => {
                        let next = row.result.expect("owner hold");
                        assert_eq!(next.to, State::OwnerHeld);
                        assert!(next.effects.contains(&Effect::OwnerWait));
                        assert!(!next.effects.contains(&Effect::CoordinatorWait));
                        assert!(!next.effects.contains(&Effect::RequireRecheck));
                    }
                    (State::Unheld, Event::Condition | Event::Until) => {
                        let next = row.result.expect("recheck hold");
                        assert_eq!(next.to, State::ConditionHeld);
                        assert!(next.effects.contains(&Effect::CoordinatorWait));
                        assert!(next.effects.contains(&Effect::RequireRecheck));
                        assert!(!next.effects.contains(&Effect::OwnerWait));
                        assert!(!next.effects.contains(&Effect::PreservesClaim));
                    }
                    (
                        State::Unheld,
                        Event::Rescope
                        | Event::Instruction
                        | Event::Ticket
                        | Event::Pull
                        | Event::ParkedRepo,
                    ) => {
                        let next = row.result.expect("coordinator hold");
                        assert_eq!(next.to, State::CoordinatorHeld);
                        assert!(next.effects.contains(&Effect::CoordinatorWait));
                        assert!(next.effects.contains(&Effect::PreservesClaim));
                        assert!(!next.effects.contains(&Effect::RequireRecheck));
                    }
                    (State::ConditionHeld | State::ConditionClearable, Event::ResetPassed) => {
                        let next = row.result.expect("reset passed");
                        assert_eq!(next.to, State::ConditionClearable);
                        assert!(next.effects.contains(&Effect::ReportClearable));
                    }
                    (State::ConditionHeld | State::ConditionClearable, Event::ResetPending) => {
                        let next = row.result.expect("reset pending");
                        assert_eq!(next.to, State::ConditionHeld);
                        assert!(!next.effects.contains(&Effect::ReportClearable));
                    }
                    (_, Event::Release) => {
                        assert_eq!(row.result.expect("release").to, State::Unheld);
                    }
                    _ => {
                        assert!(row.result.is_err(), "{from:?} + {:?}", row.event);
                    }
                }
            }
        }
    }
}
