//! A per-ticket change to one of the project's stage choices. The saved direction is a bound,
//! not a replacement: a stricter rule can never become permission when the project changes.
use super::{GoScope, Settings, When};
use crate::settings::{Direction, format::words};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    Go,
    Design,
    Review,
    TryIt,
    Approve,
}

impl Field {
    pub const ALL: [Self; 5] = [
        Self::Go,
        Self::Design,
        Self::Review,
        Self::TryIt,
        Self::Approve,
    ];

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Go => "go",
            Self::Design => "design",
            Self::Review => "review",
            Self::TryIt => "try_it",
            Self::Approve => "approve",
        }
    }

    #[must_use]
    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|field| field.key() == key)
    }

    #[must_use]
    pub const fn value(self, settings: Settings) -> Choice {
        match self {
            Self::Go => Choice::Go(settings.go),
            Self::Design => Choice::Design(settings.design),
            Self::Review => Choice::Review(settings.review),
            Self::TryIt => Choice::TryIt(settings.try_it),
            Self::Approve => Choice::Approve(settings.approve),
        }
    }

    #[must_use]
    pub fn options(self) -> [Choice; 3] {
        let timed = [When::Always, When::Risky, When::Never];
        match self {
            Self::Go => {
                [GoScope::EveryTicket, GoScope::Epics, GoScope::BugsAndChores].map(Choice::Go)
            }
            Self::Design => timed.map(Choice::Design),
            Self::Review => timed.map(Choice::Review),
            Self::TryIt => timed.map(Choice::TryIt),
            Self::Approve => timed.map(Choice::Approve),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "setting",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Choice {
    Go(GoScope),
    Design(When),
    Review(When),
    TryIt(When),
    Approve(When),
}

impl Choice {
    #[must_use]
    pub const fn field(self) -> Field {
        match self {
            Self::Go(_) => Field::Go,
            Self::Design(_) => Field::Design,
            Self::Review(_) => Field::Review,
            Self::TryIt(_) => Field::TryIt,
            Self::Approve(_) => Field::Approve,
        }
    }

    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Go(go) => words::go(go),
            Self::Design(when) | Self::Review(when) | Self::TryIt(when) | Self::Approve(when) => {
                words::when(when)
            }
        }
    }

    pub(crate) const fn rank(self) -> u8 {
        match self {
            Self::Go(GoScope::EveryTicket) => 2,
            Self::Go(GoScope::Epics) => 1,
            Self::Go(GoScope::BugsAndChores) => 0,
            Self::Design(when) | Self::Review(when) | Self::TryIt(when) | Self::Approve(when) => {
                when.strictness()
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    Agent,
    Owner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exception {
    pub choice: Choice,
    pub direction: Direction,
    pub by: Actor,
}

/// Evaluate the exceptions against today's settings, or against the stricter combination
/// of a running build's copy and today's settings.
#[must_use]
pub fn effective(mut settings: Settings, exceptions: &[Exception]) -> Settings {
    for exception in exceptions {
        exception.apply(&mut settings);
    }
    settings
}

impl Exception {
    /// Apply the saved bound without changing any other project rule.
    fn apply(self, settings: &mut Settings) {
        let rank = self.choice.rank();
        let base = self.choice.field().value(*settings).rank();
        let applies = match (self.direction, self.by) {
            (Direction::Stricter, _) => rank > base,
            (Direction::Looser, Actor::Owner) => rank < base,
            (Direction::Looser, Actor::Agent) => false,
        };
        if !applies {
            return;
        }
        match self.choice {
            Choice::Go(go) => settings.go = go,
            Choice::Design(when) => settings.design = when,
            Choice::Review(when) => settings.review = when,
            Choice::TryIt(when) => settings.try_it = when,
            Choice::Approve(when) => settings.approve = when,
        }
    }
}
