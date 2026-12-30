use std::{collections::BTreeMap, error::Error, fmt};

use yaml_rust2::{Yaml, YamlLoader};

use crate::{Status, Ticket, TicketType, valid_id};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseError {
    pub field: String,
    pub reason: String,
}

impl ParseError {
    pub(crate) fn new(field: &str, reason: &str) -> Self {
        Self {
            field: field.into(),
            reason: reason.into(),
        }
    }
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.reason)
    }
}
impl Error for ParseError {}

type Fields<'a> = BTreeMap<&'a str, &'a Yaml>;

/// Parse YAML frontmatter and an opaque Markdown body.
///
/// # Errors
/// Returns the field and reason for malformed frontmatter or invalid ticket facts.
pub fn parse(text: &str) -> Result<Ticket, ParseError> {
    let (mut ticket, mark) = parse_stored(text)?;
    if let Some(go) = mark {
        ticket.load_mark(go);
    }
    Ok(ticket)
}

pub(crate) fn parse_stored(
    text: &str,
) -> Result<(Ticket, Option<crate::ticket::GoMark>), ParseError> {
    let (header, body) = frontmatter(text)?;
    let documents = YamlLoader::load_from_str(header)
        .map_err(|error| ParseError::new("frontmatter", &error.to_string()))?;
    let [Yaml::Hash(mapping)] = documents.as_slice() else {
        return Err(ParseError::new("frontmatter", "expected one YAML mapping"));
    };
    let mut fields = BTreeMap::new();
    for (key, value) in mapping {
        let key = key
            .as_str()
            .ok_or_else(|| ParseError::new("frontmatter", "expected string keys"))?;
        if !KEYS.contains(&key) {
            return Err(ParseError::new(key, "unknown field"));
        }
        fields.insert(key, value);
    }
    let status = match string(&fields, "status")?.as_str() {
        "open" => Status::Open,
        "in_progress" => Status::InProgress,
        "closed" => Status::Closed,
        "deferred" => Status::Deferred,
        _ => {
            return Err(ParseError::new(
                "status",
                "expected open, in_progress, closed or deferred",
            ));
        }
    };
    let ticket_type = string(&fields, "type")?.parse()?;
    let priority = required(&fields, "priority")?
        .as_i64()
        .filter(|value| (0..=4).contains(value))
        .ok_or_else(|| ParseError::new("priority", "expected integer 0..4"))?;
    let priority =
        u8::try_from(priority).map_err(|error| ParseError::new("priority", &error.to_string()))?;
    let kind = if fields.contains_key("kind") {
        let kind = nullable(&fields, "kind")?;
        if kind.as_deref().is_some_and(|value| {
            !["break_fix", "mapping", "access", "feature", "internal"].contains(&value)
        }) {
            return Err(ParseError::new("kind", "invalid kind"));
        }
        Some(kind)
    } else {
        None
    };
    let ticket = Ticket {
        foreign_blockers: BTreeMap::new(),
        id: id(&fields, "id")?,
        title: string(&fields, "title")?,
        ticket_type,
        record: crate::ticket::Record::new(status, body),
        column_move: None,
        previous_wait: None,
        stage: fields
            .contains_key("stage")
            .then(|| string(&fields, "stage"))
            .transpose()?,
        priority,
        parent: nullable_id(&fields, "parent")?,
        blocked_by: list(&fields, "blocked_by", true)?,
        related: list(&fields, "related", true)?,
        supersedes: if fields.contains_key("supersedes") {
            list(&fields, "supersedes", true)?
        } else {
            Vec::new()
        },
        discovered_from: nullable_id(&fields, "discovered_from")?,
        labels: list(&fields, "labels", false)?,
        created: date(string(&fields, "created")?, "created")?,
        closed: nullable(&fields, "closed")?
            .map(|value| date(value, "closed"))
            .transpose()?,
        close_reason: nullable(&fields, "close_reason")?,
        kind,
        provenance: fields
            .get("provenance")
            .map(|value| provenance(value))
            .transpose()?,
        body: body.trim_start_matches('\n').into(),
    };
    let mark = fields
        .get("go")
        .map(|value| go_mark(value, status))
        .transpose()?;
    Ok((ticket, mark))
}

