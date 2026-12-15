//! Work approval answers, independent of ticket lifecycle and write policy.
use std::fmt;

const VISUAL: &str = "## Visual change";
pub const PARTS: [(&str, &str); 7] = [
    ("## For you", "What will you see or be able to do?"),
    ("## Why now", "What makes it worth doing now?"),
    ("## Touches", "Where will behaviour change?"),
    ("## Leaves alone", "What is out of scope?"),
    ("## How to check", "What action gives what result?"),
    (
        "## Risk or cost",
        "What could go wrong or what will it cost?",
    ),
    (VISUAL, "Yes or No"),
];

#[derive(Debug, Eq, PartialEq)]
pub enum Gap {
    Missing(Vec<&'static str>),
    Duplicate(Vec<&'static str>),
    OutOfOrder(Vec<&'static str>),
    InvalidVisual,
    AddDesign,
    DesignConflict,
}

impl fmt::Display for Gap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(names) => write!(f, "Missing: {}.", names.join(", ")),
            Self::Duplicate(names) => write!(f, "Duplicate: {}. Keep one answer.", names.join(", ")),
            Self::OutOfOrder(names) => write!(f, "Out of order: {}. Use the order below.", names.join(", ")),
            Self::InvalidVisual => write!(f, "Invalid {VISUAL}. Write Yes or No."),
            Self::AddDesign => f.write_str("Add design to --labels. Keep the other labels."),
            Self::DesignConflict => f.write_str("Visual change conflicts with design. Confirm scope with the coordinator before retrying."),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Verdict {
    /// Available answers in template order, including the `## ` heading.
    pub answers: Vec<(&'static str, String)>,
    /// Empty exactly when the proposal is complete.
    pub gaps: Vec<Gap>,
}

#[must_use]
pub fn check(ticket: &crate::Ticket) -> Verdict {
    let mut parts = PARTS.map(|(heading, prompt)| Part {
        heading,
        prompt,
        entries: Vec::new(),
    });
    markdown::collect(&ticket.body, &mut parts);
    let mut missing = Vec::new();
    let mut duplicates = Vec::new();
    let mut unique = Vec::new();
    let mut answers = Vec::new();
    let mut visual = None;
    for part in parts {
        if let [(position, _)] = part.entries.as_slice() {
            unique.push((part.heading, *position));
        } else if part.entries.len() > 1 {
            duplicates.push(part.heading);
        }
        let mut present = false;
        for (_, text) in &part.entries {
            let answer = text.trim();
            if !markdown::has_prose(answer, part.prompt) {
                continue;
            }
            present = true;
            answers.push((part.heading, answer.to_owned()));
            if part.heading == VISUAL && part.entries.len() == 1 {
                visual = visual_gap(answer, ticket.labels.iter().any(|label| label == "design"));
            }
        }
        if !present {
            missing.push(part.heading);
        }
    }
    // Name both ends of every inversion, without blaming absent or repeated parts.
    let mut order = Vec::new();
    for (index, &(heading, position)) in unique.iter().enumerate() {
        if unique
            .iter()
            .enumerate()
            .any(|(other, (_, line))| index.cmp(&other) != position.cmp(line))
        {
            order.push(heading);
        }
    }
    let mut gaps = Vec::new();
    if !missing.is_empty() {
        gaps.push(Gap::Missing(missing));
    }
    if !duplicates.is_empty() {
        gaps.push(Gap::Duplicate(duplicates));
    }
    if !order.is_empty() {
        gaps.push(Gap::OutOfOrder(order));
    }
    gaps.extend(visual);
    Verdict { answers, gaps }
}

/// A failed proposal check, kept typed so the CLI can supply command-specific repair steps.
#[derive(Debug)]
pub struct Incomplete {
    pub id: String,
    pub gaps: Vec<Gap>,
}

impl std::error::Error for Incomplete {}

impl fmt::Display for Incomplete {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.id, self.diagnostics())
    }
}

impl crate::RepositoryError {
    /// Inspect a proposal refusal without parsing its display text.
    #[must_use]
    pub fn incomplete(&self) -> Option<&Incomplete> {
        let Self::Io { source, .. } = self else {
            return None;
        };
        source.get_ref()?.downcast_ref()
    }
}

impl Incomplete {
    #[must_use]
    pub fn diagnostics(&self) -> String {
        self.gaps
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

pub(crate) fn incomplete(ticket: &crate::Ticket) -> Option<Incomplete> {
    let gaps = check(ticket).gaps;
    (!gaps.is_empty()).then(|| Incomplete {
        id: ticket.id.clone(),
        gaps,
    })
}

pub(crate) fn require(ticket: &crate::Ticket) -> std::io::Result<()> {
    match incomplete(ticket) {
        Some(error) => Err(std::io::Error::other(error)),
        None => Ok(()),
    }
}

struct Part {
    heading: &'static str,
    prompt: &'static str,
    entries: Vec<(usize, String)>,
}

fn visual_gap(answer: &str, design: bool) -> Option<Gap> {
    match (answer, design) {
        ("Yes", false) => Some(Gap::AddDesign),
        ("No", true) => Some(Gap::DesignConflict),
        ("Yes" | "No", _) => None,
        _ => Some(Gap::InvalidVisual),
    }
}

mod markdown;

#[cfg(test)]
mod tests;
