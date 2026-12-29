//! A project's settings screen: opened from the gear in the Projects menu. It reads the project's
//! settings once when it opens and again after each command, so drawing never touches the disk.
//! Every change goes through `docket_core::settings::Store`, the same code `docket settings`
//! uses, so the window and the command write the same files.
use super::{Shell, model, project_type::Types};
use docket_core::{
    rules::{DesignPick, GoScope, Risk, Template, When},
    settings::{
        Choice, Edit, Error, History, Keep, LastGood, Reading, Saved, Shown, Store, SyncStatus,
        Values,
        format::{ChecklistValue, CustomStep, StepPoint},
    },
};
use gpui::{AppContext, Context, KeyDownEvent, Window};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

mod custom_steps;
mod draw;
mod examples;
mod machine;
mod migration;
mod say;
mod setup;
use machine::{Effect, Event, State};
use migration::Migration;
pub(crate) use say::ticket_rule_words;

/// The steps the screen lists, in the order it lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Go,
    Design,
    Review,
    TryIt,
    BeforePullRequest,
    Approve,
    Install,
    AfterMergeSteps,
    Checks,
    Releases,
}

impl Step {
    pub(super) const ALL: [Self; 10] = [
        Self::Go,
        Self::Design,
        Self::Review,
        Self::TryIt,
        Self::BeforePullRequest,
        Self::Approve,
        Self::Install,
        Self::AfterMergeSteps,
        Self::Checks,
        Self::Releases,
    ];

    pub(super) const fn custom_point(self) -> Option<StepPoint> {
        match self {
            Self::BeforePullRequest => Some(StepPoint::BeforePullRequest),
            Self::AfterMergeSteps => Some(StepPoint::AfterMerge),
            Self::Go
            | Self::Design
            | Self::Review
            | Self::TryIt
            | Self::Approve
            | Self::Install
            | Self::Checks
            | Self::Releases => None,
        }
    }
}

/// The limits the size row offers, in lines.
pub(super) const SIZE_LIMITS: [u64; 5] = [100, 200, 400, 800, 1600];

#[derive(Clone)]
pub(crate) struct Screen {
    pub(super) root: PathBuf,
    pub(super) name: String,
    key: String,
    data: PathBuf,
    checkout_and_registry: Option<(PathBuf, PathBuf)>,
    pub(super) sync: SyncStatus,
    pub(super) setup: setup::State,
    pub(super) sync_job: Option<Arc<()>>,
    pub(super) state: State,
    pub(super) step: Step,
    /// Narrow window: the step's pane is showing instead of the list.
    pub(super) in_step: bool,
    install_command: InstallCommand,
    pub(super) template: Template,
    pub(super) next_template_version: Option<u32>,
    /// The template's own values, for "Use this".
    pub(super) base: Values,
    pub(super) saved: Values,
    pub(super) draft: Values,
    pub(super) saved_rules: Values,
    pub(super) draft_rules: Values,
    saved_steps: Vec<CustomStep>,
    draft_steps: Vec<CustomStep>,
    saved_install_step: Option<CustomStep>,
    draft_install_step: Option<CustomStep>,
    step_form: Option<custom_steps::Form>,
    pub(super) changed: usize,
    pub(super) versions: u32,
    pub(super) follows: bool,
    pub(super) preview: Option<Shown>,
    pub(super) last_good: Option<LastGood>,
    pub(super) error: Option<String>,
    pub(super) history: Option<Result<History, String>>,
    pub(super) types: Types,
    migration: Option<Migration>,
    /// The preview's optional "Why?" field, saved with the version.
    pub(crate) why: Option<gpui::Entity<crate::editor::Editor>>,
    /// What the field holds, mirrored so a picture can draw it without the live field.
    pub(crate) why_text: String,
    /// Set on the copy a picture is drawn from: the field is open but not live.
    pub(crate) why_static: bool,
}

impl Screen {
    pub(super) fn showing_preview(&self) -> bool {
        matches!(self.state, State::Preview | State::Conflict)
    }

    /// The copy a picture is drawn from: a live field belongs to the window's app.
    pub(crate) fn for_picture(&self) -> Self {
        let mut copy = self.clone();
        copy.why_static = copy.why.take().is_some();
        if let Some(form) = &mut copy.step_form {
            form.fields = None;
        }
        copy
    }
}

pub(super) fn template_name(template: Template) -> &'static str {
    super::summaries::template_name(template)
}

fn now() -> jiff::Timestamp {
    jiff::Timestamp::now()
}

