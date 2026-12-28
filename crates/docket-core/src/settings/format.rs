//! The stored format of one project's settings, version 1.
//!
//! A document names the template and template version it follows and records only what differs
//! from that template (decisions 1, 3 and 4). Docket ships the templates: a stored document
//! resolves against the table of the version it recorded, so a docket update alone changes no
//! project. A document written by a newer docket, or following a template version this docket
//! does not know, is unreadable rather than guessed at.
use crate::rules::{Checklist, DesignPick, GoScope, Risk, Settings, Template, Ticks, When};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fmt};

/// Format number written into every document and rule copy.
pub const FORMAT: u32 = 1;

/// The spelling of each choice, as stored, typed on the command line and printed.
pub mod words {
    use crate::rules::{DesignPick, GoScope, Risk, Template, When};

    #[must_use]
    pub const fn when(when: When) -> &'static str {
        match when {
            When::Always => "always",
            When::Risky => "risky",
            When::Never => "never",
        }
    }

    #[must_use]
    pub const fn go(go: GoScope) -> &'static str {
        match go {
            GoScope::EveryTicket => "every_ticket",
            GoScope::Epics => "epics",
            GoScope::BugsAndChores => "bugs_and_chores",
        }
    }

    #[must_use]
    pub const fn pick(pick: DesignPick) -> &'static str {
        match pick {
            DesignPick::Owner => "owner",
            DesignPick::Agent => "agent",
        }
    }

    #[must_use]
    pub const fn risk(risk: Risk) -> &'static str {
        match risk {
            Risk::Visual => "visual",
            Risk::HardToUndo => "hard_to_undo",
            Risk::NamedFolders => "named_folders",
            Risk::NewDependency => "new_dependency",
            Risk::Size => "size",
        }
    }

    #[must_use]
    pub const fn template(template: Template) -> &'static str {
        match template {
            Template::Production => "production",
            Template::Personal => "personal",
            Template::Prototyping => "prototyping",
        }
    }
}

/// The newest template table docket ships. Tables of earlier versions stay in `template_at`.
pub const LATEST_TEMPLATE: u32 = 1;

/// The template's settings as of `version`, or `None` for a version this docket does not know.
#[must_use]
pub const fn template_at(template: Template, version: u32) -> Option<Settings> {
    match version {
        1 => Some(Settings::template(template)),
        #[cfg(test)]
        2 if matches!(template, Template::Production) => {
            let mut settings = Settings::template(template);
            settings.try_it = When::Risky;
            settings.go = GoScope::EveryTicket;
            Some(settings)
        }
        _ => None,
    }
}

/// Where a custom step runs (decision 13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepPoint {
    BeforePullRequest,
    AfterMerge,
}

/// A command docket runs at one of the two points. Running out of time is a failure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustomStep {
    pub name: String,
    pub point: StepPoint,
    pub command: String,
    pub limit_seconds: u32,
}

impl CustomStep {
    fn incomplete(&self) -> bool {
        self.name.trim().is_empty() || self.command.trim().is_empty() || self.limit_seconds == 0
    }
}

/// The risk checklist as stored: the ticked items and the size limit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChecklistValue {
    pub ticked: BTreeSet<Risk>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_over: Option<u64>,
}

/// Every setting that decides a stage or an approval, as plain values. It is what `show`
/// prints and what a rule copy keeps, so a reader needs nothing else to feed `rules::answer`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Values {
    pub go: GoScope,
    pub design_pick: DesignPick,
    pub design: When,
    pub review: When,
    pub visual_skips_review: bool,
    pub try_it: When,
    pub approve: When,
    #[serde(default = "legacy_install")]
    pub install: When,
    pub checklist: ChecklistValue,
}

// Version 1 rule copies without this field predate the switch; install always ran.
const fn legacy_install() -> When {
    When::Always
}

const RISKS: [Risk; 5] = [
    Risk::Visual,
    Risk::HardToUndo,
    Risk::NamedFolders,
    Risk::NewDependency,
    Risk::Size,
];

