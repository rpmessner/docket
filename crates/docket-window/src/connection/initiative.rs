use crate::{
    Shell,
    theme::{Icon, Theme},
    view::FooterFit,
};
use docket_core::{
    Repository,
    coordinator::{
        Route,
        link::{Effect, Event, Link, State, step},
    },
};
use gpui::{Div, div, prelude::*, px, rgb};
use std::path::Path;

struct Coverage {
    label: &'static str,
    action: Option<(&'static str, Event)>,
}

fn coverage(route: &Route, state: State, repo: bool) -> Coverage {
    let (label, action) = if matches!(route, Route::Ambiguous { .. }) {
        (
            if repo {
                "Two coordinators · Repo covers it"
            } else {
                "Two coordinators"
            },
            None,
        )
    } else if state.can_focus() && route.own_address().is_some() {
        ("Own coordinator · Live", Some(("Focus", Event::Focus)))
    } else if state.can_resume() {
        (
            if repo {
                "Ended · Repo covers it"
            } else {
                "Ended"
            },
            Some(("Resume coordinator", Event::Resume)),
        )
    } else if state.can_start() {
        (
            if repo {
                "Covered by the repo coordinator"
            } else {
                "No coordinator"
            },
            Some(("Start epic coordinator", Event::Start)),
        )
    } else {
        (
            if repo {
                "Unavailable · Repo covers it"
            } else {
                "Coordinator unavailable"
            },
            None,
        )
    };
    Coverage { label, action }
}

// Keep the full label's intrinsic width for flex layout. Only the final slot knows
// what remains after the ticket number, counts, action and build controls.
fn fitted(
    id: impl Into<gpui::ElementId>,
    full: String,
    short: &'static str,
    t: Theme,
) -> gpui::Stateful<Div> {
    let tip = full.clone();
    let measure = div().opacity(0.).child(full.clone());
    let text = gpui::canvas(
        move |bounds, window, cx| {
            let style = window.text_style();
            let line = window.text_system().shape_line(
                full.clone().into(),
                style.font_size.to_pixels(window.rem_size()),
                &[style.to_run(full.len())],
                None,
            );
            let shown = if line.width <= bounds.size.width {
                full
            } else {
                short.to_owned()
            };
            let mut label = div()
                .w(bounds.size.width)
                .truncate()
                .map(crate::hit!(format!("shown {shown}")))
                .child(shown)
                .into_any_element();
            label.prepaint_as_root(
                bounds.origin,
                bounds.size.map(gpui::AvailableSpace::Definite),
                window,
                cx,
            );
            label
        },
        |_, mut label, window, cx| label.paint(window, cx),
    )
    .absolute()
    .inset_0();
    div()
        .id(id)
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .aria_label(tip.clone())
        .tooltip(move |_, cx| cx.new(|_| super::Tip(tip.clone(), t)).into())
        .child(measure)
        .child(text)
}

impl Coverage {
    fn short(&self) -> &'static str {
        match self.label {
            "Covered by the repo coordinator" => "Covered",
            "Own coordinator · Live" => "Own coordinator",
            label => label.split_once(" · ").map_or(label, |(short, _)| short),
        }
    }

    fn color(&self, t: Theme) -> u32 {
        match self.action.map(|(_, event)| event) {
            Some(Event::Focus) => t.colors[1],
            Some(Event::Resume) => t.colors[0],
            Some(Event::Start) => t.accent,
            _ => t.colors[2],
        }
    }
}

impl Shell {
    fn scoped_link(&self, root: &Path, id: &str) -> Option<&Link> {
        self.model.as_ref()?.initiatives.get(root)?.get(id)
    }

    fn coverage(&self, root: &Path, id: &str) -> Option<Coverage> {
        let repo = self.link(root)?;
        let link = self.scoped_link(root, id)?;
        Some(coverage(
            &link.route,
            link.state(false),
            repo.route.own_address().is_some(),
        ))
    }

