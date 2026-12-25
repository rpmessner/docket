//! What a change would do, split the way decision 43 asks: stricter (starts now) and looser
//! (only for builds that start later). Pure: it compares two documents and reads nothing.
//!
//! A change whose direction is not obvious counts as looser (decision 39): a different command,
//! point or time limit on a custom step. Anything this table cannot order is looser too, so a new
//! kind of setting can never be silently counted as stricter.
use super::format::{CustomStep, Document, Unusable, Values};
use crate::rules::{DesignPick, GoScope, Risk, When};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// Applies at once, to running builds too.
    Stricter,
    /// Applies only to builds that start afterwards.
    Looser,
}

/// One setting that differs, in words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    pub setting: String,
    pub before: String,
    pub after: String,
    pub direction: Direction,
}

/// What the owner is shown before a save. A save writes the `to` document and nothing else.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preview {
    pub stricter: Vec<Line>,
    pub looser: Vec<Line>,
}

impl Preview {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.stricter.is_empty() && self.looser.is_empty()
    }
}

const fn when_rank(when: When) -> u8 {
    match when {
        When::Never => 0,
        When::Risky => 1,
        When::Always => 2,
    }
}

const fn when_word(when: When) -> &'static str {
    match when {
        When::Always => "always",
        When::Risky => "risky",
        When::Never => "never",
    }
}

/// Strictest first: a ticket's own Go, then an epic's, then bugs and chores alone.
const fn go_rank(go: GoScope) -> u8 {
    match go {
        GoScope::BugsAndChores => 0,
        GoScope::Epics => 1,
        GoScope::EveryTicket => 2,
    }
}

const fn go_word(go: GoScope) -> &'static str {
    match go {
        GoScope::EveryTicket => "every_ticket",
        GoScope::Epics => "epics",
        GoScope::BugsAndChores => "bugs_and_chores",
    }
}

const fn pick_word(pick: DesignPick) -> &'static str {
    match pick {
        DesignPick::Owner => "owner",
        DesignPick::Agent => "agent",
    }
}

const fn risk_word(risk: Risk) -> &'static str {
    match risk {
        Risk::Visual => "visual",
        Risk::HardToUndo => "hard_to_undo",
        Risk::NamedFolders => "named_folders",
        Risk::NewDependency => "new_dependency",
        Risk::Size => "size",
    }
}

fn line(setting: &str, before: &str, after: &str, stricter: bool) -> Line {
    Line {
        setting: setting.to_owned(),
        before: before.to_owned(),
        after: after.to_owned(),
        direction: if stricter {
            Direction::Stricter
        } else {
            Direction::Looser
        },
    }
}

fn limit_word(limit: Option<u64>) -> String {
    limit.map_or_else(|| "none".to_owned(), |lines| lines.to_string())
}

fn step_word(step: &CustomStep) -> String {
    format!(
        "{} {:?} within {}s",
        match step.point {
            super::format::StepPoint::BeforePullRequest => "before the pull request",
            super::format::StepPoint::AfterMerge => "after the merge",
        },
        step.command,
        step.limit_seconds
    )
}

fn lines(before: &Values, after: &Values) -> Vec<Line> {
    let mut found = Vec::new();
    if before.go != after.go {
        found.push(line(
            "go",
            go_word(before.go),
            go_word(after.go),
            go_rank(after.go) > go_rank(before.go),
        ));
    }
    if before.design_pick != after.design_pick {
        found.push(line(
            "design_pick",
            pick_word(before.design_pick),
            pick_word(after.design_pick),
            after.design_pick == DesignPick::Owner,
        ));
    }
    for (name, was, now) in [
        ("design", before.design, after.design),
        ("review", before.review, after.review),
        ("try_it", before.try_it, after.try_it),
        ("approve", before.approve, after.approve),
    ] {
        if was != now {
            found.push(line(
                name,
                when_word(was),
                when_word(now),
                when_rank(now) > when_rank(was),
            ));
        }
    }
    if before.visual_skips_review != after.visual_skips_review {
        found.push(line(
            "visual_skips_review",
            &before.visual_skips_review.to_string(),
            &after.visual_skips_review.to_string(),
            !after.visual_skips_review,
        ));
    }
    let ticks = |on: bool, was: &BTreeSet<Risk>, now: &BTreeSet<Risk>| -> Vec<Risk> {
        let (from, to) = if on { (was, now) } else { (now, was) };
        to.difference(from).copied().collect()
    };
    for risk in ticks(true, &before.checklist.ticked, &after.checklist.ticked) {
        found.push(line("checklist", "unticked", risk_word(risk), true));
    }
    for risk in ticks(false, &before.checklist.ticked, &after.checklist.ticked) {
        found.push(line("checklist", risk_word(risk), "unticked", false));
    }
    let (was, now) = (before.checklist.size_over, after.checklist.size_over);
    let counts = |v: &Values| v.checklist.ticked.contains(&Risk::Size);
    if was != now && (counts(before) || counts(after)) {
        // A lower limit, or any limit where there was none, flags more changes.
        let stricter = match (was, now) {
            (None, Some(_)) => true,
            (Some(was), Some(now)) => now < was,
            (Some(_), None) | (None, None) => false,
        };
        found.push(line("size_over", &limit_word(was), &limit_word(now), stricter));
    }
    found
}

fn step_lines(before: &[CustomStep], after: &[CustomStep]) -> Vec<Line> {
    let mut found = Vec::new();
    for step in after {
        match before.iter().find(|old| old.name == step.name) {
            None => found.push(line(
                &format!("step {}", step.name),
                "none",
                &step_word(step),
                true,
            )),
            Some(old) if old != step => found.push(line(
                &format!("step {}", step.name),
                &step_word(old),
                &step_word(step),
                false,
            )),
            Some(_) => {}
        }
    }
    for old in before {
        if !after.iter().any(|step| step.name == old.name) {
            found.push(line(
                &format!("step {}", old.name),
                &step_word(old),
                "none",
                false,
            ));
        }
    }
    found
}

/// What moving from `before` to `after` changes, by direction.
/// # Errors
/// A document that cannot be read.
pub fn preview(before: &Document, after: &Document) -> Result<Preview, Unusable> {
    let mut all = lines(&before.values()?, &after.values()?);
    all.extend(step_lines(&before.custom_steps, &after.custom_steps));
    let (stricter, looser) = all
        .into_iter()
        .partition(|line| line.direction == Direction::Stricter);
    Ok(Preview { stricter, looser })
}