impl Values {
    #[must_use]
    pub fn of(settings: &Settings) -> Self {
        Self {
            go: settings.go,
            design_pick: settings.design_pick,
            design: settings.design,
            review: settings.review,
            visual_skips_review: settings.visual_skips_review,
            try_it: settings.try_it,
            approve: settings.approve,
            install: settings.install,
            checklist: ChecklistValue {
                ticked: RISKS
                    .into_iter()
                    .filter(|risk| settings.checklist.ticked.has(*risk))
                    .collect(),
                size_over: settings.checklist.size_over,
            },
        }
    }

    #[must_use]
    pub fn settings(&self) -> Settings {
        Settings {
            go: self.go,
            design_pick: self.design_pick,
            design: self.design,
            review: self.review,
            visual_skips_review: self.visual_skips_review,
            try_it: self.try_it,
            approve: self.approve,
            install: self.install,
            checklist: Checklist {
                ticked: self
                    .checklist
                    .ticked
                    .iter()
                    .fold(Ticks::NONE, |ticks, risk| ticks.with(*risk)),
                size_over: self.checklist.size_over,
            },
        }
    }
}

/// The settings a project changed from its template. Absent means "as the template".
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Changed {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub go: Option<GoScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design_pick: Option<DesignPick>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design: Option<When>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<When>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visual_skips_review: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub try_it: Option<When>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approve: Option<When>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install: Option<When>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist: Option<ChecklistValue>,
}

/// One project's stored settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub format: u32,
    pub project: String,
    pub template: Template,
    pub template_version: u32,
    #[serde(default)]
    pub changed: Changed,
    /// Extra folders imported from the project registry; absent on pre-move documents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protected_paths: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_steps: Vec<CustomStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_step: Option<CustomStep>,
}

/// Why a document cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unusable {
    /// Written in a format this docket does not know.
    Format(u32),
    /// Follows a template version this docket does not know.
    TemplateVersion(Template, u32),
    /// Not valid JSON for this format.
    Malformed(String),
    /// A custom step with no name, no command or no time limit.
    Step(String),
    /// The point's draft changed after the editor opened.
    StepsChanged,
    /// A replacement includes a step from a different point.
    StepPoint,
}

impl fmt::Display for Unusable {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(version) => {
                write!(out, "format {version} is newer than this docket reads")
            }
            Self::TemplateVersion(_, version) => {
                write!(
                    out,
                    "template version {version} is not one this docket knows"
                )
            }
            Self::Malformed(why) => write!(out, "not readable: {why}"),
            Self::Step(name) => write!(out, "custom step {name:?} is incomplete"),
            Self::StepsChanged => {
                write!(out, "These steps changed. Check the draft and try again.")
            }
            Self::StepPoint => write!(out, "a custom step is at the wrong point"),
        }
    }
}

impl Document {
    /// A project that has never saved: Production at the newest template, nothing changed.
    #[must_use]
    pub fn starting(project: &str, template: Template) -> Self {
        Self {
            format: FORMAT,
            project: project.to_owned(),
            template,
            template_version: LATEST_TEMPLATE,
            changed: Changed::default(),
            protected_paths: None,
            custom_steps: Vec::new(),
            install_step: None,
        }
    }

    /// Whether this project can preview moving to a newer shipped version of its template.
    #[must_use]
    pub const fn template_update_version(&self) -> Option<u32> {
        if self.template_version < LATEST_TEMPLATE
            && template_at(self.template, LATEST_TEMPLATE).is_some()
        {
            Some(LATEST_TEMPLATE)
        } else {
            None
        }
    }

    /// Reads a document, refusing a newer format before looking at its other fields.
    /// # Errors
    /// Names why the bytes are not a usable document.
    pub fn parse(bytes: &[u8]) -> Result<Self, Unusable> {
        #[derive(Deserialize)]
        struct Probe {
            format: u32,
        }
        let probe: Probe =
            serde_json::from_slice(bytes).map_err(|e| Unusable::Malformed(e.to_string()))?;
        if probe.format != FORMAT {
            return Err(Unusable::Format(probe.format));
        }
        let document: Self =
            serde_json::from_slice(bytes).map_err(|e| Unusable::Malformed(e.to_string()))?;
        document.check()
    }

