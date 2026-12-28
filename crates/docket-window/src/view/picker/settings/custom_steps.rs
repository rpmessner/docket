//! Draft-only editing of the custom steps at one point of the path.
use super::{Event, Screen, Shell, Step};
use crate::editor::Editor;
use docket_core::settings::{
    Edit,
    format::{CustomStep, StepPoint},
};
use gpui::{AppContext, Context, Entity, KeyDownEvent, Window};

mod flow {
    docket_fsm::machine! {
        states { Closed, Editing }
        events { Open, Submit, Close }
        effects { Show, Validate, Clear }
        refusals { NotEditing }
        transitions {
            Closed | Editing + Open => Editing / [Show];
            Editing + Submit => Editing / [Validate];
            Editing + Close => Closed / [Clear];
            Closed + Close => Closed;
        }
        refuse { Closed + Submit => NotEditing; }
    }
}

pub(super) const LABELS: [&str; 3] = ["Name", "Command", "Time limit (seconds)"];
pub(super) const ERRORS: [&str; 3] = [
    "Enter a name.",
    "Enter a command.",
    "Enter a whole number greater than 0.",
];

#[derive(Clone)]
enum Target {
    Custom {
        point: StepPoint,
        index: Option<usize>,
        original: Vec<CustomStep>,
    },
    Install {
        from: Option<CustomStep>,
    },
}

#[derive(Clone)]
pub(super) struct Form {
    target: Target,
    pub(super) text: [String; 3],
    pub(super) touched: [bool; 3],
    pub(super) fields: Option<[Entity<Editor>; 3]>,
}

impl Form {
    fn open(point: StepPoint, index: Option<usize>, original: Vec<CustomStep>) -> Option<Self> {
        let existing = match index {
            Some(i) => Some(original.get(i)?),
            None => None,
        };
        let text = Self::field_text(existing);
        Some(Self::new(
            Target::Custom {
                point,
                index,
                original,
            },
            text,
        ))
    }

    fn replacement(from: Option<CustomStep>) -> Self {
        let text = Self::field_text(from.as_ref());
        Self::new(Target::Install { from }, text)
    }

    fn field_text(step: Option<&CustomStep>) -> [String; 3] {
        step.map_or_else(
            || [String::new(), String::new(), "300".into()],
            |step| {
                [
                    step.name.clone(),
                    step.command.clone(),
                    step.limit_seconds.to_string(),
                ]
            },
        )
    }

    const fn new(target: Target, text: [String; 3]) -> Self {
        Self {
            target,
            text,
            touched: [false; 3],
            fields: None,
        }
    }

    pub(super) const fn list_index(&self) -> Option<usize> {
        match &self.target {
            Target::Custom { index, .. } => *index,
            Target::Install { .. } => None,
        }
    }

    pub(super) const fn is_replacement(&self) -> bool {
        matches!(self.target, Target::Install { .. })
    }

    pub(super) const fn is_editing(&self) -> bool {
        match &self.target {
            Target::Custom { index, .. } => index.is_some(),
            Target::Install { from } => from.is_some(),
        }
    }

    pub(super) fn validation(&self) -> Result<CustomStep, [bool; 3]> {
        let [name, command, limit] = &self.text;
        let limit_seconds = match limit.trim().parse() {
            Ok(seconds) if seconds > 0 => Some(seconds),
            Ok(_) | Err(_) => None,
        };
        let errors = [
            name.trim().is_empty(),
            command.trim().is_empty(),
            limit_seconds.is_none(),
        ];
        match limit_seconds {
            Some(limit_seconds) if !errors.into_iter().any(|bad| bad) => Ok(CustomStep {
                name: name.trim().to_owned(),
                command: command.clone(),
                point: match self.target {
                    Target::Custom { point, .. } => point,
                    Target::Install { .. } => StepPoint::AfterMerge,
                },
                limit_seconds,
            }),
            Some(_) | None => Err(errors),
        }
    }

    fn apply(&self) -> Result<Edit, [bool; 3]> {
        let step = self.validation()?;
        Ok(match &self.target {
            Target::Install { from } => Edit::ReplaceInstall {
                from: from.clone(),
                step,
            },
            Target::Custom {
                point,
                index,
                original,
            } => {
                let mut to = original.clone();
                if let Some(slot) = index.and_then(|i| to.get_mut(i)) {
                    *slot = step;
                } else {
                    to.push(step);
                }
                Edit::CustomSteps {
                    point: *point,
                    from: original.clone(),
                    to,
                }
            }
        })
    }
}

pub(super) fn at(steps: &[CustomStep], point: StepPoint) -> impl Iterator<Item = &CustomStep> {
    steps.iter().filter(move |step| step.point == point)
}

impl Screen {
    fn form_allows(&self, event: flow::Event, effect: flow::Effect) -> bool {
        let state = if self.step_form.is_some() {
            flow::State::Editing
        } else {
            flow::State::Closed
        };
        flow::step(state, event).is_ok_and(|next| next.effects.contains(&effect))
    }

