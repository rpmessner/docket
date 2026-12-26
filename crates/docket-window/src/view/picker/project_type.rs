//! The type button beside Park: shows a project's merge type and changes it.
//! `docket project-type` makes the same change from a terminal.
use super::{Shell, Theme, kit, model, row, stack};
use crate::theme::Icon;
use docket_core::project_type::{ALWAYS, Current, MergeType};
use gpui::{Div, div, prelude::*, px, rgb};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

docket_fsm::machine! {
    states { Closed, Choosing, Confirming, Saving }
    events { Toggle, PickSafe, PickLoosening, Confirm, Cancel, Saved, Failed }
    effects { Write }
    refusals { NotOpen, Busy }
    transitions {
        Closed + Toggle => Choosing;
        Choosing | Confirming + Toggle => Closed;
        Choosing + PickSafe => Saving / [Write];
        Choosing + PickLoosening => Confirming;
        Confirming + Confirm => Saving / [Write];
        Confirming + Cancel => Choosing;
        Saving + Saved => Closed;
        Saving + Failed => Choosing;
    }
    refuse {
        Saving + Toggle => Busy;
        Closed | Confirming + PickSafe => NotOpen;
        Closed | Confirming + PickLoosening => NotOpen;
        Saving + PickSafe => Busy;
        Saving + PickLoosening => Busy;
        Closed | Choosing + Confirm => NotOpen;
        Closed | Choosing + Cancel => NotOpen;
        Saving + Confirm => Busy;
        Saving + Cancel => Busy;
        Closed | Choosing | Confirming + Saved => NotOpen;
        Closed | Choosing | Confirming + Failed => NotOpen;
    }
}

/// What the button shows for one project.
pub(super) enum Shown<'a> {
    /// A type the factory defines. `set` is false when the settings have no type.
    Known { kind: &'a MergeType, set: bool },
    /// The settings name a type docket does not offer, or cannot be read.
    Unknown(Option<&'a str>),
}

/// The open panel: one project at a time.
#[derive(Clone)]
struct Open {
    root: PathBuf,
    state: State,
    /// The type chosen, while confirming or saving.
    to: Option<String>,
    error: Option<String>,
}

/// Settings read when the picker opens, so drawing never touches the disk.
#[derive(Clone, Default)]
pub(super) struct Types {
    offered: Vec<MergeType>,
    current: BTreeMap<PathBuf, Current>,
    open: Option<Open>,
}

pub(super) fn main_of(model: &model::Model, root: &Path) -> Option<PathBuf> {
    let recorded = model.roots.get(root).unwrap_or(&root.to_path_buf()).clone();
    let Ok(main) = recorded.canonicalize() else {
        return None;
    };
    Some(main)
}

impl Types {
    pub(super) fn read(model: &model::Model) -> Self {
        let dir = model.registry_dir.as_deref();
        let mut current = BTreeMap::new();
        for repo in &model.repos {
            let state = match (dir, main_of(model, &repo.root)) {
                (Some(dir), Some(main)) => docket_core::project_type::current(&main, dir),
                _ => Current::Unreadable,
            };
            current.insert(repo.root.clone(), state);
        }
        Self {
            offered: docket_core::project_type::types(&model.routing.repos),
            current,
            open: None,
        }
    }

    /// The type's name as the owner reads it, for a project that has no saved settings.
    pub(super) fn type_name(&self, root: &Path) -> Option<String> {
        match self.shown(root)? {
            Shown::Known { kind, .. } => Some(kind.name.clone()),
            Shown::Unknown(_) => None,
        }
    }

    fn kind(&self, key: &str) -> Option<&MergeType> {
        self.offered.iter().find(|t| t.key == key)
    }

    /// `None` when the project is not in the settings, so no type can be set.
    pub(super) fn shown(&self, root: &Path) -> Option<Shown<'_>> {
        match self.current.get(root)? {
            Current::Unregistered => None,
            Current::Unset => Some(Shown::Known {
                kind: self.kind("production")?,
                set: false,
            }),
            Current::Set(key) => Some(match self.kind(key) {
                Some(kind) => Shown::Known { kind, set: true },
                None => Shown::Unknown(Some(key)),
            }),
            Current::Unreadable => Some(Shown::Unknown(None)),
        }
    }

    /// Moving to `key` lets agents merge without Approve where they could not before.
    fn loosens(&self, root: &Path, key: &str) -> bool {
        let to_free = self.kind(key).is_some_and(|t| !t.owner_approve);
        let from_free = matches!(
            self.shown(root),
            Some(Shown::Known { kind, .. }) if !kind.owner_approve
        );
        to_free && !from_free
    }

    fn state(&self, root: &Path) -> State {
        self.open
            .as_ref()
            .filter(|open| open.root == root)
            .map_or(State::Closed, |open| open.state)
    }

    /// `step`, when a refusal means there is nothing to do.
    fn apply(&mut self, root: &Path, event: Event) -> Option<Step> {
        let Ok(next) = self.step(root, event) else {
            return None;
        };
        Some(next)
    }

    /// Apply an event to one project's control. Opening another project's panel replaces it.
    fn step(&mut self, root: &Path, event: Event) -> Result<Step, Refused> {
        let next = step(self.state(root), event)?;
        if next.to == State::Closed {
            self.open = None;
        } else {
            let open = self.open.get_or_insert_with(|| Open {
                root: root.to_path_buf(),
                state: State::Closed,
                to: None,
                error: None,
            });
            if open.root != root {
                *open = Open {
                    root: root.to_path_buf(),
                    state: State::Closed,
                    to: None,
                    error: None,
                };
            }
            open.state = next.to;
        }
        Ok(next)
    }
}