/// How many settings differ between two sets of values.
pub(super) fn differing(a: &Values, b: &Values) -> usize {
    [
        a.go != b.go,
        a.design_pick != b.design_pick,
        a.design != b.design,
        a.review != b.review,
        a.visual_skips_review != b.visual_skips_review,
        a.try_it != b.try_it,
        a.approve != b.approve,
        a.install != b.install,
        a.checklist.ticked != b.checklist.ticked,
        a.checklist.size_over != b.checklist.size_over,
    ]
    .into_iter()
    .filter(|d| *d)
    .count()
}

/// The choices of a step, in the order they are drawn and numbered.
pub(super) fn options(step: Step) -> Vec<(&'static str, Edit)> {
    let whens = |labels: [&'static str; 3], make: fn(When) -> Edit| {
        vec![
            (labels[0], make(When::Always)),
            (labels[1], make(When::Risky)),
            (labels[2], make(When::Never)),
        ]
    };
    match step {
        Step::Go => vec![
            ("Every ticket", Edit::Go(GoScope::EveryTicket)),
            ("Epics cover their tickets", Edit::Go(GoScope::Epics)),
            (
                "Bugs and chores start alone",
                Edit::Go(GoScope::BugsAndChores),
            ),
        ],
        Step::Design => whens(
            [
                "Always for visual changes",
                "Only for risky changes",
                "Never",
            ],
            Edit::Design,
        ),
        Step::Review => whens(["Always", "Only for risky changes", "Never"], Edit::Review),
        Step::TryIt => whens(["Always", "Only for risky changes", "Never"], Edit::TryIt),
        Step::Approve => whens(
            [
                "Always",
                "Only for risky changes",
                "Never, except one-way changes and protected folders",
            ],
            Edit::Approve,
        ),
        Step::Install => whens(["Always", "Only for risky changes", "Never"], Edit::Install),
        Step::Checks | Step::Releases | Step::BeforePullRequest | Step::AfterMergeSteps => {
            Vec::new()
        }
    }
}

/// Which choice of `step` these values hold.
pub(super) fn chosen(step: Step, v: &Values) -> usize {
    let when = |w: When| match w {
        When::Always => 0,
        When::Risky => 1,
        When::Never => 2,
    };
    match step {
        Step::Go => match v.go {
            GoScope::EveryTicket => 0,
            GoScope::Epics => 1,
            GoScope::BugsAndChores => 2,
        },
        Step::Design => when(v.design),
        Step::Review => when(v.review),
        Step::TryIt => when(v.try_it),
        Step::Approve => when(v.approve),
        Step::Install => when(v.install),
        Step::Checks | Step::Releases | Step::BeforePullRequest | Step::AfterMergeSteps => 0,
    }
}

/// Whether the step's settings differ between two sets of values.
pub(super) fn step_differs(step: Step, a: &Values, b: &Values) -> bool {
    match step {
        Step::Go => a.go != b.go,
        Step::Design => a.design != b.design || a.design_pick != b.design_pick,
        Step::Review => a.review != b.review || a.visual_skips_review != b.visual_skips_review,
        Step::TryIt => a.try_it != b.try_it,
        Step::Approve => {
            a.approve != b.approve
                || a.checklist.ticked != b.checklist.ticked
                || a.checklist.size_over != b.checklist.size_over
        }
        Step::Install => a.install != b.install,
        Step::Checks | Step::Releases | Step::BeforePullRequest | Step::AfterMergeSteps => false,
    }
}

pub(super) const RISKS: [(Risk, &str); 4] = [
    (Risk::Visual, "A visual change"),
    (Risk::HardToUndo, "Hard to undo"),
    (Risk::NamedFolders, "Named folders"),
    (Risk::NewDependency, "A new outside dependency"),
];

