//! One place that works out which stages and approvals apply to a ticket or pull request,
//! and which rule decided each (project settings spec, decision 45). Pure: it reads no file,
//! forge or checkout. Callers gather the facts; this function answers as data.
//!
//! A fact that does not exist yet at a stage is `Fact::NotYet`, which matches no risk.
//! A fact that exists but cannot be read is `Fact::Unreadable`, which counts as a match
//! (decision 8), so it can never loosen a rule.
use serde::{Deserialize, Serialize};

pub mod exception;

/// The starting settings docket ships. Today's three project types are these three templates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Template {
    Production,
    Personal,
    Prototyping,
}

/// How often a switchable step applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    Always,
    /// Only when a risk on the project's checklist matches.
    Risky,
    Never,
}

/// What the owner's Go mark covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoScope {
    EveryTicket,
    /// An epic's mark covers its tickets.
    Epics,
    /// Bugs and chores that are not visual start alone; the rest follow `Epics`.
    BugsAndChores,
}

/// Who picks among design options.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DesignPick {
    Owner,
    Agent,
}

/// The set of risks a project's checklist ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticks(u8);

impl Ticks {
    pub const NONE: Self = Self(0);

    #[must_use]
    pub const fn with(self, risk: Risk) -> Self {
        Self(self.0 | risk.bit())
    }

    #[must_use]
    pub const fn without(self, risk: Risk) -> Self {
        Self(self.0 & !risk.bit())
    }

    #[must_use]
    pub const fn has(self, risk: Risk) -> bool {
        self.0 & risk.bit() != 0
    }
}

/// The project's risk checklist: which kinds of change count as risky. One match is enough.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checklist {
    pub ticked: Ticks,
    /// Lines added plus removed above which a change is risky, when `Risk::Size` is ticked.
    pub size_over: Option<u64>,
}

/// Every setting that decides a stage or an approval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub go: GoScope,
    pub design_pick: DesignPick,
    pub design: When,
    pub review: When,
    /// Visual changes may skip review when `review` would skip them.
    pub visual_skips_review: bool,
    pub try_it: When,
    pub approve: When,
    pub install: When,
    pub checklist: Checklist,
}

impl Settings {
    /// Every item ticked except size.
    pub const CHECKLIST: Checklist = Checklist {
        ticked: Ticks::NONE
            .with(Risk::Visual)
            .with(Risk::HardToUndo)
            .with(Risk::NamedFolders)
            .with(Risk::NewDependency),
        size_over: None,
    };

    #[must_use]
    pub const fn template(template: Template) -> Self {
        match template {
            Template::Production => Self::from_factory_type(true, true),
            Template::Personal => Self::from_factory_type(false, true),
            Template::Prototyping => Self::from_factory_type(false, false),
        }
    }

    /// Settings for a type of the factory's merge table, which says only whether the owner
    /// approves and whether a review is needed. Every other setting is the templates' shared value.
    #[must_use]
    pub const fn from_factory_type(owner_approve: bool, review: bool) -> Self {
        Self {
            go: GoScope::Epics,
            design_pick: DesignPick::Owner,
            design: When::Always,
            review: if review { When::Always } else { When::Never },
            visual_skips_review: false,
            try_it: When::Always,
            approve: if owner_approve {
                When::Always
            } else {
                When::Never
            },
            install: When::Always,
            checklist: Self::CHECKLIST,
        }
    }
}

impl When {
    /// 2 asks most often, 0 least.
    const fn strictness(self) -> u8 {
        match self {
            Self::Always => 2,
            Self::Risky => 1,
            Self::Never => 0,
        }
    }

    const fn stricter(self, other: Self) -> Self {
        if other.strictness() > self.strictness() {
            other
        } else {
            self
        }
    }
}