    /// The document itself when its format, template version and steps are all usable.
    /// # Errors
    /// Names why it is not.
    pub fn check(self) -> Result<Self, Unusable> {
        if self.format != FORMAT {
            return Err(Unusable::Format(self.format));
        }
        self.values()?;
        Ok(self)
    }

    /// The template's own values at the recorded version.
    /// # Errors
    /// A template version this docket does not know.
    pub fn base(&self) -> Result<Settings, Unusable> {
        template_at(self.template, self.template_version).ok_or(Unusable::TemplateVersion(
            self.template,
            self.template_version,
        ))
    }

    /// The values in force: the template at the recorded version with the changes on top.
    /// # Errors
    /// A template version this docket does not know, or an incomplete custom step.
    pub fn values(&self) -> Result<Values, Unusable> {
        if let Some(step) = self.custom_steps.iter().find(|s| s.incomplete()) {
            return Err(Unusable::Step(step.name.clone()));
        }
        if let Some(step) = &self.install_step {
            check_install_step(step)?;
        }
        let mut values = Values::of(&self.base()?);
        let changed = &self.changed;
        values.go = changed.go.unwrap_or(values.go);
        values.design_pick = changed.design_pick.unwrap_or(values.design_pick);
        values.design = changed.design.unwrap_or(values.design);
        values.review = changed.review.unwrap_or(values.review);
        values.visual_skips_review = changed
            .visual_skips_review
            .unwrap_or(values.visual_skips_review);
        values.try_it = changed.try_it.unwrap_or(values.try_it);
        values.approve = changed.approve.unwrap_or(values.approve);
        values.install = changed.install.unwrap_or(values.install);
        if let Some(checklist) = &changed.checklist {
            values.checklist = checklist.clone();
        }
        Ok(values)
    }

    fn replace_steps(
        &mut self,
        point: StepPoint,
        from: &[CustomStep],
        to: &[CustomStep],
    ) -> Result<(), Unusable> {
        if !self
            .custom_steps
            .iter()
            .filter(|s| s.point == point)
            .eq(from)
        {
            return Err(Unusable::StepsChanged);
        }
        if to.iter().any(|s| s.point != point) {
            return Err(Unusable::StepPoint);
        }
        if let Some(step) = to.iter().find(|s| s.incomplete()) {
            return Err(Unusable::Step(step.name.clone()));
        }
        if from != to {
            let mut steps = std::mem::take(&mut self.custom_steps);
            let at = steps
                .iter()
                .position(|s| s.point == point)
                .unwrap_or(steps.len());
            steps.retain(|s| s.point != point);
            steps.splice(at..at, to.iter().cloned());
            self.custom_steps = steps;
        }
        Ok(())
    }

    /// Drops every change that equals the template, so `changed` holds only differences.
    pub fn normalize(&mut self) {
        let Ok(base) = self.base().map(|settings| Values::of(&settings)) else {
            return;
        };
        let changed = &mut self.changed;
        if same(changed.go, &base.go) {
            changed.go = None;
        }
        if same(changed.design_pick, &base.design_pick) {
            changed.design_pick = None;
        }
        if same(changed.design, &base.design) {
            changed.design = None;
        }
        if same(changed.review, &base.review) {
            changed.review = None;
        }
        if same(changed.visual_skips_review, &base.visual_skips_review) {
            changed.visual_skips_review = None;
        }
        if same(changed.try_it, &base.try_it) {
            changed.try_it = None;
        }
        if same(changed.approve, &base.approve) {
            changed.approve = None;
        }
        if same(changed.install, &base.install) {
            changed.install = None;
        }
        if changed.checklist.as_ref() == Some(&base.checklist) {
            changed.checklist = None;
        }
    }

