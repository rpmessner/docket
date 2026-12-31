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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Design,
    Build,
    Fix,
    Review,
    TryIt,
    Publish,
    MergeApproval,
    Integrate,
    End,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pull<'a> {
    #[default]
    None,
    Waiting {
        url: &'a str,
    },
    Blocked {
        ticket: &'a str,
    },
    Ready {
        clock: MergeClock,
        conflict: bool,
    },
    Merged {
        at: Timestamp,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeClock {
    Owner(Timestamp),
    Exempt(Option<Timestamp>),
}

impl Stage {
    #[must_use]
    pub fn recorded(name: &str) -> Self {
        match name {
            "design" => Self::Design,
            "build" => Self::Build,
            "correct" | "fix" => Self::Fix,
            "review" => Self::Review,
            "try-it" => Self::TryIt,
            "publish" => Self::Publish,
            "merge-approval" => Self::MergeApproval,
            "integrate" => Self::Integrate,
            "end" => Self::End,
            _ => Self::Other,
        }
    }

    #[must_use]
    pub const fn finishing_reason(self) -> Option<&'static str> {
        match self {
            Self::Review => Some("In review"),
            Self::TryIt => Some("At Try it"),
            Self::Publish => Some("Publishing"),
            Self::MergeApproval => Some("At merge approval stage"),
            Self::Integrate => Some("Integrating"),
            Self::End => Some("Build loop ended"),
            Self::Design | Self::Build | Self::Fix | Self::Other => None,
        }
    }
}

impl Herdr {
    /// Time of the terminal answer, not the time when an outage was detected.
    #[must_use]
    pub const fn observed_at(self, now: Timestamp) -> Option<Timestamp> {
        self.evidence(now).1
    }

    #[must_use]
    pub fn age_seconds(self, now: Timestamp) -> Option<i64> {
        self.observed_at(now)
            .map(|at| now.duration_since(at).as_secs().max(0))
    }

    #[must_use]
    pub const fn evidence(self, now: Timestamp) -> (Option<Build>, Option<Timestamp>) {
        match self {
            Self::Fresh(build) => (build, Some(now)),
            Self::Last { build, observed_at } => (build, Some(observed_at)),
            Self::Unavailable => (None, None),
        }
    }
}

/// A live build problem. It never moves the card out of its saved column.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Failure {
    pub reason: &'static str,
    pub since: Option<Timestamp>,
}

/// Interpret a gate or terminal observation. A cached observation freezes
/// Herdr's gate clock; the saved pending gate keeps its own clock.
#[must_use]
pub fn failure(
    build: Option<Build>,
    as_of: Option<Timestamp>,
    pending_gate_at: Option<Timestamp>,
    now: Timestamp,
) -> Option<Failure> {
    let limit = jiff::SignedDuration::from_secs(crate::stalled::GATE_STALL_LIMIT_SECS);
    if let Some(start) = pending_gate_at
        && now.duration_since(start) >= limit
    {
        return Some(Failure {
            reason: "No test result after 45 min",
            since: Some(start),
        });
    }
    let build = build?;
    if let Some(check) = build.check {
        let (since, reason) = match check {
            Check::Waiting(since) => (since, "Check waiting for over 45 minutes"),
            Check::Running(since) => (since, "Check running for over 45 minutes"),
        };
        if as_of.is_some_and(|at| at.duration_since(since) > limit) {
            return Some(Failure {
                reason,
                since: Some(since),
            });
        }
    }
    let reason = match build.turn {
        Turn::Failed => "Build failed",
        Turn::Died => "Build died",
        Turn::Prompt => "Build stopped at a prompt",
        Turn::UsageLimit => "Usage limit reached",
        Turn::Working | Turn::Ended => return None,
    };
    Some(Failure {
        reason,
        since: None,
    })
}
