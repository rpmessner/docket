//! Far tab running-revision line under the machine strip: what the peer runs, what its updater
//! is doing, and a Details disclosure with the full revisions. Shows only while they differ.
use super::Session;
use crate::{
    Shell, kit,
    theme::{Icon, Theme, mono},
};
use docket_core::remote::{
    AgreementEffect, AgreementEvent, AgreementState, PeerRevision, Updater, agreement_step,
    fresh_event,
};
use gpui::{Div, FontWeight, Stateful, div, prelude::*, px, rgb};
use std::time::{Duration, SystemTime};

/// The agreement state, the last revisions the peer reported, and the Details toggle.
#[derive(Clone)]
pub(crate) struct Track {
    here: Option<String>,
    state: AgreementState,
    peer: Option<(PeerRevision, SystemTime)>,
    details: bool,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            here: docket_wire::SOURCE_SHA.map(str::to_owned),
            state: AgreementState::Unchecked,
            peer: None,
            details: false,
        }
    }
}

impl Track {
    /// A connected snapshot arrived. `peer` is `None` when it carried no revision.
    pub(crate) fn observe(&mut self, peer: Option<&PeerRevision>, now: SystemTime) {
        let event = fresh_event(self.here.as_deref(), peer);
        self.step(event, peer, now);
    }

    /// The link to the peer dropped or a read failed.
    pub(crate) fn lost(&mut self) {
        self.step(AgreementEvent::Lost, None, SystemTime::now());
    }

    fn step(&mut self, event: AgreementEvent, peer: Option<&PeerRevision>, now: SystemTime) {
        let Ok(change) = agreement_step(self.state, event);
        self.state = change.to;
        for effect in change.effects {
            match effect {
                AgreementEffect::Remember => {
                    if let Some(peer) = peer {
                        self.peer = Some((peer.clone(), now));
                    }
                }
                AgreementEffect::Forget | AgreementEffect::Clear => self.peer = None,
                AgreementEffect::Retain => {}
            }
        }
        if !self.visible() {
            self.details = false;
        }
    }

    fn visible(&self) -> bool {
        matches!(
            self.state,
            AgreementState::Different
                | AgreementState::LastKnownDifferent
                | AgreementState::Unknown
        )
    }

    /// Seed the track as if the snapshots had arrived `age` ago.
    #[cfg(test)]
    pub(crate) fn fixture(
        &mut self,
        here: Option<&str>,
        peer: Option<&PeerRevision>,
        lost: bool,
        details: bool,
        age: Duration,
    ) {
        self.here = here.map(str::to_owned);
        let seen = SystemTime::now()
            .checked_sub(age)
            .unwrap_or(SystemTime::UNIX_EPOCH);
        self.step(fresh_event(self.here.as_deref(), peer), peer, seen);
        if lost {
            self.lost();
        }
        self.details = details;
    }

