//! A project's pause for grants after a lapse (docs/specs/build-slots.md,
//! decision 23): only its coordinator's read lifts it, logging seen once.
#[cfg(test)]
mod tests {
    use docket_core::slots::pause::{
        Effect::LogSeen,
        Event::{CoordinatorRead, GrantLapsed},
        Refused,
        State::{Open, Paused},
        Step, TABLE, step,
    };

    #[test]
    fn a_lapse_pauses_and_the_coordinators_read_lifts_it_once() {
        let paused = Step {
            to: Paused,
            effects: &[],
        };
        assert_eq!(step(Open, GrantLapsed), Ok(paused));
        assert_eq!(step(Paused, GrantLapsed), Ok(paused), "still one pause");
        assert_eq!(
            step(Paused, CoordinatorRead),
            Ok(Step {
                to: Open,
                effects: &[LogSeen]
            })
        );
        assert_eq!(step(Open, CoordinatorRead), Err(Refused::NotPaused));
        assert_eq!(TABLE.iter().map(|row| row.from.len()).sum::<usize>(), 4);
    }
}
