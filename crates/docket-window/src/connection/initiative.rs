use crate::{Shell, kit, theme::Theme};
use docket_core::{
    Repository,
    coordinator::{
        Route,
        link::{Effect, Event, Link, State, step},
    },
};
use gpui::{Div, div, prelude::*, rgb};
use std::path::Path;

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

impl Coverage {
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

    pub(crate) fn home_epic_coordinator(
        &self,
        repo: &Repository,
        epic: &docket_core::Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        // Only the Board epic header has a coordinator control.

        let root = repo.root.as_path();
        let id = epic.id.as_str();
        let title = &epic.title;
        let link = self.scoped_link(root, id)?;
        let coverage = self.coverage(root, id)?;
        let key = (link.main.clone(), id.to_owned());
        let row = div().flex().items_center().flex_wrap().gap_2().min_w_0();
        let message = |id, text| super::message(id, text, t, cx);
        let button = |verb, suffix, state| {
            kit::secondary(
                t,
                "home-epic-coordinator",
                format!("{verb} epic {suffix}"),
                state,
            )
            .aria_label(format!("{verb} {title} {suffix}"))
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
        let detail = summary;
        Some(
            row.child(
                button(verb, "coordinator", kit::State::Rest)
                    .tooltip(move |_, cx| cx.new(|_| super::Tip(detail.clone(), t)).into())
                    .map(crate::hit!("scope action"))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        let selected = shell.home_finder()
                            && shell
                                .home_epic()
                                .is_some_and(|(repo, epic)| repo.root == root && epic.id == id);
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
                        super::start::launch(&config, &root, &id, &original, &command, event);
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
}
