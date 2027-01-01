//! The top bar's revision mark. It shows when the installed docket revision
//! differs from this window's; its card names both revisions and relaunches.
mod session;
pub(crate) use session::RelaunchSession;

use crate::{Shell, theme::Theme};
use docket_wire::{InstalledRevision, Relation};
use gpui::{
    Bounds, Div, KeyDownEvent, MouseDownEvent, Pixels, Stateful, Window, canvas, div, prelude::*,
    px, rgb,
};
use std::sync::OnceLock;

static WINDOW_GENERATION: OnceLock<Option<u64>> = OnceLock::new();

fn installed() -> Option<InstalledRevision> {
    let Ok(dir) = docket_platform::data_dir() else {
        return None;
    };
    docket_wire::read_install_receipt(&dir.join("install-receipt.json"))
}

/// The install generation this window started from. Read once, so an install
/// made while the window runs cannot make it look newer.
pub(crate) fn window_generation() -> Option<u64> {
    *WINDOW_GENERATION.get_or_init(|| {
        let receipt = installed()?;
        (Some(receipt.source_sha.as_str()) == docket_wire::SOURCE_SHA).then_some(receipt.generation)
    })
}

// The card opened from the dot. Failed is the open card showing why a relaunch
// did not start; the dot and Relaunch stay available.
docket_fsm::machine! {
    states { Closed, Open, Failed }
    events { Toggle, Dismiss, Clear, Relaunch, Fail }
    effects { Relaunch }
    refusals { Ignored }
    transitions {
        Closed + Toggle => Open / [];
        Open | Failed + Toggle => Closed / [];
        Open | Failed + Dismiss => Closed / [];
        Closed | Open | Failed + Clear => Closed / [];
        Open | Failed + Relaunch => Open / [Relaunch];
        Open | Failed + Fail => Failed / [];
    }
    refuse {
        Closed + Dismiss => Ignored;
        Closed + Relaunch => Ignored;
        Closed + Fail => Ignored;
    }
}

#[derive(Clone)]
pub(crate) struct Mark {
    /// `None` when the installed revision matches this window (no mark).
    pub(crate) relation: Option<Relation>,
    pub(crate) installed: Option<InstalledRevision>,
    pub(crate) card: State,
    /// Why the last relaunch did not start; held only while `Failed`.
    pub(crate) failure: Option<Failure>,
    pub(crate) marker_bounds: Option<Bounds<Pixels>>,
    pub(crate) card_bounds: Option<Bounds<Pixels>>,
}

impl Default for Mark {
    fn default() -> Self {
        Self {
            relation: None,
            installed: None,
            card: State::Closed,
            failure: None,
            marker_bounds: None,
            card_bounds: None,
        }
    }
}

/// The card's sentence for a mismatch, and whether it offers Relaunch to update
/// (the approved pictures show it only when relaunching can help).
#[must_use]
pub(crate) fn card_copy(relation: Relation) -> Option<(&'static str, bool)> {
    match relation {
        Relation::CliNewer => Some(("The CLI is newer than this window.", true)),
        Relation::Different => Some((
            "The window and CLI are different revisions: relaunch to update",
            true,
        )),
        Relation::Unknown => Some(("Window revision unknown: relaunch to check", false)),
        Relation::WindowNewer => Some((
            "This window is newer than the CLI: reinstall the CLI",
            false,
        )),
        Relation::Same => None,
    }
}

/// The mark for this window against the installed revision. `None` means no
/// receipt to compare with, or the same revision.
#[must_use]
pub(crate) fn mark(
    installed: Option<&InstalledRevision>,
    window: (Option<&str>, Option<u64>),
) -> Option<Relation> {
    let installed = installed?;
    let relation =
        docket_wire::relation(window, (&installed.source_sha, Some(installed.generation)));
    (relation != Relation::Same).then_some(relation)
}

impl Mark {
    fn inside(&self, point: gpui::Point<Pixels>) -> bool {
        self.card_bounds.is_some_and(|b| b.contains(&point))
            || self.marker_bounds.is_some_and(|b| b.contains(&point))
    }

