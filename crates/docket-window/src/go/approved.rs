use super::{Action, Shell};
use crate::{
    kit,
    theme::{Icon, Theme},
};
use docket_core::{Repository, Ticket};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};

docket_fsm::machine! {
    states { Open, Closed }
    events { Toggle }
    effects {}
    refusals {}
    transitions {
        Open + Toggle => Closed / [];
        Closed + Toggle => Open / [];
    }
    refuse {}
}
#[derive(Default)]
pub(super) struct Disclosure(std::collections::BTreeSet<String>);
pub(super) fn activate(event: &gpui::KeyDownEvent) -> bool {
    !event.is_held && matches!(event.keystroke.key.as_str(), "enter" | "space")
}
pub(super) fn invoke(
    button: gpui::Stateful<Div>,
    cx: &Context<Shell>,
    action: impl Fn(&mut Shell, &mut Context<Shell>) + Clone + 'static,
) -> gpui::Stateful<Div> {
    let keyboard = action.clone();
    button
        .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
            if activate(e) {
                keyboard(s, cx);
                cx.stop_propagation();
            }
        }))
        .on_click(cx.listener(move |s, _, _, cx| action(s, cx)))
}
impl Shell {
    pub(crate) fn approval_tab(
        &mut self,
        e: &gpui::KeyDownEvent,
        w: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if self.decisions_visible() && e.keystroke.key == "tab" {
            if e.keystroke.modifiers.shift {
                w.focus_prev(cx);
            } else {
                w.focus_next(cx);
            }
            cx.stop_propagation();
            cx.notify();
        }
    }
    fn toggle_work(&mut self, key: &str, cx: &mut Context<Self>) {
        let expanded = self
            .machines
            .expanded_mut()
            .unwrap_or(&mut self.go.disclosure.0);
        let from = if expanded.contains(key) {
            State::Open
        } else {
            State::Closed
        };
        let Ok(next) = step(from, Event::Toggle);
        match next.to {
            State::Open => {
                expanded.insert(key.into());
            }
            State::Closed => {
                expanded.remove(key);
            }
        }
        cx.notify();
    }
    pub(super) fn disclose(
        &self,
        key: String,
        content: Div,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Div, bool) {
        let open = self
            .machines
            .expanded()
            .unwrap_or(&self.go.disclosure.0)
            .contains(&key);
        let keyboard = key.clone();
        let face = div()
            .flex()
            .items_center()
            .gap(px(5.))
            .px(px(8.))
            .min_h(px(28.))
            .min_w_0()
            .child(if open { Icon::Down } else { Icon::Right }.draw(12., t.muted))
            .child(content);
        let button = kit::disclosure(face, SharedString::from(key.clone()), "Work details", open)
            .aria_label(key.clone())
            .map(crate::hit!(key.clone()))
            .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                if activate(e) {
                    s.toggle_work(&keyboard, cx);
                    cx.stop_propagation();
                }
            }))
            .on_click(cx.listener(move |s, _, _, cx| s.toggle_work(&key, cx)));
        (
            div().border_b_1().border_color(rgb(t.border)).child(button),
            open,
        )
    }
    pub(super) fn withdrawal_state(&self, ticket: &Ticket) -> super::State {
        if self.build_reading(&ticket.id) == Some(false) {
            self.go.state()
        } else {
            super::State::Locked
        }
    }
    pub(super) fn withdrawal_controls(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        use super::reader::Choice;
        use crate::menu::row;
        let id = &ticket.id;
        let reason = match self.build_reading(id) {
            None => Some("Build state unknown"),
            Some(true) => Some("Locked during a build"),
            Some(false) => None,
        };
        let choices = super::reader::choices(ticket);
        let items = [
            (
                "Move to Backlog",
                Icon::Archive,
                Choice::Move,
                Action::Park(id.clone()),
            ),
            (
                "Remove Go",
                Icon::Error,
                Choice::Remove,
                Action::Remove(id.clone()),
            ),
        ]
        .into_iter()
        .filter(|(_, _, choice, _)| choices.contains(choice))
        .map(|(label, icon, choice, action)| {
            let entry = if let Some(reason) = reason {
                row::Item::refused(label, icon, reason)
            } else {
                row::Item::action(label, icon, move |s, _, cx| s.go_action(&action, cx))
            };
            if choice == Choice::Remove {
                entry.danger()
            } else {
                entry
            }
        })
        .collect();
        let source = repo.go_source(id).filter(|source| source.id != *id);
        let label =
            div().children(source.map(|source| format!("Approved through epic {}", source.id)));
        row::rail(
            &format!("approved-{}", repo.root.display()),
            id,
            label,
            items,
            t,
            cx,
        )
    }
}
