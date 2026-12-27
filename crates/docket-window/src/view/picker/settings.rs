//! A project's settings screen: opened from the gear in the Projects menu. It reads the project's
//! settings once when it opens and again after each command, so drawing never touches the disk.
//! Every change goes through `docket_core::settings::Store`, the same code `docket settings`
//! uses, so the window and the command write the same files.
use super::{Shell, model, project_type::Types};
use docket_core::{
    rules::{DesignPick, GoScope, Risk, Template, When},
    settings::{
        Edit, Entry, Reading, Saved, Shown, Store, Values,
        format::{ChecklistValue, CustomStep, StepPoint},
    },
};
use gpui::{AppContext, Context, KeyDownEvent, Window};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

mod custom_steps;
mod draw;
mod examples;
mod machine;
mod say;
use machine::{Effect, Event, State};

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

    /// The steps with choices and examples.
    pub(super) const fn editable(self) -> bool {
        matches!(
            self,
            Self::Go | Self::Design | Self::Review | Self::TryIt | Self::Approve
        )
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
    pub(super) state: State,
    pub(super) step: Step,
    /// Narrow window: the step's pane is showing instead of the list.
    pub(super) in_step: bool,
    pub(super) template: Template,
    /// The template's own values, for "Use this".
    pub(super) base: Values,
    pub(super) saved: Values,
    pub(super) draft: Values,
    saved_steps: Vec<CustomStep>,
    draft_steps: Vec<CustomStep>,
    step_form: Option<custom_steps::Form>,
    pub(super) changed: usize,
    pub(super) versions: u32,
    pub(super) follows: bool,
    pub(super) preview: Option<Shown>,
    /// Why settings can't be read, when they can't.
    pub(super) unreadable: Option<String>,
    pub(super) error: Option<String>,
    pub(super) history: Option<Vec<Entry>>,
    pub(super) types: Types,
    /// The preview's optional "Why?" field, saved with the version.
    pub(crate) why: Option<gpui::Entity<crate::editor::Editor>>,
    /// What the field holds, mirrored so a picture can draw it without the live field.
    pub(crate) why_text: String,
    /// Set on the copy a picture is drawn from: the field is open but not live.
    pub(crate) why_static: bool,
}

impl Screen {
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
        Step::Install
        | Step::Checks
        | Step::Releases
        | Step::BeforePullRequest
        | Step::AfterMergeSteps => Vec::new(),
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
        Step::Install
        | Step::Checks
        | Step::Releases
        | Step::BeforePullRequest
        | Step::AfterMergeSteps => 0,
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
        Step::Install
        | Step::Checks
        | Step::Releases
        | Step::BeforePullRequest
        | Step::AfterMergeSteps => false,
    }
}

pub(super) const RISKS: [(Risk, &str); 4] = [
    (Risk::Visual, "A visual change"),
    (Risk::HardToUndo, "Hard to undo"),
    (Risk::NamedFolders, "Named folders"),
    (Risk::NewDependency, "A new outside dependency"),
];