    /// How many settings differ from the template.
    #[must_use]
    pub fn changed_count(&self) -> usize {
        let c = &self.changed;
        [
            c.go.is_some(),
            c.design_pick.is_some(),
            c.design.is_some(),
            c.review.is_some(),
            c.visual_skips_review.is_some(),
            c.try_it.is_some(),
            c.approve.is_some(),
            c.install.is_some(),
            self.install_step.is_some(),
            c.checklist.is_some(),
            self.custom_steps
                .iter()
                .any(|step| step.point == StepPoint::BeforePullRequest),
            self.custom_steps
                .iter()
                .any(|step| step.point == StepPoint::AfterMerge),
        ]
        .into_iter()
        .filter(|changed| *changed)
        .count()
    }
}

fn check_install_step(step: &CustomStep) -> Result<(), Unusable> {
    if step.point != StepPoint::AfterMerge {
        Err(Unusable::StepPoint)
    } else if step.incomplete() {
        Err(Unusable::Step(step.name.clone()))
    } else {
        Ok(())
    }
}

fn same<T: PartialEq>(value: Option<T>, base: &T) -> bool {
    value.is_some_and(|v| &v == base)
}

/// One edit named on the command line: `key=value`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    Go(GoScope),
    DesignPick(DesignPick),
    Design(When),
    Review(When),
    VisualSkipsReview(bool),
    TryIt(When),
    Approve(When),
    Install(When),
    /// Replace one point's list only if the draft still holds the expected steps.
    CustomSteps {
        point: StepPoint,
        from: Vec<CustomStep>,
        to: Vec<CustomStep>,
    },
    /// Replace the saved instructions with a command in the Install stage.
    ReplaceInstall {
        from: Option<CustomStep>,
        step: CustomStep,
    },
    /// The ticked items, replacing the list.
    Ticks(BTreeSet<Risk>),
    SizeOver(Option<u64>),
    Template(Template),
    /// Back to the template's own value for this key.
    Reset(&'static str),
}

/// The setting names an edit can use.
pub const KEYS: [&str; 11] = [
    "go",
    "design_pick",
    "design",
    "review",
    "visual_skips_review",
    "try_it",
    "approve",
    "install",
    "checklist",
    "size_over",
    "template",
];

/// The choice of `all` whose spelling is `value`.
fn choice<T: Copy>(
    key: &str,
    value: &str,
    all: &[T],
    spelling: fn(T) -> &'static str,
) -> Result<T, String> {
    all.iter()
        .copied()
        .find(|choice| spelling(*choice) == value)
        .ok_or_else(|| {
            let choices: Vec<_> = all.iter().map(|choice| spelling(*choice)).collect();
            format!(
                "{value:?} is not a choice for {key}; use {}",
                choices.join(", ")
            )
        })
}

const WHENS: [When; 3] = [When::Always, When::Risky, When::Never];
const GOS: [GoScope; 3] = [GoScope::EveryTicket, GoScope::Epics, GoScope::BugsAndChores];
const PICKS: [DesignPick; 2] = [DesignPick::Owner, DesignPick::Agent];
const TEMPLATES: [Template; 3] = [
    Template::Production,
    Template::Personal,
    Template::Prototyping,
];

impl Edit {
    /// # Errors
    /// An unknown setting or a value that is not one of its choices.
    pub fn parse(text: &str) -> Result<Self, String> {
        let (key, value) = text
            .split_once('=')
            .ok_or_else(|| format!("{text:?} should look like setting=value"))?;
        let key = KEYS
            .into_iter()
            .find(|known| *known == key)
            .ok_or_else(|| format!("{key:?} is not a setting; use one of {}", KEYS.join(", ")))?;
        if value == "template" && key != "template" {
            return Ok(Self::Reset(key));
        }
        let when = || choice(key, value, &WHENS, words::when);
        Ok(match key {
            "go" => Self::Go(choice(key, value, &GOS, words::go)?),
            "design_pick" => Self::DesignPick(choice(key, value, &PICKS, words::pick)?),
            "design" => Self::Design(when()?),
            "review" => Self::Review(when()?),
            "visual_skips_review" => Self::VisualSkipsReview(match value {
                "true" => true,
                "false" => false,
                _ => return Err(format!("{value:?} is not true or false")),
            }),
            "try_it" => Self::TryIt(when()?),
            "approve" => Self::Approve(when()?),
            "install" => Self::Install(when()?),
            "checklist" => Self::Ticks(if value == "none" {
                BTreeSet::new()
            } else {
                value
                    .split(',')
                    .map(|risk| choice(key, risk, &RISKS, words::risk))
                    .collect::<Result<_, _>>()?
            }),
            "size_over" => Self::SizeOver(if value == "none" {
                None
            } else {
                Some(value.parse().map_err(|error: std::num::ParseIntError| {
                    format!("{value:?} is not a number of lines or none ({error})")
                })?)
            }),
            // `key` is one of `KEYS`, and `template` is the last of them.
            _ => Self::Template(choice(key, value, &TEMPLATES, words::template)?),
        })
    }

