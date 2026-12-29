use super::super::signed_approval::{CardFace, format_utc_hhmm};
use super::{
    Click, Pane, Phase, Project, Reviewed, Shell, Target, Theme, stack, status, text_line,
};
use crate::{
    kit::{self, State as Face},
    menu::row::{Item, trailing_desk_footer},
    theme::Icon,
};
use docket_core::{
    pull::sent_back::{self, Delivery},
    remote::Pull,
};
use gpui::{Div, SharedString, prelude::*, rgb};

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

fn destination_copy(
    face: &CardFace,
    name: &str,
    short_head: &str,
    t: Theme,
) -> (String, u32, Face) {
    match face {
        CardFace::Setup => (
            format!("Pair both windows to approve here. You can still approve on {name}."),
            t.muted,
            Face::Disabled,
        ),
        CardFace::Ready => (format!("Paired with {name}"), t.muted, Face::Rest),
        CardFace::Busy => (
            format!("Checking {short_head}…"),
            t.muted,
            Face::Busy("Approving…"),
        ),
        CardFace::Unknown => (
            format!("Checking whether {name} saved your approval…"),
            t.needs_you,
            Face::Disabled,
        ),
        CardFace::Stale => (
            format!("Version changed on {name}. Refresh and review the new version."),
            t.needs_you,
            Face::Disabled,
        ),
        CardFace::Expired => (
            "Request expired. Refresh and approve again.".into(),
            t.needs_you,
            Face::Disabled,
        ),
        CardFace::Unpaired => (
            format!("Pairing ended. Pair both windows again or approve on {name}."),
            t.needs_you,
            Face::Disabled,
        ),
        CardFace::Receipt { from, at } => {
            let prefix = match from {
                Some(window) => format!("Approved from {window} · {short_head}"),
                None => format!("Approved on {name} · {short_head}"),
            };
            let text = match format_utc_hhmm(at.as_deref()) {
                Some(hhmm) => format!("{prefix} · {hhmm}"),
                None => prefix,
            };
            (text, t.closed, Face::Disabled)
        }
    }
}

fn pull_for_header<'a>(p: &'a Pull, card_face: &CardFace) -> std::borrow::Cow<'a, Pull> {
    match card_face {
        CardFace::Receipt { .. } if p.approved != Some(true) => {
            let mut copy = p.clone();
            copy.approved = Some(true);
            std::borrow::Cow::Owned(copy)
        }
        CardFace::Stale if p.approved.is_some() => {
            let mut copy = p.clone();
            copy.approved = None;
            std::borrow::Cow::Owned(copy)
        }
        CardFace::Setup
        | CardFace::Ready
        | CardFace::Busy
        | CardFace::Unknown
        | CardFace::Stale
        | CardFace::Expired
        | CardFace::Unpaired
        | CardFace::Receipt { .. } => std::borrow::Cow::Borrowed(p),
    }
}

fn fix_menu(p: &Pull, face: &CardFace, name: &str) -> Vec<Item> {
    let why = if p.details.mergeable.as_deref() == Some("CONFLICTING") {
        "Resolve conflicts with the base branch first."
    } else {
        "Checks must pass before approval."
    };
    let mut items = vec![Item::refused("Approve", Icon::Approved, why)];
    if matches!(face, CardFace::Setup | CardFace::Unpaired) {
        let recording = name.to_owned();
        items.push(Item::action(
            "Pair windows",
            Icon::Monitor,
            move |shell, _, cx| {
                shell.pairing_open(&recording);
                cx.notify();
            },
        ));
    }
    if *face == CardFace::Unknown {
        items.push(Item::action("Refresh", Icon::Refresh, |shell, _, cx| {
            shell.refresh_machine_view(cx);
        }));
    }
    items
}

fn pull_key(
    filled: bool,
    t: Theme,
    id: SharedString,
    label: String,
    state: Face,
) -> gpui::Stateful<Div> {
    if filled {
        kit::primary(t, id, label, state)
    } else {
        kit::secondary(t, id, label, state)
    }
}