impl Shell {
    pub(super) fn toggle_type(&mut self, root: &Path, cx: &mut Context<Self>) {
        let Some(types) = self.type_state() else {
            return;
        };
        types.apply(root, Event::Toggle);
        cx.notify();
    }

    pub(super) fn pick_type(&mut self, root: &Path, key: &str, cx: &mut Context<Self>) {
        let Some(types) = self.type_state() else {
            return;
        };
        let in_force = matches!(
            types.shown(root),
            Some(Shown::Known { kind, .. }) if kind.key == key
        );
        if in_force {
            types.apply(root, Event::Toggle);
            cx.notify();
            return;
        }
        let event = if types.loosens(root, key) {
            Event::PickLoosening
        } else {
            Event::PickSafe
        };
        if let Ok(next) = types.step(root, event) {
            if let Some(open) = &mut types.open {
                open.to = Some(key.to_owned());
                open.error = None;
            }
            self.run_type_effects(root, next, cx);
        }
        cx.notify();
    }

    pub(super) fn confirm_type(&mut self, root: &Path, cx: &mut Context<Self>) {
        let Some(types) = self.type_state() else {
            return;
        };
        if let Ok(next) = types.step(root, Event::Confirm) {
            self.run_type_effects(root, next, cx);
        }
        cx.notify();
    }

    pub(super) fn cancel_type(&mut self, root: &Path, cx: &mut Context<Self>) {
        let Some(types) = self.type_state() else {
            return;
        };
        types.apply(root, Event::Cancel);
        cx.notify();
    }

    /// Escape closes an open panel first, then the picker.
    pub(super) fn close_type_panel(&mut self) -> bool {
        self.type_state()
            .is_some_and(|types| types.open.take().is_some())
    }

    fn type_state(&mut self) -> Option<&mut Types> {
        self.picker.menu.as_mut().map(|menu| &mut menu.types)
    }

    fn run_type_effects(&mut self, root: &Path, next: Step, cx: &mut Context<Self>) {
        for effect in next.effects {
            match effect {
                Effect::Write => self.write_type(root, cx),
            }
        }
    }

    fn write_type(&mut self, root: &Path, cx: &mut Context<Self>) {
        let Some(model) = &self.model else { return };
        let Some(to) = self
            .picker
            .menu
            .as_ref()
            .and_then(|menu| menu.types.open.as_ref()?.to.clone())
        else {
            return;
        };
        let offered = self
            .picker
            .menu
            .as_ref()
            .map_or_else(Vec::new, |menu| menu.types.offered.clone());
        let result = match (model.registry_dir.as_deref(), main_of(model, root)) {
            (Some(dir), Some(main)) => docket_core::project_type::set(&main, &to, &offered, dir)
                .map(|_| docket_core::project_type::current(&main, dir)),
            _ => Err(std::io::Error::other("Cannot find this project's settings")),
        };
        let name = model::name(root);
        let Some(types) = self.type_state() else {
            return;
        };
        match result {
            Ok(current) => {
                types.current.insert(root.to_path_buf(), current);
                types.apply(root, Event::Saved);
                self.refresh_after_type_change(cx);
            }
            Err(e) => {
                let label = types.kind(&to).map_or(to.clone(), |t| t.name.clone());
                types.apply(root, Event::Failed);
                if let Some(open) = &mut types.open {
                    open.error = Some(format!(
                        "Could not change {name} to {label}: {e}. Try again."
                    ));
                }
            }
        }
    }
}