    fn toggle(&mut self) {
        self.details = !self.details;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phrase {
    Updating,
    Ready,
    Retrying,
    WaitingReconnect,
    WaitingFork,
    WaitingHook,
    NotEnabled,
    VersionUnknown,
}

fn phrase(peer: Option<&PeerRevision>, state: AgreementState) -> Option<Phrase> {
    if state == AgreementState::Unknown {
        return Some(Phrase::VersionUnknown);
    }
    if state == AgreementState::LastKnownDifferent {
        return Some(Phrase::WaitingReconnect);
    }
    let peer = peer?;
    match peer.updater {
        Updater::Updating => Some(Phrase::Updating),
        Updater::Ready => Some(Phrase::Ready),
        Updater::Retrying => Some(Phrase::Retrying),
        Updater::WaitingFork => Some(Phrase::WaitingFork),
        Updater::WaitingHook => Some(Phrase::WaitingHook),
        Updater::Offline => Some(Phrase::WaitingReconnect),
        Updater::NotEnabled => Some(Phrase::NotEnabled),
        Updater::Unverified => Some(Phrase::VersionUnknown),
        Updater::Current => peer.relaunch_pending().then_some(Phrase::Ready),
    }
}

fn meta(phrase: Option<Phrase>, t: Theme) -> (&'static str, u32, Option<Icon>) {
    match phrase {
        Some(Phrase::Updating) => ("Updating", t.colors[0], Some(Icon::Working)),
        Some(Phrase::Ready) => ("Ready to relaunch", t.colors[1], Some(Icon::Refresh)),
        Some(Phrase::Retrying) => ("Retrying", t.colors[2], Some(Icon::Error)),
        Some(Phrase::WaitingReconnect) => ("Waiting for reconnect", t.needs_you, None),
        Some(Phrase::WaitingFork) => ("Waiting for fork", t.needs_you, Some(Icon::Conflict)),
        Some(Phrase::WaitingHook) => ("Waiting for hook update", t.needs_you, Some(Icon::Conflict)),
        Some(Phrase::NotEnabled) => ("Automatic updates not enabled", t.muted, Some(Icon::Server)),
        Some(Phrase::VersionUnknown) => ("Version unknown", t.needs_you, None),
        None => ("", t.muted, Some(Icon::Server)),
    }
}

/// Shortest prefix of each SHA (at least 7 characters) that tells the two apart.
fn short_pair(here: Option<&str>, peer: Option<&str>) -> (Option<String>, Option<String>) {
    match (here, peer) {
        (Some(h), Some(p)) => {
            // The first character where they differ, so each prefix stays distinct.
            let common = h.chars().zip(p.chars()).take_while(|(a, b)| a == b).count();
            let len = common.saturating_add(1).max(7);
            (
                Some(h.chars().take(len).collect()),
                Some(p.chars().take(len).collect()),
            )
        }
        (h, p) => (
            h.map(|s| s.chars().take(7).collect()),
            p.map(|s| s.chars().take(7).collect()),
        ),
    }
}

fn ago(elapsed: Duration) -> String {
    let minutes = elapsed.as_secs() / 60;
    if minutes < 60 {
        format!("{}m ago", minutes.max(1))
    } else {
        format!("{}h ago", minutes / 60)
    }
}

/// Everything the line needs, read from the track at render time.
struct View<'a> {
    here: Option<&'a str>,
    peer: Option<&'a PeerRevision>,
    /// Set when the peer's revisions are last-known (the link is down).
    last_known: Option<Duration>,
    phrase: Option<Phrase>,
    state: AgreementState,
    details: bool,
}

impl Track {
    fn view(&self, now: SystemTime) -> Option<View<'_>> {
        if !self.visible() {
            return None;
        }
        let (peer, last_known) = match (&self.peer, self.state) {
            (Some((peer, seen)), AgreementState::LastKnownDifferent) => (
                Some(peer),
                Some(now.duration_since(*seen).unwrap_or(Duration::ZERO)),
            ),
            (Some((peer, _)), _) => (Some(peer), None),
            (None, _) => (None, None),
        };
        Some(View {
            here: self.here.as_deref(),
            peer,
            last_known,
            phrase: phrase(peer, self.state),
            state: self.state,
            details: self.details,
        })
    }
}

fn peer_label(name: &str, view: &View<'_>, short: Option<&str>) -> String {
    let Some(peer) = view.peer else {
        return name.to_owned();
    };
    let short = short.map_or_else(String::new, |s| format!(" {s}"));
    if let Some(elapsed) = view.last_known {
        let kind = if peer.window_open { "" } else { " CLI" };
        return format!("{name}{kind}{short} (last known {})", ago(elapsed));
    }
    if peer.window_open {
        format!("{name}{short}")
    } else {
        format!("{name} CLI{short}")
    }
}

