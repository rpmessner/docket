//! Temporary comparison surfaces. No preview navigation is persisted.
use crate::{Shell, editor::Editor, theme::Theme};
use docket_core::{
    Role,
    steps::{Action, OwnerStep, Steps},
};
use gpui::{Div, Entity, SharedString, div, prelude::*, px, rgb};
use std::path::PathBuf;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Variant {
    #[default]
    Off,
    Tab,
    Section,
    Inbox,
}
#[derive(Default, Clone)]
pub(super) struct Preview {
    pub variant: Variant,
    pub selected: bool,
    editor: Option<(String, Entity<Editor>)>,
    pending: Option<String>,
    receipt: Option<(PathBuf, String)>,
}
impl Preview {
    pub(super) fn from_env() -> Self {
        let variant = match std::env::var("DOCKET_STEPS").as_deref() {
            Ok("tab") => Variant::Tab,
            Ok("section") => Variant::Section,
            Ok("inbox") => Variant::Inbox,
            _ => Variant::Off,
        };
        Self {
            variant,
            ..Self::default()
        }
    }
    pub(super) fn snapshot(&self) -> Self {
        Self {
            editor: None,
            ..self.clone()
        }
    }
    pub(super) fn separate(&self) -> bool {
        self.variant == Variant::Tab
    }
}
impl Shell {
    fn owner_rows(&self, index: usize) -> &[OwnerStep] {
        self.model
            .as_ref()
            .and_then(|m| m.steps.get(&m.repos.get(index)?.root))
            .map_or(&[], Vec::as_slice)
    }
    pub(super) fn step_badge(&self, index: usize) -> usize {
        if self.steps.separate() {
            self.owner_rows(index).len()
        } else {
            0
        }
    }
    pub(super) fn inbox_count(&self, index: usize) -> usize {
        self.waiting_count(index)
            .saturating_add(match self.steps.variant {
                Variant::Section | Variant::Inbox => self.owner_rows(index).len(),
                Variant::Off | Variant::Tab => 0,
            })
    }
    pub(super) fn step_list(&self, t: Theme, cx: &Context<Self>) -> Div {
        let rows = self.owner_rows(self.repo);
        let mut list = div().flex().flex_col().flex_none().px_4();
        if self.steps.variant == Variant::Section && !rows.is_empty() {
            list = list.child(
                div()
                    .pt_3()
                    .text_size(px(18.))
                    .text_color(rgb(t.accent))
                    .child(format!("Your steps · {}", rows.len())),
            );
        }
        if let Some((root, text)) = &self.steps.receipt
            && self.repo().is_some_and(|r| r.root == *root)
        {
            list = list.child(div().py_2().child(text.clone()));
        }
        if rows.is_empty() && self.steps.variant != Variant::Section {
            return list.child(div().py_3().child("No open steps for this repo."));
        }
        for record in rows {
            list = list.child(self.step_row(record, t, cx));
        }
        list
    }
    fn step_row(&self, record: &OwnerStep, t: Theme, cx: &Context<Self>) -> Div {
        let row = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap_1()
            .py_2()
            .border_b_1()
            .border_color(rgb(t.border))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .text_size(px(16.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(record.instruction.clone()),
                    )
                    .when_some(record.ticket.clone(), |d, ticket| {
                        d.child(
                            div()
                                .flex_none()
                                .text_size(px(12.))
                                .text_color(rgb(t.muted))
                                .child(ticket),
                        )
                    }),
            )
            .child(
                div()
                    .text_color(rgb(t.muted))
                    .text_size(px(13.))
                    .child(format!("Then: {}", record.then)),
            );
        self.step_actions(record, row, t, cx)
    }
    fn copy_line(id: &str, text: &str, t: Theme, cx: &Context<Self>) -> Div {
        let command = text.to_owned();
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                t.button(
                    SharedString::from(format!("copy-{id}")),
                    "Copy".into(),
                    false,
                )
                .on_click(cx.listener(move |s, _, _, cx| {
                    docket_platform::copy_text(cx, &command);
                    s.steps.receipt = s
                        .repo()
                        .map(|r| (r.root.clone(), "Copied to clipboard.".into()));
                    cx.notify();
                })),
            )
            .child(
                div()
                    .min_w_0()
                    .text_size(px(13.))
                    .text_color(rgb(t.accent))
                    .child(text.to_owned()),
            )
    }
    fn step_actions(&self, record: &OwnerStep, mut row: Div, t: Theme, cx: &Context<Self>) -> Div {
        let id = record.id.clone();
        let mut actions = div().flex().items_center().gap_2().pt_1();
        if let Some(text) = &record.copy {
            let line = Self::copy_line(&id, text, t, cx);
            if self.desk.layout.narrow() && text.len() < 44 {
                actions = actions.child(line);
            } else {
                row = row.child(line);
            }
        }
        actions = actions.child(div().flex_1());
        if self.steps.pending.as_ref() == Some(&id) {
            return row.child(actions.child("Saving…"));
        }
        let key = id.clone();
        if let Some((_, editor)) = self.steps.editor.as_ref().filter(|(key, _)| key == &id) {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child("Why?")
                    .child(div().flex_1().h(px(32.)).child(editor.clone())),
            );
            actions = actions
                .child(
                    t.button("step-cancel", "Cancel".into(), false)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.steps.editor = None;
                            cx.notify();
                        })),
                )
                .child(
                    t.button("step-send", "Send reason".into(), true)
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if let Some((_, field)) = &s.steps.editor {
                                s.respond_step(key.clone(), Some(field.read(cx).text.clone()), cx);
                            }
                        })),
                );
        } else {
            actions = actions
                .child(
                    t.button(
                        SharedString::from(format!("cannot-{id}")),
                        "Cannot do".into(),
                        false,
                    )
                    .on_click(cx.listener(move |s, _, w, cx| {
                        let field = cx.new(|cx| Editor::reason(t, cx));
                        field.read(cx).focus.clone().focus(w, cx);
                        s.steps.editor = Some((key.clone(), field));
                        cx.notify();
                    })),
                )
                .child(
                    t.button(
                        SharedString::from(format!("done-{id}")),
                        "Done".into(),
                        true,
                    )
                    .on_click(cx.listener(move |s, _, _, cx| s.respond_step(id.clone(), None, cx))),
                );
        }
        row.child(actions)
    }
    fn respond_step(&mut self, id: String, reason: Option<String>, cx: &mut Context<Self>) {
        let Some(root) = self.repo().map(|r| r.root.clone()) else {
            return;
        };
        if self.steps.pending.is_some() {
            return;
        }
        if reason.as_ref().is_some_and(|r| r.trim().is_empty()) {
            self.steps.receipt = Some((root, "Enter a reason before sending.".into()));
            cx.notify();
            return;
        }
        self.steps.pending = Some(id.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let target = root.clone();
            let key = id.clone();
            let result = cx
                .background_spawn(async move {
                    let action = reason.as_deref().map_or(Action::Done, Action::CannotDo);
                    Steps::open(&target)?.change(&key, action, Some(Role::Owner))
                })
                .await;
            drop(this.update(cx, |s, cx| {
                s.steps.pending = None;
                let text = match result {
                    Ok(receipt) => {
                        s.last_write = Some(std::time::Instant::now());
                        if let Some(rows) = s.model.as_mut().and_then(|m| m.steps.get_mut(&root)) {
                            rows.retain(|r| r.id != id);
                        }
                        if s.steps.editor.as_ref().is_some_and(|(key, _)| *key == id) {
                            s.steps.editor = None;
                        }
                        receipt.warning.map_or_else(
                            || "Saved and notified the coordinator.".into(),
                            |why| format!("Saved, but the coordinator wasn't notified: {why}"),
                        )
                    }
                    Err(e) => format!("Could not save step: {e}"),
                };
                s.steps.receipt = Some((root, text));
                cx.notify();
            }));
        })
        .detach();
    }
}