    pub(crate) fn coverage_chip(&self, repo: &Repository, ticket: &str, t: Theme) -> Option<Div> {
        let id = repo.initiative(ticket)?;
        let coverage = self.coverage(&repo.root, id)?;
        let color = coverage.color(t);
        Some(
            div()
                .flex()
                .min_w_0()
                .max_w_full()
                .items_center()
                .gap_1()
                .px(px(6.))
                .rounded(px(4.))
                .bg(rgb(t.wash(color, 12)))
                .text_color(rgb(color))
                .text_size(px(12.))
                .line_height(px(19.))
                .whitespace_nowrap()
                .child(Icon::Terminal.draw(13., color))
                .child(fitted(
                    gpui::SharedString::from(format!("coverage-{ticket}")),
                    coverage.label.into(),
                    coverage.short(),
                    t,
                ))
                .map(crate::hit!(format!("cover {id}"))),
        )
    }

    fn selected_initiative(&self) -> Option<&str> {
        let repo = self.repo()?;
        if self.all_projects() || self.checkout_root()? != repo.root {
            return None;
        }
        let ticket = if self.finder() == crate::State::Dashboard {
            self.graph
                .board_epic()
                .or(self.graph.map.highlight.as_deref())
        } else if self.screen.graph() && self.graph.on_map() {
            self.graph.map.highlight.as_deref()
        } else {
            self.selected.as_deref()
        }?;
        repo.initiative(ticket)
    }

    pub(crate) fn has_scoped_footer(&self, root: &Path) -> bool {
        self.selected_initiative()
            .is_some_and(|id| self.scoped_link(root, id).is_some())
    }

