//! The Local tab's revision mark. It shows when the installed docket revision
//! differs from this window's; its card names both revisions and relaunches.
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

#[derive(Clone, Default)]
pub(crate) struct Mark {
    /// `None` when the installed revision matches this window (no mark).
    pub(crate) relation: Option<Relation>,
    pub(crate) installed: Option<InstalledRevision>,
    pub(crate) open: bool,
    pub(crate) error: Option<String>,
    pub(crate) marker: Option<Bounds<Pixels>>,
    pub(crate) card: Option<Bounds<Pixels>>,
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
        self.card.is_some_and(|b| b.contains(&point))
            || self.marker.is_some_and(|b| b.contains(&point))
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
        let changed = relation != self.revision.relation;
        if relation.is_none() {
            self.revision.open = false;
            self.revision.error = None;
        }
        self.revision.relation = relation;
        self.revision.installed = installed;
        changed
    }

    /// Refreshes the mark at startup and whenever the window is activated.
    pub(crate) fn refresh_revision_mark(&mut self, cx: &mut Context<Self>) {
        if self.refresh_revision() {
            cx.notify();
        }
    }

    /// A press outside an open card closes it and is consumed, like the footer menus.
    pub(crate) fn revision_press(&mut self, e: &MouseDownEvent, cx: &mut Context<Self>) -> bool {
        if !self.revision.open || self.revision.inside(e.position) {
            return false;
        }
        self.revision.open = false;
        self.revision.error = None;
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
        if self.revision.open && e.keystroke.key == "escape" {
            cx.stop_propagation();
            window.prevent_default();
            self.revision.open = false;
            self.revision.error = None;
            cx.notify();
        }
    }

    pub(crate) fn toggle_revision(&mut self, cx: &mut Context<Self>) {
        if self.revision.relation.is_none() {
            return;
        }
        self.revision.open = !self.revision.open;
        self.revision.error = None;
        cx.notify();
    }

    pub(crate) fn relaunch_revision(&mut self, cx: &mut Context<Self>) {
        if let Err(e) = self.save_relaunch_session(cx) {
            self.revision.error = Some(format!("Cannot save drafts: {e}"));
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
            Err(message) => {
                self.revision.error = Some(message);
                cx.notify();
            }
        }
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
                shell.update(cx, |s, _| s.revision.marker = Some(bounds));
            },
        )
        .absolute()
        .inset_0();
        Some(
            div()
                .id("revision-marker")
                .absolute()
                .top(px(-3.))
                // Inside the Local tab's top-right corner, as in the approved picture.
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
        if !self.revision.open {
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
                shell.update(cx, |s, _| s.revision.card = Some(bounds));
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
        if let Some(error) = &self.revision.error {
            card = card.child(div().text_color(rgb(red)).child(error.clone()));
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
            marker: Some(Bounds::new(
                gpui::point(px(0.), px(0.)),
                gpui::size(px(8.), px(8.)),
            )),
            card: Some(Bounds::new(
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
