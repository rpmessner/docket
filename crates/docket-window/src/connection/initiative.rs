use crate::{
    Shell, kit,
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

fn initiative_button(
    t: Theme,
    fit: FooterFit,
    narrow: bool,
    verb: &str,
    title: &str,
    suffix: &str,
    state: kit::State,
) -> gpui::Stateful<Div> {
    let label = format!("{verb} {title} {suffix}");
    #[cfg(test)]
    let target = label.clone();
    let id = "initiative-action";
    // The densities above ShortTitle all keep the whole title. Only when even the
    // tightest of them does not fit the row does the word stand in for it.
    let button = if fit.short_title() {
        // Sighted users read the word; the accessible name keeps the whole title.
        super::footer_button(t, id, format!("{verb} epic {suffix}"), state, narrow, false)
            // Tests and automation still find the button by its whole name.
            .map(crate::hit!(label.clone()))
            .aria_label(label)
    } else {
        super::footer_button(t, id, label, state, narrow, fit.stacked)
    };
    button.when(state == kit::State::Disabled, |b| {
        b.opacity(1.)
            .text_color(rgb(t.colors[0]))
            .bg(rgb(t.wash(t.colors[0], 10)))
            .border_color(rgb(t.wash(t.colors[0], 35)))
            .map(crate::hit!(target))
    })
}

// Where the button says "epic" the tooltip names the epic it stands for.
fn action_tooltip(fit: FooterFit, verb: &str, title: &str, summary: String) -> String {
    if fit.short_title() {
        format!("{verb} {title} coordinator · {summary}")
    } else {
        summary
    }
}

#[derive(Clone, Copy)]
enum Placement {
    Footer(FooterFit),
    Home,
}

struct Coverage {
    label: &'static str,
    action: Option<Event>,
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
        ("Own coordinator · Live", Some(Event::Focus))
    } else if state.can_resume() {
        (
            if repo {
                "Ended · Repo covers it"
            } else {
                "Ended"
            },
            Some(Event::Resume),
        )
    } else if state.can_start() {
        (
            if repo {
                "Covered by the repo coordinator"
            } else {
                "No coordinator"
            },
            Some(Event::Start),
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

    fn detail(&self, link: &Link) -> String {
        if matches!(link.route, Route::Ambiguous { .. }) {
            format!("{}. Remove the extra coordinator label.", self.label)
        } else if let Some(ended) = &link.ended {
            self.label.replacen(
                "Ended",
                &format!("Ended {} ago", super::age(Some(ended.when))),
                1,
            )
        } else {
            self.label.to_owned()
        }
    }

    fn color(&self, t: Theme) -> u32 {
        match self.action {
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
        let repo = self.repo()?;
        self.initiative_control(repo, repo.get(id)?, Placement::Footer(fit), t, cx)
    }

    pub(crate) fn home_epic_coordinator(
        &self,
        repo: &Repository,
        epic: &docket_core::Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        self.initiative_control(repo, epic, Placement::Home, t, cx)
    }

    fn initiative_control(
        &self,
        repo: &Repository,
        epic: &docket_core::Ticket,
        placement: Placement,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let root = repo.root.as_path();
        let id = epic.id.as_str();
        let title = &epic.title;
        let link = self.scoped_link(root, id)?;
        let coverage = self.coverage(root, id)?;
        let fit = match placement {
            Placement::Footer(fit) => fit,
            Placement::Home => FooterFit::LEGACY,
        };
        let key = (link.main.clone(), id.to_owned());
        let narrow = self.narrow_window();
        let row = match placement {
            Placement::Footer(_) => super::footer_action_row(narrow, fit.stacked),
            Placement::Home => div().flex().items_center().flex_wrap().gap_2().min_w_0(),
        };
        let message =
            |id, text: String| super::message_with_detail(id, text.clone(), text, fit, t, cx);
        let button = |verb, suffix, state| match placement {
            Placement::Footer(_) => initiative_button(t, fit, narrow, verb, title, suffix, state),
            Placement::Home => kit::secondary(
                t,
                "home-epic-coordinator",
                format!("{verb} epic {suffix}"),
                state,
            )
            .aria_label(format!("{verb} {title} {suffix}")),
        };
        let pending = match self.connections.scoped_pending.get(&key) {
            Some(State::Starting) => Some("Starting"),
            Some(State::Focusing) => Some("Focusing"),
            _ => None,
        };
        if let Some(verb) = pending {
            return Some(row.child(button(verb, "coordinator…", kit::State::Disabled)));
        }
        let mut summary = coverage.detail(link);
        let verb = match coverage.action {
            Some(Event::Focus) => Some("Focus"),
            Some(Event::Start) => Some("Start"),
            Some(Event::Resume) => Some("Resume"),
            _ => None,
        };
        let error = self
            .connections
            .scoped_errors
            .get(&key)
            .filter(|(route, _)| route == &link.route)
            .map(|(_, error)| error.as_str());
        let action = verb.zip(coverage.action).filter(|_| {
            self.model
                .as_ref()
                .is_some_and(|m| m.routing.launcher(root).is_some())
        });
        let error_message =
            |reason: &str| message("scope-error", reason.to_owned()).text_color(rgb(t.colors[2]));
        let Some((verb, event)) = action else {
            if let Some(error) = error {
                return Some(row.child(error_message(error)));
            }
            if verb.is_some() {
                summary.push_str(" · Launcher needed. Set coordinator_start.");
            }
            return Some(
                row.child(
                    message("scope-summary", format!("{title} · {summary}"))
                        .text_color(rgb(coverage.color(t)))
                        .map(crate::hit!("scope summary")),
                ),
            );
        };
        let root = root.to_owned();
        let id = id.to_owned();
        let original = link.clone();
        let detail = action_tooltip(fit, verb, title, summary);
        Some(
            row.child(
                button(verb, "coordinator", kit::State::Rest)
                    .tooltip(move |_, cx| cx.new(|_| super::Tip(detail.clone(), t)).into())
                    .map(crate::hit!("scope action"))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        let selected = match placement {
                            Placement::Footer(_) => {
                                shell.checkout_root() == Some(&root)
                                    && shell.selected_initiative() == Some(&id)
                            }
                            Placement::Home => {
                                shell.home_finder()
                                    && shell.home_epic().is_some_and(|(repo, epic)| {
                                        repo.root == root && epic.id == id
                                    })
                            }
                        };
                        if selected && shell.scoped_link(&root, &id) == Some(&original) {
                            shell.initiative_action(&root, &id, &original, event, cx);
                        }
                    })),
            )
            .when_some(error, |row, reason| row.child(error_message(reason))),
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
            assert_eq!(coverage.action, event);
        }
    }

    #[test]
    fn the_tooltip_holds_the_full_title_where_the_button_says_epic() {
        let fit = |density| FooterFit {
            density,
            ..FooterFit::LEGACY
        };
        let title = "Search archived projects across every remote workspace";
        let word = action_tooltip(
            fit(crate::view::FooterDensity::ShortTitle),
            "Focus",
            title,
            "Live".into(),
        );
        assert_eq!(word, format!("Focus {title} coordinator · Live"));
        let whole = action_tooltip(
            fit(crate::view::FooterDensity::Condensed),
            "Focus",
            title,
            "Live".into(),
        );
        assert_eq!(whole, "Live");
    }
}
