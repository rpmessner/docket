//! Who raised a ticket, from what, and when. Recorded once at creation by the
//! caller; it is attribution only and grants no Go or permission.
use std::collections::BTreeMap;

use serde::Serialize;

use crate::{ParseError, valid_id};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    OwnerChat,
    InboxMessage,
    BuildReport,
    Ticket,
}

impl SourceKind {
    fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "owner_chat" => Self::OwnerChat,
            "inbox_message" => Self::InboxMessage,
            "build_report" => Self::BuildReport,
            "ticket" => Self::Ticket,
            _ => return None,
        })
    }
}

/// Field order is the printed order.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Provenance {
    pub raised_by: String,
    pub source_kind: SourceKind,
    /// Opaque chat-turn id, Inbox message id, repo-relative report path or ticket id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
    /// UTC RFC 3339 time the source raised the work, not the filing time.
    pub raised_at: String,
}

const KEYS: [&str; 4] = ["raised_by", "source_kind", "source_ref", "raised_at"];

impl Provenance {
    /// Read the map's string fields. A `None` value is an explicit null.
    ///
    /// # Errors
    /// Names the first unknown, missing or invalid field.
    pub fn from_fields(fields: &BTreeMap<String, Option<String>>) -> Result<Self, ParseError> {
        if let Some(key) = fields.keys().find(|key| !KEYS.contains(&key.as_str())) {
            return Err(ParseError::new(key, "unknown field"));
        }
        let text = |key: &str| {
            fields
                .get(key)
                .and_then(Option::as_deref)
                .ok_or_else(|| ParseError::new(key, "missing required field"))
        };
        let raised_by = text("raised_by")?;
        if raised_by.trim().is_empty()
            || raised_by.len() > 80
            || raised_by.chars().any(char::is_control)
        {
            return Err(ParseError::new(
                "raised_by",
                "expected a name on one line, up to 80 characters",
            ));
        }
        let kind = text("source_kind")?;
        let source_kind = SourceKind::parse(kind).ok_or_else(|| {
            ParseError::new(
                "source_kind",
                "expected owner_chat, inbox_message, build_report or ticket",
            )
        })?;
        let raised_at = text("raised_at")?;
        if !raised_at.ends_with('Z') || raised_at.parse::<jiff::Timestamp>().is_err() {
            return Err(ParseError::new(
                "raised_at",
                "expected a UTC time like 2026-12-16T15:20:00Z",
            ));
        }
        let source_ref = fields
            .get("source_ref")
            .and_then(Option::as_deref)
            .map(|value| Self::check_ref(source_kind, value))
            .transpose()?;
        Ok(Self {
            raised_by: raised_by.into(),
            source_kind,
            source_ref,
            raised_at: raised_at.into(),
        })
    }

    fn check_ref(kind: SourceKind, value: &str) -> Result<String, ParseError> {
        let bad = |reason: &str| ParseError::new("source_ref", reason);
        if value.trim().is_empty() || value.len() > 200 || value.chars().any(char::is_control) {
            return Err(bad("expected one non-blank line, up to 200 characters"));
        }
        if value.starts_with(['/', '~'])
            || value.contains('\\')
            || value.split('/').any(|part| part == "..")
        {
            return Err(bad(
                "expected a repo-relative reference, not a machine path",
            ));
        }
        if kind == SourceKind::Ticket && !valid_id(value) {
            return Err(bad("expected a ticket id"));
        }
        Ok(value.into())
    }

    /// Parse the `--provenance` JSON object.
    ///
    /// # Errors
    /// Names the invalid field, or says the value is not a JSON object of strings.
    pub fn from_json(text: &str) -> Result<Self, ParseError> {
        let value: serde_json::Value = serde_json::from_str(text)
            .map_err(|error| ParseError::new("provenance", &format!("not JSON: {error}")))?;
        let serde_json::Value::Object(map) = value else {
            return Err(ParseError::new("provenance", "expected a JSON object"));
        };
        let mut fields = BTreeMap::new();
        for (key, value) in map {
            let value = match value {
                serde_json::Value::String(text) => Some(text),
                serde_json::Value::Null => None,
                _ => return Err(ParseError::new(&key, "expected a string")),
            };
            fields.insert(key, value);
        }
        Self::from_fields(&fields)
    }

    pub(crate) fn print(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}