impl std::str::FromStr for TicketType {
    type Err = ParseError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "epic" => Ok(Self::Epic),
            "feature" => Ok(Self::Feature),
            "task" => Ok(Self::Task),
            "bug" => Ok(Self::Bug),
            "decision" => Ok(Self::Decision),
            "chore" => Ok(Self::Chore),
            _ => Err(ParseError::new("type", "invalid ticket type")),
        }
    }
}

const KEYS: &[&str] = &[
    "id",
    "title",
    "type",
    "status",
    "priority",
    "parent",
    "blocked_by",
    "related",
    "supersedes",
    "discovered_from",
    "labels",
    "created",
    "closed",
    "close_reason",
    "kind",
    "stage",
    "provenance",
    "go",
];

fn provenance(value: &Yaml) -> Result<crate::Provenance, ParseError> {
    let map = value
        .as_hash()
        .ok_or_else(|| ParseError::new("provenance", "expected a map"))?;
    let mut fields = BTreeMap::new();
    for (key, value) in map {
        let key = key
            .as_str()
            .ok_or_else(|| ParseError::new("provenance", "expected string keys"))?;
        let value = match value {
            Yaml::String(text) => Some(text.clone()),
            Yaml::Null => None,
            Yaml::Real(_)
            | Yaml::Integer(_)
            | Yaml::Boolean(_)
            | Yaml::Array(_)
            | Yaml::Hash(_)
            | Yaml::Alias(_)
            | Yaml::BadValue => return Err(ParseError::new(key, "expected a string")),
        };
        fields.insert(key.to_owned(), value);
    }
    crate::Provenance::from_fields(&fields)
}

fn go_mark(value: &Yaml, status: Status) -> Result<crate::ticket::GoMark, ParseError> {
    if status == Status::Closed {
        return Err(ParseError::new(
            "go",
            "closed tickets cannot have a go mark",
        ));
    }
    let invalid = || ParseError::new("go", "expected {by: owner, at: UTC timestamp}");
    let map = value
        .as_hash()
        .filter(|m| m.len() == 2)
        .ok_or_else(invalid)?;
    let field = |key: &str| map.get(&Yaml::String(key.into())).and_then(Yaml::as_str);
    if !matches!(field("by"), Some("owner" | "ryan")) {
        return Err(invalid());
    }
    let at = field("at")
        .filter(|s| s.ends_with('Z'))
        .ok_or_else(invalid)?;
    at.parse::<jiff::Timestamp>()
        .map_err(|error| ParseError::new("go", &error.to_string()))?;
    Ok(crate::ticket::GoMark {
        by: crate::ticket::Source::Owner,
        request: None,
        at: at.into(),
    })
}

fn frontmatter(text: &str) -> Result<(&str, &str), ParseError> {
    let rest = text
        .strip_prefix("---\r\n")
        .or_else(|| text.strip_prefix("---\n"))
        .ok_or_else(|| ParseError::new("frontmatter", "expected opening --- line"))?;
    let mut offset = 0_usize;
    for line in rest.split_inclusive('\n') {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            let header = rest
                .get(..offset)
                .ok_or_else(|| ParseError::new("frontmatter", "invalid boundary"))?;
            let end = offset
                .checked_add(line.len())
                .ok_or_else(|| ParseError::new("frontmatter", "file too large"))?;
            let body = rest
                .get(end..)
                .ok_or_else(|| ParseError::new("frontmatter", "invalid boundary"))?;
            return Ok((header, body));
        }
        offset = offset
            .checked_add(line.len())
            .ok_or_else(|| ParseError::new("frontmatter", "file too large"))?;
    }
    Err(ParseError::new("frontmatter", "expected closing --- line"))
}

