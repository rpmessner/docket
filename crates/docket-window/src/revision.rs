//! The Local tab's revision mark. It shows when the installed docket revision
//! differs from this window's; its card names both revisions and relaunches.
use crate::{Shell, theme::Theme};
use docket_wire::{InstalledRevision, Relation};
use gpui::{
    Bounds, Div, KeyDownEvent, MouseDownEvent, Pixels, Stateful, Window, canvas, div, prelude::*,
    px, rgb,
};
use std::{
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    sync::OnceLock,
};

static WINDOW_GENERATION: OnceLock<Option<u64>> = OnceLock::new();

const RELAUNCH_WAIT_SCRIPT: &str = r#"i=0; while kill -0 "$1" 2>/dev/null && [ "$i" -lt 100 ]; do sleep 0.1; i=$((i+1)); done; exec docket ui"#;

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

#[derive(Default)]
pub(crate) struct Mark {
    /// `None` when the installed revision matches this window (no mark).
    pub(crate) relation: Option<Relation>,
    pub(crate) installed: Option<InstalledRevision>,
    pub(crate) open: bool,
    pub(crate) error: Option<String>,
    pub(crate) marker: Option<Bounds<Pixels>>,
    pub(crate) card: Option<Bounds<Pixels>>,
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

/// Relaunch as the installed build: close this window once it has exited, then
/// start `docket ui`. Stages, verifies and installs nothing. Fails before the
/// window closes if the installed `docket` cannot run.
fn relaunch_installed_window() -> Result<(), String> {
    let check = Command::new("docket")
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Cannot run docket: {e}"))?;
    if !check.success() {
        return Err("Cannot run docket --version".into());
    }
    Command::new("sh")
        .arg("-c")
        .arg(RELAUNCH_WAIT_SCRIPT)
        .arg("docket-relaunch")
        .arg(std::process::id().to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(drop)
        .map_err(|e| format!("Cannot start the relaunch: {e}"))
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
        match relaunch_installed_window() {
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
                .right(px(-3.))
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

    pub(crate) fn revision_card(&self, t: Theme, cx: &Context<Self>) -> Option<Stateful<Div>> {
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
        let (line, action) = match relation {
            Relation::CliNewer => ("The CLI is newer than this window.", true),
            Relation::Different => (
                "The window and CLI are different revisions: relaunch to update",
                true,
            ),
            Relation::Unknown => ("Window revision unknown: relaunch to check", true),
            Relation::WindowNewer => (
                "This window is newer than the CLI: reinstall the CLI",
                false,
            ),
            Relation::Same => return None,
        };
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
            .top(px(40.))
            .left(px(0.))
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
                    .text_color(rgb(t.muted))
                    .child(format!("window {window_sha} · CLI {cli_sha}")),
            )
            .child(div().child(line));
        if action {
            card = card.child(
                t.pill(green)
                    .id("revision-relaunch")
                    .h(px(28.))
                    .px(px(12.))
                    .rounded(px(14.))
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
        Some(card)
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
