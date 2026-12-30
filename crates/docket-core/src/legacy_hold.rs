//! Codec for historical wait records used during the board migration.
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::OnceLock};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionKind {
    Auth,
    Quota,
    Harness,
}

impl ConditionKind {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "auth" => Some(Self::Auth),
            "quota" => Some(Self::Quota),
            "harness" => Some(Self::Harness),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auth => "auth",
            Self::Quota => "quota",
            Self::Harness => "harness",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoldOwner {
    Owner,
    Coordinator,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HoldKind<'a> {
    Owner,
    Instruction,
    Rescope,
    Ticket,
    Ask,
    Pull,
    Condition(ConditionKind),
    Until(jiff::Timestamp),
    Machine(&'a str),
    ParkedRepo(&'a Path),
}

fn utc_deadline(text: &str) -> Option<jiff::Timestamp> {
    // Jiff also accepts ISO 8601 forms that aren't RFC 3339, such as omitted seconds.
    static SHAPE: OnceLock<Result<regex::Regex, regex::Error>> = OnceLock::new();
    let Ok(shape) = SHAPE.get_or_init(|| {
        regex::Regex::new(r"\A[0-9]{4}-[0-9]{2}-[0-9]{2}[Tt][0-9]{2}:[0-9]{2}:[0-9]{2}(?:\.[0-9]{1,9})?(?:[Zz]|\+00:00)\z")
    }) else {
        return None;
    };
    if !shape.is_match(text) {
        return None;
    }
    let Ok(at) = text.parse() else {
        return None;
    };
    Some(at)
}

impl<'a> HoldKind<'a> {
    #[must_use]
    pub fn parse(text: &'a str) -> Option<Self> {
        if let Some(path) = text.strip_prefix("parked-repo:") {
            let checkout = Path::new(path);
            return (checkout.is_absolute() && !path.contains(char::is_control))
                .then_some(Self::ParkedRepo(checkout));
        }
        if let Some(id) = text.strip_prefix("instruction:") {
            return (id.len() == 12 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
                .then_some(Self::Instruction);
        }
        if let Some(name) = text.strip_prefix("condition:") {
            return ConditionKind::parse(name).map(Self::Condition);
        }
        if let Some(date) = text.strip_prefix("until:") {
            return utc_deadline(date).map(Self::Until);
        }
        if let Some(name) = text.strip_prefix("machine:") {
            return crate::herdr::valid_machine_name(name).then_some(Self::Machine(name));
        }
        match text {
            "owner" => Some(Self::Owner),
            "rescope" => Some(Self::Rescope),
            id if crate::valid_id(id) => Some(Self::Ticket),
            id if ask_id(id) => Some(Self::Ask),
            url if crate::forge::pull_identity(url).is_some() => Some(Self::Pull),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recheck {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_at: Option<String>,
}

impl Recheck {
    #[must_use]
    pub fn valid(&self) -> bool {
        if self.command.is_none() && self.reset_at.is_none() {
            return false;
        }
        let command_ok = self
            .command
            .as_deref()
            .is_none_or(|cmd| !cmd.trim().is_empty() && !cmd.contains(char::is_control));
        let reset_ok = self
            .reset_at
            .as_deref()
            .is_none_or(|s| s.ends_with('Z') && s.parse::<jiff::Timestamp>().is_ok());
        command_ok && reset_ok
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    pub reason: String,
    pub waits_on: String,
    pub by: String,
    pub at: String,
    pub approved_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recheck: Option<Recheck>,
    /// Old clients joined this on read; the on-disk codec requires it to be absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<HoldOwner>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearable: Option<bool>,
}

#[must_use]
pub fn ask_id(id: &str) -> bool {
    let Some((prefix, tail)) = id.split_once('-') else {
        return false;
    };
    let Some((kind, suffix)) = tail.split_once('-') else {
        return false;
    };
    crate::valid_id(&format!("{prefix}-1"))
        && match kind {
            "q" => suffix.len() == 16 && suffix.bytes().all(|b| b.is_ascii_hexdigit()),
            "s" => {
                !suffix.is_empty()
                    && suffix
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'))
            }
            _ => false,
        }
}