impl Screen {
    pub(crate) fn open(model: &model::Model, root: &Path) -> Self {
        let types = Types::read(model);
        let key = super::project_type::settings_key(model, root);
        let blank = blank();
        let mut screen = Self {
            root: root.to_path_buf(),
            name: model::name(root),
            key: key.clone().unwrap_or_default(),
            data: model.data_dir.clone().unwrap_or_default(),
            state: State::Loading,
            step: Step::Go,
            in_step: false,
            template: Template::Production,
            base: blank.clone(),
            saved: blank.clone(),
            draft: blank,
            saved_steps: Vec::new(),
            draft_steps: Vec::new(),
            step_form: None,
            changed: 0,
            versions: 0,
            follows: false,
            preview: None,
            unreadable: None,
            error: None,
            history: None,
            types,
            why: None,
            why_text: String::new(),
            why_static: false,
        };
        if key.is_some() {
            screen.reload();
        } else {
            screen.unreadable = Some("Cannot find this project's settings".to_owned());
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

    fn store(&self) -> Result<Store, docket_core::settings::Error> {
        Store::at(&self.data, &self.key)
    }

    /// Reads the project's settings again and shows what the store says is happening.
    pub(super) fn reload(&mut self) {
        let Ok(store) = self.store() else {
            self.unreadable = Some("Cannot find this project's settings".to_owned());
            self.see(Event::SeeCantRead);
            return;
        };
        let at = now();
        self.follows = store.follows();
        self.preview = None;
        match store.read(at) {
            Reading::Readable { version, document } => {
                let (Ok(saved), Ok(base)) = (document.values(), document.base()) else {
                    self.unreadable = Some("These settings use an unknown template".to_owned());
                    self.see(Event::SeeCantRead);
                    return;
                };
                self.unreadable = None;
                self.versions = version;
                self.template = document.template;
                self.changed = document.changed_count();
                self.base = Values::of(&base);
                let draft = store.unsaved().and_then(|draft| {
                    draft
                        .values()
                        .map_or(None, |values| Some((values, draft.custom_steps)))
                });
                self.saved_steps = document.custom_steps;
                (self.draft, self.draft_steps) =
                    draft.unwrap_or_else(|| (saved.clone(), self.saved_steps.clone()));
                self.saved = saved;
                let event = match store.phase(at) {
                    docket_core::settings::Phase::Viewing => Event::SeeViewing,
                    docket_core::settings::Phase::Unsaved => Event::SeeUnsaved,
                    docket_core::settings::Phase::Preview => {
                        self.preview = None;
                        if let Ok(shown) = store.preview(at) {
                            self.preview = Some(shown);
                        }
                        Event::SeePreview
                    }
                    docket_core::settings::Phase::CantRead => Event::SeeCantRead,
                };
                self.see(event);
            }
            Reading::Unreadable { reason, .. } => {
                self.unreadable = Some(reason);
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
        differing(&self.saved, &self.draft).saturating_add(steps)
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
                self.error = Some(error.to_string());
                if edits
                    .iter()
                    .any(|edit| matches!(edit, Edit::CustomSteps { .. }))
                {
                    self.reload();
                }
                false
            }
        }
    }

    /// Choose option `n` of the selected step.
    pub(super) fn choose(&mut self, n: usize) {
        if let Some((_, edit)) = options(self.step).into_iter().nth(n) {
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
            Err(error) => self.error = Some(error.to_string()),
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
                self.preview = Some(shown);
                self.state = next.to;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    pub(super) fn keep_editing(&mut self) {
        if let Ok(next) = self.allow(Event::KeepEditing) {
            self.preview = None;
            self.why = None;
            self.state = next.to;
        }
    }

    /// Write exactly what the preview shows. A failed write keeps the edits.
    pub(super) fn save(&mut self, why: Option<&str>) {
        let Ok(next) = self.allow(Event::Save) else {
            return;
        };
        debug_assert!(next.effects.contains(&Effect::Write));
        self.state = next.to;
        match self.store().and_then(|store| store.save(why, now())) {
            Ok(Saved::Written { .. }) => {
                self.see_write(Event::Saved);
                self.why = None;
                self.close_custom_step();
                self.error = None;
                self.reload();
            }
            Ok(Saved::Changed(shown)) => {
                self.see_write(Event::Stale);
                self.reload();
                self.preview = Some(shown);
                self.error =
                    Some("These settings changed since the preview. Check it again.".into());
            }
            Err(error) => {
                self.see_write(Event::SaveFailed);
                self.error = Some(error.to_string());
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
        self.history = match self.history {
            Some(_) => None,
            None => Some(
                self.store()
                    .and_then(|store| store.history())
                    .unwrap_or_else(|_| Vec::new()),
            ),
        };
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

impl Shell {
    /// The gear: opens the project's settings screen.
    pub(super) fn open_settings(&mut self, root: &Path, cx: &mut Context<Self>) {
        self.picker.menu = None;
        if let Some(model) = &self.model {
            self.settings = Some(Screen::open(model, root));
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
        self.with_settings(cx, |s| s.save(why.as_deref()));
    }

    pub(super) fn with_settings(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Screen)) {
        if let Some(screen) = &mut self.settings {
            f(screen);
        }
        cx.notify();
    }

    /// Keys on the settings screen: every control has one.
    pub(crate) fn settings_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let Some(screen) = &self.settings else { return };
        if screen.state != State::Preview && screen.history.is_none() && screen.step_form.is_some()
        {
            match key {
                "escape" => self.with_settings(cx, Screen::close_custom_step),
                "enter" if crate::editor::focused_spot(window, cx).is_some() => {
                    self.apply_custom_step(window, cx);
                }
                "tab" => crate::kit::tab_key(event, window, cx),
                _ => return,
            }
            if key != "tab" {
                cx.stop_propagation();
                window.prevent_default();
            }
            return;
        }
        // Typing a reason: only escape and enter belong to the screen.
        let typing = screen.state == State::Preview
            && screen
                .why
                .as_ref()
                .is_some_and(|e| e.read(cx).focus.is_focused(window));
        if typing && !matches!(key, "escape" | "enter") {
            return;
        }
        let (state, in_step, panel, history, follows, root) = (
            screen.state,
            screen.in_step,
            screen.types.is_open(&screen.root),
            screen.history.is_some(),
            screen.follows,
            screen.root.clone(),
        );
        match key {
            "escape" => {
                if panel {
                    self.close_type_panel();
                    cx.notify();
                } else if history {
                    self.with_settings(cx, Screen::show_history);
                } else if state == State::Preview {
                    self.with_settings(cx, Screen::keep_editing);
                } else if in_step {
                    self.with_settings(cx, |s| s.in_step = false);
                } else {
                    self.close_settings(cx);
                }
            }
            "up" => self.with_settings(cx, |s| s.move_step(false)),
            "down" => self.with_settings(cx, |s| s.move_step(true)),
            "1" | "2" | "3" => {
                let n = key.parse::<usize>().map_or(0, |n| n.saturating_sub(1));
                self.with_settings(cx, |s| s.choose(n));
            }
            "u" => self.with_settings(cx, Screen::use_template),
            "a" if screen.step.custom_point().is_some()
                && !panel
                && !history
                && state != State::Preview =>
            {
                self.open_custom_step(None, window, cx);
            }
            "tab" => crate::kit::tab_key(event, window, cx),
            "d" => self.with_settings(cx, Screen::discard),
            "h" => self.with_settings(cx, Screen::show_history),
            "t" if !follows => self.toggle_type(&root, cx),
            "enter" => match state {
                State::Preview => self.save_settings(cx),
                State::Unsaved | State::Failed => self.preview_settings(window, cx),
                State::Loading | State::Viewing | State::Saving | State::CantRead => {}
            },
            _ => {}
        }
    }
}
