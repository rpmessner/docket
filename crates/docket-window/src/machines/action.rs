docket_fsm::machine! {
    states { Draft,Sent,Unknown,Retryable,Retiring,Changed,Refused,Confirmed }
    events { Edit,Submit,Lost,Found,Denied,Stale,Absent,Missing,Retry,Review,Cancel,Focus,Focused,FocusFailed }
    effects { Save,Send,Clear,Retire,Navigate }
    refusals { Obsolete }
    transitions {
        Draft + Focus => Sent / [Navigate];
        Sent + Focused => Confirmed;
        Sent + FocusFailed => Refused;
        Draft + Edit => Draft / [Save];
        Draft + Cancel => Draft / [Clear,Save];
        Draft + Submit => Sent / [Save,Send];
        Draft + Lost => Draft / [Save];
        Sent | Unknown | Retryable | Retiring + Lost => Unknown / [Save];
        Sent | Unknown | Retryable | Retiring + Found => Confirmed / [Clear,Save];
        Sent | Unknown | Retryable | Retiring + Denied => Refused / [Save];
        Draft | Sent | Unknown | Retryable | Retiring + Stale => Changed / [Save];
        Unknown | Retryable + Absent => Retryable / [Save];
        Unknown | Retryable + Missing => Retiring / [Save,Retire];
        Retryable + Retry => Sent / [Save,Send];
        Changed | Refused + Review => Draft / [Save];
    }
    refuse {
        Sent | Unknown | Retryable | Retiring | Changed | Refused | Confirmed + Focus => Obsolete;
        Draft | Unknown | Retryable | Retiring | Changed | Refused | Confirmed + Focused => Obsolete;
        Draft | Unknown | Retryable | Retiring | Changed | Refused | Confirmed + FocusFailed => Obsolete;
        Sent | Unknown | Retryable | Retiring | Changed | Refused | Confirmed + Cancel => Obsolete;
        Sent | Unknown | Retryable | Retiring | Changed | Refused | Confirmed + Edit => Obsolete;
        Sent | Unknown | Retryable | Retiring | Changed | Refused | Confirmed + Submit => Obsolete;
        Changed | Refused | Confirmed + Lost => Obsolete;
        Draft | Changed | Refused | Confirmed + Found => Obsolete;
        Draft | Changed | Refused | Confirmed + Denied => Obsolete;
        Changed | Refused | Confirmed + Stale => Obsolete;
        Draft | Sent | Retiring | Changed | Refused | Confirmed + Absent => Obsolete;
        Draft | Sent | Retiring | Changed | Refused | Confirmed + Missing => Obsolete;
        Draft | Sent | Unknown | Retiring | Changed | Refused | Confirmed + Retry => Obsolete;
        Draft | Sent | Unknown | Retryable | Retiring | Confirmed + Review => Obsolete;
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(remote = "State")]
pub(super) enum Phase {
    Draft,
    Sent,
    Unknown,
    Retryable,
    Retiring,
    Changed,
    Refused,
    Confirmed,
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, State, TABLE, step};
    #[test]
    fn only_owner_clicks_send_and_retry_needs_a_checked_absence() {
        use Event::{
            Absent, Cancel, Denied, Edit, Focus, FocusFailed, Focused, Found, Lost, Missing, Retry,
            Review, Stale, Submit,
        };
        use State::{Changed, Confirmed, Draft, Refused, Retiring, Retryable, Sent, Unknown};
        for state in [
            Draft, Sent, Unknown, Retryable, Retiring, Changed, Refused, Confirmed,
        ] {
            for event in [
                Edit,
                Submit,
                Lost,
                Found,
                Denied,
                Stale,
                Absent,
                Missing,
                Retry,
                Review,
                Cancel,
                Focus,
                Focused,
                FocusFailed,
            ] {
                let result = step(state, event);
                let rows: Vec<_> = TABLE
                    .iter()
                    .filter(|r| r.from.contains(&state) && r.event == event)
                    .collect();
                assert_eq!(rows.len(), 1);
                assert_eq!(rows.first().unwrap().result, result);
                assert_eq!(
                    result.is_ok_and(|s| s.effects.contains(&Effect::Send)),
                    matches!((state, event), (Draft, Submit) | (Retryable, Retry))
                );
                assert_eq!(
                    result.is_ok_and(|s| s.effects.contains(&Effect::Navigate)),
                    (state, event) == (Draft, Focus)
                );
                if event == Cancel {
                    assert_eq!(result.is_ok(), state == Draft);
                }
                if state == Confirmed {
                    assert!(result.is_err());
                }
            }
        }
        for (event, to) in [(Focused, Confirmed), (FocusFailed, Refused)] {
            let result = step(Sent, event).unwrap();
            assert_eq!(result.to, to);
            assert_eq!(result.effects, &[]);
        }
        assert_eq!(step(Sent, Lost).unwrap().to, Unknown);
        assert_eq!(step(Unknown, Absent).unwrap().to, Retryable);
        assert_eq!(step(Unknown, Missing).unwrap().to, Retiring);
        for state in [Sent, Unknown, Retryable, Retiring] {
            assert_eq!(step(state, Found).unwrap().to, Confirmed);
            assert_eq!(step(state, Denied).unwrap().to, Refused);
            assert_eq!(step(state, Stale).unwrap().to, Changed);
        }
        for state in [Changed, Refused] {
            assert_eq!(step(state, Review).unwrap().to, Draft);
        }
    }
}