    #[must_use]
    pub(crate) fn open(&self) -> bool {
        self.card != State::Closed
    }

    /// Steps the card; refusals change nothing. Leaving `Failed` drops the failure.
    pub(crate) fn transition(&mut self, event: Event) -> &'static [Effect] {
        let Ok(outcome) = step(self.card, event) else {
            return &[];
        };
        self.card = outcome.to;
        if self.card != State::Failed {
            self.failure = None;
        }
        outcome.effects
    }

    fn fail(&mut self, failure: Failure) {
        self.transition(Event::Fail);
        if self.card == State::Failed {
            self.failure = Some(failure);
        }
    }
}

/// The owner's copy for a relaunch whose installed docket did not start.
pub(crate) const START_FAILED: &str =
    "Couldn't relaunch: the installed docket didn't start. Reinstall it, then try again.";

/// The owner's copy for a relaunch stopped because open drafts could not be
/// saved (docket-q-72d8b235fb91c7ba).
pub(crate) const DRAFTS_FAILED: &str =
    "Couldn't relaunch: your drafts couldn't be saved, so the window stayed open.";

/// Why Relaunch to update left the window open. Either way the raw reason
/// goes to the window's log only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// The installed docket did not start.
    Start,
    /// Open drafts could not be saved first.
    Drafts,
}

impl Failure {
    const fn copy(self) -> &'static str {
        match self {
            Self::Start => START_FAILED,
            Self::Drafts => DRAFTS_FAILED,
        }
    }
}

fn short(sha: &str) -> &str {
    docket_wire::short_sha(sha)
}

impl Shell {
    /// Recomputes the mark from the install receipt. Returns whether it changed.
    pub(crate) fn refresh_revision(&mut self) -> bool {
        let installed = installed();
        let relation = mark(
            installed.as_ref(),
            (docket_wire::SOURCE_SHA, window_generation()),
        );
        let changed = relation != self.revision.relation || installed != self.revision.installed;
        if relation.is_none() {
            self.revision.transition(Event::Clear);
        }
        self.revision.relation = relation;
        self.revision.installed = installed;
        changed
    }

    /// Refreshes the mark at startup, on activation and while the window is open.
    pub(crate) fn refresh_revision_mark(&mut self, cx: &mut Context<Self>) {
        if self.refresh_revision() {
            cx.notify();
        }
    }

    /// A press outside an open card closes it and is consumed, like the footer menus.
    pub(crate) fn revision_press(&mut self, e: &MouseDownEvent, cx: &mut Context<Self>) -> bool {
        if !self.revision.open() || self.revision.inside(e.position) {
            return false;
        }
        self.revision.transition(Event::Dismiss);
        cx.stop_propagation();
        cx.notify();
        true
    }

    pub(crate) fn revision_key(
        &mut self,
        e: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.revision.open() && e.keystroke.key == "escape" {
            cx.stop_propagation();
            window.prevent_default();
            self.revision.transition(Event::Dismiss);
            cx.notify();
        }
    }

    pub(crate) fn toggle_revision(&mut self, cx: &mut Context<Self>) {
        if self.revision.relation.is_none() {
            return;
        }
        self.revision.transition(Event::Toggle);
        cx.notify();
    }

    pub(crate) fn relaunch_revision(&mut self, cx: &mut Context<Self>) {
        if !self
            .revision
            .transition(Event::Relaunch)
            .contains(&Effect::Relaunch)
        {
            return;
        }
        if let Err(e) = self.save_relaunch_session(cx) {
            self.relaunch_failed(Failure::Drafts, format!("Cannot save drafts: {e}"));
            cx.notify();
            return;
        }
        let result = docket_platform::launcher::relaunch_binary()
            .map_err(|e| format!("Cannot find the installed docket: {e}"))
            .and_then(|binary| {
                docket_platform::window_relaunch::relaunch_installed_window(
                    std::process::id(),
                    &binary,
                )
            });
        match result {
            Ok(()) => cx.quit(),
            Err(reason) => {
                RelaunchSession::clear(self.journal.as_ref());
                self.relaunch_failed(Failure::Start, reason);
                cx.notify();
            }
        }
    }