    pub(crate) fn initiative_line(
        &self,
        fit: FooterFit,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let id = self.selected_initiative()?;
        let root = self.checkout_root()?;
        let link = self.scoped_link(root, id)?;
        let coverage = self.coverage(root, id)?;
        let title = self.repo()?.get(id)?.title.clone();
        let key = (link.main.clone(), id.to_owned());
        let mut action = coverage.action;
        let mut summary = coverage.label.to_owned();
        let mut fit_summary = true;
        if let Some(pending) = self.connections.scoped_pending.get(&key) {
            action = None;
            fit_summary = false;
            summary = if *pending == State::Starting {
                "Starting coordinator…"
            } else {
                "Focusing coordinator…"
            }
            .into();
        } else if matches!(link.route, Route::Ambiguous { .. }) {
            summary.push_str(". Remove the extra coordinator label.");
        } else if let Some((route, error)) = self.connections.scoped_errors.get(&key)
            && route == &link.route
        {
            fit_summary = false;
            summary.clone_from(error);
        } else if let Some(ended) = &link.ended {
            summary = summary.replacen(
                "Ended",
                &format!("Ended {} ago", super::age(Some(ended.when))),
                1,
            );
        }
        if action.is_some() && self.model.as_ref()?.routing.launcher(root).is_none() {
            action = None;
            summary.push_str(" · Launcher needed. Set coordinator_start.");
        }
        let summary = if fit_summary {
            fitted("scope-summary", summary, coverage.short(), t)
        } else {
            super::message_with_detail("scope-summary", summary.clone(), summary, fit, t, cx)
        };
        let root = root.to_owned();
        let id = id.to_owned();
        let original = link.clone();
        let compact = self.narrow_window();
        Some(
            div()
                .flex()
                .items_center()
                .min_w_0()
                .gap(px(if compact { 3. } else { 10. }))
                .when(!compact, |row| {
                    row.child(Icon::Layers.draw(16., t.identity))
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .line_height(px(18.))
                        .child(
                            super::message_with_detail(
                                "scope-name",
                                title.clone(),
                                title,
                                fit,
                                t,
                                cx,
                            )
                            .map(crate::hit!("scope name")),
                        )
                        .child(
                            summary
                                .text_color(rgb(coverage.color(t)))
                                .map(crate::hit!("scope summary")),
                        ),
                )
                .when_some(action, |row, (label, event)| {
                    row.child(
                        crate::kit::secondary(
                            t,
                            "initiative-action",
                            label.into(),
                            crate::kit::State::Rest,
                        )
                        .when(compact, |button| button.px(px(8.)))
                        .when(fit.condensed(), Styled::flex_none)
                        .map(crate::hit!("scope action"))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            if shell.checkout_root() == Some(&root)
                                && shell.selected_initiative() == Some(&id)
                                && shell.scoped_link(&root, &id) == Some(&original)
                            {
                                shell.initiative_action(&root, &id, &original, event, cx);
                            }
                        })),
                    )
                }),
        )
    }

    fn initiative_action(
        &mut self,
        root: &Path,
        id: &str,
        link: &Link,
        event: Event,
        cx: &mut Context<Self>,
    ) {
        let Some(model) = &self.model else { return };
        let key = (link.main.clone(), id.to_owned());
        let state = self
            .connections
            .scoped_pending
            .get(&key)
            .copied()
            .unwrap_or_else(|| link.state(false));
        let Ok(next) = step(state, event) else { return };
        if !matches!(next.effects, [Effect::Launch | Effect::FocusTerminal]) {
            return;
        }
        let Some(command) = model.routing.launcher(root) else {
            return;
        };
        self.connections.scoped_pending.insert(key.clone(), next.to);
        self.connections.scoped_errors.remove(&key);
        let config = model.routing.clone();
        let original = link.clone();
        let root = root.to_owned();
        let id = id.to_owned();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (root, id, observed, result) = cx
                .background_spawn(async move {
                    let (observed, result) =
                        super::start::launch(&config, &root, Some(&id), &original, &command, event);
                    (root, id, observed, result)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.connections.scoped_pending.remove(&key);
                if let Some(current) = shell
                    .model
                    .as_mut()
                    .and_then(|m| m.initiatives.get_mut(&root))
                    .and_then(|links| links.get_mut(&id))
                    && current.main == key.0
                {
                    if let Some(observed) = observed {
                        *current = observed;
                    }
                    if let Err(reason) = result {
                        let message = if reason.starts_with("Terminal ")
                            || reason.starts_with("Herdr did not confirm ")
                        {
                            "Coordinator changed. Check Herdr.".into()
                        } else {
                            reason
                        };
                        shell
                            .connections
                            .scoped_errors
                            .insert(key, (current.route.clone(), message));
                    }
                }
                cx.notify();
            }));
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Shell {
        pub(crate) fn start_in_flight(&mut self) {
            let id = self.selected_initiative().unwrap().to_owned();
            let link = self
                .scoped_link(self.checkout_root().unwrap(), &id)
                .unwrap();
            let next = step(link.state(false), Event::Start).unwrap();
            self.connections
                .scoped_pending
                .insert((link.main.clone(), id), next.to);
        }
    }

    #[test]
    fn only_a_unique_live_scope_can_offer_focus() {
        let empty = Route::Unreachable { reason: "absent" };
        let live = Route::Label {
            address: "t41".into(),
        };
        let conflict = Route::Ambiguous {
            addresses: vec!["t41".into(), "t42".into()],
            fix: "remove one",
        };
        for (route, state, label, event) in [
            (
                &live,
                State::Own,
                "Own coordinator · Live",
                Some(Event::Focus),
            ),
            (
                &empty,
                State::Ended,
                "Ended · Repo covers it",
                Some(Event::Resume),
            ),
            (
                &empty,
                State::Uncovered,
                "Covered by the repo coordinator",
                Some(Event::Start),
            ),
            (
                &conflict,
                State::Choose,
                "Two coordinators · Repo covers it",
                None,
            ),
            (
                &conflict,
                State::Uncovered,
                "Two coordinators · Repo covers it",
                None,
            ),
        ] {
            let absent = coverage(route, state, false);
            assert!(!absent.label.contains("repo") && !absent.label.contains("Repo"));
            let coverage = coverage(route, state, true);
            assert_eq!(coverage.label, label);
            assert_eq!(coverage.action.map(|(_, event)| event), event);
        }
    }
}