impl Ticks {
    const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl Settings {
    /// The stricter of two rule sets (decision 38), setting by setting: the step that applies
    /// more often wins, every risk tick on either side applies, and the smaller size limit
    /// applies. It never allows what either side refuses.
    #[must_use]
    pub const fn stricter(self, other: Self) -> Self {
        let approve = self.approve.stricter(other.approve);
        let mut ticked = self.checklist.ticked.union(other.checklist.ticked);
        // "Never" still asks for a one-way change and protected folders (decision 9). When the
        // other side makes the combined Approve "risky", those two have to stay on the list.
        if matches!(approve, When::Risky)
            && (matches!(self.approve, When::Never) || matches!(other.approve, When::Never))
        {
            ticked = ticked.with(Risk::HardToUndo).with(Risk::NamedFolders);
        }
        Self {
            go: match (self.go, other.go) {
                (GoScope::EveryTicket, _) | (_, GoScope::EveryTicket) => GoScope::EveryTicket,
                (GoScope::Epics, _) | (_, GoScope::Epics) => GoScope::Epics,
                (GoScope::BugsAndChores, GoScope::BugsAndChores) => GoScope::BugsAndChores,
            },
            design_pick: match (self.design_pick, other.design_pick) {
                (DesignPick::Agent, DesignPick::Agent) => DesignPick::Agent,
                _ => DesignPick::Owner,
            },
            design: self.design.stricter(other.design),
            review: self.review.stricter(other.review),
            visual_skips_review: self.visual_skips_review && other.visual_skips_review,
            try_it: self.try_it.stricter(other.try_it),
            approve,
            install: self.install.stricter(other.install),
            checklist: Checklist {
                ticked,
                size_over: match (self.checklist.size_over, other.checklist.size_over) {
                    (Some(a), Some(b)) => Some(if a < b { a } else { b }),
                    (Some(limit), None) | (None, Some(limit)) => Some(limit),
                    (None, None) => None,
                },
            },
        }
    }
}

/// A fact about a change, which may not exist yet or may not be readable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fact<T = bool> {
    /// Nothing at this stage can say yet. Never a match.
    #[default]
    NotYet,
    /// It exists and cannot be read. A match.
    Unreadable,
    Known(T),
}

/// A ticket's type, as far as Go and the checklist care.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Bug,
    Chore,
    #[default]
    Other,
}

/// What the ticket says. Available from the first stage on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ticket {
    pub kind: Kind,
    pub visual: bool,
    pub hard_to_undo: bool,
    pub in_epic: bool,
}

impl Ticket {
    /// What a stored ticket says: its type, whether it is a visual change (an unanswered
    /// Visual change counts as one, as it does at merge today), and whether an epic covers it.
    /// The ticket does not carry a hard-to-undo mark yet.
    #[must_use]
    pub fn read(repository: &crate::Repository, ticket: &crate::Ticket) -> Self {
        use crate::{ticket::TicketType, work_approval};
        Self {
            kind: match ticket.ticket_type {
                TicketType::Bug => Kind::Bug,
                TicketType::Chore => Kind::Chore,
                TicketType::Epic
                | TicketType::Feature
                | TicketType::Task
                | TicketType::Decision => Kind::Other,
            },
            visual: !matches!(
                work_approval::check(ticket).visual,
                Some(work_approval::Visual::No)
            ),
            hard_to_undo: false,
            in_epic: repository
                .initiative(&ticket.id)
                .is_some_and(|epic| epic != ticket.id),
        }
    }
}

/// Whether evidence the merge needs exists at the evaluated head.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Evidence {
    #[default]
    NotYet,
    Met,
    Unmet,
    Unreadable,
}

/// The change as it stands: the finished build's changes, then the pull request at merge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pull {
    pub one_way: Fact,
    pub named_folders: Fact,
    pub new_dependency: Fact,
    pub size: Fact<u64>,
    pub gate: Evidence,
    pub review: Evidence,
}

/// The stages a change can go through, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    Select,
    Prepare,
    Design,
    Build,
    Review,
    TryIt,
    Publish,
    MergeApproval,
    Integrate,
    Install,
    CloseOut,
}

/// The setting that decided an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    /// Not switchable: the stage always runs.
    Fixed,
    Go,
    Design,
    Review,
    VisualReview,
    TryIt,
    Approve,
    Install,
    /// Decision 9: kept when Approve is never.
    ProtectedAlways,
}

/// One checklist item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    Visual,
    HardToUndo,
    NamedFolders,
    NewDependency,
    Size,
}

impl Risk {
    const fn bit(self) -> u8 {
        match self {
            Self::Visual => 1,
            Self::HardToUndo => 2,
            Self::NamedFolders => 4,
            Self::NewDependency => 8,
            Self::Size => 16,
        }
    }
}

/// Why a risk counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Hit {
    Matched,
    /// The fact could not be read, which counts as a match.
    Unreadable,
}