    /// Logs the raw reason and shows the owner's copy, never the reason.
    pub(crate) fn relaunch_failed(&mut self, failure: Failure, reason: String) {
        self.record(docket_wire::Detail::RelaunchFailed { reason });
        self.revision.fail(failure);
    }

    pub(crate) fn revision_marker(&self, t: Theme, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let relation = self.revision.relation?;
        let [amber, _, _] = t.colors;
        let ink = if relation == Relation::CliNewer {
            amber
        } else {
            t.muted
        };
        let label = "Revision mismatch";
        let shell = cx.entity();
        let probe = canvas(
            |_, _, _| (),
            move |bounds, (), _, cx| {
                shell.update(cx, |s, _| s.revision.marker_bounds = Some(bounds));
            },
        )
        .absolute()
        .inset_0();
        Some(
            div()
                .id("revision-marker")
                .absolute()
                .top(px(-3.))
                .right(px(9.))
                .size(px(8.))
                .rounded(px(4.))
                .bg(rgb(ink))
                .cursor_pointer()
                .role(gpui::Role::Button)
                .aria_label(label)
                .map(crate::hit!(label))
                .on_click(cx.listener(|s, _, _, cx| s.toggle_revision(cx)))
                .child(probe),
        )
    }

    pub(crate) fn revision_card(&self, t: Theme, cx: &Context<Self>) -> Option<gpui::Deferred> {
        if !self.revision.open() {
            return None;
        }
        let relation = self.revision.relation?;
        let [amber, green, red] = t.colors;
        let window_sha =
            docket_wire::SOURCE_SHA.map_or_else(|| "unknown".into(), |s| short(s).to_owned());
        let cli_sha = self
            .revision
            .installed
            .as_ref()
            .map_or_else(|| "unknown".into(), |i| short(&i.source_sha).to_owned());
        let (line, action) = card_copy(relation)?;
        let border = if relation == Relation::CliNewer {
            amber
        } else {
            t.border
        };
        let shell = cx.entity();
        let probe = canvas(
            |_, _, _| (),
            move |bounds, (), _, cx| {
                shell.update(cx, |s, _| s.revision.card_bounds = Some(bounds));
            },
        )
        .absolute()
        .inset_0();
        let mut card = div()
            .id("revision-card")
            .absolute()
            .top(px(39.))
            .left(px(1.))
            .w(px(300.))
            .p(px(12.))
            .flex()
            .flex_col()
            .gap_2()
            .rounded(px(6.))
            .bg(rgb(t.surface))
            .border_1()
            .border_color(rgb(border))
            .text_size(px(12.5))
            .text_color(rgb(t.foreground))
            .child(probe)
            .child(
                div()
                    .text_size(px(13.))
                    .line_height(px(20.))
                    .text_color(rgb(t.muted))
                    .child(format!("window {window_sha} · CLI {cli_sha}")),
            )
            .child(div().child(line));
        if action {
            card = card.child(
                t.pill(green)
                    .id("revision-relaunch")
                    .w_full()
                    .h(px(26.))
                    .px(px(10.))
                    .rounded(px(13.))
                    .border_1()
                    .border_color(rgb(green))
                    .cursor_pointer()
                    .tab_stop(true)
                    .role(gpui::Role::Button)
                    .aria_label("Relaunch to update")
                    .map(crate::hit!("Relaunch to update"))
                    .on_click(cx.listener(|s, _, _, cx| s.relaunch_revision(cx)))
                    .child("Relaunch to update"),
            );
        }
        if let Some(failure) = self
            .revision
            .failure
            .filter(|_| self.revision.card == State::Failed)
        {
            let copy = failure.copy().to_owned();
            card = card.child(
                div()
                    .text_color(rgb(red))
                    .map(crate::hit!(copy.clone()))
                    .child(copy),
            );
        }
        // Painted after the panes so it sits over the board, and occluding so a
        // press on it never reaches what is underneath.
        Some(gpui::deferred(card.occlude()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: &str = "1111111111111111111111111111111111111111";
    const OTHER: &str = "2222222222222222222222222222222222222222";

    fn at(sha: &str, generation: u64) -> InstalledRevision {
        InstalledRevision {
            generation,
            source_sha: sha.into(),
        }
    }

    #[test]
    fn mark_follows_the_installed_revision() {
        assert_eq!(mark(None, (Some(WINDOW), Some(1))), None);
        assert_eq!(mark(Some(&at(WINDOW, 1)), (Some(WINDOW), Some(1))), None);
        assert_eq!(
            mark(Some(&at(OTHER, 2)), (Some(WINDOW), Some(1))),
            Some(Relation::CliNewer)
        );
        assert_eq!(
            mark(Some(&at(OTHER, 1)), (Some(WINDOW), Some(2))),
            Some(Relation::WindowNewer)
        );
        assert_eq!(
            mark(Some(&at(OTHER, 2)), (None, None)),
            Some(Relation::Unknown)
        );
        assert_eq!(
            mark(Some(&at(OTHER, 2)), (Some(WINDOW), None)),
            Some(Relation::Different)
        );
    }

    #[test]
    fn card_table_covers_every_pair_and_relaunches_only_from_an_open_card() {
        let mut seen = 0usize;
        for row in TABLE {
            for &from in row.from {
                seen += 1;
                assert_eq!(step(from, row.event), row.result);
            }
        }
        assert_eq!(seen, 3 * 5);
        assert_eq!(step(State::Closed, Event::Relaunch), Err(Refused::Ignored));
        for from in [State::Open, State::Failed] {
            let outcome = step(from, Event::Relaunch).unwrap();
            assert_eq!(
                (outcome.to, outcome.effects),
                (State::Open, &[Effect::Relaunch][..])
            );
        }
        assert!(mermaid().contains("stateDiagram-v2"));
    }

    #[test]
    fn leaving_failed_drops_the_failure() {
        let mut mark = Mark::default();
        mark.transition(Event::Toggle);
        mark.fail(Failure::Start);
        assert_eq!(
            (mark.card, mark.failure),
            (State::Failed, Some(Failure::Start))
        );
        mark.transition(Event::Dismiss);
        assert_eq!((mark.card, mark.failure), (State::Closed, None));
        // A failure reported after the card closed is not shown.
        mark.fail(Failure::Start);
        assert_eq!((mark.card, mark.failure), (State::Closed, None));
    }

    #[test]
    fn card_copy_matches_the_design_and_offers_relaunch_only_where_it_helps() {
        assert_eq!(
            card_copy(Relation::CliNewer),
            Some(("The CLI is newer than this window.", true))
        );
        assert_eq!(
            card_copy(Relation::WindowNewer),
            Some((
                "This window is newer than the CLI: reinstall the CLI",
                false
            ))
        );
        assert_eq!(
            card_copy(Relation::Unknown),
            Some(("Window revision unknown: relaunch to check", false))
        );
        assert_eq!(
            card_copy(Relation::Different),
            Some((
                "The window and CLI are different revisions: relaunch to update",
                true
            ))
        );
        assert_eq!(card_copy(Relation::Same), None);
    }

    #[test]
    fn press_inside_the_marker_or_card_is_not_outside() {
        let mark = Mark {
            marker_bounds: Some(Bounds::new(
                gpui::point(px(0.), px(0.)),
                gpui::size(px(8.), px(8.)),
            )),
            card_bounds: Some(Bounds::new(
                gpui::point(px(0.), px(40.)),
                gpui::size(px(300.), px(100.)),
            )),
            ..Mark::default()
        };
        assert!(mark.inside(gpui::point(px(4.), px(4.))));
        assert!(mark.inside(gpui::point(px(10.), px(50.))));
        assert!(!mark.inside(gpui::point(px(400.), px(400.))));
    }
}