fn required<'a>(fields: &Fields<'a>, key: &str) -> Result<&'a Yaml, ParseError> {
    fields
        .get(key)
        .copied()
        .ok_or_else(|| ParseError::new(key, "missing required field"))
}
fn string(fields: &Fields<'_>, key: &str) -> Result<String, ParseError> {
    let value = required(fields, key)?
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| ParseError::new(key, "expected non-blank string"))?;
    Ok(value.into())
}
fn nullable(fields: &Fields<'_>, key: &str) -> Result<Option<String>, ParseError> {
    if required(fields, key)? == &Yaml::Null {
        Ok(None)
    } else {
        string(fields, key).map(Some)
    }
}
fn id(fields: &Fields<'_>, key: &str) -> Result<String, ParseError> {
    let value = string(fields, key)?;
    if valid_id(&value) {
        Ok(value)
    } else {
        Err(ParseError::new(key, "invalid ticket id"))
    }
}
fn nullable_id(fields: &Fields<'_>, key: &str) -> Result<Option<String>, ParseError> {
    let value = nullable(fields, key)?;
    if value.as_deref().is_none_or(valid_id) {
        Ok(value)
    } else {
        Err(ParseError::new(key, "invalid ticket id"))
    }
}
fn list(fields: &Fields<'_>, key: &str, ids: bool) -> Result<Vec<String>, ParseError> {
    let values = required(fields, key)?
        .as_vec()
        .ok_or_else(|| ParseError::new(key, "expected list"))?;
    let mut result = Vec::new();
    for value in values {
        let value = value
            .as_str()
            .filter(|value| {
                if ids {
                    valid_id(value)
                } else {
                    !value.trim().is_empty()
                }
            })
            .ok_or_else(|| ParseError::new(key, "invalid list item"))?;
        result.push(value.into());
    }
    result.sort();
    Ok(result)
}
pub(crate) fn date(value: String, key: &str) -> Result<String, ParseError> {
    let valid = || {
        let mut parts = value.split('-');
        let year = parts.next()?;
        let month = parts.next()?;
        let day = parts.next()?;
        if parts.next().is_some()
            || year.len() != 4
            || month.len() != 2
            || day.len() != 2
            || ![year, month, day]
                .iter()
                .all(|s| s.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
        let year = decimal(year)?;
        let month = decimal(month)?;
        let day = decimal(day)?;
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let max = match month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            _ => return None,
        };
        (day >= 1 && day <= max).then_some(())
    };
    if valid().is_some() {
        Ok(value)
    } else {
        Err(ParseError::new(key, "expected real ISO date YYYY-MM-DD"))
    }
}

fn decimal(value: &str) -> Option<u32> {
    value.bytes().try_fold(0_u32, |total, digit| {
        total
            .checked_mul(10)?
            .checked_add(u32::from(digit.checked_sub(b'0')?))
    })
}

/// Print the canonical file form; this does not write to disk.
///
/// # Errors
/// Returns a JSON encoding error if a string or list cannot be encoded.
pub fn print(ticket: &Ticket) -> Result<String, serde_json::Error> {
    let mut output = String::from("---\n");
    let pairs = [
        ("id", ticket.id.clone()),
        ("title", serde_json::to_string(&ticket.title)?),
        ("type", ticket.ticket_type.as_str().into()),
        ("status", ticket.status().as_str().into()),
        ("priority", ticket.priority.to_string()),
        ("parent", bare(ticket.parent.as_deref())),
        ("blocked_by", sorted_json(&ticket.blocked_by)?),
        ("related", sorted_json(&ticket.related)?),
        ("supersedes", sorted_json(&ticket.supersedes)?),
        ("discovered_from", bare(ticket.discovered_from.as_deref())),
        ("labels", sorted_json(&ticket.labels)?),
        ("created", ticket.created.clone()),
        ("closed", bare(ticket.closed.as_deref())),
        ("close_reason", serde_json::to_string(&ticket.close_reason)?),
    ];
    for (key, value) in pairs {
        append_field(&mut output, key, &value);
    }
    if let Some(Some(kind)) = &ticket.kind {
        append_field(&mut output, "kind", kind);
    }
    if let Some(stage) = &ticket.stage {
        append_field(&mut output, "stage", &serde_json::to_string(stage)?);
    }
    if let Some(provenance) = &ticket.provenance {
        append_field(&mut output, "provenance", &provenance.print()?);
    }
    output.push_str("---\n");
    if !ticket.body.trim().is_empty() {
        output.push('\n');
        output.push_str(ticket.body.trim_end_matches('\n'));
        output.push('\n');
    }
    Ok(output)
}
fn append_field(output: &mut String, key: &str, value: &str) {
    output.push_str(key);
    output.push_str(": ");
    output.push_str(value);
    output.push('\n');
}
fn bare(value: Option<&str>) -> String {
    value.unwrap_or("null").into()
}
fn sorted_json(values: &[String]) -> Result<String, serde_json::Error> {
    let mut values: Vec<_> = values.iter().collect();
    values.sort();
    serde_json::to_string(&values)
}