impl Shell {
    fn activate_signed_far_approval(
        &mut self,
        project_key: &str,
        pull_url: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(machine_id) = self.machines.current().cloned() else {
            return;
        };
        let Some(machine_name) = self.machines.selected.clone() else {
            return;
        };
        let Some(session) = self.machines.session() else {
            return;
        };
        if session.state != super::State::Connected {
            return;
        }
        let Some(data) = session.data.clone() else {
            return;
        };
        let Some(project) = data.projects.iter().find(|p| p.key == project_key) else {
            return;
        };
        let Some(pull) = project
            .sections
            .pulls
            .rows
            .iter()
            .flatten()
            .find(|p| p.url == pull_url)
        else {
            return;
        };
        if self
            .machines
            .signed_approvals
            .activate(&machine_id, &machine_name, &data, project, pull)
            .is_some()
        {
            cx.notify();
        }
    }

    pub(super) fn pull_card(
        &self,
        project: &Project,
        p: &Pull,
        name: &str,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        let source = format!("{name} · {}", project.name);
        let filled = self.fill_far_pull_key(p);
        let (details, fix) = self.pull_details(project, p, filled, t, cx);
        let chat = self
            .machines
            .desk_chat(&project.key, p.details.issue_ticket.as_deref(), t, cx);
        let id = format!("PR #{}", p.number);
        let card_face = match (
            self.machines.current(),
            self.machines.session(),
            self.machines.session().and_then(|s| s.data.as_ref()),
        ) {
            (Some(machine), Some(session), Some(data)) => self.machines.signed_approvals.face(
                machine,
                name,
                session.state == super::State::Connected,
                data,
                project,
                p,
            ),
            _ => CardFace::Setup,
        };
        let short_head = p.oid.get(..7).unwrap_or(&p.oid);
        let (note_text, note_color, button_face) =
            destination_copy(&card_face, name, short_head, t);
        let note = text_line(Pane::Pulls, cx, note_text).text_color(rgb(note_color));
        let display_pull = pull_for_header(p, &card_face);
        let card = Shell::read_only_pull(t, &source, name, &display_pull, cx).child(details);

        if let Some(fix) = fix {
            return card
                .child(trailing_desk_footer(
                    "far-pull",
                    &id,
                    fix,
                    fix_menu(p, &card_face, name),
                    chat,
                    t,
                    cx.weak_entity(),
                ))
                .child(note);
        }
        if matches!(card_face, CardFace::Receipt { .. }) {
            return card
                .when_some(chat, |c, chat| {
                    c.child(trailing_desk_footer(
                        "far-pull",
                        &id,
                        stack(),
                        Vec::new(),
                        Some(chat),
                        t,
                        cx.weak_entity(),
                    ))
                })
                .child(note);
        }

        let items = if matches!(card_face, CardFace::Ready | CardFace::Busy) {
            vec![Item::refused(
                "Send back",
                Icon::Left,
                "Send back is available when there are blockers.",
            )]
        } else {
            vec![Item::refused(
                "Approve",
                Icon::Approved,
                match card_face {
                    CardFace::Setup | CardFace::Unpaired => "Pair both windows to approve here.",
                    CardFace::Unknown => "Waiting to learn whether approval was saved.",
                    CardFace::Ready
                    | CardFace::Busy
                    | CardFace::Stale
                    | CardFace::Expired
                    | CardFace::Receipt { .. } => "Refresh and review the current version first.",
                },
            )]
        };
        let primary =
            Self::far_approval_control((project, p), name, &card_face, button_face, filled, t, cx);
        card.child(note).child(trailing_desk_footer(
            "far-pull",
            &id,
            primary,
            items,
            chat,
            t,
            cx.weak_entity(),
        ))
    }