#[derive(Clone, Copy)]
enum InstallCommand {
    Declared,
    Unavailable,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct InstallDeclaration {
    target: String,
    install: String,
}

// Dispatch close-out reads this declaration from the committed main checkout, not the worktree files.
fn install_declaration(root: &Path) -> Option<InstallDeclaration> {
    let git = |args: &[&str]| {
        let Ok(out) = Command::new("git").current_dir(root).args(args).output() else {
            return None;
        };
        out.status.success().then_some(out.stdout)
    };
    let entry = git(&[
        "ls-tree",
        "--full-tree",
        "--format=%(objectmode) %(objectname)",
        "HEAD",
        "--",
        ".agents/closeout.toml",
    ])?;
    let Ok(entry) = std::str::from_utf8(&entry) else {
        return None;
    };
    let (mode, blob) = entry.trim_end().split_once(' ')?;
    if !matches!(mode, "100644" | "100755") {
        return None;
    }
    let content = git(&["cat-file", "blob", blob])?;
    let Ok(content) = std::str::from_utf8(&content) else {
        return None;
    };
    let Ok(parsed) = toml::from_str::<InstallDeclaration>(content) else {
        return None;
    };
    (!parsed.target.trim().is_empty() && !parsed.install.trim().is_empty()).then_some(parsed)
}

impl Screen {
    pub(crate) fn open(model: &model::Model, root: &Path) -> Self {
        let types = Types::read(model);
        let key = super::project_type::settings_key(model, root);
        let migration = (|| {
            key.as_ref()?;
            let project = docket_core::settings::store::migration::Project::at(
                model.data_dir.as_deref()?,
                model.registry_dir.as_deref()?,
                &super::project_type::main_of(model, root)?,
                &model.routing.repos,
            );
            Some(Migration::open(project))
        })();
        let blank = blank();
        let mut screen = Self {
            root: root.to_path_buf(),
            name: model::name(root),
            key: key.clone().unwrap_or_default(),
            data: model.data_dir.clone().unwrap_or_default(),
            checkout_and_registry: super::project_type::main_of(model, root)
                .zip(model.registry_dir.clone()),
            sync: SyncStatus::LocalOnly,
            setup: setup::State::Closed,
            sync_job: None,
            state: State::Loading,
            step: Step::Go,
            in_step: false,
            install_command: if key.is_some()
                && super::project_type::main_of(model, root)
                    .is_some_and(|main| install_declaration(&main).is_some())
            {
                InstallCommand::Declared
            } else {
                InstallCommand::Unavailable
            },
            template: Template::Production,
            next_template_version: None,
            base: blank.clone(),
            saved: blank.clone(),
            draft: blank.clone(),
            saved_rules: blank.clone(),
            draft_rules: blank,
            saved_steps: Vec::new(),
            draft_steps: Vec::new(),
            saved_install_step: None,
            draft_install_step: None,
            step_form: None,
            changed: 0,
            versions: 0,
            follows: false,
            preview: None,
            last_good: None,
            error: None,
            history: None,
            types,
            migration,
            why: None,
            why_text: String::new(),
            why_static: false,
        };
        if key.is_some() {
            screen.reload();
        } else {
            screen.see(Event::SeeCantRead);
        }
        screen
    }

    fn see(&mut self, event: Event) {
        if let Ok(next) = machine::step(self.state, event) {
            self.state = next.to;
        }
    }

    /// The machine's answer, without moving.
    fn allow(&self, event: Event) -> Result<machine::Step, machine::Refused> {
        machine::step(self.state, event)
    }

    fn store(&self) -> Result<Store, Error> {
        let store = Store::at(&self.data, &self.key)?;
        Ok(
            if let Some((main, registry)) = &self.checkout_and_registry {
                store.for_checkout(main, registry)
            } else {
                store
            },
        )
    }

