//! Three-way comparison for a local draft and a newer saved version. Choices are pinned to
//! the saved version that was shown; a later save must go through this comparison again.
use super::format::{ChecklistValue, Document, Unusable, Values, words};
use crate::rules::{Risk, When};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conflict {
    pub setting: String,
    pub mine: String,
    pub elsewhere: String,
    pub meanwhile: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Keep {
    Mine,
    Elsewhere,
}

pub(super) struct Rebased {
    pub(super) target: Document,
    pub(super) conflicts: Vec<Conflict>,
    pub(super) meanwhile: Values,
}

pub(super) fn checklist(value: &ChecklistValue) -> String {
    let ticks = value
        .ticked
        .iter()
        .map(|&risk| words::risk(risk))
        .collect::<Vec<_>>()
        .join(", ");
    let limit = value
        .size_over
        .map_or_else(|| "no size limit".into(), |n| format!("over {n} lines"));
    if ticks.is_empty() {
        limit
    } else {
        format!("{ticks}; {limit}")
    }
}

fn step_names(d: &Document) -> String {
    if d.custom_steps.is_empty() {
        "No custom steps".into()
    } else {
        d.custom_steps
            .iter()
            .map(|s| format!("{}: {} ({}s)", s.name, s.command, s.limit_seconds))
            .collect::<Vec<_>>()
            .join("; ")
    }
}

fn template_label(d: &Document) -> String {
    format!("{} {}", words::template(d.template), d.template_version)
}

fn keep_approve_exceptions(overlap: bool, local: When, remote: When, meanwhile: &mut Values) {
    if overlap
        && meanwhile.approve == When::Risky
        && (local == When::Never || remote == When::Never)
    {
        meanwhile
            .checklist
            .ticked
            .extend([Risk::HardToUndo, Risk::NamedFolders]);
    }
}

pub(super) fn rebase(
    base: &Document,
    mine: &Document,
    elsewhere: &Document,
    restore: bool,
    choices: &BTreeMap<String, Keep>,
) -> Result<Rebased, Unusable> {
    rebase_with_rules(
        base,
        mine,
        elsewhere,
        restore,
        choices,
        &elsewhere.values()?,
    )
}

// Compare the saved documents, but calculate the rule floor using the values in force here.
pub(super) fn rebase_with_rules(
    base: &Document,
    mine: &Document,
    elsewhere: &Document,
    restore: bool,
    choices: &BTreeMap<String, Keep>,
    remote: &Values,
) -> Result<Rebased, Unusable> {
    let local = mine.values()?;
    let strict = Values::of(&remote.settings().stricter(local.settings()));
    let mut meanwhile = remote.clone();
    let mut target = elsewhere.clone();
    let mut conflicts = Vec::new();
    macro_rules! field {
        ($key:expr, $old:expr, $mine:expr, $remote:expr, $label_mine:expr, $label_remote:expr, $label_strict:expr, $hold:expr) => {{
            let (base, mine, remote) = ($old, $mine, $remote);
            if (restore || mine != base) && mine != remote {
                if remote != base {
                    ($hold)();
                    if !choices.contains_key($key) {
                        conflicts.push(Conflict {
                            setting: $key.into(),
                            mine: $label_mine,
                            elsewhere: $label_remote,
                            meanwhile: $label_strict,
                        });
                    }
                }
                if remote == base || choices.get($key) != Some(&Keep::Elsewhere) {
                    mine.clone()
                } else {
                    remote.clone()
                }
            } else {
                remote.clone()
            }
        }};
    }
    let template = |d: &Document| (d.template, d.template_version);
    (target.template, target.template_version) = field!(
        "template",
        &template(base),
        &template(mine),
        &template(elsewhere),
        template_label(mine),
        template_label(elsewhere),
        "the stricter rules from both templates".into(),
        || meanwhile = strict.clone()
    );
    macro_rules! setting {
        ($field:ident, $words:expr) => {
            target.changed.$field = field!(
                stringify!($field),
                &base.changed.$field,
                &mine.changed.$field,
                &elsewhere.changed.$field,
                $words(&local.$field),
                $words(&remote.$field),
                $words(&strict.$field),
                || meanwhile.$field.clone_from(&strict.$field)
            );
        };
    }
    setting!(go, |&v| words::go(v).to_owned());
    setting!(design_pick, |&v| words::pick(v).to_owned());
    setting!(design, |&v| words::when(v).to_owned());
    setting!(review, |&v| words::when(v).to_owned());
    setting!(try_it, |&v| words::when(v).to_owned());
    setting!(approve, |&v| words::when(v).to_owned());
    setting!(install, |&v| words::when(v).to_owned());
    setting!(visual_skips_review, |v: &bool| v.to_string());
    setting!(checklist, checklist);
    // Keeping a stricter Risky value must also keep the one-way/protected-folder
    // exceptions of a conflicting Never value (spec decision 9).
    let approve_overlap = (restore || mine.changed.approve != base.changed.approve)
        && elsewhere.changed.approve != base.changed.approve
        && elsewhere.changed.approve != mine.changed.approve;
    keep_approve_exceptions(
        approve_overlap,
        local.approve,
        remote.approve,
        &mut meanwhile,
    );
    target.custom_steps = field!(
        "custom_steps",
        &base.custom_steps,
        &mine.custom_steps,
        &elsewhere.custom_steps,
        step_names(mine),
        step_names(elsewhere),
        "the saved custom steps".into(),
        || {}
    );
    target.install_step = field!(
        "install_step",
        &base.install_step,
        &mine.install_step,
        &elsewhere.install_step,
        super::preview::install_step_word(mine.install_step.as_ref()),
        super::preview::install_step_word(elsewhere.install_step.as_ref()),
        "the saved install command".into(),
        || {}
    );
    Ok(Rebased {
        target,
        conflicts,
        meanwhile,
    })
}