/// A checklist item that counted, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Counted {
    pub risk: Risk,
    pub hit: Hit,
}

/// The rule that decided one answer: the setting, its value, and the risks that matched.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Why {
    pub setting: Setting,
    /// The setting's value in words: "always", "risky", "never", "visual only", ...
    pub value: &'static str,
    pub risks: Vec<Counted>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket_exception: Option<exception::Exception>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StageAnswer {
    pub stage: Stage,
    pub applies: bool,
    pub why: Why,
}

/// Whether the owner's Go mark starts this ticket by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Start {
    /// The ticket needs its own Go mark.
    OwnMark,
    /// The mark on its epic covers it.
    EpicMark,
    /// A bug or chore that is not visual starts alone.
    Alone,
}

/// What a merge may rest on when the owner's Approve is not needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Allowance {
    GateAndReview,
    GateOnly,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ApprovalAnswer {
    /// The owner's Approve is needed.
    pub owner_needed: bool,
    /// Every rule that asks for it; the strictest wins, so any one is enough.
    pub because: Vec<Why>,
    /// A review at the head is part of the merge's evidence.
    pub review_needed: bool,
    /// Set when the owner is not needed and the evidence is met.
    pub without_owner: Option<Allowance>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Answer {
    pub start: Start,
    pub start_why: Why,
    /// Who picks among design options; set only when the design stage applies.
    pub design_pick: Option<DesignPick>,
    pub stages: Vec<StageAnswer>,
    pub approval: ApprovalAnswer,
}

impl Answer {
    /// Whether `stage` applies.
    #[must_use]
    pub fn applies(&self, stage: Stage) -> bool {
        self.stages
            .iter()
            .any(|answer| answer.stage == stage && answer.applies)
    }
}

const fn word(when: When) -> &'static str {
    match when {
        When::Always => "always",
        When::Risky => "risky",
        When::Never => "never",
    }
}

fn hit<T>(fact: Fact<T>, matches: impl FnOnce(T) -> bool) -> Option<Hit> {
    match fact {
        Fact::NotYet => None,
        Fact::Unreadable => Some(Hit::Unreadable),
        Fact::Known(value) => matches(value).then_some(Hit::Matched),
    }
}

fn flag(fact: Fact) -> Option<Hit> {
    hit(fact, |on| on)
}

/// The checklist items that match. `changes` is false for a stage that sees the ticket only.
fn risks(checklist: Checklist, ticket: Ticket, pull: Option<&Pull>, changes: bool) -> Vec<Counted> {
    let pull = pull.filter(|_| changes);
    let mut found = Vec::new();
    if checklist.ticked.has(Risk::Visual) && ticket.visual {
        found.push(Counted {
            risk: Risk::Visual,
            hit: Hit::Matched,
        });
    }
    if checklist.ticked.has(Risk::HardToUndo) {
        let own = ticket.hard_to_undo.then_some(Hit::Matched);
        if let Some(hit) = own.or_else(|| pull.and_then(|pull| flag(pull.one_way))) {
            found.push(Counted {
                risk: Risk::HardToUndo,
                hit,
            });
        }
    }
    if checklist.ticked.has(Risk::NamedFolders)
        && let Some(hit) = pull.and_then(|pull| flag(pull.named_folders))
    {
        found.push(Counted {
            risk: Risk::NamedFolders,
            hit,
        });
    }
    if checklist.ticked.has(Risk::NewDependency)
        && let Some(hit) = pull.and_then(|pull| flag(pull.new_dependency))
    {
        found.push(Counted {
            risk: Risk::NewDependency,
            hit,
        });
    }
    if checklist.ticked.has(Risk::Size)
        && let (Some(limit), Some(pull)) = (checklist.size_over, pull)
        && let Some(hit) = hit(pull.size, |lines| lines > limit)
    {
        found.push(Counted {
            risk: Risk::Size,
            hit,
        });
    }
    found
}

