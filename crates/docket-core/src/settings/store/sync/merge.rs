//! Merge effective settings, not serialized overrides. An absent override is a value, changing
//! a template can change several settings, and each risk tick travels independently.
use super::{Document, Failure, Snapshot};
use crate::{
    rules::{DesignPick, GoScope, Risk, Template, When},
    settings::{
        Edit, Values,
        format::{CustomStep, words},
    },
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type", content = "value")]
enum Value {
    Template(Template, u32),
    Go(GoScope),
    Pick(DesignPick),
    When(When),
    Toggle(bool),
    Size(Option<u64>),
    Steps(Vec<CustomStep>),
    InstallStep(Option<CustomStep>),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Side {
    machine: String,
    value: Value,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Dispute {
    first: Side,
    second: Side,
    applies: Value,
}

pub(super) type Disputes = BTreeMap<String, Dispute>;

/// The question to display. The version in the status pins a choice to what was shown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Disagreement {
    pub key: String,
    pub setting: String,
    pub first_machine: String,
    pub first_value: String,
    pub second_machine: String,
    pub second_value: String,
    pub applies: String,
}

#[derive(Clone, Copy)]
enum Field {
    Template,
    Go,
    DesignPick,
    Design,
    Review,
    VisualSkipsReview,
    TryIt,
    Approve,
    Install,
    Risk(Risk),
    SizeOver,
    Steps,
    InstallStep,
}

impl Field {
    const ALL: [Self; 17] = [
        Self::Template,
        Self::Go,
        Self::DesignPick,
        Self::Design,
        Self::Review,
        Self::VisualSkipsReview,
        Self::TryIt,
        Self::Approve,
        Self::Install,
        Self::Risk(Risk::Visual),
        Self::Risk(Risk::HardToUndo),
        Self::Risk(Risk::NamedFolders),
        Self::Risk(Risk::NewDependency),
        Self::Risk(Risk::Size),
        Self::SizeOver,
        Self::Steps,
        Self::InstallStep,
    ];

    const fn key(self) -> &'static str {
        match self {
            Self::Template => "template",
            Self::Go => "go",
            Self::DesignPick => "design_pick",
            Self::Design => "design",
            Self::Review => "review",
            Self::VisualSkipsReview => "visual_skips_review",
            Self::TryIt => "try_it",
            Self::Approve => "approve",
            Self::Install => "install",
            Self::Risk(risk) => words::risk(risk),
            Self::SizeOver => "size_over",
            Self::Steps => "custom_steps",
            Self::InstallStep => "install_step",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Template => "Template",
            Self::Go => "Go",
            Self::Design => "Design",
            Self::DesignPick => "Design pick",
            Self::Review => "Review",
            Self::VisualSkipsReview => "Visual approval skips review",
            Self::TryIt => "Try it",
            Self::Approve => "Approve",
            Self::Install => "Install",
            Self::SizeOver => "Change size limit",
            Self::Risk(Risk::Visual) => "Visual changes are risky",
            Self::Risk(Risk::HardToUndo) => "Hard-to-undo changes are risky",
            Self::Risk(Risk::NamedFolders) => "Named folders are risky",
            Self::Risk(Risk::NewDependency) => "New dependencies are risky",
            Self::Risk(Risk::Size) => "Large changes are risky",
            Self::Steps => "Custom steps",
            Self::InstallStep => "Install command",
        }
    }

    fn find(key: &str) -> Result<Self, Failure> {
        Self::ALL
            .into_iter()
            .find(|field| field.key() == key)
            .ok_or(Failure::Other)
    }

    fn read(self, document: &Document, values: &Values) -> Value {
        match self {
            Self::Template => Value::Template(document.template, document.template_version),
            Self::Go => Value::Go(values.go),
            Self::DesignPick => Value::Pick(values.design_pick),
            Self::Design => Value::When(values.design),
            Self::Review => Value::When(values.review),
            Self::VisualSkipsReview => Value::Toggle(values.visual_skips_review),
            Self::TryIt => Value::When(values.try_it),
            Self::Approve => Value::When(values.approve),
            Self::Install => Value::When(values.install),
            Self::Risk(risk) => Value::Toggle(values.checklist.ticked.contains(&risk)),
            Self::SizeOver => Value::Size(values.checklist.size_over),
            Self::Steps => Value::Steps(document.custom_steps.clone()),
            Self::InstallStep => Value::InstallStep(document.install_step.clone()),
        }
    }

    fn apply(self, value: &Value, document: &mut Document) -> Result<(), Failure> {
        let edit = match (self, value) {
            (Self::Template, Value::Template(template, version)) => {
                (document.template, document.template_version) = (*template, *version);
                return document
                    .values()
                    .map(|_values| ())
                    .map_err(|_why| Failure::Other);
            }
            (Self::Go, Value::Go(v)) => Edit::Go(*v),
            (Self::DesignPick, Value::Pick(v)) => Edit::DesignPick(*v),
            (Self::Design, Value::When(v)) => Edit::Design(*v),
            (Self::Review, Value::When(v)) => Edit::Review(*v),
            (Self::VisualSkipsReview, Value::Toggle(v)) => Edit::VisualSkipsReview(*v),
            (Self::TryIt, Value::When(v)) => Edit::TryIt(*v),
            (Self::Approve, Value::When(v)) => Edit::Approve(*v),
            (Self::Install, Value::When(v)) => Edit::Install(*v),
            (Self::SizeOver, Value::Size(v)) => Edit::SizeOver(*v),
            (Self::Risk(risk), Value::Toggle(v)) => {
                let mut ticked = values(document)?.checklist.ticked;
                if *v {
                    ticked.insert(risk);
                } else {
                    ticked.remove(&risk);
                }
                Edit::Ticks(ticked)
            }
            (Self::Steps, Value::Steps(steps)) => {
                document.custom_steps.clone_from(steps);
                return document
                    .values()
                    .map(|_values| ())
                    .map_err(|_why| Failure::Other);
            }
            (Self::InstallStep, Value::InstallStep(step)) => {
                document.install_step.clone_from(step);
                return values(document).map(|_values| ());
            }
            _ => return Err(Failure::Other),
        };
        edit.apply(document).map_err(|_why| Failure::Other)
    }

    fn safer(self, base: &Value, local: &Value, remote: &Value) -> Value {
        match (local, remote) {
            (Value::When(a), Value::When(b)) => Value::When(higher(when_rank, *a, *b)),
            (Value::Go(a), Value::Go(b)) => Value::Go(higher(go_rank, *a, *b)),
            (Value::Pick(a), Value::Pick(b)) => {
                Value::Pick(higher(|p| p == DesignPick::Owner, *a, *b))
            }
            (Value::Toggle(a), Value::Toggle(b)) => {
                Value::Toggle(if matches!(self, Self::VisualSkipsReview) {
                    *a && *b
                } else {
                    *a || *b
                })
            }
            (Value::Size(a), Value::Size(b)) => Value::Size([*a, *b].into_iter().flatten().min()),
            // There is no stricter tool command, step order, time limit, or template name.
            _ => base.clone(),
        }
    }

    fn word(self, value: &Value) -> String {
        match value {
            Value::When(When::Always) if matches!(self, Self::Design) => {
                "Always for visual changes".into()
            }
            Value::When(When::Always) => "Always".into(),
            Value::When(When::Risky) => "Only for risky changes".into(),
            Value::When(When::Never) => "Never".into(),
            Value::Go(GoScope::EveryTicket) => "Every ticket".into(),
            Value::Go(GoScope::Epics) => "Epics cover their tickets".into(),
            Value::Go(GoScope::BugsAndChores) => "Bugs and chores start alone".into(),
            Value::Template(template, _) => words::template(*template).into(),
            Value::Pick(pick) => words::pick(*pick).into(),
            Value::Toggle(on) => if *on { "On" } else { "Off" }.into(),
            Value::Size(limit) => limit.map_or_else(|| "None".into(), |n| format!("{n} lines")),
            Value::InstallStep(step) => crate::settings::preview::install_step_word(step.as_ref()),
            Value::Steps(steps) if steps.is_empty() => "No custom steps".into(),
            Value::Steps(steps) => steps
                .iter()
                .map(|step| format!("{}: {}", step.name, step.command))
                .collect::<Vec<_>>()
                .join("; "),
        }
    }
}

fn values(document: &Document) -> Result<Values, Failure> {
    document.values().map_err(|_why| Failure::Other)
}

fn higher<T: Copy, K: Ord>(rank: impl Fn(T) -> K, a: T, b: T) -> T {
    if rank(a) >= rank(b) { a } else { b }
}

const fn when_rank(value: When) -> u8 {
    match value {
        When::Always => 2,
        When::Risky => 1,
        When::Never => 0,
    }
}

const fn go_rank(value: GoScope) -> u8 {
    match value {
        GoScope::EveryTicket => 2,
        GoScope::Epics => 1,
        GoScope::BugsAndChores => 0,
    }
}

pub(super) fn changed_keys(
    before: &Document,
    after: &Document,
) -> Result<Vec<&'static str>, Failure> {
    let a = values(before)?;
    let b = values(after)?;
    Ok(Field::ALL
        .into_iter()
        .filter(|field| field.read(before, &a) != field.read(after, &b))
        .map(Field::key)
        .collect())
}

