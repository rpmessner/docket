//! Centered pairing sheet over a dimmed window (`docket-6wr`, "Centered sheet").
//! Copy is as approved in the design pack; changing a word is a question first.
use super::{Event, State};
use crate::{Shell, kit, theme::Theme};
use gpui::{Div, ParentElement as _, Styled as _, div, prelude::*, px, rgb};
use std::sync::Arc;

impl Shell {
    /// Open the sheet from the far machine strip or a Setup card. Starts nothing
    /// unless the Rule 1 gate is verified: with the gate closed the button only
    /// shows the existing Setup state.
    pub(crate) fn pairing_open(&mut self, recording: &str, projects: Vec<String>) {
        if !self.machines.signed_gate_enabled() {
            return;
        }
        recording.clone_into(&mut self.pairing.recording);
        self.pairing.projects = projects;
        self.pairing.error = None;
        self.pairing.fire(Event::Open);
    }

    /// Escape and Cancel. Ceremony states discard provisional state; a pairing stays.
    pub(crate) fn pairing_cancel(&mut self) {
        self.pairing.fire(Event::Cancel);
    }

    pub(crate) fn pairing_begin(&mut self) {
        self.pairing.fire(Event::Begin);
    }

    pub(crate) fn pairing_confirm(&mut self) {
        let event = if self.pairing.peer_confirmed {
            Event::ConfirmAfterPeer
        } else {
            Event::Confirm
        };
        self.pairing.fire(event);
    }

    pub(crate) fn pairing_unpair(&mut self) {
        self.pairing.fire(Event::ClickUnpair);
    }

    /// Ask the peer to revoke; an acknowledged revocation closes, otherwise it stays pending.
    pub(crate) fn pairing_confirm_unpair(&mut self) {
        let peer = Arc::clone(&self.pairing.peer);
        let event = if peer.revoke(&self.pairing.recording, 1).is_ok() {
            Event::ConfirmUnpair
        } else {
            Event::ConfirmUnpairOffline
        };
        self.pairing.fire(event);
    }

    pub(crate) fn pairing_retry(&mut self) {
        self.pairing.fire(Event::Retry);
    }

    /// Render the sheet, or nothing when closed. The scrim occludes the window, so
    /// nothing behind the sheet can be clicked during the ceremony.
    pub(crate) fn pairing_sheet(
        &self,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        if !self.pairing.open() {
            return None;
        }
        let (title, pill, mut body, primary, secondary) = self.pairing_copy()?;
        let s = &self.pairing;
        if let Some(error) = &s.error {
            body.push(error.clone());
        }
        let panel = kit::menu_panel(t)
            .flex_none()
            .gap_2()
            .w(px(520.))
            .p_4()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(title)
                    .child(div().text_color(rgb(t.muted)).child(pill)),
            )
            .children(
                body.into_iter()
                    .map(|line| div().text_color(rgb(t.muted)).child(line)),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        kit::secondary(
                            t,
                            "pairing-secondary",
                            secondary.0.clone(),
                            kit::State::Rest,
                        )
                        .map(crate::hit!(secondary.0.clone()))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.pairing_event(secondary.1, cx);
                        })),
                    )
                    .child(
                        kit::primary(t, "pairing-primary", primary.0.clone(), kit::State::Rest)
                            .map(crate::hit!(primary.0.clone()))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.pairing_event(primary.1, cx);
                            })),
                    ),
            );
        Some(
            div()
                .id("pairing-sheet")
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .justify_center()
                .items_start()
                .pt(px(120.))
                .bg(gpui::rgba(0x0000_0080))
                .child(panel),
        )
    }

    /// Escape cancels an open ceremony sheet, on any screen it can appear over.
    pub(crate) fn pairing_key(
        &mut self,
        e: &gpui::KeyDownEvent,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if e.keystroke.key == "escape" && self.pairing.open() {
            cx.stop_propagation();
            window.prevent_default();
            self.pairing_cancel();
            cx.notify();
        }
    }

    fn pairing_event(&mut self, event: Event, cx: &mut Context<Self>) {
        match event {
            Event::Begin => self.pairing_begin(),
            Event::Confirm => self.pairing_confirm(),
            Event::ClickUnpair => self.pairing_unpair(),
            Event::ConfirmUnpair => self.pairing_confirm_unpair(),
            Event::Retry => self.pairing_retry(),
            Event::Cancel => self.pairing_cancel(),
            Event::Open
            | Event::Ready
            | Event::Unreachable
            | Event::ConfirmAfterPeer
            | Event::PeerConfirmed
            | Event::Timeout
            | Event::ConfirmUnpairOffline => {}
        }
        cx.notify();
    }
}

