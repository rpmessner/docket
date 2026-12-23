//! Work approval answers, independent of ticket lifecycle and write policy.
use crate::TicketType;
use std::fmt;

fn required(kind: TicketType, heading: &str) -> bool {
    !matches!(kind, TicketType::Bug | TicketType::Chore)
        || matches!(heading, "## For you" | "## How to check" | VISUAL)
}

const VISUAL: &str = "## Visual change";
const LEGACY_VISUAL_PROMPT: &str = "Yes or No";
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
    (VISUAL, "Yes, No or Specified"),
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
            Self::InvalidVisual => write!(f, "Invalid {VISUAL}. Write Yes, No or Specified followed by a quote."),
            Self::AddDesign => f.write_str("Add design to --labels. Keep the other labels."),
            Self::DesignConflict => f.write_str("Visual change conflicts with design. Confirm scope with the coordinator before retrying."),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Verdict {
    pub visual: Option<Visual>,
    /// Available answers in template order, including the `## ` heading.
    pub answers: Vec<(&'static str, String)>,
    /// Empty exactly when the proposal is complete.
    pub gaps: Vec<Gap>,
}

#[must_use]
pub fn check(ticket: &crate::Ticket) -> Verdict {
    inspect(ticket).0
}

fn inspect(ticket: &crate::Ticket) -> (Verdict, Option<&'static str>) {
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
    let mut visual_gap = None;
    let mut visual_line_error = None;
    for part in parts {
        if part.heading == VISUAL {
            visual_line_error = part
                .entries
                .iter()
                .find_map(|(_, text)| bad_visual_line(text.trim()));
        }
        if let [(position, _)] = part.entries.as_slice() {
            unique.push((part.heading, *position));
        } else if part.entries.len() > 1 {
            duplicates.push(part.heading);
        }
        let mut present = false;
        for (_, text) in &part.entries {
            let answer = text.trim();
            if !markdown::has_prose(answer, part.prompt)
                || (part.heading == VISUAL && answer == LEGACY_VISUAL_PROMPT)
            {
                continue;
            }
            present = true;
            answers.push((part.heading, answer.to_owned()));
            if part.heading == VISUAL && part.entries.len() == 1 {
                visual = Visual::parse(answer);
                let design = ticket.labels.iter().any(|label| label == "design");
                visual_gap = match (&visual, design) {
                    (Some(Visual::Yes), false) => Some(Gap::AddDesign),
                    (Some(Visual::No | Visual::Specified(_)), true) => Some(Gap::DesignConflict),
                    (None, _) => Some(Gap::InvalidVisual),
                    _ => None,
                };
            }
        }
        if !present && (!part.entries.is_empty() || required(ticket.ticket_type, part.heading)) {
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
    gaps.extend(visual_gap);
    (
        Verdict {
            visual,
            answers,
            gaps,
        },
        visual_line_error,
    )
}

fn bad_visual_line(answer: &str) -> Option<&'static str> {
    if answer == LEGACY_VISUAL_PROMPT {
        return None;
    }
    let line = answer.lines().next()?.trim_end();
    for (word, diagnostic) in [
        (
            "Yes",
            "Invalid ## Visual change. Write Yes alone on its line.",
        ),
        (
            "No",
            "Invalid ## Visual change. Write No alone on its line.",
        ),
    ] {
        if line
            .strip_prefix(word)
            .and_then(|rest| rest.chars().next())
            .is_some_and(|c| !c.is_alphanumeric() && c != '_')
        {
            return Some(diagnostic);
        }
    }
    None
}

/// A failed proposal check, kept typed so the CLI can supply command-specific repair steps.
#[derive(Debug, PartialEq, Eq)]
pub struct Incomplete {
    pub id: String,
    stale: bool,
    kind: TicketType,
    pub gaps: Vec<Gap>,
    visual_line_error: Option<&'static str>,
}

impl std::error::Error for Incomplete {}

impl fmt::Display for Incomplete {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.stale {
            f.write_str("The list was out of date. ")?;
        }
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
    pub fn required_parts(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
        PARTS
            .into_iter()
            .filter(|(heading, _)| required(self.kind, heading))
    }

    #[must_use]
    pub fn owner_reason(&self) -> &'static str {
        match self.gaps.first() {
            Some(Gap::Missing(_)) => {
                "This ticket was written before proposals were required. Its coordinator must complete the proposal before you can approve it."
            }
            Some(Gap::Duplicate(_)) => {
                "The proposal repeats a section. Its coordinator must keep one answer before you can approve it."
            }
            Some(Gap::OutOfOrder(_)) => {
                "The proposal sections are out of order. Its coordinator must put them in order before you can approve it."
            }
            Some(Gap::InvalidVisual) => {
                "The coordinator must answer Visual change with Yes, No or Specified followed by a quote before you can approve it."
            }
            Some(Gap::AddDesign | Gap::DesignConflict) => {
                "The proposal and the design label disagree about whether this changes what you see. The coordinator must resolve that before you can approve it."
            }
            None => "The coordinator must complete the proposal before you can approve it.",
        }
    }

    #[must_use]
    pub const fn visual_line_error(&self) -> Option<&'static str> {
        self.visual_line_error
    }

    pub(crate) fn take_visual_line_error(&mut self) -> Option<&'static str> {
        let error = self.visual_line_error.take()?;
        self.gaps.retain(|gap| *gap != Gap::InvalidVisual);
        Some(error)
    }

    #[must_use]
    pub fn diagnostics(&self) -> String {
        self.gaps
            .iter()
            .filter(|gap| self.visual_line_error.is_none() || **gap != Gap::InvalidVisual)
            .map(ToString::to_string)
            .chain(self.visual_line_error.map(str::to_owned))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[must_use]
pub fn incomplete(ticket: &crate::Ticket) -> Option<Incomplete> {
    let (verdict, visual_line_error) = inspect(ticket);
    (!verdict.gaps.is_empty()).then(|| Incomplete {
        id: ticket.id.clone(),
        stale: false,
        kind: ticket.ticket_type,
        gaps: verdict.gaps,
        visual_line_error,
    })
}

/// Body replacements on approved or closed tickets need not repair legacy gaps.
pub(crate) fn require_visual_line(ticket: &crate::Ticket) -> std::io::Result<()> {
    if let Some(visual_line_error) = inspect(ticket).1 {
        return Err(std::io::Error::other(Incomplete {
            id: ticket.id.clone(),
            stale: false,
            kind: ticket.ticket_type,
            gaps: vec![Gap::InvalidVisual],
            visual_line_error: Some(visual_line_error),
        }));
    }
    Ok(())
}

/// Only replace a stale approval refusal when the locked ticket lacks answers.
pub(crate) fn stale_form(ticket: &crate::Ticket) -> Option<Incomplete> {
    let mut problem = incomplete(ticket)?;
    problem.stale = true;
    matches!(problem.gaps.first(), Some(Gap::Missing(_))).then_some(problem)
}

/// Approved work may have legacy gaps. A Specified edit must still be
/// unambiguous and cannot put the ticket back in the design queue.
pub(crate) fn require_specified(ticket: &crate::Ticket) -> std::io::Result<()> {
    let verdict = check(ticket);
    if !verdict
        .answers
        .iter()
        .any(|(heading, answer)| *heading == VISUAL && answer.lines().next() == Some("Specified"))
    {
        return Ok(());
    }
    for gap in verdict.gaps {
        let problem = match gap {
            Gap::Duplicate(names) if names.contains(&VISUAL) => Gap::Duplicate(vec![VISUAL]),
            Gap::InvalidVisual | Gap::DesignConflict => gap,
            Gap::Missing(_) | Gap::Duplicate(_) | Gap::OutOfOrder(_) | Gap::AddDesign => continue,
        };
        return Err(std::io::Error::other(Incomplete {
            id: ticket.id.clone(),
            stale: false,
            kind: ticket.ticket_type,
            gaps: vec![problem],
            visual_line_error: None,
        }));
    }
    Ok(())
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

#[derive(Debug, Eq, PartialEq)]
pub enum Visual {
    No,
    Yes,
    Specified(String),
}

impl Visual {
    fn parse(answer: &str) -> Option<Self> {
        match answer {
            "Yes" => Some(Self::Yes),
            "No" => Some(Self::No),
            _ => {
                let lines = answer.strip_prefix("Specified\n")?;
                let mut quote = Vec::new();
                for line in lines.lines() {
                    let text = line.strip_prefix("> ")?;
                    if text.trim().is_empty() {
                        return None;
                    }
                    quote.push(text);
                }
                Some(Self::Specified(quote.join("\n")))
            }
        }
    }
}

pub(crate) mod markdown;

#[cfg(test)]
mod tests;