pub(super) fn check(snapshot: &Snapshot) -> Result<(), Failure> {
    let values = values(&snapshot.document)?;
    for (key, machine) in &snapshot.origins {
        Field::find(key)?;
        if !super::machine_ok(machine) {
            return Err(Failure::Other);
        }
    }
    for (key, dispute) in &snapshot.disputes {
        let field = Field::find(key)?;
        if field.read(&snapshot.document, &values) != dispute.applies
            || dispute.first.value == dispute.second.value
            || field.safer(
                &dispute.applies,
                &dispute.first.value,
                &dispute.second.value,
            ) != dispute.applies
        {
            return Err(Failure::Other);
        }
        for side in [&dispute.first, &dispute.second] {
            if !super::machine_ok(&side.machine) {
                return Err(Failure::Other);
            }
            field.apply(&side.value, &mut snapshot.document.clone())?;
        }
    }
    Ok(())
}

pub(super) fn answer(
    snapshot: &mut Snapshot,
    key: &str,
    choice: super::Choice,
) -> Result<(), Failure> {
    let dispute = snapshot.disputes.remove(key).ok_or(Failure::Other)?;
    let side = match choice {
        super::Choice::First => dispute.first,
        super::Choice::Second => dispute.second,
    };
    // Changing the chosen template does not reset other decisions. Keep their effective values.
    let before = values(&snapshot.document)?;
    let prior = snapshot.document.clone();
    Field::find(key)?.apply(&side.value, &mut snapshot.document)?;
    if key == Field::Template.key() {
        for field in Field::ALL.into_iter().filter(|field| field.key() != key) {
            field.apply(&field.read(&prior, &before), &mut snapshot.document)?;
        }
    }
    snapshot.origins.insert(key.to_owned(), side.machine);
    Ok(())
}

