use super::{
    Click, Phase, Project, Reviewed, Session, Shell, Target, Theme, card, failure, feedback, line,
    row, stack,
};
use crate::{
    kit::{self, State as Face},
    menu::row::{Item, trailing_desk_footer},
    steps::{Field, history_row},
    theme::Icon,
};
use docket_core::steps::{OwnerStep, State};
use gpui::{Div, SharedString, prelude::*};

struct Controls {
    key: Target,
    reviewed: Reviewed,
    online: bool,
    single: bool,
}
impl Controls {
    fn send(
        &self,
        label: &'static str,
        click: Click,
        t: Theme,
        cx: &Context<Shell>,
    ) -> gpui::Stateful<Div> {
        let key = self.key.clone();
        let reviewed = self.reviewed.clone();
        let button = if self.single {
            kit::primary
        } else {
            kit::secondary
        };
        button(
            t,
            SharedString::from(format!("{label}-{}", key.id)),
            label.into(),
            if self.online {
                Face::Rest
            } else {
                Face::Disabled
            },
        )
        .map(crate::hit!(label))
        .when(self.online, |d| {
            d.on_click(cx.listener(move |shell, _, _, cx| {
                shell.far_click(&key, &reviewed, click.clone(), cx);
            }))
        })
    }
    fn cancel(&self, t: Theme, cx: &Context<Shell>) -> impl IntoElement {
        let key = self.key.clone();
        let reviewed = self.reviewed.clone();
        kit::icon_button(
            t,
            SharedString::from(format!("cancel-{}", key.id)),
            "Cancel",
            Icon::Error,
            32.,
            Face::Rest,
            cx.listener(move |shell, _, w, cx| {
                shell.edit_far_step(&key, &reviewed, None, t, w, cx);
            }),
        )
    }
    fn render(
        &self,
        shell: &Shell,
        s: &Session,
        mut body: Div,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        let answers = &shell.machines.answers;
        let Reviewed::Step { step, .. } = &self.reviewed else {
            return body;
        };
        let open = step.state == State::Open;
        let mut actions = row().flex_wrap().justify_end();
        if let Some(d) = answers.find(&self.key) {
            let same = s.data.as_ref().is_some_and(|data| data.store == d.store);
            body = feedback(body, d, t, cx, same && open && d.phase == Phase::Draft);
            if !same {
                return body
                    .child("The records on this machine were replaced. Check the step there.");
            }
            if self.reviewed.version() != d.reviewed.version()
                && d.phase != Phase::Confirmed
                && let Reviewed::Step { step: old, .. } = &d.reviewed
            {
                body = body.child(description(old, "Previously reviewed", t, cx));
            }
            if !open {
                return body;
            }
            match d.phase {
                Phase::Retryable if self.online => {
                    return body.child(actions.child(self.send("Send again", Click::Retry, t, cx)));
                }
                Phase::Changed | Phase::Refused if self.online => {
                    return body.child(actions.child(self.send(
                        "Review step",
                        Click::Review,
                        t,
                        cx,
                    )));
                }
                Phase::Draft => {
                    if let Some(field) = d.field {
                        let editor = answers.editors.get(&self.key).map(|(_, e)| e.clone());
                        body = body.child(field.input(t, editor, &d.text));
                        if self.online && !d.text.trim().is_empty() {
                            actions = actions.child(self.send(
                                field.send_label(),
                                Click::Complete,
                                t,
                                cx,
                            ));
                        }
                        return body.child(actions.child(self.cancel(t, cx)));
                    }
                }
                Phase::Sent
                | Phase::Unknown
                | Phase::Retryable
                | Phase::Retiring
                | Phase::Changed
                | Phase::Refused
                | Phase::Confirmed => return body,
            }
        }
        if !open {
            return body;
        }
        let items = [
            (Field::Result, "Done with a result", Icon::Pen),
            (Field::Reason, "Cannot do", Icon::Error),
        ]
        .into_iter()
        .map(|(field, label, icon)| {
            let key = self.key.clone();
            let reviewed = self.reviewed.clone();
            Item::action(label, icon, move |shell, w, cx| {
                shell.edit_far_step(&key, &reviewed, Some(field), t, w, cx);
            })
        })
        .collect();
        let chat = shell
            .machines
            .desk_chat(&self.key.project, step.ticket.as_deref(), t, cx);
        let primary = self.send("Done", Click::Complete, t, cx);
        body.child(trailing_desk_footer(
            "far-step",
            &step.id,
            primary,
            items,
            chat,
            t,
            cx.weak_entity(),
        ))
    }
}
fn description(step: &OwnerStep, source: &str, t: Theme, cx: &Context<Shell>) -> Div {
    use crate::selection::Pane::Steps;
    let mut body = card(t, source, step.instruction.clone(), Steps, cx)
        .child(Shell::next_action(step, Steps, t, cx));
    for item in step.ticket.iter().chain(&step.evidence) {
        body = body.child(super::text_line(Steps, cx, item.clone()));
    }
    body
}
impl Shell {
    pub(super) fn far_steps(
        &self,
        s: &Session,
        p: &Project,
        name: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let data = &p.sections.steps;
        let mut list = stack().flex_none();
        if let Some(error) = failure(s, p, name, "Your steps", data) {
            list = list.child(error);
        }
        let Some(versions) = &p.sections.step_versions else {
            return list.child(line(format!("Update docket on {name} to see steps")));
        };
        let Some(machine) = self.machines.current() else {
            return list;
        };
        let source = format!("{name} · {}", p.name);
        let mut rows: Vec<_> = data.rows.iter().flatten().collect();
        rows.sort_by_key(|r| {
            (
                r.state != State::Open,
                Some(&r.id) != s.linked.as_ref(),
                std::cmp::Reverse(&r.resolved),
            )
        });
        if data.error.is_none() && rows.first().is_none_or(|r| r.state != State::Open) {
            list = list.child(line("Nothing needs you here.".into()));
        }
        let single = rows
            .iter()
            .filter(|step| step.state == State::Open && versions.contains_key(&step.id))
            .count()
            == 1;
        let mut history = false;
        for step in rows {
            let Some(version) = versions.get(&step.id) else {
                continue;
            };
            let key = Target {
                machine: machine.clone(),
                project: p.key.clone(),
                id: step.id.clone(),
                step: true,
            };
            let body = if step.state == State::Open {
                let mut body = if let Some(gallery) = s.gallery(&p.key, &step.id) {
                    let text_line = |text| super::text_line(super::Pane::Steps, cx, text);
                    let mut heading = stack()
                        .child(text_line(source.clone()))
                        .child(text_line(step.instruction.clone()));
                    for text in step
                        .ticket
                        .iter()
                        .chain(&step.evidence)
                        .filter(|u| !gallery.contains(u))
                    {
                        heading = heading.child(text_line(text.clone()));
                    }
                    let details = step.details.clone().unwrap_or_default();
                    let extra = gallery.previews_except(details.images(), t, cx);
                    self.rich_content(step, (&details, Some(gallery)), heading, Some(extra), t, cx)
                        .relative()
                        .child(gallery.visibility(cx))
                } else {
                    description(step, &source, t, cx)
                };
                if let Some(text) = &step.copy {
                    body = body.child(self.copy_line(
                        &format!("far-{}-{}", machine.id, step.id),
                        text,
                        t,
                        cx,
                    ));
                }
                body
            } else {
                if !history {
                    list = list.child(line(format!("History · {source}")));
                    history = true;
                }
                stack().child(history_row(step, t, cx))
            };
            let controls = Controls {
                online: s.fresh(&key, version),
                single,
                key,
                reviewed: Reviewed::Step {
                    version: version.clone(),
                    step: Box::new(step.clone()),
                },
            };
            list = list.child(controls.render(self, s, body, t, cx));
        }
        list
    }
}