fn detail_note(name: &str, view: &View<'_>, here: Option<&str>, t: Theme) -> Option<(String, u32)> {
    let peer = view.peer;
    let phrase = view.phrase?;
    let note = match phrase {
        Phrase::Updating => format!(
            "Building {} in the background on {name}. Clears after fresh agreement; compatible actions stay available.",
            here.map_or_else(String::new, short_of)
        ),
        Phrase::Ready => match peer {
            Some(p) if p.relaunch_pending() => format!(
                "Update {} is installed on {name}. Click 'Relaunch to update' there to switch.",
                p.installed_sha
                    .as_deref()
                    .map_or_else(String::new, short_of)
            ),
            _ => format!(
                "Update {} is staged and verified on {name}. Click 'Relaunch to update' there to switch.",
                here.map_or_else(String::new, short_of)
            ),
        },
        Phrase::Retrying => {
            let stage = peer
                .and_then(|p| p.failure_stage.as_deref())
                .map_or_else(|| "update".to_owned(), str::to_owned);
            let closed = match peer {
                Some(p) if !p.window_open => {
                    p.installed_sha.as_deref().map_or_else(String::new, |sha| {
                        format!(" (window closed; installed CLI is {})", short_of(sha))
                    })
                }
                _ => String::new(),
            };
            format!(
                "Last {stage} attempt failed on {name}{closed}. Updater retries automatically; compatible actions stay available."
            )
        }
        Phrase::WaitingReconnect => match view.last_known {
            Some(elapsed) => format!(
                "Showing last-known revision from {}. Clears only after a fresh connected check confirms agreement.",
                ago(elapsed).trim_end_matches(" ago")
            ),
            None => format!(
                "{name} cannot reach the desktop. Rechecks automatically; compatible actions stay available."
            ),
        },
        Phrase::WaitingFork => format!(
            "Waiting for a reviewed fork port on {name}. Rechecks automatically; compatible actions stay available."
        ),
        Phrase::WaitingHook => format!(
            "Waiting for a compatible live guard update on {name}. Rechecks automatically; compatible actions stay available."
        ),
        Phrase::NotEnabled => format!(
            "Automatic updates are not enabled on {name}. Compatible actions stay available."
        ),
        Phrase::VersionUnknown => match peer {
            Some(_) if view.state != AgreementState::Unknown => format!(
                "{name}'s updater could not verify its update. Compatible actions stay available."
            ),
            _ => format!(
                "{name} is unreachable and has not reported a revision yet. Retry after reconnecting."
            ),
        },
    };
    let color = match phrase {
        Phrase::Retrying => t.colors[2],
        Phrase::WaitingReconnect
        | Phrase::WaitingFork
        | Phrase::WaitingHook
        | Phrase::VersionUnknown => t.needs_you,
        Phrase::Updating | Phrase::Ready | Phrase::NotEnabled => t.muted,
    };
    Some((note, color))
}

fn short_of(sha: &str) -> String {
    sha.chars().take(7).collect()
}

fn detail_row(label: String, sha: Option<&str>, t: Theme, mono_font: &'static str) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x(px(10.))
        .gap_y(px(2.))
        .child(
            div()
                .w(px(236.))
                .flex_none()
                .text_size(px(11.5))
                .text_color(rgb(t.muted))
                .map(crate::hit!(format!("revision row {label}")))
                .child(label),
        )
        .child(match sha {
            Some(full) => div()
                .font_family(mono_font)
                .text_size(px(11.5))
                .text_color(rgb(t.foreground))
                .map(crate::hit!(format!("revision sha {full}")))
                .child(full.to_owned()),
            None => div()
                .text_size(px(11.5))
                .text_color(rgb(t.muted))
                .map(crate::hit!("revision sha missing"))
                .child("No revision reported yet"),
        })
}

fn detail_rows(name: &str, view: &View<'_>, t: Theme, mono_font: &'static str) -> Vec<Div> {
    let mut rows = vec![detail_row(
        "Here (running window)".into(),
        view.here,
        t,
        mono_font,
    )];
    let Some(peer) = view.peer else {
        rows.push(detail_row(
            format!("{name} (unreachable)"),
            None,
            t,
            mono_font,
        ));
        return rows;
    };
    let last = view
        .last_known
        .map(|elapsed| format!(" (last known {})", ago(elapsed)));
    if peer.window_open {
        let label = last.unwrap_or_else(|| " (running window)".into());
        rows.push(detail_row(
            format!("{name}{label}"),
            peer.running_sha.as_deref(),
            t,
            mono_font,
        ));
        if peer.relaunch_pending() {
            rows.push(detail_row(
                format!("{name} (installed CLI)"),
                peer.installed_sha.as_deref(),
                t,
                mono_font,
            ));
        }
    } else {
        let label = last.unwrap_or_else(|| " (installed CLI · window closed)".into());
        rows.push(detail_row(
            format!("{name}{label}"),
            peer.installed_sha.as_deref(),
            t,
            mono_font,
        ));
    }
    rows
}

