use super::{
    Click, Machines, Phase, Project, Reviewed, Session, Shell, Tab, Target, Theme, line, row,
    status,
};
use docket_core::remote::{Args, Coordinator, Outcome, Presence};
use gpui::{Div, SharedString, div, prelude::*};

// Size the flex item with the same font and variable-length names as the
// painted label. Otherwise a wider age can wrap the adjacent actions.
const AGE_SAMPLE: &str = "88888 h 88 min";

fn timed_label(sample: String, label: impl IntoElement) -> Div {
    div()
        .relative()
        .min_w_0()
        .child(div().invisible().child(sample))
        .child(div().absolute().inset_0().child(label))
}

struct Controls {
    now: std::time::SystemTime,
    target: Target,
    reviewed: Reviewed,
}
impl Controls {
    fn button(
        &self,
        label: &'static str,
        click: Option<Click>,
        t: Theme,
        cx: &Context<Shell>,
    ) -> gpui::Stateful<Div> {
        let key = self.target.clone();
        let reviewed = self.reviewed.clone();
        crate::kit::secondary(
            t,
            SharedString::from(format!("coordinator-{label}")),
            label.into(),
            crate::kit::State::Rest,
        )
        .map(crate::hit!(label))
        .on_click(cx.listener(move |shell, _, _, cx| {
            if let Some(click) = &click {
                shell.far_click(&key, &reviewed, click.clone(), cx);
            } else {
                shell.focus_far(&key, &reviewed, cx);
            }
        }))
    }
    fn actions(
        &self,
        mut body: Div,
        c: &Coordinator,
        go: bool,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        let launch =
            |label, op| self.button(label, Some(Click::Coordinator(op, Args::Empty {})), t, cx);
        body = match c.presence {
            Presence::Live { .. } => body.child(row().child(self.button("Focus", None, t, cx))),
            Presence::Missing | Presence::Ended { .. } if !c.launch_enabled => body,
            Presence::Missing => body.child(row().child(launch("Start", "start"))),
            Presence::Ended { .. } => body.child(
                row()
                    .flex_wrap()
                    .child(launch("Resume coordinator", "resume"))
                    .child(launch("Start a new one", "fresh")),
            ),
            Presence::Choose | Presence::Offline | Presence::Trouble { .. } => body,
        };
        if go {
            for candidate in &c.candidates {
                let address = candidate.address.clone();
                let click = Click::Coordinator(
                    "choose_coordinator",
                    Args::Address {
                        address: address.clone(),
                    },
                );
                let label = |age: &str| {
                    format!(
                        "{} · {address} · {} · {age}",
                        candidate.name, candidate.program
                    )
                };
                let age = crate::connection::age_at(candidate.created_ms, self.now);
                let text = line(label(&age));
                let text = if candidate.created_ms.is_some() {
                    timed_label(label(AGE_SAMPLE), text)
                } else {
                    text
                };
                body = body.child(
                    row()
                        .id(SharedString::from(address))
                        .child(text.map(crate::hit!("candidate label")).flex_1().min_w_0())
                        .child(self.button("Use this one", Some(click), t, cx)),
                );
            }
        }
        body
    }
}
fn summary(c: &Coordinator, role: &str, name: &str, project: &str, age: &str) -> String {
    let mut text = match &c.presence {
        Presence::Offline => format!("{role} unavailable · Cannot verify Herdr on {name}"),
        Presence::Missing if c.covered.is_some() => "No project coordinator".into(),
        Presence::Missing => format!("No {} running on {name}.", role.to_lowercase()),
        Presence::Live { .. } => format!("{role}: {project}"),
        Presence::Ended { .. } => format!("{role} ended · {age} ago"),
        Presence::Trouble { reason, .. } => format!("{role}: {reason}"),
        Presence::Choose => "Choose a coordinator on the Work approvals tab".into(),
    };
    if c.covered.is_some() {
        text = format!("{text} · Covered by global coordinator on {name}");
    }
    text
}
impl Machines {
    pub(in crate::machines) fn coordinator_line(
        &self,
        s: &Session,
        selected: Option<&Project>,
        name: &str,
        compact: bool,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Option<Div> {
        let data = s.data.as_ref()?;
        let (project, role) = match selected {
            Some(repo) => (repo.key.clone(), "Coordinator"),
            None if s.prefs.page.project.is_none() => (String::new(), "Global coordinator"),
            None => return None,
        };
        let c = data.coordinator(&project)?;
        let target = Target {
            machine: self.current()?.clone(),
            project,
            id: "coordinator".into(),
            step: false,
        };
        let now = std::time::SystemTime::now();
        #[cfg(test)]
        let now = s.strip_clock.unwrap_or(now);
        let label = selected.map_or(name, |p| p.name.as_str());
        let message = |age: &str| {
            crate::connection::message("far-connection", summary(c, role, name, label, age), t, cx)
        };
        let mut body = crate::connection::coordinator_row(t, compact).when(
            !matches!(c.presence, Presence::Live { .. })
                || c.warning.is_some()
                || self.answers.find(&target).is_some()
                || s.navigation.contains_key(&c.group),
            |d| d.flex_wrap().whitespace_normal(),
        );
        body = if let Presence::Ended { ended } = &c.presence {
            let age = crate::connection::age_at(Some(ended.when), now);
            body.child(
                timed_label(summary(c, role, name, label, AGE_SAMPLE), message(&age))
                    .whitespace_nowrap(),
            )
        } else {
            body.child(message(""))
        };
        if let Some(warning) = &c.warning {
            body = body.child(line(warning.clone()));
        }
        let online = s.fresh(&target, &c.version);
        let controls = Controls {
            now,
            target: target.clone(),
            reviewed: Reviewed::Coordinator {
                coordinator_version: c.version.clone(),
                group: c.group.clone(),
            },
        };
        if let Some(phase) = s.navigation.get(&c.group) {
            let message = match phase {
                Phase::Sent => "Focusing coordinator…",
                Phase::Confirmed => "Focused in Herdr",
                Phase::Draft
                | Phase::Unknown
                | Phase::Retryable
                | Phase::Retiring
                | Phase::Changed
                | Phase::Refused => "Could not focus coordinator. Check Herdr.",
            };
            body = body.child(line(message.into()));
        } else if let Some(d) = self.answers.find(&target) {
            if d.store != data.store {
                return Some(body.child("The remote store changed. Check Herdr."));
            }
            let message = match (&d.phase, &d.result) {
                (
                    Phase::Confirmed,
                    Some(Outcome::Confirmed {
                        address: Some(_),
                        version,
                        ..
                    }),
                ) if version == &c.version => format!("{} · {name}", status(d)),
                (Phase::Confirmed, _) => String::new(),
                (Phase::Changed | Phase::Retiring, _) => {
                    "Coordinator changed. Check the current sessions.".into()
                }
                _ => status(d),
            };
            if !message.is_empty() {
                body = body.child(line(message));
            }
            if online && d.phase == Phase::Retryable && d.reviewed.version() == c.version {
                return Some(body.child(row().child(controls.button(
                    "Send again",
                    Some(Click::Retry),
                    t,
                    cx,
                ))));
            }
        }
        if online && !self.busy_coordinator(&target, &c.group) {
            body = controls.actions(body, c, s.prefs.page.tab == Tab::Go, t, cx);
        }
        Some(body)
    }
}