/// The row, with its panel (if any) directly under it.
pub(super) fn beneath(line: Div, panel: Option<Div>) -> Div {
    match panel {
        Some(panel) => stack().child(line).child(panel),
        None => line,
    }
}

fn radio(t: Theme, on: bool) -> Div {
    div()
        .flex_none()
        .size(px(16.))
        .rounded_full()
        .border_1()
        .border_color(rgb(if on { t.accent } else { t.muted }))
        .flex()
        .items_center()
        .justify_center()
        .when(on, |d| {
            d.child(div().size(px(8.)).rounded_full().bg(rgb(t.accent)))
        })
}

/// What the button says, and whether it is a warning. `None` when no type can be set.
fn shown_label(types: &Types, root: &Path) -> Option<(String, bool)> {
    Some(match types.shown(root)? {
        Shown::Known { kind, .. } => (kind.name.clone(), false),
        Shown::Unknown(_) => ("Unknown type".to_owned(), true),
    })
}

/// The button beside Park: the type in force, or "Unknown type" as a warning.
pub(super) fn button(
    t: Theme,
    i: usize,
    root: &Path,
    types: &Types,
    cx: &Context<Shell>,
) -> Option<gpui::Stateful<Div>> {
    let (label, bad) = shown_label(types, root)?;
    let open = types.state(root) != State::Closed;
    let root = root.to_path_buf();
    Some(
        kit::control(
            t,
            ("type", i),
            label,
            kit::Kind::Menu,
            if bad { t.needs_you } else { t.accent },
            open.into(),
        )
        .px_2()
        .gap_1()
        .w(px(128.))
        .justify_between()
        .when(bad, |d| d.text_color(rgb(t.needs_you)))
        .map(crate::hit!(format!(
            "Type {}: {}",
            model::name(&root),
            shown_label(types, &root).map_or_else(String::new, |(text, _)| text)
        )))
        .on_click(cx.listener(move |s, _, _, cx| s.toggle_type(&root, cx))),
    )
}

/// The panel under the row: the choices, or the confirmation after one.
pub(super) fn panel(t: Theme, root: &Path, types: &Types, cx: &Context<Shell>) -> Option<Div> {
    let open = types.open.as_ref().filter(|open| open.root == root)?;
    match open.state {
        State::Closed => None,
        State::Choosing => Some(chooser(t, root, types, open.error.as_deref(), cx)),
        State::Confirming | State::Saving => {
            let to = types.kind(open.to.as_deref()?)?;
            Some(confirm(t, root, to, cx))
        }
    }
}