impl Shell {
    /// The revision line under the machine strip, or nothing when the revisions agree.
    pub(super) fn revision_line(&self, name: &str, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let session: &Session = self.machines.session()?;
        let view = session.revision.view(SystemTime::now())?;
        let mono_font = mono(cx);
        let (_, color, _) = meta(view.phrase, t);
        let open = view.details;

        let bar = div()
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .pl(px(12.))
            .pr(px(10.))
            .py(px(5.))
            .min_h(px(30.))
            .bg(rgb(t.surface))
            .border_t_1()
            .border_b_1()
            .border_color(rgb(t.border))
            .map(crate::hit!("revision line"))
            .child(accent(color))
            .child(segments(&view, name, t, mono_font).flex_1().min_w_0())
            .child(toggle(open, t, cx));

        let mut container = div().flex().flex_col().mx(Theme::inset()).child(bar);
        if open {
            container = container.child(panel(name, &view, color, t, mono_font));
        }
        Some(container)
    }
}

/// The phrase line: the mark, both short revisions and the status pill.
fn segments(view: &View<'_>, name: &str, t: Theme, mono_font: &'static str) -> Div {
    let (here_short, peer_short) = short_pair(view.here, view.peer.and_then(PeerRevision::shown));
    let (label, color, icon) = meta(view.phrase, t);
    let mut line = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(6.))
        .gap_y(px(3.))
        .text_size(px(12.))
        .child(mark(icon, color, 13.))
        .child(div().text_color(rgb(t.muted)).child("Here"))
        .child(
            div()
                .font_family(mono_font)
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(t.foreground))
                .child(here_short.unwrap_or_else(|| "unknown".into())),
        )
        .child(div().text_color(rgb(t.muted)).child("·"));
    let peer = peer_label(name, view, peer_short.as_deref());
    line = line.child(
        div()
            .text_color(rgb(t.muted))
            .map(crate::hit!(format!("revision peer {peer}")))
            .child(peer),
    );
    if view.phrase.is_some() {
        let text = match (
            view.phrase,
            view.peer.and_then(|p| p.failure_stage.as_deref()),
        ) {
            (Some(Phrase::Retrying), Some(stage)) => format!("Retrying: {stage}"),
            _ => label.to_owned(),
        };
        line = line.child(div().text_color(rgb(t.muted)).child("·")).child(
            t.pill(color)
                .map(crate::hit!(format!("revision status {text}")))
                .child(text),
        );
    }
    line
}

fn toggle(open: bool, t: Theme, cx: &Context<Shell>) -> Stateful<Div> {
    kit::disclosure(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .h(px(22.))
            .px(px(7.))
            .rounded(px(5.))
            .border_1()
            .border_color(rgb(if open { t.accent } else { t.control_border() }))
            .bg(rgb(if open {
                t.wash(t.accent, 15)
            } else {
                t.inset_fill()
            }))
            .text_size(px(11.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(if open { t.accent } else { t.foreground }))
            .child("Details")
            .child(Icon::Down.draw(12., if open { t.accent } else { t.muted }))
            .map(crate::hit!("revision details")),
        "revision details",
        "Details",
        open,
    )
    .on_key_down(kit::tab_key)
    .on_click(cx.listener(|shell, _, _, cx| {
        if let Some(s) = shell.machines.session_mut() {
            s.revision.toggle();
        }
        cx.notify();
    }))
}

/// The expanded full-revision panel under the line.
fn panel(name: &str, view: &View<'_>, color: u32, t: Theme, mono_font: &'static str) -> Div {
    let mut panel = div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(12.))
        .py(px(8.))
        .bg(rgb(t.inset_fill()))
        .border_b_1()
        .border_color(rgb(t.border))
        .child(accent(color));
    for row in detail_rows(name, view, t, mono_font) {
        panel = panel.child(row);
    }
    if let Some((note, note_color)) = detail_note(name, view, view.here, t) {
        panel = panel.child(
            div()
                .pt(px(2.))
                .text_size(px(11.5))
                .text_color(rgb(note_color))
                .child(note),
        );
    }
    panel
}

fn accent(color: u32) -> Div {
    div()
        .absolute()
        .left_0()
        .top_0()
        .bottom_0()
        .w(px(3.))
        .bg(rgb(color))
}

fn mark(icon: Option<Icon>, color: u32, size: f32) -> Div {
    let slot = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size));
    match icon {
        Some(icon) => slot.child(icon.draw(size, color)),
        None => slot.child(Theme::spot(color)),
    }
}
