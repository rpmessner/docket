use crate::{
    Shell,
    theme::{Icon, Theme},
};
use docket_core::{
    Repository,
    coordinator::{
        Route,
        link::{Event, Link, State, step},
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
            Some(("Start", Event::Start)),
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
                .flex_none()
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
                .child(coverage.label)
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

    pub(crate) fn initiative_line(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let id = self.selected_initiative()?;
        let root = self.checkout_root()?;
        let link = self.scoped_link(root, id)?;
        let coverage = self.coverage(root, id)?;
        let title = self.repo()?.get(id)?.title.clone();
        let key = (link.main.clone(), id.to_owned());
        let mut action = coverage.action;
        let mut summary = coverage.label.to_owned();
        if let Some(pending) = self.connections.scoped_pending.get(&key) {
            action = None;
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
        let root = root.to_owned();
        let id = id.to_owned();
        let original = link.clone();
        Some(
            div()
                .flex()
                .items_center()
                .min_w_0()
                .gap_2()
                .child(Icon::Layers.draw(16., t.identity))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .line_height(px(18.))
                        .child(
                            super::message("scope-name", title, t, cx)
                                .map(crate::hit!("scope name")),
                        )
                        .child(
                            super::message("scope-summary", summary, t, cx)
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
                        let message = if reason.split_whitespace().any(|word| {
                            docket_core::remote::terminal_id(
                                word.trim_matches(|c: char| !c.is_ascii_alphanumeric()),
                            ) && word.chars().any(|c| c.is_ascii_digit())
                        }) {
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