fn chooser(t: Theme, root: &Path, types: &Types, error: Option<&str>, cx: &Context<Shell>) -> Div {
    let name = model::name(root);
    let shown = types.shown(root);
    let (intro, warn) = match &shown {
        Some(Shown::Unknown(Some(kind))) => (
            format!(
                "{name}'s type \u{201c}{kind}\u{201d} isn't one docket knows. Until you pick one, pull requests need your Approve."
            ),
            true,
        ),
        Some(Shown::Unknown(None)) => (
            format!(
                "{name}'s type can't be read. Until you pick one, pull requests need your Approve."
            ),
            true,
        ),
        Some(Shown::Known { set: false, .. }) => (
            format!("{name} has no type set, so it counts as Production."),
            false,
        ),
        _ => (format!("Type of {name}"), false),
    };
    let current = match shown {
        Some(Shown::Known { kind, .. }) => Some(kind.key.as_str()),
        _ => None,
    };
    let mut d = stack()
        .gap_1()
        .mx_2()
        .mb_2()
        .p_2()
        .rounded_md()
        .bg(rgb(t.background))
        .border_1()
        .border_color(rgb(t.border))
        .map(crate::hit!(format!("Types of {name}")))
        .child(
            div()
                .px_1()
                .text_xs()
                .text_color(rgb(if warn { t.needs_you } else { t.muted }))
                .child(intro),
        );
    for (k, kind) in types.offered.iter().enumerate() {
        let on = current == Some(kind.key.as_str());
        let (path, key) = (root.to_path_buf(), kind.key.clone());
        d = d.child(
            row()
                .id(("type-choice", k))
                .map(crate::hit!(format!("Choose type {} for {name}", kind.name)))
                .items_start()
                .gap_2()
                .px_1()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .hover(|d| d.bg(rgb(t.wash(t.accent, 10))))
                .when(on, |d| d.bg(rgb(t.wash(t.accent, 15))))
                .child(div().mt(px(2.)).child(radio(t, on)))
                .child(
                    stack()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(kind.name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(t.muted))
                                .child(kind.rule.clone()),
                        ),
                )
                .on_click(cx.listener(move |s, _, _, cx| s.pick_type(&path, &key, cx))),
        );
    }
    d.when_some(error, |d, text| {
        d.child(
            div()
                .px_1()
                .text_xs()
                .text_color(rgb(t.needs_you))
                .child(text.to_owned()),
        )
    })
    .child(
        div()
            .px_1()
            .pt_1()
            .text_xs()
            .text_color(rgb(t.muted))
            .child(ALWAYS),
    )
}

fn confirm(t: Theme, root: &Path, to: &MergeType, cx: &Context<Shell>) -> Div {
    let name = model::name(root);
    let (cancel, accept) = (root.to_path_buf(), root.to_path_buf());
    stack()
        .gap_2()
        .mx_2()
        .mb_2()
        .p_3()
        .rounded_md()
        .bg(rgb(t.background))
        .border_1()
        .border_color(rgb(t.needs_you))
        .map(crate::hit!(format!("Confirm type change for {name}")))
        .child(
            row()
                .gap_2()
                .child(Icon::Info.draw(16., t.needs_you))
                .child(
                    div()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(format!("Change {name} to {}?", to.name)),
                ),
        )
        .child(div().child(format!(
            "Agents can then merge {name} pull requests without your Approve. A pull request will need {}.",
            to.needs
        )))
        .child(div().text_xs().text_color(rgb(t.muted)).child(ALWAYS))
        .child(
            row()
                .gap_2()
                .justify_end()
                .child(
                    kit::secondary(t, "type-cancel", "Cancel".into(), kit::State::Rest)
                        .px_2()
                        .map(crate::hit!(format!("Cancel type change for {name}")))
                        .on_click(cx.listener(move |s, _, _, cx| s.cancel_type(&cancel, cx))),
                )
                .child(
                    kit::primary(
                        t,
                        "type-confirm",
                        format!("Change to {}", to.name),
                        kit::State::Rest,
                    )
                    .px_2()
                    .map(crate::hit!(format!("Change {name} to {}", to.name)))
                    .on_click(cx.listener(move |s, _, _, cx| s.confirm_type(&accept, cx))),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_written_except_from_a_pick_or_a_confirmation() {
        for row in TABLE {
            for &from in row.from {
                let writes =
                    step(from, row.event).is_ok_and(|s| s.effects.contains(&Effect::Write));
                assert_eq!(
                    writes,
                    matches!(
                        (from, row.event),
                        (State::Choosing, Event::PickSafe) | (State::Confirming, Event::Confirm)
                    ),
                    "{from:?} + {:?}",
                    row.event
                );
            }
        }
    }

    #[test]
    fn a_confirmation_is_reached_only_by_a_loosening_pick_and_leaves_only_by_a_decision() {
        let into = |to| {
            TABLE
                .iter()
                .filter_map(|row| match row.result {
                    Ok(next) => Some((row, next)),
                    Err(_) => None,
                })
                .filter(move |(_, next)| next.to == to)
                .map(|(row, _)| row.event)
                .collect::<Vec<_>>()
        };
        assert_eq!(into(State::Confirming), [Event::PickLoosening]);
        assert_eq!(into(State::Saving), [Event::PickSafe, Event::Confirm]);
        // A save in flight cannot be closed over or started twice.
        for event in [Event::Toggle, Event::PickSafe, Event::PickLoosening] {
            assert_eq!(step(State::Saving, event), Err(Refused::Busy));
        }
    }
}