/// Install runs after the merge: a missing change fact is unreadable, not a reason to skip.
fn install_risks(checklist: Checklist, ticket: Ticket, pull: Option<&Pull>) -> Vec<Counted> {
    fn after_merge<T>(fact: Fact<T>) -> Fact<T> {
        match fact {
            Fact::NotYet => Fact::Unreadable,
            Fact::Unreadable | Fact::Known(_) => fact,
        }
    }

    let pull = pull.copied().unwrap_or_default();
    let finished = Pull {
        one_way: after_merge(pull.one_way),
        named_folders: after_merge(pull.named_folders),
        new_dependency: after_merge(pull.new_dependency),
        size: after_merge(pull.size),
        ..pull
    };
    risks(checklist, ticket, Some(&finished), true)
}

/// A switchable stage: `when`, narrowed by the checklist when it is `Risky`.
fn decide(setting: Setting, when: When, found: Vec<Counted>) -> (bool, Why) {
    let applies = match when {
        When::Always => true,
        When::Never => false,
        When::Risky => !found.is_empty(),
    };
    let risks = if when == When::Risky {
        found
    } else {
        Vec::new()
    };
    (
        applies,
        Why {
            setting,
            value: word(when),
            risks,
            ticket_exception: None,
        },
    )
}

fn fixed(stage: Stage) -> StageAnswer {
    StageAnswer {
        stage,
        applies: true,
        why: Why {
            setting: Setting::Fixed,
            value: "always",
            risks: Vec::new(),
            ticket_exception: None,
        },
    }
}

fn visual_only(ticket: Ticket, stage: Stage, setting: Setting) -> Option<StageAnswer> {
    (!ticket.visual).then(|| StageAnswer {
        stage,
        applies: false,
        why: Why {
            setting,
            value: "visual only",
            risks: Vec::new(),
            ticket_exception: None,
        },
    })
}

fn switchable(stage: Stage, (applies, why): (bool, Why)) -> StageAnswer {
    StageAnswer {
        stage,
        applies,
        why,
    }
}

fn start(settings: &Settings, ticket: Ticket) -> (Start, Why) {
    let (start, value) = match settings.go {
        GoScope::EveryTicket => (Start::OwnMark, "every ticket"),
        GoScope::BugsAndChores
            if matches!(ticket.kind, Kind::Bug | Kind::Chore) && !ticket.visual =>
        {
            (Start::Alone, "bugs and chores start alone")
        }
        GoScope::Epics | GoScope::BugsAndChores if ticket.in_epic => {
            (Start::EpicMark, "epics cover their tickets")
        }
        GoScope::Epics | GoScope::BugsAndChores => (Start::OwnMark, "epics cover their tickets"),
    };
    (
        start,
        Why {
            setting: Setting::Go,
            value,
            risks: Vec::new(),
            ticket_exception: None,
        },
    )
}

fn approval(
    settings: &Settings,
    ticket: Ticket,
    pull: Option<&Pull>,
    keep_protections: bool,
) -> ApprovalAnswer {
    let found = risks(settings.checklist, ticket, pull, true);
    let mut because = Vec::new();
    if settings.approve == When::Always {
        because.push(Why {
            setting: Setting::Approve,
            value: "always",
            risks: Vec::new(),
            ticket_exception: None,
        });
    }
    if settings.approve == When::Risky && !found.is_empty() {
        because.push(Why {
            setting: Setting::Approve,
            value: "risky",
            risks: found,
            ticket_exception: None,
        });
    }
    // Decision 9: with Approve on never, a one-way change and a change to protected folders
    // still need it, and so does a change whose files cannot be read.
    let always = pull.map_or_else(Vec::new, |pull| {
        [
            (Risk::HardToUndo, pull.one_way),
            (Risk::NamedFolders, pull.named_folders),
        ]
        .into_iter()
        .filter_map(|(risk, fact)| flag(fact).map(|hit| Counted { risk, hit }))
        .collect::<Vec<_>>()
    });
    if (settings.approve == When::Never || keep_protections)
        && because.is_empty()
        && !always.is_empty()
    {
        because.push(Why {
            setting: Setting::ProtectedAlways,
            value: "always",
            risks: always,
            ticket_exception: None,
        });
    }
    let review_needed = settings.review != When::Never;
    let owner_needed = !because.is_empty();
    let evidence = pull.is_some_and(|pull| {
        pull.gate == Evidence::Met && (!review_needed || pull.review == Evidence::Met)
    });
    ApprovalAnswer {
        owner_needed,
        because,
        review_needed,
        without_owner: (!owner_needed && evidence).then_some(if review_needed {
            Allowance::GateAndReview
        } else {
            Allowance::GateOnly
        }),
    }
}