pub(super) fn overlay_disputes(
    document: &mut Document,
    disputes: &Disputes,
) -> Result<(), Failure> {
    for (key, dispute) in disputes {
        // The owner cannot define a template exception; choosing the already in-force template
        // would have no effect, and could otherwise normalize another exception away.
        if key != Field::Template.key() {
            Field::find(key)?.apply(&dispute.applies, document)?;
        }
    }
    if disputes.get(Field::Approve.key()).is_some_and(|dispute| {
        dispute.applies == Value::When(When::Risky)
            && (dispute.first.value == Value::When(When::Never)
                || dispute.second.value == Value::When(When::Never))
    }) {
        // As in rules::Settings::stricter, Never's unconditional protections must survive
        // while Risky applies. Do not make these extra ticks a saved checklist edit.
        for risk in [Risk::HardToUndo, Risk::NamedFolders] {
            Field::Risk(risk).apply(&Value::Toggle(true), document)?;
        }
    }
    Ok(())
}

fn origin(snapshot: &Snapshot, key: &str) -> String {
    snapshot
        .origins
        .get(key)
        .unwrap_or(&snapshot.machine)
        .clone()
}

fn merge_field(
    result: &mut Snapshot,
    field: Field,
    [base, local, remote]: [&Snapshot; 3],
    [b, l, r]: [Value; 3],
) -> Result<(), Failure> {
    let key = field.key();
    let bd = base.disputes.get(key);
    let ld = local.disputes.get(key);
    let rd = remote.disputes.get(key);
    let pick = if l == r && ld == rd || r == b && rd == bd {
        Some((local, ld, &l))
    } else if l == b && ld == bd {
        Some((remote, rd, &r))
    } else {
        None
    };
    if let Some((snapshot, dispute, value)) = pick {
        if let Some(dispute) = dispute {
            result.disputes.insert(key.into(), dispute.clone());
        }
        result.origins.insert(key.into(), origin(snapshot, key));
        return field.apply(value, &mut result.document);
    }
    // A third value must not silently replace either side of the existing question.
    if ld.is_some() || rd.is_some() {
        return Err(Failure::Other);
    }
    let applies = field.safer(&b, &l, &r);
    field.apply(&applies, &mut result.document)?;
    let first = Side {
        machine: origin(local, key),
        value: l,
    };
    let second = Side {
        machine: origin(remote, key),
        value: r,
    };
    if applies == second.value {
        result.origins.insert(key.into(), second.machine.clone());
    } else if applies == first.value {
        result.origins.insert(key.into(), first.machine.clone());
    }
    result.disputes.insert(
        key.into(),
        Dispute {
            first,
            second,
            applies,
        },
    );
    Ok(())
}

pub(super) fn combine(
    base: &Snapshot,
    local: &Snapshot,
    remote: &Snapshot,
) -> Result<Snapshot, Failure> {
    let b = values(&base.document)?;
    let l = values(&local.document)?;
    let r = values(&remote.document)?;
    let mut result = Snapshot {
        format: local.format,
        document: local.document.clone(),
        machine: local.machine.clone(),
        disputes: Disputes::new(),
        origins: BTreeMap::new(),
    };
    for field in Field::ALL {
        merge_field(
            &mut result,
            field,
            [base, local, remote],
            [
                field.read(&base.document, &b),
                field.read(&local.document, &l),
                field.read(&remote.document, &r),
            ],
        )?;
    }
    result.document.normalize();
    Ok(result)
}

impl Disagreement {
    pub(super) fn of(key: &str, dispute: &Dispute) -> Option<Self> {
        let Ok(field) = Field::find(key) else {
            return None;
        };
        Some(Self {
            key: key.into(),
            setting: field.label().into(),
            first_machine: dispute.first.machine.clone(),
            first_value: field.word(&dispute.first.value),
            second_machine: dispute.second.machine.clone(),
            second_value: field.word(&dispute.second.value),
            applies: field.word(&dispute.applies),
        })
    }
}