    /// Reads the project's settings again and shows what the store says is happening.
    pub(super) fn reload(&mut self) {
        let Ok(store) = self.store() else {
            self.see(Event::SeeCantRead);
            return;
        };
        let at = now();
        self.follows = store.follows();
        if let Some(migration) = &mut self.migration {
            migration.refresh();
        }
        self.sync = store.sync_status();
        self.preview = None;
        self.last_good = None;
        match store.read(at) {
            Reading::Readable { version, document } => {
                let (Ok(saved), Ok(base)) = (document.values(), document.base()) else {
                    self.see(Event::SeeCantRead);
                    return;
                };
                self.versions = version;
                self.template = document.template;
                self.next_template_version = document.template_update_version();
                self.changed = document.changed_count();
                self.base = Values::of(&base);
                let draft = store.unsaved();
                self.saved_rules = match store.example_values(&document, version) {
                    Ok(values) => values,
                    Err(_why) => blank(),
                };
                self.draft_rules = match &draft {
                    Some(draft) => match store.example_values(draft, version) {
                        Ok(values) => values,
                        Err(_why) => blank(),
                    },
                    None => self.saved_rules.clone(),
                };
                self.saved_steps = document.custom_steps;
                self.saved_install_step = document.install_step;
                let event = if draft.is_some() {
                    if self.state != State::CantRead {
                        self.preview = store.last_preview();
                    }
                    match &self.preview {
                        Some(p) if !p.conflicts.is_empty() => Event::SeeConflict,
                        Some(_) => Event::SeePreview,
                        None => Event::SeeUnsaved,
                    }
                } else {
                    Event::SeeViewing
                };
                let draft = draft.and_then(|draft| {
                    draft.values().map_or(None, |values| {
                        Some((values, draft.custom_steps, draft.install_step))
                    })
                });
                (self.draft, self.draft_steps, self.draft_install_step) =
                    draft.unwrap_or_else(|| {
                        (
                            saved.clone(),
                            self.saved_steps.clone(),
                            self.saved_install_step.clone(),
                        )
                    });
                self.saved = saved;
                self.see(event);
            }
            Reading::Unreadable { last_good, .. } => {
                if let Some(good) = &last_good
                    && let Ok(saved) = good.document.values()
                    && let Ok(base) = good.document.base()
                {
                    self.versions = good.version;
                    self.template = good.document.template;
                    self.changed = good.document.changed_count();
                    self.base = Values::of(&base);
                    self.draft = saved.clone();
                    self.saved = saved;
                    self.saved_steps.clone_from(&good.document.custom_steps);
                    self.draft_steps.clone_from(&self.saved_steps);
                    self.saved_install_step
                        .clone_from(&good.document.install_step);
                    self.draft_install_step.clone_from(&self.saved_install_step);
                }
                self.last_good = last_good;
                self.see(Event::SeeCantRead);
            }
        }
    }

    pub(super) fn unsaved_count(&self) -> usize {
        let steps = [StepPoint::BeforePullRequest, StepPoint::AfterMerge]
            .into_iter()
            .filter(|point| {
                !custom_steps::at(&self.saved_steps, *point)
                    .eq(custom_steps::at(&self.draft_steps, *point))
            })
            .count();
        differing(&self.saved, &self.draft)
            .saturating_add(steps)
            .saturating_add(usize::from(
                self.saved_install_step != self.draft_install_step,
            ))
    }

    /// Apply edits to the unsaved settings.
    pub(super) fn edit(&mut self, edits: &[Edit]) {
        self.try_edit(edits);
    }

    fn try_edit(&mut self, edits: &[Edit]) -> bool {
        let Ok(next) = self.allow(Event::Edit) else {
            return false;
        };
        let result = self.store().and_then(|store| store.change(edits, now()));
        match result {
            Ok(_) => {
                debug_assert!(next.effects.contains(&Effect::Change));
                self.error = None;
                self.reload();
                true
            }
            Err(error) => {
                self.command_failed(&error);
                if edits.iter().any(|edit| {
                    matches!(edit, Edit::CustomSteps { .. } | Edit::ReplaceInstall { .. })
                }) {
                    self.reload();
                }
                false
            }
        }
    }

    pub(super) fn can_choose(&self, step: Step) -> bool {
        match step {
            Step::Install => {
                matches!(self.install_command, InstallCommand::Declared)
                    || self.saved_install_step.is_some()
            }
            Step::Checks | Step::Releases | Step::BeforePullRequest | Step::AfterMergeSteps => {
                false
            }
            Step::Go | Step::Design | Step::Review | Step::TryIt | Step::Approve => true,
        }
    }

    /// Choose option `n` of the selected step.
    pub(super) fn choose(&mut self, n: usize) {
        if self.can_choose(self.step)
            && let Some((_, edit)) = options(self.step).into_iter().nth(n)
        {
            self.edit(&[edit]);
        }
    }

    /// Put the template's own choice back for the selected step.
    pub(super) fn use_template(&mut self) {
        if let Some(point) = self.step.custom_point() {
            self.reset_custom_steps(point);
            return;
        }
        let n = chosen(self.step, &self.base);
        self.choose(n);
    }

    pub(super) fn toggle_risk(&mut self, risk: Risk) {
        let mut ticks: BTreeSet<Risk> = self.draft.checklist.ticked.clone();
        if !ticks.remove(&risk) {
            ticks.insert(risk);
        }
        let mut edits = vec![Edit::Ticks(ticks)];
        if risk == Risk::Size {
            let ticked = self.draft.checklist.ticked.contains(&Risk::Size);
            edits.push(Edit::SizeOver(if ticked {
                None
            } else {
                Some(SIZE_LIMITS[2])
            }));
        }
        self.edit(&edits);
    }