/// What applies to `ticket` under `settings`, and for a pull request, what it needs to merge.
#[must_use]
pub fn answer(settings: &Settings, ticket: Ticket, pull: Option<&Pull>) -> Answer {
    answer_with_exceptions(settings, ticket, pull, &[])
}

/// What applies after considering the ticket's exceptions. For running builds `settings`
/// must be the stricter of the build's copy and today's project settings.
#[must_use]
pub fn answer_with_exceptions(
    settings: &Settings,
    ticket: Ticket,
    pull: Option<&Pull>,
    exceptions: &[exception::Exception],
) -> Answer {
    let mut effective = exception::effective(*settings, exceptions);
    if ticket.visual && !effective.visual_skips_review && effective.review == When::Never {
        effective.review = settings.review;
    }
    let keep_protections = exceptions.iter().any(|change| {
        use exception::{Actor, Choice};
        let field = change.choice.field();
        change.by == Actor::Owner
            && change.direction == crate::settings::Direction::Looser
            && matches!(change.choice, Choice::Approve(_) | Choice::Review(_))
            && field.value(*settings) != field.value(effective)
    });
    let mut answer = evaluate(&effective, ticket, pull, keep_protections);
    for change in exceptions {
        use exception::Field;
        let field = change.choice.field();
        if field.value(*settings) == field.value(effective) {
            continue;
        }
        let setting = match field {
            Field::Go => Setting::Go,
            Field::Design => Setting::Design,
            Field::Review => Setting::Review,
            Field::TryIt => Setting::TryIt,
            Field::Approve => Setting::Approve,
        };
        for why in std::iter::once(&mut answer.start_why)
            .chain(answer.stages.iter_mut().map(|stage| &mut stage.why))
            .chain(&mut answer.approval.because)
        {
            if why.setting == setting && why.value != "visual only" {
                why.ticket_exception = Some(*change);
            }
        }
    }
    answer
}

fn evaluate(
    settings: &Settings,
    ticket: Ticket,
    pull: Option<&Pull>,
    keep_protections: bool,
) -> Answer {
    let (start, start_why) = start(settings, ticket);
    let ticket_only = risks(settings.checklist, ticket, pull, false);
    let changes = risks(settings.checklist, ticket, pull, true);
    let design = visual_only(ticket, Stage::Design, Setting::Design).unwrap_or_else(|| {
        switchable(
            Stage::Design,
            decide(Setting::Design, settings.design, ticket_only),
        )
    });
    // Review for a visual change has its own switch: it stays on unless the owner allows a skip.
    let review = if ticket.visual && !settings.visual_skips_review {
        StageAnswer {
            stage: Stage::Review,
            applies: true,
            why: Why {
                setting: Setting::VisualReview,
                value: "always",
                risks: Vec::new(),
                ticket_exception: None,
            },
        }
    } else {
        switchable(
            Stage::Review,
            decide(Setting::Review, settings.review, changes.clone()),
        )
    };
    let try_it = visual_only(ticket, Stage::TryIt, Setting::TryIt).unwrap_or_else(|| {
        switchable(
            Stage::TryIt,
            decide(Setting::TryIt, settings.try_it, changes),
        )
    });
    let install = switchable(
        Stage::Install,
        decide(
            Setting::Install,
            settings.install,
            if settings.install == When::Risky {
                install_risks(settings.checklist, ticket, pull)
            } else {
                Vec::new()
            },
        ),
    );
    let approval = approval(settings, ticket, pull, keep_protections);
    let approve = StageAnswer {
        stage: Stage::MergeApproval,
        applies: approval.owner_needed,
        why: approval.because.first().cloned().unwrap_or(Why {
            setting: Setting::Approve,
            value: word(settings.approve),
            risks: Vec::new(),
            ticket_exception: None,
        }),
    };
    Answer {
        start,
        start_why,
        design_pick: design.applies.then_some(settings.design_pick),
        stages: vec![
            fixed(Stage::Select),
            fixed(Stage::Prepare),
            design,
            fixed(Stage::Build),
            review,
            try_it,
            fixed(Stage::Publish),
            approve,
            fixed(Stage::Integrate),
            install,
            fixed(Stage::CloseOut),
        ],
        approval,
    }
}

#[cfg(test)]
mod tests;