/// Copy for one sheet state: title, status pill, body lines, and the two actions.
type Copy = (
    &'static str,
    &'static str,
    Vec<String>,
    (String, Event),
    (String, Event),
);

impl Shell {
    fn pairing_copy(&self) -> Option<Copy> {
        let s = &self.pairing;
        let direction = format!(
            "{} (Approving · this window) → {} (Recording)",
            s.approving, s.recording
        );
        let scope = format!(
            "Tracked projects ({}) · {}",
            s.projects.len(),
            s.projects.join(" · ")
        );
        Some(match s.state {
            State::Start => (
                "Pair windows for far approval",
                "One-way",
                vec![
                    direction,
                    format!("Allowed projects ({}) · Watch-only repos are excluded", s.projects.len()),
                    format!("One-way only: {} can approve pull requests recorded on {}. Reverse direction needs its own pairing.", s.approving, s.recording),
                ],
                ("Start pairing".into(), Event::Begin),
                ("Cancel".into(), Event::Cancel),
            ),
            State::Connecting => (
                "Pair windows for far approval",
                "Connecting…",
                vec![format!("Exchanging pairing commitments with {}…", s.recording)],
                ("Starting…".into(), Event::Begin),
                ("Cancel".into(), Event::Cancel),
            ),
            State::Compare | State::Waiting => {
                let code = s.code.clone().unwrap_or_default();
                let mut lines = vec![direction, scope, code];
                if s.state == State::Waiting {
                    lines.push("Confirmed here · waiting for the other screen to confirm.".into());
                } else if s.peer_confirmed {
                    lines.push(format!("{} confirmed · check both screens, then confirm here.", s.recording));
                } else {
                    lines.push("Compare this code on both screens in person — never over chat. Both windows must confirm within 2 minutes.".into());
                }
                ("Confirm pairing on both screens", "2:00 left", lines, ("Confirm match".into(), Event::Confirm), ("Cancel".into(), Event::Cancel))
            }
            State::Paired => (
                "Paired",
                "Paired",
                vec![direction, scope, "Approve pull requests on desktop with one click. Unpairing stops new approvals without removing saved ones.".into()],
                ("Close".into(), Event::Cancel),
                ("Unpair".into(), Event::ClickUnpair),
            ),
            State::UnpairConfirm => (
                "Unpair this window",
                "Irreversible",
                vec![direction, scope, format!("Stop new approvals from {}? Approvals already saved stay valid. Pairing again requires confirming on both screens.", s.approving)],
                (format!("Unpair {}", s.approving), Event::ConfirmUnpair),
                ("Keep paired".into(), Event::Cancel),
            ),
            State::RevocationPending => (
                "Revocation pending",
                "Revocation pending",
                vec![direction, format!("Signing stopped on {}, but {} was unreachable. An approval already in flight cannot be recalled. Finish unpairing on {}, then check status here.", s.approving, s.recording, s.recording)],
                ("Check desktop".into(), Event::Cancel),
                ("Close".into(), Event::Cancel),
            ),
            State::Expired => (
                "Pairing timed out",
                "Timed out",
                vec![direction, scope, "Pairing timed out after 2 minutes. Provisional keys were discarded and nothing was paired.".into()],
                ("Start again".into(), Event::Retry),
                ("Close".into(), Event::Cancel),
            ),
            State::Failed => (
                "Pair windows for far approval",
                "Offline",
                vec![format!("Could not reach {} to start pairing. Check the Herdr connection and try again.", s.recording)],
                ("Try again".into(), Event::Retry),
                ("Close".into(), Event::Cancel),
            ),
            State::Closed => return None,
        })
    }
}
