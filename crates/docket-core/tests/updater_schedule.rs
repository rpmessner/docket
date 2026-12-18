#[cfg(test)]
mod tests {
    use docket_core::updater_schedule::{Effect, Event, State, TABLE, mermaid, step};
    use std::fmt::Write;

    #[test]
    fn every_pair_and_only_verified_receipts_can_hand_off() {
        let mut matrix = String::new();
        let mut reached = vec![State::Unscheduled];
        for row in TABLE {
            for &from in row.from {
                let result = step(from, row.event);
                assert_eq!(result, row.result);
                assert_eq!(
                    result.is_ok_and(|next| next.effects.contains(&Effect::HandOff)),
                    from == State::Reading && matches!(row.event, Event::Current | Event::Newer)
                );
                assert_eq!(
                    result.is_ok_and(|next| next.effects.contains(&Effect::ReportIncompatible)),
                    (from, row.event) == (State::Reading, Event::Incompatible)
                );
                let revoked = step(from, Event::Revoke).expect("always permitted");
                assert_eq!(revoked.to, State::Unscheduled);
                assert_eq!(revoked.effects, &[Effect::WithdrawJob]);
                writeln!(matrix, "{from:?} {:?}: {result:?}", row.event).expect("format");
            }
        }
        for _ in 0..5 {
            for row in TABLE {
                if let Ok(next) = row.result
                    && row.from.iter().any(|s| reached.contains(s))
                    && !reached.contains(&next.to)
                {
                    reached.push(next.to);
                }
            }
        }
        assert_eq!(reached.len(), 5);
        assert_eq!(matrix.lines().count(), 65);
        assert_eq!(matrix, include_str!("fixtures/updater_schedule.matrix"));
        assert_eq!(mermaid(), include_str!("fixtures/updater_schedule.mmd"));
    }
}