    fn far_approval_control(
        (project, p): (&Project, &Pull),
        name: &str,
        card_face: &CardFace,
        button_face: Face,
        filled: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let id = SharedString::from(format!("far-approve-{}-{}", project.key, p.number));
        match card_face {
            CardFace::Setup | CardFace::Unpaired => {
                let recording = name.to_owned();
                kit::secondary(t, id, "Pair windows".into(), Face::Rest)
                    .map(crate::hit!("Pair windows"))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        shell.pairing_open(&recording);
                        cx.notify();
                    }))
            }
            CardFace::Unknown => kit::secondary(t, id, "Refresh".into(), Face::Rest)
                .on_click(cx.listener(|shell, _, _, cx| shell.refresh_machine_view(cx))),
            CardFace::Ready
            | CardFace::Busy
            | CardFace::Stale
            | CardFace::Expired
            | CardFace::Receipt { .. } => {
                let project_key = project.key.clone();
                let pull_url = p.url.clone();
                pull_key(filled, t, id, format!("Approve on {name}"), button_face).when(
                    *card_face == CardFace::Ready,
                    |button| {
                        button.key_context("FarApprove").on_click(cx.listener(
                            move |shell, _, _, cx| {
                                cx.stop_propagation();
                                shell.activate_signed_far_approval(&project_key, &pull_url, cx);
                            },
                        ))
                    },
                )
            }
        }
    }

    fn fill_far_pull_key(&self, pull: &Pull) -> bool {
        let Some(s) = self.machines.session() else {
            return false;
        };
        let pulls = s
            .projects()
            .into_iter()
            .filter(|project| {
                s.prefs
                    .page
                    .project
                    .as_ref()
                    .is_none_or(|key| key == &project.key)
            })
            .flat_map(|project| project.sections.pulls.rows.iter().flatten());
        if pull.fix_op().is_some() {
            pulls.filter(|p| p.fix_op().is_some()).take(2).count() == 1
        } else {
            pulls.take(2).count() == 1
        }
    }

    fn pull_details(
        &self,
        project: &Project,
        p: &Pull,
        filled: bool,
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
            for (i, block) in crate::pulls::images::pr_blocks(&p.body).iter().enumerate() {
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
            let receipt = d.sent_back_receipt.as_ref();
            let heading = receipt.map_or_else(|| "Sent back".into(), sent_back::Receipt::heading);
            card = card.child(text_line(
                Pane::Pulls,
                cx,
                format!("{heading} · {delivery}"),
            ));
            if let Some(detail) = receipt.and_then(sent_back::Receipt::detail) {
                card = card.child(text_line(Pane::Pulls, cx, detail.to_owned()));
            }
        }
        let Some(version) = &d.fix_version else {
            return (card, None);
        };
        let online = s.fresh(&key, version);
        let reviewed = Reviewed::Pull {
            pull_version: version.clone(),
            head: p.oid.clone(),
        };
        let id = SharedString::from(format!("fix-{}-{}", key.project, key.id));
        let mut retry = false;
        if let Some(decision) = self.machines.answers.find(&key)
            && (decision.pending() || decision.reviewed.version() == version)
        {
            card = card.child(text_line(Pane::Pulls, cx, status(decision)));
            retry = decision.phase == Phase::Retryable && decision.reviewed.version() == version;
            if decision.pending() && !retry {
                // Keep the kit busy button in place as on the local pull card (docket-4kb.13).
                return (
                    card,
                    Some(pull_key(
                        filled,
                        t,
                        id,
                        "Send back".into(),
                        Face::Busy("Sending…"),
                    )),
                );
            }
            if decision.phase == Phase::Confirmed {
                return (card, None);
            }
        }
        let Some(op) = p.fix_op() else {
            return (card, None);
        };
        let (label, click) = if retry {
            ("Send again", Click::Retry)
        } else if op == "send_back" {
            ("Send back", Click::Fix(op))
        } else {
            ("Retry notice", Click::Fix(op))
        };
        let face = if online { Face::Rest } else { Face::Disabled };
        let fix = pull_key(filled, t, id, label.into(), face).when(online, |button| {
            button.on_click(cx.listener(move |shell, _, _, cx| {
                shell.far_click(&key, &reviewed, click.clone(), cx);
            }))
        });
        (card, Some(fix))
    }
}
