//! What a change would do, split the way decision 43 asks: stricter (starts now) and looser
//! (only for builds that start later). Pure: it compares two documents and reads nothing.
//!
//! A change whose direction is not obvious counts as looser (decision 39): a different command,
//! point or time limit on a custom step. Anything this table cannot order is looser too, so a new
//! kind of setting can never be silently counted as stricter.
use super::format::{CustomStep, Document, StepPoint, Unusable, Values, words};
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

/// Strictest first: a ticket's own Go, then an epic's, then bugs and chores alone.
const fn go_rank(go: GoScope) -> u8 {
    match go {
        GoScope::BugsAndChores => 0,
        GoScope::Epics => 1,
        GoScope::EveryTicket => 2,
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
            StepPoint::BeforePullRequest => "before the pull request",
            StepPoint::AfterMerge => "after the merge",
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
            words::go(before.go),
            words::go(after.go),
            go_rank(after.go) > go_rank(before.go),
        ));
    }
    if before.design_pick != after.design_pick {
        found.push(line(
            "design_pick",
            words::pick(before.design_pick),
            words::pick(after.design_pick),
            after.design_pick == DesignPick::Owner,
        ));
    }
    for (name, was, now) in [
        ("design", before.design, after.design),
        ("review", before.review, after.review),
        ("try_it", before.try_it, after.try_it),
        ("approve", before.approve, after.approve),
        ("install", before.install, after.install),
    ] {
        if was != now {
            found.push(line(
                name,
                words::when(was),
                words::when(now),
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
        found.push(line("checklist", "unticked", words::risk(risk), true));
    }
    for risk in ticks(false, &before.checklist.ticked, &after.checklist.ticked) {
        found.push(line("checklist", words::risk(risk), "unticked", false));
    }
    let (was, now) = (before.checklist.size_over, after.checklist.size_over);
    let counts = |v: &Values| v.checklist.ticked.contains(&Risk::Size);
    if was != now && (counts(before) || counts(after)) {
        // A lower limit, or any limit where there was none, flags more changes.
        let stricter = match (was, now) {
            (None, Some(_)) => true,
            (Some(was), Some(now)) => now < was,
            (_, None) => false,
        };
        found.push(line(
            "size_over",
            &limit_word(was),
            &limit_word(now),
            stricter,
        ));
    }
    found
}

fn step_lines(before: &[CustomStep], after: &[CustomStep]) -> Vec<Line> {
    let mut unmatched: Vec<_> = before.iter().collect();
    // Match unchanged occurrences first: the editor doesn't require unique names.
    let changed: Vec<_> = after
        .iter()
        .filter(|step| {
            if let Some(i) = unmatched.iter().position(|old| old == step) {
                unmatched.remove(i);
                false
            } else {
                true
            }
        })
        .collect();
    let named: Vec<_> = changed
        .into_iter()
        .map(|step| {
            let old = unmatched
                .iter()
                .position(|old| old.name == step.name)
                .map(|i| unmatched.remove(i));
            (step, old)
        })
        .collect();
    let mut found = Vec::new();
    for (step, old) in named {
        let old = old.or_else(|| {
            unmatched
                .iter()
                .position(|old| old.point == step.point)
                .map(|i| unmatched.remove(i))
        });
        if let Some(old) = old.filter(|old| old.name != step.name) {
            found.push(line(
                &format!("step {}", old.name),
                &format!("{}: {}", old.name, step_word(old)),
                &format!("{}: {}", step.name, step_word(step)),
                false,
            ));
        } else {
            found.push(line(
                &format!("step {}", step.name),
                &old.map_or_else(|| "none".to_owned(), step_word),
                &step_word(step),
                old.is_none(),
            ));
        }
    }
    for old in unmatched {
        found.push(line(
            &format!("step {}", old.name),
            &step_word(old),
            "none",
            false,
        ));
    }
    if found.is_empty() {
        for (point, label) in [
            (StepPoint::BeforePullRequest, "before the pull request"),
            (StepPoint::AfterMerge, "after the merge"),
        ] {
            let old = before.iter().filter(|step| step.point == point);
            let new = after.iter().filter(|step| step.point == point);
            if !old.eq(new) {
                let order = |steps: &[CustomStep]| {
                    steps
                        .iter()
                        .filter(|step| step.point == point)
                        .map(|step| format!("{}: {}", step.name, step_word(step)))
                        .collect::<Vec<_>>()
                        .join("; ")
                };
                found.push(line(
                    &format!("step order {label}"),
                    &order(before),
                    &order(after),
                    false,
                ));
            }
        }
    }
    found
}

pub(super) fn install_step_word(step: Option<&CustomStep>) -> String {
    step.map_or_else(
        || "No install command".into(),
        |step| format!("{}: {}", step.name, step_word(step)),
    )
}

/// What moving from `before` to `after` changes, by direction.
/// # Errors
/// A document that cannot be read.
pub fn preview(before: &Document, after: &Document) -> Result<Preview, Unusable> {
    let mut all = lines(&before.values()?, &after.values()?);
    all.extend(step_lines(&before.custom_steps, &after.custom_steps));
    if before.install_step != after.install_step {
        all.push(line(
            "install_step",
            &install_step_word(before.install_step.as_ref()),
            &install_step_word(after.install_step.as_ref()),
            before.install_step.is_none(),
        ));
    }
    let (stricter, looser) = all
        .into_iter()
        .partition(|line| line.direction == Direction::Stricter);
    Ok(Preview { stricter, looser })
}