    pub(super) fn close_custom_step(&mut self) {
        if self.form_allows(flow::Event::Close, flow::Effect::Clear) {
            self.step_form = None;
        }
    }

    pub(super) fn custom_steps(&self, point: StepPoint) -> Vec<CustomStep> {
        at(&self.draft_steps, point).cloned().collect()
    }

    pub(super) fn remove_custom_step(&mut self, index: usize) {
        let Some(point) = self.step.custom_point() else {
            return;
        };
        let from = self.custom_steps(point);
        if index < from.len() {
            let mut to = from.clone();
            to.remove(index);
            if self.try_edit(&[Edit::CustomSteps { point, from, to }]) {
                self.close_custom_step();
            }
        }
    }

    pub(super) fn reset_custom_steps(&mut self, point: StepPoint) {
        let from = self.custom_steps(point);
        if self.try_edit(&[Edit::CustomSteps {
            point,
            from,
            to: Vec::new(),
        }]) {
            self.close_custom_step();
        }
    }
}

impl Shell {
    pub(super) fn custom_step_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event.keystroke.key.as_str() {
            "escape" => self.with_settings(cx, Screen::close_custom_step),
            "enter" if crate::editor::focused_spot(window, cx).is_some() => {
                self.apply_custom_step(window, cx);
            }
            "tab" => return crate::kit::tab_key(event, window, cx),
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
    }

    pub(super) fn open_custom_step(
        &mut self,
        index: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(form) = self.settings.as_ref().and_then(|screen| {
            let point = screen.step.custom_point()?;
            Form::open(point, index, screen.custom_steps(point))
        }) {
            self.open_step_form(form, window, cx);
        }
    }

    pub(super) fn open_install_replacement(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(screen) = self.settings.as_ref().filter(|screen| {
            screen.step == Step::AfterMergeSteps && !screen.can_choose(Step::Install)
        }) {
            self.open_step_form(
                Form::replacement(screen.draft_install_step.clone()),
                window,
                cx,
            );
        }
    }

    fn open_step_form(&mut self, mut form: Form, window: &mut Window, cx: &mut Context<Self>) {
        let Some(screen) = &mut self.settings else {
            return;
        };
        if screen.allow(Event::Edit).is_err()
            || !screen.form_allows(flow::Event::Open, flow::Effect::Show)
        {
            return;
        }
        let theme = self
            .model
            .as_ref()
            .map_or_else(crate::theme::Theme::default, |m| m.theme);
        let [name, command, limit] = form.text.clone();
        let fields = [
            (0, LABELS[0], name),
            (1, LABELS[1], command),
            (2, LABELS[2], limit),
        ]
        .map(|(i, label, text)| {
            let editor = cx.new(|cx| Editor::settings_field(theme, text, label, cx));
            cx.observe(&editor, move |shell, editor, cx| {
                let Some(form) = shell.settings.as_mut().and_then(|s| s.step_form.as_mut()) else {
                    return;
                };
                if form.fields.as_ref().and_then(|fields| fields.get(i)) != Some(&editor) {
                    return;
                }
                let text = &editor.read(cx).text;
                if let Some((previous, touched)) = form.text.get_mut(i).zip(form.touched.get_mut(i))
                    && *previous != *text
                {
                    previous.clone_from(text);
                    *touched = true;
                    cx.notify();
                }
            })
            .detach();
            editor
        });
        fields[0].read(cx).focus.clone().focus(window, cx);
        form.fields = Some(fields);
        screen.in_step = true;
        screen.step_form = Some(form);
        cx.notify();
    }

    pub(super) fn apply_custom_step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(screen) = &mut self.settings else {
            return;
        };
        if !screen.form_allows(flow::Event::Submit, flow::Effect::Validate) {
            return;
        }
        let Some(form) = &mut screen.step_form else {
            return;
        };
        if let Some(fields) = &form.fields {
            for (text, field) in form.text.iter_mut().zip(fields) {
                text.clone_from(&field.read(cx).text);
            }
        }
        match form.apply() {
            Ok(edit) => {
                if screen.try_edit(&[edit]) {
                    screen.close_custom_step();
                }
            }
            Err(errors) => {
                form.touched.fill(true);
                if let Some(fields) = &form.fields
                    && let Some((_, field)) = errors.into_iter().zip(fields).find(|(bad, _)| *bad)
                {
                    field.read(cx).focus.clone().focus(window, cx);
                }
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_fields_are_named_without_losing_typed_text() {
        let mut form = Form::open(StepPoint::BeforePullRequest, None, vec![]).unwrap();
        form.text = [
            "Build samples".into(),
            "./scripts/build-samples".into(),
            "0".into(),
        ];
        assert_eq!(form.validation(), Err([false, false, true]));
        assert_eq!(form.text, ["Build samples", "./scripts/build-samples", "0"]);
        form.text[2] = "300".into();
        assert_eq!(form.validation().unwrap().limit_seconds, 300);
        form.text = [" ".into(), "\t".into(), "1.5".into()];
        assert_eq!(form.validation(), Err([true, true, true]));
    }
}
