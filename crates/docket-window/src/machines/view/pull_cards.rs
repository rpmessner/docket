use super::{
    Click, Pane, Phase, Project, Reviewed, Shell, Target, Theme, row, stack, status, text_line,
};
use docket_core::{pull::sent_back::Delivery, remote::Pull};
use gpui::{Div, SharedString, prelude::*};

fn summary(p: &Pull, mut card: Div, cx: &Context<Shell>) -> Div {
    let line = |text| text_line(Pane::Pulls, cx, text);
    let d = &p.details;
    let merge = match d.mergeable.as_deref() {
        Some("CONFLICTING") => "Conflicts",
        Some("MERGEABLE") => "No conflicts",
        _ => "Conflicts unknown",
    };
    card = card.child(line(format!(
        "{}   ·   {merge}",
        p.oid.get(..7).unwrap_or(&p.oid)
    )));
    for c in d.checks.iter().flatten() {
        let name = c
            .name
            .as_ref()
            .or(c.context.as_ref())
            .map_or("Check", String::as_str);
        card = card.child(line(format!(
            "{name} · {}",
            c.result().or(c.status.as_deref()).unwrap_or("Unknown")
        )));
    }
    for file in d.files.iter().flatten() {
        card = card.child(line(format!(
            "{}   +{} −{}",
            file.path, file.additions, file.deletions
        )));
    }
    card
}
impl Shell {
    pub(super) fn pull_card(
        &self,
        project: &Project,
        p: &Pull,
        name: &str,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        let source = format!("{name} · {}", project.name);
        let (mut details, mut fix) = self.pull_details(project, p, t, cx);
        let chat = self
            .machines
            .far_chat(&project.key, p.details.issue_ticket.as_deref(), t, cx);
        // Leave the original far layout alone on pulls without a linked ticket.
        if chat.is_none()
            && let Some(button) = fix.take()
        {
            details = details.child(row().child(button));
        }
        Shell::read_only_pull(t, &source, name, p, cx)
            .child(details)
            .child(
                row().flex_wrap().children(chat).children(fix).child(
                    crate::kit::primary(
                        t,
                        SharedString::from(format!("far-approve-{}-{}", project.key, p.number)),
                        "Approve".into(),
                        crate::kit::State::Disabled,
                    )
                    .tooltip(move |_, cx| {
                        cx.new(|_| {
                            crate::connection::Tip(
                                "Pull approval is unavailable on another machine.".into(),
                                t,
                            )
                        })
                        .into()
                    }),
                ),
            )
            .when(p.fix_op().is_none(), |card| {
                card.child(t.read_only_note(name))
            })
    }
    fn pull_details(
        &self,
        project: &Project,
        p: &Pull,
        t: Theme,
        cx: &Context<Shell>,
    ) -> (Div, Option<gpui::Stateful<Div>>) {
        let d = &p.details;
        let (Some(s), Some(machine)) = (self.machines.session(), self.machines.current()) else {
            return (stack(), None);
        };
        let mut card = stack();
        if let Some(g) = s.gallery(&project.key, &p.url) {
            card = card.relative().child(g.visibility(cx));
            let prose = crate::prose::Prose::new(t, self, cx).far_pull(g);
            for (i, block) in crate::markdown::parse(&p.body).iter().enumerate() {
                card = card.child(prose.block(i, block));
            }
        } else if !p.body.is_empty() {
            card = card.child(text_line(Pane::Pulls, cx, p.body.clone()));
        }
        card = summary(p, card, cx);
        let key = Target {
            machine: machine.clone(),
            project: project.key.clone(),
            id: p.url.clone(),
            step: false,
        };
        if let Some(saved) = &d.sent_back {
            let delivery = match &saved.delivery {
                Delivery::Local => "No coordinator",
                Delivery::Failed(_) => "Notice not delivered",
                Delivery::Unknown => "Notice delivery unknown",
                Delivery::Sent(_) => "Coordinator notified",
            };
            card = card.child(text_line(
                Pane::Pulls,
                cx,
                format!("Sent back · {delivery}"),
            ));
        }
        let Some(version) = &d.fix_version else {
            return (card, None);
        };
        let online = s.fresh(&key, version);
        let reviewed = Reviewed::Pull {
            pull_version: version.clone(),
            head: p.oid.clone(),
        };
        let mut retry = false;
        if let Some(decision) = self.machines.answers.find(&key)
            && (decision.pending() || decision.reviewed.version() == version)
        {
            card = card.child(text_line(Pane::Pulls, cx, status(decision)));
            retry = decision.phase == Phase::Retryable && decision.reviewed.version() == version;
            if (decision.pending() && !retry) || decision.phase == Phase::Confirmed {
                return (card, None);
            }
        }
        let Some(op) = p.fix_op().filter(|_| online) else {
            return (card, None);
        };
        let (label, click) = if retry {
            ("Send again", Click::Retry)
        } else if op == "send_back" {
            ("Send back for a fix", Click::Fix(op))
        } else {
            ("Retry notice", Click::Fix(op))
        };
        let id = SharedString::from(format!("fix-{}-{}", key.project, key.id));
        let fix = t
            .button(id, label.into(), true)
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.far_click(&key, &reviewed, click.clone(), cx);
            }));
        (card, Some(fix))
    }
}