    /// Applies the edit and drops anything that now equals the template.
    /// # Errors
    /// An unreadable document, or a step edit that doesn't match the current draft or point.
    pub fn apply(&self, document: &mut Document) -> Result<(), Unusable> {
        let current = document.values()?;
        let changed = &mut document.changed;
        match self {
            Self::Go(v) => changed.go = Some(*v),
            Self::DesignPick(v) => changed.design_pick = Some(*v),
            Self::Design(v) => changed.design = Some(*v),
            Self::Review(v) => changed.review = Some(*v),
            Self::VisualSkipsReview(v) => changed.visual_skips_review = Some(*v),
            Self::TryIt(v) => changed.try_it = Some(*v),
            Self::Approve(v) => changed.approve = Some(*v),
            Self::Install(v) => changed.install = Some(*v),
            Self::CustomSteps { point, from, to } => {
                return document.replace_steps(*point, from, to);
            }
            Self::ReplaceInstall { from, step } => {
                if &document.install_step != from {
                    return Err(Unusable::StepsChanged);
                }
                check_install_step(step)?;
                document.install_step = Some(step.clone());
                return Ok(());
            }
            Self::Ticks(ticked) => {
                changed.checklist = Some(ChecklistValue {
                    ticked: ticked.clone(),
                    size_over: current.checklist.size_over,
                });
            }
            Self::SizeOver(limit) => {
                changed.checklist = Some(ChecklistValue {
                    ticked: current.checklist.ticked,
                    size_over: *limit,
                });
            }
            Self::Template(template) => {
                document.template = *template;
                document.template_version = LATEST_TEMPLATE;
            }
            Self::Reset(key) => match *key {
                "go" => changed.go = None,
                "design_pick" => changed.design_pick = None,
                "design" => changed.design = None,
                "review" => changed.review = None,
                "visual_skips_review" => changed.visual_skips_review = None,
                "try_it" => changed.try_it = None,
                "approve" => changed.approve = None,
                "install" => changed.install = None,
                // `parse` never resets the template itself: it names the template to use.
                _ => changed.checklist = None,
            },
        }
        // A template update can bring an inherited value up to an explicit override.
        // An edit to a different setting must not quietly forget that override.
        let explicit = document.changed.clone();
        document.normalize();
        let changed = &mut document.changed;
        let edited = match self {
            Self::Go(_) => "go",
            Self::DesignPick(_) => "design_pick",
            Self::Design(_) => "design",
            Self::Review(_) => "review",
            Self::VisualSkipsReview(_) => "visual_skips_review",
            Self::TryIt(_) => "try_it",
            Self::Approve(_) => "approve",
            Self::Install(_) => "install",
            Self::Ticks(_) | Self::SizeOver(_) => "checklist",
            Self::Reset(key) => key,
            Self::Template(_) | Self::CustomSteps { .. } | Self::ReplaceInstall { .. } => {
                return Ok(());
            }
        };
        macro_rules! retain_override {
            ($field:ident) => {
                if edited != stringify!($field) {
                    changed.$field = explicit.$field;
                }
            };
        }
        retain_override!(go);
        retain_override!(design_pick);
        retain_override!(design);
        retain_override!(review);
        retain_override!(visual_skips_review);
        retain_override!(try_it);
        retain_override!(approve);
        retain_override!(install);
        retain_override!(checklist);
        Ok(())
    }
}
