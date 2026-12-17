#[cfg(test)]
mod tests {
    use docket_core::updater::{Effect, Event, State, TABLE, mermaid, step};
    use std::fmt::Write;

    #[test]
    fn every_pair_and_only_ready_click_can_request_relaunch() {
        let mut matrix = String::new();
        let mut reached = vec![State::NotEnrolled];
        for row in TABLE {
            for &from in row.from {
                let result = step(from, row.event);
                assert_eq!(result, row.result);
                assert_eq!(
                    result.is_ok_and(|next| next.effects.contains(&Effect::Relaunch)),
                    (from, row.event) == (State::Ready, Event::Click)
                );
                assert_eq!(
                    step(from, Event::Revoke).expect("always permitted").to,
                    State::NotEnrolled
                );
                writeln!(matrix, "{from:?} {:?}: {result:?}", row.event).expect("format");
            }
        }
        for _ in 0..8 {
            for row in TABLE {
                if let Ok(next) = row.result
                    && row.from.iter().any(|s| reached.contains(s))
                    && !reached.contains(&next.to)
                {
                    reached.push(next.to);
                }
            }
        }
        assert_eq!(reached.len(), 8);
        assert_eq!(matrix.lines().count(), 112);
        assert_eq!(matrix, include_str!("fixtures/updater.matrix"));
        assert_eq!(mermaid(), include_str!("fixtures/updater.mmd"));
    }
}
