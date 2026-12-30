//! Centered pairing sheet over a dimmed window (`docket-6wr`, "Centered sheet").
//! Copy is as approved in the design pack; changing a word is a question first.
use super::{APPROVING_FALLBACK, Event, ExchangeAction, SCRIM, State};
use crate::{Shell, kit, theme::Theme, view::width};
use docket_core::pull::signed::{
    ApprovalJournal, Direction, PairStatus, PairingRecord, UnavailableKeyProvider,
};
use gpui::{Div, KeyDownEvent, ParentElement as _, Styled as _, Window, div, prelude::*, px, rgb};
use std::{sync::Arc, time::Duration, time::Instant};

/// The Pairing button's label when collapsed: the arrows of a two-way link.
const PAIRING_ICON: &str = "⇆";

/// What a sheet button does. Effects run in `Shell`, outside the table.
#[derive(Clone, Debug)]
pub(crate) enum Action {
    Begin,
    Confirm,
    Cancel,
    Close,
    KeepPaired,
    Unpair,
    ConfirmUnpair,
    Retry,
    Restart,
    Check,
}

impl Action {
    /// Accessible name and test hook for the button this action drives.
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Begin => "Start pairing",
            Self::Confirm => "Confirm match",
            Self::Cancel => "Cancel",
            Self::Close => "Close",
            Self::KeepPaired => "Keep paired",
            Self::Unpair => "Unpair",
            Self::ConfirmUnpair => "Unpair this window",
            Self::Retry => "Try again",
            Self::Restart => "Start again",
            Self::Check => "Check desktop",
        }
    }
}

#[derive(Clone, Copy)]
enum Tone {
    Accent,
    Warn,
    Bad,
    Ok,
}

enum Line {
    Text(String),
    /// The boxed direction card from the picture: who approves what, on which machine.
    Card(String),
    Code(String, String),
    Callout(String, Tone),
}

struct Copy {
    title: &'static str,
    pill: String,
    tone: Tone,
    body: Vec<Line>,
    primary: (String, Action, bool),
    secondary: (String, Action),
    checkboxes: bool,
}

fn tone_color(t: Theme, tone: Tone) -> u32 {
    match tone {
        Tone::Accent => t.accent,
        Tone::Warn => t.needs_you,
        Tone::Bad => t.colors[2],
        Tone::Ok => t.colors[1],
    }
}

/// `m:ss left` for the confirmation window.
fn countdown(left: Duration) -> String {
    let secs = left.as_secs();
    format!("{}:{:02} left", secs / 60, secs % 60)
}