    /// Count a pull request over `limit` lines as risky.
    pub(super) fn set_size(&mut self, limit: u64) {
        let mut ticks = self.draft.checklist.ticked.clone();
        ticks.insert(Risk::Size);
        self.edit(&[Edit::Ticks(ticks), Edit::SizeOver(Some(limit))]);
    }

    pub(super) fn use_template_size(&mut self) {
        let base = &self.base.checklist;
        let edits = [
            Edit::Ticks(base.ticked.clone()),
            Edit::SizeOver(base.size_over),
        ];
        self.edit(&edits);
    }

    pub(super) fn discard(&mut self) {
        let Ok(next) = self.allow(Event::Discard) else {
            return;
        };
        debug_assert!(next.effects.contains(&Effect::Discard));
        match self.store().and_then(|store| store.discard(now())) {
            Ok(_) => {
                self.error = None;
                self.why = None;
                self.close_custom_step();
                self.reload();
            }
            Err(error) => self.command_failed(&error),
        }
    }

    pub(super) fn show_preview(&mut self) {
        let Ok(next) = self.allow(Event::ShowPreview) else {
            return;
        };
        debug_assert!(next.effects.contains(&Effect::Preview));
        match self.store().and_then(|store| store.preview(now())) {
            Ok(shown) => {
                self.error = None;
                self.present_preview(shown);
            }
            Err(error) => self.command_failed(&error),
        }
    }

    fn present_preview(&mut self, shown: Shown) {
        self.see(if shown.conflicts.is_empty() {
            Event::SeePreview
        } else {
            Event::SeeConflict
        });
        self.preview = Some(shown);
    }

    fn command_failed(&mut self, error: &Error) {
        if self
            .store()
            .is_ok_and(|store| matches!(store.read(now()), Reading::Unreadable { .. }))
        {
            self.reload();
        } else if self.state == State::Saving {
            self.see(Event::SaveFailed);
        }
        self.error = Some(error.to_string());
    }

    pub(super) fn keep_editing(&mut self) {
        if let Some(shown) = self
            .preview
            .as_ref()
            .filter(|p| p.restores.is_some() || p.template_update.is_some())
        {
            let restore = shown.restores.is_some();
            self.discard();
            if restore && self.state == State::Viewing {
                self.show_history();
            }
        } else if let Ok(next) = self.allow(Event::KeepEditing) {
            self.preview = None;
            self.why = None;
            self.state = next.to;
        }
    }

    /// Write exactly what the preview shows. A failed write keeps the edits.
    pub(super) fn save(&mut self, why: Option<&str>) -> bool {
        let Some(shown) = &self.preview else {
            return false;
        };
        if self.history.is_some() || self.sync_job.is_some() {
            return false;
        }
        let Ok(next) = self.allow(Event::Save) else {
            return false;
        };
        debug_assert!(next.effects.contains(&Effect::Write));
        self.state = next.to;
        match self
            .store()
            .and_then(|store| store.save_shown(shown, why, now()))
        {
            Ok(Saved::Written { .. }) => {
                self.see_write(Event::Saved);
                self.why = None;
                self.close_custom_step();
                self.error = None;
                self.reload();
                true
            }
            Ok(Saved::Changed(shown)) => {
                self.see_write(Event::Stale);
                self.reload();
                if self.state != State::CantRead {
                    self.present_preview(*shown);
                }
                false
            }
            Err(error) => {
                self.command_failed(&error);
                false
            }
        }
    }

    fn see_write(&mut self, event: Event) {
        if let Ok(next) = self.allow(event) {
            self.state = next.to;
        }
    }

    pub(super) fn select(&mut self, step: Step) {
        if self.step != step {
            self.close_custom_step();
        }
        self.step = step;
        self.in_step = true;
    }

    pub(super) fn move_step(&mut self, down: bool) {
        let i = Step::ALL.iter().position(|s| *s == self.step).unwrap_or(0);
        let j = if down {
            i.saturating_add(1)
        } else {
            i.saturating_sub(1)
        };
        if let Some(step) = Step::ALL.get(j).filter(|step| **step != self.step) {
            self.close_custom_step();
            self.step = *step;
        }
    }

    pub(super) fn show_history(&mut self) {
        if let Ok(next) = setup::step(self.setup, setup::Event::Close) {
            self.setup = next.to;
        }
        if self.history.take().is_none() {
            if self.state != State::CantRead
                && self
                    .store()
                    .is_ok_and(|store| matches!(store.read(now()), Reading::Unreadable { .. }))
            {
                self.reload();
            }
            self.history = Some(
                self.store()
                    .and_then(|store| store.browse_history(now()))
                    .map_err(|error| error.to_string()),
            );
        }
    }

