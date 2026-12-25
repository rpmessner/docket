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

/// The newest template table docket ships. Tables of earlier versions stay in `template_at`.
pub const LATEST_TEMPLATE: u32 = 1;

/// The template's settings as of `version`, or `None` for a version this docket does not know.
#[must_use]
pub const fn template_at(template: Template, version: u32) -> Option<Settings> {
    match version {
        1 => Some(Settings::template(template)),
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
    pub checklist: ChecklistValue,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_steps: Vec<CustomStep>,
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
}

impl fmt::Display for Unusable {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(version) => write!(out, "format {version} is newer than this docket reads"),
            Self::TemplateVersion(_, version) => {
                write!(out, "template version {version} is not one this docket knows")
            }
            Self::Malformed(why) => write!(out, "not readable: {why}"),
            Self::Step(name) => write!(out, "custom step {name:?} is incomplete"),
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
            custom_steps: Vec::new(),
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
        document.values()?;
        Ok(document)
    }

    /// The template's own values at the recorded version.
    /// # Errors
    /// A template version this docket does not know.
    pub fn base(&self) -> Result<Settings, Unusable> {
        template_at(self.template, self.template_version)
            .ok_or(Unusable::TemplateVersion(self.template, self.template_version))
    }

    /// The values in force: the template at the recorded version with the changes on top.
    /// # Errors
    /// A template version this docket does not know, or an incomplete custom step.
    pub fn values(&self) -> Result<Values, Unusable> {
        if let Some(step) = self
            .custom_steps
            .iter()
            .find(|s| s.name.trim().is_empty() || s.command.trim().is_empty() || s.limit_seconds == 0)
        {
            return Err(Unusable::Step(step.name.clone()));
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
        if let Some(checklist) = &changed.checklist {
            values.checklist = checklist.clone();
        }
        Ok(values)
    }

    /// Drops every change that equals the template, so `changed` holds only differences.
    pub fn normalize(&mut self) {
        let Ok(base) = self.base().map(|settings| Values::of(&settings)) else {
            return;
        };
        fn same<T: PartialEq>(value: Option<T>, base: T) -> bool {
            value.is_some_and(|v| v == base)
        }
        let changed = &mut self.changed;
        if same(changed.go, base.go) {
            changed.go = None;
        }
        if same(changed.design_pick, base.design_pick) {
            changed.design_pick = None;
        }
        if same(changed.design, base.design) {
            changed.design = None;
        }
        if same(changed.review, base.review) {
            changed.review = None;
        }
        if same(changed.visual_skips_review, base.visual_skips_review) {
            changed.visual_skips_review = None;
        }
        if same(changed.try_it, base.try_it) {
            changed.try_it = None;
        }
        if same(changed.approve, base.approve) {
            changed.approve = None;
        }
        if changed.checklist.as_ref() == Some(&base.checklist) {
            changed.checklist = None;
        }
    }

    /// How many settings differ from the template.
    #[must_use]
    pub fn changed_count(&self) -> usize {
        let c = &self.changed;
        usize::from(c.go.is_some())
            + usize::from(c.design_pick.is_some())
            + usize::from(c.design.is_some())
            + usize::from(c.review.is_some())
            + usize::from(c.visual_skips_review.is_some())
            + usize::from(c.try_it.is_some())
            + usize::from(c.approve.is_some())
            + usize::from(c.checklist.is_some())
    }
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
    /// The ticked items, replacing the list.
    Ticks(BTreeSet<Risk>),
    SizeOver(Option<u64>),
    Template(Template),
    /// Back to the template's own value for this key.
    Reset(&'static str),
}

/// The setting names an edit can use.
pub const KEYS: [&str; 10] = [
    "go",
    "design_pick",
    "design",
    "review",
    "visual_skips_review",
    "try_it",
    "approve",
    "checklist",
    "size_over",
    "template",
];

fn word<T: for<'de> Deserialize<'de>>(key: &str, value: &str) -> Result<T, String> {
    serde_json::from_value(serde_json::Value::String(value.to_owned()))
        .map_err(|_| format!("{value:?} is not a choice for {key}"))
}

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
        Ok(match key {
            "go" => Self::Go(word(key, value)?),
            "design_pick" => Self::DesignPick(word(key, value)?),
            "design" => Self::Design(word(key, value)?),
            "review" => Self::Review(word(key, value)?),
            "visual_skips_review" => Self::VisualSkipsReview(
                value
                    .parse()
                    .map_err(|_| format!("{value:?} is not true or false"))?,
            ),
            "try_it" => Self::TryIt(word(key, value)?),
            "approve" => Self::Approve(word(key, value)?),
            "checklist" => Self::Ticks(if value == "none" {
                BTreeSet::new()
            } else {
                value
                    .split(',')
                    .map(|risk| word::<Risk>(key, risk))
                    .collect::<Result<_, _>>()?
            }),
            "size_over" => Self::SizeOver(if value == "none" {
                None
            } else {
                Some(
                    value
                        .parse()
                        .map_err(|_| format!("{value:?} is not a number of lines or none"))?,
                )
            }),
            "template" => Self::Template(word(key, value)?),
            _ => unreachable!("KEYS lists every setting"),
        })
    }

    /// Applies the edit and drops anything that now equals the template.
    /// # Errors
    /// A document that cannot be read.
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
                // `parse` never resets the template itself: it names the template to use.
                _ => changed.checklist = None,
            },
        }
        document.normalize();
        Ok(())
    }
}

/// The template's name in words, as the screen and commands spell it.
#[must_use]
pub const fn template_word(template: Template) -> &'static str {
    match template {
        Template::Production => "production",
        Template::Personal => "personal",
        Template::Prototyping => "prototyping",
    }
}