impl Shell {
    /// Label for the far machine strip button, from the pairing records on disk.
    pub(crate) fn pairing_label(&self, recording: &str) -> &'static str {
        match self.pairing_record(recording) {
            Some(PairStatus::Active) => "Paired",
            Some(PairStatus::RevocationPending { .. }) => "Unpair pending",
            _ => "Pair…",
        }
    }

    fn pairing_record(&self, recording: &str) -> Option<PairStatus> {
        self.pairing
            .records()
            .into_iter()
            .find(|r| r.recording_name == recording && r.local_role == Direction::Approving)
            .map(|r| r.status)
    }

    /// Open the sheet from the far strip or a Setup card. The sheet opens on the pairing
    /// already on disk when there is one; a new pairing starts only with the Rule 1 gate on.
    pub(crate) fn pairing_open(&mut self, recording: &str) {
        if self.pairing.open() {
            return;
        }
        self.pairing.route = self.machines.pairing_route(recording);
        self.pairing.role = Direction::Approving;
        APPROVING_FALLBACK.clone_into(&mut self.pairing.approving);
        recording.clone_into(&mut self.pairing.recording);
        self.pairing.error = None;
        let records = self.pairing.records();
        let mine: Vec<&PairingRecord> = records
            .iter()
            .filter(|r| {
                r.local_role == Direction::Approving
                    && (r.recording_name == recording
                        || self
                            .pairing
                            .route
                            .as_ref()
                            .is_some_and(|route| r.store == route.store))
            })
            .collect();
        if let Some(r) = mine.iter().find(|r| matches!(r.status, PairStatus::Active)) {
            self.pairing.approving.clone_from(&r.approving_name);
            self.pairing.recording.clone_from(&r.recording_name);
            self.pairing.pair = Some((r.transcript_id.clone(), r.epoch));
            self.pairing.state = State::Paired;
            return;
        }
        if let Some(r) = mine
            .iter()
            .find(|r| matches!(r.status, PairStatus::RevocationPending { .. }))
        {
            self.pairing.pair = Some((r.transcript_id.clone(), r.epoch));
            self.pairing.state = State::RevocationPending;
            return;
        }
        if !self.machines.signed_gate_enabled() {
            return;
        }
        self.pairing.pair = None;
        self.pairing.projects = self.machines.far_tracked_projects();
        self.pairing.excluded.clear();
        self.pairing.fire(Event::Open);
    }

    /// Escape and Cancel. Ceremony states discard provisional state; a pairing stays.
    pub(crate) fn pairing_cancel(&mut self, cx: &mut Context<Self>) {
        if self.pairing.peer.live()
            && matches!(
                self.pairing.state,
                State::Connecting | State::Compare | State::Waiting
            )
        {
            self.advance_live_pairing(ExchangeAction::Cancel, cx);
        } else if !self.pairing.work.running() {
            self.pairing.fire(Event::Cancel);
        }
    }

    pub(crate) fn pairing_begin(&mut self) {
        if self.pairing.selected().is_empty() {
            return;
        }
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

    /// Ask the far window to revoke, then record the local stop. Acknowledged closes the
    /// sheet; offline leaves Revocation pending on disk until the recording machine finishes.
    pub(crate) fn pairing_confirm_unpair(&mut self) {
        let Some((transcript, epoch)) = self.pairing.pair.clone() else {
            return;
        };
        let event = match self.pairing.role {
            Direction::Approving => self.unpair_approving(&transcript, epoch),
            Direction::Recording => self.unpair_recording(&transcript, epoch),
        };
        if let Some(event) = event {
            self.pairing.fire(event);
        }
    }

    /// Approving side: ask the far window to revoke, then record the local stop.
    fn unpair_approving(&mut self, transcript: &str, epoch: u64) -> Option<Event> {
        let peer = Arc::clone(&self.pairing.peer);
        let acknowledged = peer.revoke(transcript, epoch).is_ok();
        let at = jiff::Timestamp::now();
        let recorded = self.pairing.store().and_then(|store| {
            store.revoke_approving(transcript, epoch, &UnavailableKeyProvider, acknowledged, at)
        });
        if let Err(e) = recorded {
            self.pairing.error = Some(e.to_string());
            return None;
        }
        Some(if acknowledged {
            Event::ConfirmUnpair
        } else {
            Event::ConfirmUnpairOffline
        })
    }

    /// Recording side: revoke locally at the protected lock and retire the epoch, as
    /// `docket pull unpair` does. A failure stays in Unpair confirm with the reason shown.
    fn unpair_recording(&mut self, transcript: &str, epoch: u64) -> Option<Event> {
        let recorded = self.pairing.store().and_then(|trust| {
            let journal = ApprovalJournal::new(trust.root().to_path_buf());
            let now = docket_core::pull::signed::Timestamp::now();
            trust.with_lock(|lock| {
                let record = lock.revoke_recording(transcript, epoch, Direction::Recording, now)?;
                journal.retire_epoch(transcript, epoch)?;
                docket_core::pull::signed::KeyProvider::destroy(
                    &UnavailableKeyProvider,
                    &record.key_handle,
                )
            })
        });
        match recorded {
            Ok(()) => Some(Event::ConfirmUnpair),
            Err(e) => {
                self.pairing.error = Some(e.to_string());
                None
            }
        }
    }

    /// Pairing button on the local screen: an active recording pairing opens Paired; an
    /// incoming request from an approving window opens the comparison.
    pub(crate) fn pairing_open_local(&mut self) {
        if self.pairing.open() {
            return;
        }
        self.pairing.route = None;
        if let Some(comparison) = self.pairing.peer.comparison() {
            self.pairing.role = Direction::Recording;
            self.pairing.pair = None;
            self.pairing.show_live_code(comparison);
            return;
        }
        let records = self.pairing.records();
        let paired = records.iter().find(|r| {
            r.local_role == Direction::Recording && matches!(r.status, PairStatus::Active)
        });
        if let Some(r) = paired {
            self.pairing.role = Direction::Recording;
            r.approving_name.clone_into(&mut self.pairing.approving);
            r.recording_name.clone_into(&mut self.pairing.recording);
            self.pairing.pair = Some((r.transcript_id.clone(), r.epoch));
            self.pairing.state = State::Paired;
            return;
        }
        if let Some(incoming) = self.pairing.peer.incoming() {
            self.pairing.pair = None;
            self.pairing.receive(incoming);
        }
    }

    /// The Pairing button is on the local top bar on every local screen.
    pub(crate) fn pairing_button_shown(&self) -> bool {
        self.machines.legacy_ui() && self.machines.selected.is_none()
    }

    /// Pairing button on the local top bar, collapsed to its icon when the words would take
    /// width another top-bar control needs (`docket-q-238ab94e4228bfdc`, option A). The
    /// render pass decides in `fit_top_bar`, which has the mutable context measuring needs.
    pub(crate) fn pairing_button(&self, bar: Div, t: Theme, cx: &Context<Self>) -> Div {
        if !self.pairing_button_shown() {
            return bar;
        }
        let label = if self.pairing.collapsed {
            PAIRING_ICON.to_owned()
        } else {
            self.pairing_words()
        };
        let waiting = self.pairing.peer.incoming().is_some();
        let button = kit::secondary(t, "pairing-local", label, kit::State::Rest)
            .aria_label("Pairing")
            // First in the top bar's tab order: Add machine stays next to the project tabs,
            // and Projects next to the footer.
            .tab_index(-1)
            .map(crate::hit!("Pairing"))
            .on_click(cx.listener(|s, _, _, cx| {
                s.pairing_open_local();
                Self::start_countdown(cx);
                cx.notify();
            }));
        // The waiting badge sits beside the button, as pictured.
        bar.child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(button)
                .when(waiting, |d| {
                    d.child(
                        div()
                            .px_1p5()
                            .rounded_full()
                            .bg(rgb(t.needs_you))
                            .text_size(px(11.))
                            .text_color(rgb(t.background))
                            .child("1"),
                    )
                }),
        )
    }

    /// The words label: `Pairing`, or `Pairing (n)` for recording pairings on this machine.
    fn pairing_words(&self) -> String {
        let paired = self
            .pairing
            .records()
            .iter()
            .filter(|r| {
                r.local_role == Direction::Recording && matches!(r.status, PairStatus::Active)
            })
            .count();
        if paired == 0 {
            "Pairing".to_owned()
        } else {
            format!("Pairing ({paired})")
        }
    }

    /// How much wider the words make the Pairing button than its icon.
    pub(crate) fn pairing_words_extra(
        &self,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> u32 {
        let button = |label: String| {
            div().child(kit::secondary(
                t,
                "pairing-measure",
                label,
                kit::State::Rest,
            ))
        };
        let words = width(button(self.pairing_words()), window, cx);
        words.saturating_sub(width(button(PAIRING_ICON.to_owned()), window, cx))
    }

    /// Check desktop: close only once the pairing is no longer pending on disk.
    pub(crate) fn pairing_check(&mut self) {
        let Some((transcript, epoch)) = self.pairing.pair.clone() else {
            return;
        };
        let still_pending = self.pairing.records().iter().any(|r| {
            r.transcript_id == transcript
                && r.epoch == epoch
                && matches!(r.status, PairStatus::RevocationPending { .. })
        });
        if still_pending {
            self.pairing.error = Some(format!(
                "{} has not finished unpairing yet. Finish it there, then check again.",
                self.pairing.recording
            ));
        } else {
            self.pairing.pair = None;
            self.pairing.fire(Event::Cancel);
        }
    }

    pub(crate) fn pairing_retry(&mut self) {
        self.pairing.fire(Event::Retry);
    }

    /// Escape cancels an open ceremony sheet, on any screen it can appear over.
    pub(crate) fn pairing_key(
        &mut self,
        e: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if e.keystroke.key == "escape" && self.pairing_ui_open() {
            cx.stop_propagation();
            window.prevent_default();
            self.pairing_cancel(cx);
            cx.notify();
        }
    }

    pub(crate) fn pairing_ui_open(&self) -> bool {
        self.machines.legacy_ui() && self.pairing.open()
    }

    /// Render the sheet, or nothing when closed. The scrim occludes the window, so nothing
    /// behind the sheet can be clicked during the ceremony.
    pub(crate) fn pairing_sheet(
        &self,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        if !self.pairing_ui_open() {
            return None;
        }
        let copy = self.pairing_copy(Instant::now())?;
        let body = self.pairing_body(t, cx, copy.body, copy.checkboxes);
        let (primary_label, primary_action, primary_enabled) = copy.primary;
        let (secondary_label, secondary_action) = copy.secondary;
        // The spinner marks a comparison or a connection still in progress, as pictured.
        let icon = matches!(
            self.pairing.state,
            State::Compare | State::Waiting | State::Connecting
        )
        .then_some(crate::theme::Icon::Working);
        let header = div()
            .flex()
            .justify_between()
            .items_center()
            .child(div().text_color(rgb(t.foreground)).child(copy.title))
            .child(kit::status_receipt(
                copy.pill,
                tone_color(t, copy.tone),
                icon,
            ));
        let actions = div()
            .flex()
            .justify_end()
            .gap_2()
            .child(
                kit::secondary(t, "pairing-secondary", secondary_label, kit::State::Rest)
                    .aria_label(secondary_action.name())
                    .map(crate::hit!(secondary_action.name()))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.pairing_action(&secondary_action, cx);
                    })),
            )
            .child(
                kit::primary(
                    t,
                    "pairing-primary",
                    primary_label,
                    if primary_enabled {
                        kit::State::Rest
                    } else {
                        kit::State::Disabled
                    },
                )
                .aria_label(primary_action.name())
                .map(crate::hit!(primary_action.name()))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if primary_enabled {
                        s.pairing_action(&primary_action, cx);
                    }
                })),
            );
        let panel = kit::menu_panel(t)
            .flex_none()
            .gap_3()
            .w(px(520.))
            .p_4()
            .child(header)
            .child(body)
            .child(actions);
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
                .bg(gpui::rgba(SCRIM))
                .child(panel),
        )
    }

    /// Body lines for the sheet, with the project checkboxes when the state shows them.
    fn pairing_body(
        &self,
        t: Theme,
        cx: &Context<Self>,
        lines: Vec<Line>,
        checkboxes: bool,
    ) -> Div {
        let mut body = div().flex().flex_col().gap_2();
        for line in lines {
            body = body.child(match line {
                Line::Text(text) => div().text_color(rgb(t.muted)).child(text),
                Line::Card(text) => div()
                    .p_2()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(t.border))
                    .bg(rgb(t.well))
                    .text_color(rgb(t.foreground))
                    .child(text),
                Line::Code(first, second) => div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(t.well))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.muted))
                            .child("Verification code · Epoch 1"),
                    )
                    .child(
                        div()
                            .font_family(crate::theme::mono(cx))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.foreground))
                            .child(first),
                    )
                    .child(
                        div()
                            .font_family(crate::theme::mono(cx))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.foreground))
                            .child(second),
                    ),
                Line::Callout(text, tone) => div()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(t.wash(tone_color(t, tone), 14)))
                    .text_color(rgb(tone_color(t, tone)))
                    .child(text),
            });
        }
        if checkboxes {
            let mut list = div().flex().flex_col().gap_1();
            for (i, project) in self.pairing.projects.iter().enumerate() {
                let on = !self.pairing.excluded.contains(project);
                let name = project.clone();
                list = list.child(
                    kit::checkbox(t, ("pairing-project", i), project.clone(), on.into(), false)
                        .map(crate::hit!(format!("Project {project}")))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.pairing_toggle(&name);
                            cx.notify();
                        })),
                );
            }
            body = body.child(list);
        }
        body
    }

    fn pairing_toggle(&mut self, project: &str) {
        if !self.pairing.excluded.remove(project) {
            self.pairing.excluded.insert(project.to_owned());
        }
    }

    /// Copy for the code-comparison states, `Compare` and `Waiting`.
    fn compare_copy(&self, direction: String, scope: String, left: String) -> Copy {
        let s = &self.pairing;

        let code = s.code.clone().unwrap_or_default();
        let (first, second) = code.split_once(' ').unwrap_or((code.as_str(), ""));
        let mut body = vec![
            Line::Card(direction),
            Line::Text(scope),
            Line::Code(first.to_owned(), second.to_owned()),
        ];
        if s.state == State::Waiting {
            body.push(Line::Text(
                "Confirmed here · waiting for the other screen to confirm.".into(),
            ));
        } else if s.peer_confirmed {
            body.push(Line::Text(if s.role == Direction::Recording {
                format!(
                    "{} confirmed · check both screens, then confirm on this machine.",
                    s.approving
                )
            } else {
                format!(
                    "{} confirmed · check both screens, then confirm here.",
                    s.recording
                )
            }));
        } else {
            body.push(Line::Callout(
                        "Compare this code on both screens in person — never over chat. Both windows must confirm within 2 minutes.".into(),
                        Tone::Warn,
                    ));
        }
        Copy {
            title: "Confirm pairing on both screens",
            pill: left,
            tone: Tone::Warn,
            body,
            primary: ("Confirm match".into(), Action::Confirm, true),
            secondary: ("Cancel".into(), Action::Cancel),
            checkboxes: false,
        }
    }

    /// Copy for the recovery states: pending revocation, timed out, offline.
    fn recovery_copy(&self, state: State, direction: String, scope: String) -> Option<Copy> {
        let s = &self.pairing;
        match state {
            State::RevocationPending => Some(Copy {
                title: "Revocation pending",
                pill: "Revocation pending".into(),
                tone: Tone::Warn,
                body: vec![
                    Line::Card(direction),
                    Line::Callout(format!(
                        "Signing stopped on {}, but {} was unreachable. An approval already in flight cannot be recalled. Finish unpairing on {}, then check status here.",
                        s.approving, s.recording, s.recording
                    ), Tone::Warn),
                ],
                primary: ("Check desktop".into(), Action::Check, true),
                secondary: ("Close".into(), Action::Close),
                checkboxes: false,
            }),
            State::Expired => Some(Copy {
                title: "Pairing timed out",
                pill: "Timed out".into(),
                tone: Tone::Bad,
                body: vec![
                    Line::Card(direction),
                    Line::Text(scope),
                    Line::Callout("Pairing timed out after 2 minutes. Provisional keys were discarded and nothing was paired.".into(), Tone::Bad),
                ],
                primary: ("Start again".into(), Action::Restart, true),
                secondary: ("Close".into(), Action::Close),
                checkboxes: false,
            }),
            State::Start
            | State::Connecting
            | State::Compare
            | State::Waiting
            | State::Paired
            | State::UnpairConfirm
            | State::Closed => None,
            State::Failed => Some(Copy {
                title: "Pair windows for far approval",
                pill: "Offline".into(),
                tone: Tone::Warn,
                body: vec![Line::Text(format!(
                    "Could not reach {} to start pairing. Check the Herdr connection and try again.",
                    s.recording
                ))],
                primary: ("Try again".into(), Action::Retry, true),
                secondary: ("Close".into(), Action::Close),
                checkboxes: false,
            }),
        }
    }

    /// Copy for the current state. `now` drives the countdown.
    fn pairing_copy(&self, now: Instant) -> Option<Copy> {
        let s = &self.pairing;
        let direction = if s.role == Direction::Recording {
            format!("{} (Approving) → {} (Recording)", s.approving, s.recording)
        } else {
            format!(
                "{} (Approving · this window) → {} (Recording)",
                s.approving, s.recording
            )
        };
        let selected = s.selected();
        let scope = format!(
            "Tracked projects ({}) · {}",
            selected.len(),
            selected.join(" · ")
        );
        let left = s.remaining(now).map_or_else(String::new, countdown);
        let copy = match s.state {
            State::Start => Copy {
                title: "Pair windows for far approval",
                pill: "One-way".into(),
                tone: Tone::Accent,
                body: vec![
                    Line::Card(direction),
                    Line::Text(format!(
                        "Allowed projects ({}) · Watch-only repos are excluded",
                        selected.len()
                    )),
                    Line::Text(format!(
                        "One-way only: {} can approve pull requests recorded on {}. Reverse direction needs its own pairing.",
                        s.approving, s.recording
                    )),
                ],
                primary: ("Start pairing".into(), Action::Begin, !selected.is_empty()),
                secondary: ("Cancel".into(), Action::Cancel),
                checkboxes: true,
            },
            State::Connecting => Copy {
                title: "Pair windows for far approval",
                pill: "Connecting…".into(),
                tone: Tone::Warn,
                body: vec![Line::Text(format!(
                    "Exchanging pairing commitments with {}…",
                    s.recording
                ))],
                primary: ("Starting…".into(), Action::Begin, false),
                secondary: ("Cancel".into(), Action::Cancel),
                checkboxes: false,
            },
            State::Compare | State::Waiting => self.compare_copy(direction, scope, left),
            State::Paired => Copy {
                title: "Paired",
                pill: "Paired".into(),
                tone: Tone::Ok,
                body: vec![
                    Line::Card(direction),
                    Line::Text(scope),
                    Line::Text("Approve pull requests on desktop with one click. Unpairing stops new approvals without removing saved ones.".into()),
                ],
                primary: ("Close".into(), Action::Close, true),
                secondary: ("Unpair".into(), Action::Unpair),
                checkboxes: false,
            },
            State::UnpairConfirm => Copy {
                title: "Unpair this window",
                pill: "Irreversible".into(),
                tone: Tone::Bad,
                body: vec![
                    Line::Card(direction),
                    Line::Text(scope),
                    Line::Callout(format!(
                        "Stop new approvals from {}? Approvals already saved stay valid. Pairing again requires confirming on both screens.",
                        s.approving
                    ), Tone::Bad),
                ],
                primary: (format!("Unpair {}", s.approving), Action::ConfirmUnpair, true),
                secondary: ("Keep paired".into(), Action::KeepPaired),
                checkboxes: false,
            },
            State::RevocationPending | State::Expired | State::Failed => {
                return self.recovery_copy(s.state, direction, scope);
            }
            State::Closed => return None,
        };
        Some(copy)
    }

    fn pairing_action(&mut self, action: &Action, cx: &mut Context<Self>) {
        match action {
            Action::Begin => {
                if self.pairing.peer.live() {
                    self.begin_live_pairing(cx);
                } else {
                    self.pairing_begin();
                }
                Self::start_countdown(cx);
            }
            Action::Confirm if self.pairing.peer.live() => {
                self.advance_live_pairing(ExchangeAction::Confirm, cx);
            }
            Action::Confirm => self.pairing_confirm(),
            Action::Cancel | Action::Close | Action::KeepPaired => self.pairing_cancel(cx),
            Action::Unpair => self.pairing_unpair(),
            Action::ConfirmUnpair if self.pairing.peer.live() => self.unpair_live(cx),
            Action::ConfirmUnpair => self.pairing_confirm_unpair(),
            Action::Retry | Action::Restart => {
                self.pairing_retry();
                Self::start_countdown(cx);
            }
            Action::Check => self.pairing_check(),
        }
        cx.notify();
    }

    /// Redraw once a second while a code is compared, and time the ceremony out at zero.
    /// Tests do not run the timer; they call `pairing.tick` directly.
    fn start_countdown(cx: &mut Context<Self>) {
        if cfg!(test) {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let live = this.update(cx, |s, cx| {
                    if s.pairing.peer.live() {
                        let action = if s.pairing.work.cancelling() {
                            ExchangeAction::Cancel
                        } else {
                            ExchangeAction::Status
                        };
                        s.advance_live_pairing(action, cx);
                    } else {
                        s.pairing.tick(Instant::now());
                    }
                    cx.notify();
                    matches!(
                        s.pairing.state,
                        State::Connecting | State::Compare | State::Waiting
                    )
                });
                if !matches!(live, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }
}