    pub(super) fn resolve(&mut self, setting: &str, keep: Keep) {
        let Ok(next) = self.allow(Event::Resolve) else {
            return;
        };
        if self.history.is_some() {
            return;
        }
        debug_assert!(next.effects.contains(&Effect::Resolve));
        match self
            .store()
            .and_then(|store| store.resolve(setting, keep, now()))
        {
            Ok(shown) => {
                self.present_preview(shown);
                self.error = None;
            }
            Err(error) => self.command_failed(&error),
        }
    }

    pub(super) fn retry(&mut self) {
        self.history = None;
        self.error = None;
        self.reload();
    }

    fn begin_special_preview(&mut self, prepare: impl FnOnce(Store) -> Result<Shown, Error>) {
        let Ok(next) = self.allow(Event::BeginSpecialPreview) else {
            return;
        };
        debug_assert!(next.effects.contains(&Effect::Preview));
        match self.store().and_then(prepare) {
            Ok(shown) => {
                self.history = None;
                self.error = None;
                self.present_preview(shown);
            }
            Err(error) => {
                self.command_failed(&error);
                if self.state == State::CantRead {
                    self.history = None;
                }
            }
        }
    }
}

/// What the screen holds before it has read anything.
fn blank() -> Values {
    Values {
        go: GoScope::EveryTicket,
        design_pick: DesignPick::Owner,
        design: When::Always,
        review: When::Always,
        visual_skips_review: false,
        try_it: When::Always,
        approve: When::Always,
        install: When::Always,
        checklist: ChecklistValue {
            ticked: BTreeSet::new(),
            size_over: None,
        },
    }
}

enum SyncWork {
    Publish,
    Answer {
        version: u32,
        key: String,
        choice: Choice,
    },
}

impl Shell {
    fn run_settings_sync(&mut self, work: SyncWork, cx: &mut Context<Self>) {
        let Some(screen) = &mut self.settings else {
            return;
        };
        if screen.sync_job.is_some()
            || matches!(
                screen.sync,
                SyncStatus::LocalOnly | SyncStatus::NoRepository
            )
        {
            return;
        }
        let Ok(store) = screen.store() else {
            return;
        };
        let job = Arc::new(());
        screen.sync_job = Some(Arc::clone(&job));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    match work {
                        SyncWork::Publish => Ok(store.sync(now())),
                        SyncWork::Answer {
                            version,
                            key,
                            choice,
                        } => store.resolve_sync(version, &key, choice, now()),
                    }
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                let Some(screen) = &mut shell.settings else {
                    return;
                };
                if !screen
                    .sync_job
                    .as_ref()
                    .is_some_and(|active| Arc::ptr_eq(active, &job))
                {
                    return;
                }
                screen.sync_job = None;
                screen.reload();
                if let Err(error) = result {
                    screen.error = Some(error.to_string());
                }
                cx.notify();
            }));
        })
        .detach();
    }

    /// The gear: opens the project's settings screen.
    pub(super) fn open_settings(&mut self, root: &Path, cx: &mut Context<Self>) {
        self.picker.menu = None;
        if let Some(model) = &self.model {
            self.settings = Some(Screen::open(model, root));
            self.run_settings_sync(SyncWork::Publish, cx);
        }
        cx.notify();
    }

    pub(crate) fn close_settings(&mut self, cx: &mut Context<Self>) {
        if self.settings.take().is_some() {
            cx.notify();
        }
    }

    /// Open the preview and put the cursor in its "Why?" field.
    pub(super) fn preview_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.with_settings(cx, Screen::show_preview);
        self.focus_reason(window, cx);
    }

    pub(super) fn preview_restore(
        &mut self,
        version: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.with_settings(cx, |s| {
            s.begin_special_preview(|store| store.restore(version, now()));
        });
        self.focus_reason(window, cx);
    }

    pub(super) fn preview_template_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.with_settings(cx, |s| {
            s.begin_special_preview(|store| store.preview_template_update(now()));
        });
        self.focus_reason(window, cx);
    }

    fn focus_reason(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let theme = self
            .model
            .as_ref()
            .map_or_else(crate::theme::Theme::default, |m| m.theme)
            .for_window(window);
        let Some(screen) = &mut self.settings else {
            return;
        };
        if screen.state != State::Preview {
            return;
        }
        if let Some(editor) = &screen.why {
            editor.read(cx).focus.clone().focus(window, cx);
            return;
        }
        // A fresh field starts empty, and only a fresh field needs watching.
        screen.why_text.clear();
        let editor = cx.new(|cx| crate::editor::Editor::reason(theme, cx));
        screen.why = Some(editor.clone());
        editor.read(cx).focus.clone().focus(window, cx);
        cx.observe(&editor, |shell, editor, cx| {
            let text = editor.read(cx).text.clone();
            if let Some(screen) = &mut shell.settings {
                screen.why_text = text;
            }
        })
        .detach();
    }

    /// Save what the preview shows, with the typed reason when there is one.
    pub(super) fn save_settings(&mut self, cx: &mut Context<Self>) {
        let why = self
            .settings
            .as_ref()
            .and_then(|s| s.why.as_ref())
            .map(|e| e.read(cx).text.trim().to_owned())
            .filter(|text| !text.is_empty());
        if self
            .settings
            .as_mut()
            .is_some_and(|screen| screen.save(why.as_deref()))
        {
            self.run_settings_sync(SyncWork::Publish, cx);
        }
        cx.notify();
    }

    pub(super) fn with_settings(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Screen)) {
        if let Some(screen) = &mut self.settings {
            f(screen);
        }
        cx.notify();
    }

    fn change_rule_source(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Screen)) {
        let followed = self.settings.as_ref().is_some_and(|screen| screen.follows);
        self.with_settings(cx, f);
        if followed != self.settings.as_ref().is_some_and(|screen| screen.follows) {
            self.refresh_after_type_change(cx);
        }
    }

    fn settings_overlay_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let Some(screen) = &self.settings else {
            return false;
        };
        if screen.setup == setup::State::Open {
            if key == "escape" {
                self.settings_setup(setup::Event::Close, cx);
            }
        } else if screen.migration.as_ref().is_some_and(Migration::comparing) {
            match key {
                "escape" => self.with_settings(cx, Migration::back),
                "enter" => self.change_rule_source(cx, Migration::confirm),
                _ => {}
            }
        } else {
            return false;
        }
        true
    }

    /// Keys on the settings screen: every control has one.
    pub(crate) fn settings_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        if self.settings_overlay_key(key, cx) {
            return;
        }
        let Some(screen) = &self.settings else { return };
        let may_return = screen.migration.as_ref().is_some_and(Migration::may_return);
        if !screen.showing_preview() && screen.history.is_none() && screen.step_form.is_some() {
            self.custom_step_key(event, window, cx);
            return;
        }
        // Typing a reason: only escape and enter belong to the screen.
        let conflict = screen
            .preview
            .as_ref()
            .and_then(|p| p.conflicts.first())
            .map(|c| c.setting.clone());
        let typing = screen.showing_preview()
            && screen
                .why
                .as_ref()
                .is_some_and(|e| e.read(cx).focus.is_focused(window));
        if typing && !matches!(key, "escape" | "enter") {
            return;
        }
        let (state, preview, in_step, panel, history, follows, root) = (
            screen.state,
            screen.showing_preview(),
            screen.in_step,
            screen.types.is_open(&screen.root),
            screen.history.is_some(),
            screen.follows,
            screen.root.clone(),
        );
        if history && !matches!(key, "escape" | "h") {
            return;
        }
        match key {
            "escape" => {
                if panel {
                    self.close_type_panel();
                    cx.notify();
                } else if history {
                    self.with_settings(cx, Screen::show_history);
                } else if preview {
                    self.with_settings(cx, Screen::keep_editing);
                } else if in_step {
                    self.with_settings(cx, |s| s.in_step = false);
                } else {
                    self.close_settings(cx);
                }
            }
            "up" => self.with_settings(cx, |s| s.move_step(false)),
            "down" => self.with_settings(cx, |s| s.move_step(true)),
            "1" | "2" if state == State::Conflict => {
                if let Some(setting) = conflict {
                    let keep = if key == "1" {
                        Keep::Elsewhere
                    } else {
                        Keep::Mine
                    };
                    self.with_settings(cx, |s| s.resolve(&setting, keep));
                }
            }
            "1" | "2" | "3" if !preview => {
                let n = key.parse::<usize>().map_or(0, |n| n.saturating_sub(1));
                self.with_settings(cx, |s| s.choose(n));
            }
            "u" if !preview => self.with_settings(cx, Screen::use_template),
            "a" if screen.step.custom_point().is_some() && !panel && !history && !preview => {
                self.open_custom_step(None, window, cx);
            }
            "tab" => crate::kit::tab_key(event, window, cx),
            "d" => self.with_settings(cx, Screen::discard),
            "h" => self.with_settings(cx, Screen::show_history),
            "m" if !follows && !panel && !history && state != State::CantRead && !preview => {
                self.with_settings(cx, Migration::compare);
            }
            "t" if !follows && state != State::CantRead && !preview => self.toggle_type(&root, cx),
            "t" if may_return && !history && state == State::Viewing => {
                self.change_rule_source(cx, Migration::return_to_type);
            }
            "p" if state == State::Viewing && screen.next_template_version.is_some() => {
                self.preview_template_update(window, cx);
            }
            "enter" => match state {
                State::Preview => self.save_settings(cx),
                State::Unsaved | State::Failed => self.preview_settings(window, cx),
                State::CantRead => self.with_settings(cx, Screen::retry),
                State::Loading | State::Viewing | State::Conflict | State::Saving => {}
            },
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write};

    fn put(path: PathBuf, text: impl AsRef<[u8]>) {
        fs::File::create_new(path)
            .unwrap()
            .write_all(text.as_ref())
            .unwrap();
    }

    fn git(root: &Path, args: &[&str]) {
        let out = Command::new("git")
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.test",
            ])
            .args(args)
            .current_dir(root)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {:?}", out.stderr);
    }

    fn fixture(declaration: Option<&str>) -> (tempfile::TempDir, Screen) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("harbour-reports");
        let registry = dir.path().join("registry");
        fs::create_dir_all(root.join(".agents")).unwrap();
        fs::create_dir(&registry).unwrap();
        if let Some(text) = declaration {
            put(root.join(".agents/closeout.toml"), text);
        }
        git(&root, &["init", "-qb", "main"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "--allow-empty", "-m", "Fixture"]);
        put(
            registry.join("projects.toml"),
            format!(
                "[[repos]]\nkey = 'harbour-reports'\npath = '{}'\ntype = 'production'\n",
                root.display()
            ),
        );
        let model = model::Model {
            registry_dir: Some(registry),
            data_dir: Some(dir.path().join("data")),
            ..model::Model::default()
        };
        let mut screen = Screen::open(&model, &root);
        assert_eq!(screen.state, State::Viewing, "{:?}", screen.error);
        screen.select(Step::Install);
        (dir, screen)
    }

    #[test]
    fn install_choices_preview_save_and_reset_against_the_template() {
        let (_dir, mut screen) = fixture(Some("target = 'local'\ninstall = 'true'\n"));
        for (index, value, changed) in [
            (2, When::Never, true),
            (0, When::Always, false),
            (1, When::Risky, true),
        ] {
            screen.choose(index);
            assert_eq!(screen.draft.install, value);
            assert_eq!(chosen(Step::Install, &screen.draft), index);
            assert_eq!(
                step_differs(Step::Install, &screen.base, &screen.draft),
                changed
            );
        }
        screen.show_preview();
        let shown = screen
            .preview
            .as_ref()
            .expect("install edit opens a preview");
        assert!(
            shown.preview.looser.iter().any(|line| {
                say::line_words(line) == "Install: Always → Only for risky changes"
            })
        );
        screen.save(None);
        let Reading::Readable { version, document } = screen.store().unwrap().read(now()) else {
            panic!("saved settings must be readable");
        };
        assert_eq!(version, 1);
        assert_eq!(document.changed_count(), 1);
        assert_eq!(document.values().unwrap().install, When::Risky);
        screen.use_template();
        assert_eq!(screen.draft.install, When::Always);
        assert!(!step_differs(Step::Install, &screen.base, &screen.draft));
        assert_eq!(screen.saved.install, When::Risky, "reset is only a draft");
    }

    #[test]
    fn install_without_a_command_offers_no_controls_or_keyboard_edits() {
        for declaration in [None, Some("target = 'local'\ninstall = ' '\n")] {
            let (_dir, mut screen) = fixture(declaration);
            screen.choose(1);
            assert_eq!(screen.unsaved_count(), 0);
            assert_eq!(
                screen.step_summary(Step::Install, &screen.draft),
                "No install command"
            );
            assert_eq!(
                screen.step_description(Step::Install),
                "This project has no install command. Nothing installs after a merge."
            );
            assert!(!screen.can_choose(Step::Install));
        }
    }
}
