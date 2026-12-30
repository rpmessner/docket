//! Wait targets and Herdr observations used by the board.
use jiff::Timestamp;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Cause<'a> {
    Owner,
    Question { id: &'a str },
    Step { id: &'a str },
    Pull { url: &'a str },
    Ticket { id: &'a str },
    Date { at: Timestamp },
    Machine { name: &'a str },
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wait<'a> {
    pub explanation: &'a str,
    pub cause: Cause<'a>,
    pub since: Option<Timestamp>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Working,
    Ended,
    Failed,
    Died,
    Prompt,
    UsageLimit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Waiting(Timestamp),
    Running(Timestamp),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Build {
    pub turn: Turn,
    pub check: Option<Check>,
}

impl From<&crate::herdr::Build> for Build {
    fn from(build: &crate::herdr::Build) -> Self {
        let turn = if build.usage_limit.is_some() {
            Turn::UsageLimit
        } else {
            match build.turn {
                crate::herdr::Turn::Building => Turn::Working,
                crate::herdr::Turn::Ended => Turn::Ended,
                crate::herdr::Turn::Blocked => Turn::Prompt,
                crate::herdr::Turn::Error => Turn::Failed,
                crate::herdr::Turn::Dead => Turn::Died,
            }
        };
        let check = build.gate.as_ref().and_then(|check| {
            let at = Timestamp::from_second(check.started_at_secs)
                .into_iter()
                .next()?;
            Some(match check.kind {
                crate::stalled::GateStallKind::BlockedOnLock => Check::Waiting(at),
                crate::stalled::GateStallKind::RunningGate => Check::Running(at),
            })
        });
        Self { turn, check }
    }
}

impl From<crate::herdr::RecordedStop> for Build {
    fn from(stop: crate::herdr::RecordedStop) -> Self {
        let turn = match stop {
            crate::herdr::RecordedStop::Ended => Turn::Ended,
            crate::herdr::RecordedStop::Failed => Turn::Failed,
            crate::herdr::RecordedStop::Died => Turn::Died,
            crate::herdr::RecordedStop::UsageLimit => Turn::UsageLimit,
        };
        Self { turn, check: None }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Herdr {
    Fresh(Option<Build>),
    Last {
        build: Option<Build>,
        observed_at: Timestamp,
    },
    #[default]
    Unavailable,
}
