//! A checkout owns one replay worker or one retry timer, never both.
use std::sync::Arc;

docket_fsm::machine! {
    states { Idle, Running, Cooling }
    events { Refresh, Finish, Retry, Due }
    effects { Start, Schedule }
    refusals { Obsolete }
    transitions {
        Idle + Refresh => Running / [Start];
        Running + Refresh => Running;
        Cooling + Refresh => Cooling;
        Running + Finish => Idle;
        Running + Retry => Cooling / [Schedule];
        Cooling + Due => Idle;
    }
    refuse {
        Idle | Cooling + Finish => Obsolete;
        Idle | Cooling + Retry => Obsolete;
        Idle | Running + Due => Obsolete;
    }
}

#[derive(Clone)]
pub(super) struct Replay {
    state: State,
    // A late completion must not release a replacement checkout's worker.
    pub(super) token: Arc<()>,
}

impl Default for Replay {
    fn default() -> Self {
        Self {
            state: State::Idle,
            token: Arc::default(),
        }
    }
}

impl Replay {
    pub(super) fn apply(&mut self, event: Event) -> Option<Effect> {
        let Ok(next) = step(self.state, event) else {
            return None;
        };
        self.state = next.to;
        next.effects.first().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_idle_refresh_starts_a_worker() {
        for row in TABLE {
            for &state in row.from {
                assert_eq!(
                    step(state, row.event).is_ok_and(|next| next.effects.contains(&Effect::Start)),
                    (state, row.event) == (State::Idle, Event::Refresh)
                );
            }
        }
    }
}
