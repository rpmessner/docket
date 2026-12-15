use crate::{Shell, theme::Theme};
use docket_core::capacity::{Capacity, Limits};
use gpui::{Div, div, prelude::*, rgb};

docket_fsm::machine! {
    states { Closed, Open }
    events { Toggle, Change }
    effects { Save }
    refusals { Hidden }
    transitions {
        Closed + Toggle => Open / [];
        Open + Toggle => Closed / [];
        Open + Change => Open / [Save];
    }
    refuse {
        Closed + Change => Hidden;
    }
}

#[derive(Clone, Copy)]
enum Adjustment {
    Decrease,
    Increase,
    Clear,
}

struct Disabled;

impl Adjustment {
    fn apply(self, limit: Option<u32>) -> Result<Option<u32>, Disabled> {
        match self {
            Self::Decrease => limit.and_then(|n| n.checked_sub(1)).map(Some),
            Self::Increase => limit.unwrap_or_default().checked_add(1).map(Some),
            Self::Clear => limit.map(|_| None),
        }
        .ok_or(Disabled)
    }
}

fn label(capacity: &Capacity) -> String {
    let count = |n: Option<usize>| n.map_or_else(|| "unknown".into(), |v| v.to_string());
    let running = count(capacity.running);
    let mut text = match capacity.limit {
        Some(limit) => format!("Builds {running}/{limit}"),
        None => format!("Set build limit · {running} running"),
    };
    if let Some(limit) = capacity.repo_limit {
        text = format!("{text} · repo {}/{limit}", count(capacity.repo_running));
    }
    if capacity.remaining == Some(0) {
        text.push_str(" · Approved work waits: limit reached");
    } else if capacity.running.is_none() {
        text.push_str(" · Approved work waits for Herdr");
    }
    text
}

impl Shell {
    pub(super) fn build_indicator(
        &self,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        let model = self.model.as_ref()?;
        let repo = self.repo()?;
        let capacity =
            model
                .limits
                .capacity(repo.prefix(), repo.repo_limit, self.builds.as_deref());
        let text = label(&capacity);
        Some(
            t.button("builds", text, self.limits == State::Open)
                .h(gpui::px(28.))
                .when(self.limits == State::Closed, |b| b.bg(rgb(t.chrome)))
                .border_0()
                .text_size(gpui::px(11.8))
                .when(
                    capacity.limit.is_none() && self.limits == State::Closed,
                    |button| button.text_color(rgb(t.needs_you)),
                )
                .min_w_0()
                .truncate()
                .on_click(cx.listener(|shell, _, _, cx| {
                    shell.change_limit(Event::Toggle, None, None, cx);
                })),
        )
    }

    fn change_limit(
        &mut self,
        event: Event,
        prefix: Option<&str>,
        value: Option<u32>,
        cx: &mut Context<Self>,
    ) {
        let Ok(next) = step(self.limits, event) else {
            return;
        };
        self.limits = next.to;
        self.limit_error = None;
        self.click(Some(if event == Event::Toggle {
            "Builds"
        } else {
            "Build limit"
        }));
        for Effect::Save in next.effects {
            if let Some(model) = &mut self.model {
                let saved = if prefix.is_some() {
                    model
                        .repos
                        .get_mut(self.repo)
                        .and_then(|checkout| match &mut checkout.health {
                            crate::model::Health::Readable(repo) if repo.prefix() == prefix => {
                                Some(repo)
                            }
                            crate::model::Health::Readable(_)
                            | crate::model::Health::Watched
                            | crate::model::Health::Unreadable { .. } => None,
                        })
                        .ok_or_else(|| std::io::Error::other("repository changed"))
                        .and_then(|repo| {
                            repo.set_repo_limit(value, Some(docket_core::Role::Owner))
                                .map_err(std::io::Error::other)
                        })
                } else {
                    Limits::set_global(&model.config_path, value)
                        .map(|limits| model.limits = limits)
                };
                match saved {
                    Ok(()) => self.last_write = Some(std::time::Instant::now()),
                    Err(e) => {
                        let reason = if e.kind() == std::io::ErrorKind::IsADirectory {
                            "the config path is a folder".into()
                        } else {
                            crate::model::io_reason(&e)
                        };
                        self.limit_error = Some((
                            prefix.map(str::to_owned),
                            format!("Build limit not saved: {reason}. Try again."),
                        ));
                    }
                }
            }
        }
        cx.notify();
    }

    fn build_limit(&self, prefix: Option<&str>) -> Option<u32> {
        match prefix {
            Some(_) => self.repo()?.repo_limit,
            None => self.model.as_ref()?.limits.global,
        }
    }

    pub(super) fn limit_controls(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        if self.limits == State::Closed {
            return None;
        }
        let prefix = self.repo()?.prefix();
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap_3()
            .px_4()
            .py_2();
        let mut feedback = None;
        for key in std::iter::once(None).chain(prefix.map(Some)) {
            let limit = self.build_limit(key);
            let scope = key.map_or_else(|| "Global".into(), |p| format!("Repo ({p})"));
            let mut group = div().flex().items_center().gap_1().child(format!(
                "{scope}: {}",
                limit.map_or_else(|| "unset".into(), |n| n.to_string())
            ));
            for (title, change) in [
                ("−", Adjustment::Decrease),
                ("+", Adjustment::Increase),
                ("Clear", Adjustment::Clear),
            ] {
                let prefix = key.map(str::to_owned);
                let button = t.button(
                    gpui::SharedString::from(format!("{scope}-{title}")),
                    title.into(),
                    false,
                );
                group = group.child(if change.apply(limit).is_ok() {
                    button.on_click(cx.listener(move |shell, _, _, cx| {
                        // Several clicks can use the same frame's listener.
                        let prefix = prefix.as_deref();
                        if let Ok(value) = change.apply(shell.build_limit(prefix)) {
                            shell.change_limit(Event::Change, prefix, value, cx);
                        }
                    }))
                } else {
                    button.opacity(0.45).cursor_default()
                });
            }
            row = row.child(group);
            if let Some((failed, message)) = &self.limit_error
                && failed.as_deref() == key
            {
                feedback = Some(
                    div()
                        .px_4()
                        .text_right()
                        .text_color(rgb(t.colors[2]))
                        .child(format!("{scope}: {message}")),
                );
            }
        }
        let controls = row.child(
            div()
                .text_xs()
                .text_color(rgb(t.muted))
                .child("0 pauses builds"),
        );
        Some(div().flex_none().children(feedback).child(controls))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_visible_controls_save_limits() {
        for row in TABLE {
            for state in row.from {
                let save = step(*state, row.event).is_ok_and(|s| s.effects == [Effect::Save]);
                assert_eq!(save, *state == State::Open && row.event == Event::Change);
            }
        }
    }

    #[test]
    fn unavailable_is_not_idle_and_a_full_repo_explains_the_wait() {
        let mut settings = Limits::default();
        let unknown = label(&settings.capacity(Some("demo"), None, None));
        assert!(unknown.contains("unknown"));
        assert!(unknown.starts_with("Set build limit"));
        settings.global = Some(3);
        let full = settings.capacity(
            Some("demo"),
            Some(1),
            Some(&["demo-1".into(), "other-2".into()]),
        );
        assert_eq!(
            label(&full),
            "Builds 2/3 · repo 1/1 · Approved work waits: limit reached"
        );
    }
}
