use super::super::signed_approval::{CardFace, format_utc_hhmm};
use super::{
    Click, Pane, Phase, Project, Reviewed, Shell, Target, Theme, row, stack, status, text_line,
};
use crate::{
    kit::{self, State as Face},
    menu::row::{Item, desk_footer},
    theme::Icon,
};
use docket_core::{
    pull::sent_back::{self, Delivery},
    remote::Pull,
};
use gpui::{Div, SharedString, prelude::*, px, rgb};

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
) -> (String, u32, Face, bool) {
    match face {
        CardFace::Setup => (
            format!("Pair both windows to approve here. You can still approve on {name}."),
            t.muted,
            Face::Disabled,
            false,
        ),
        CardFace::Ready => (format!("Paired with {name}"), t.muted, Face::Rest, true),
        CardFace::Busy => (
            format!("Checking {short_head}…"),
            t.muted,
            Face::Busy("Approving…"),
            true,
        ),
        CardFace::Unknown => (
            format!("Checking whether {name} saved your approval…"),
            t.needs_you,
            Face::Busy("Checking…"),
            false,
        ),
        CardFace::Stale => (
            format!("Version changed on {name}. Refresh and review the new version."),
            t.needs_you,
            Face::Disabled,
            false,
        ),
        CardFace::Expired => (
            "Request expired. Refresh and approve again.".into(),
            t.needs_you,
            Face::Disabled,
            false,
        ),
        CardFace::Unpaired => (
            format!("Pairing ended. Pair both windows again or approve on {name}."),
            t.needs_you,
            Face::Disabled,
            false,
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
            (text, t.closed, Face::Disabled, false)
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
        let (details, fix) = self.pull_details(project, p, t, cx);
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
        let (note_text, note_color, button_face, inline) =
            destination_copy(&card_face, name, short_head, t);
        let note = text_line(Pane::Pulls, cx, note_text).text_color(rgb(note_color));
        let display_pull = pull_for_header(p, &card_face);
        let card = Shell::read_only_pull(t, &source, name, &display_pull, cx).child(details);

        if let Some(fix) = fix {
            let why = if p.details.mergeable.as_deref() == Some("CONFLICTING") {
                "Resolve conflicts with the base branch first."
            } else {
                "Checks must pass before approval."
            };
            let mut items = vec![Item::refused("Approve", Icon::Approved, why)];
            if matches!(card_face, CardFace::Setup | CardFace::Unpaired) {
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
            if card_face == CardFace::Unknown {
                items.push(Item::action("Refresh", Icon::Refresh, |shell, _, cx| {
                    shell.refresh_machine_view(cx);
                }));
            }
            return card
                .child(desk_footer(
                    "far-pull",
                    &id,
                    fix,
                    items,
                    chat,
                    t,
                    cx.weak_entity(),
                ))
                .child(note);
        }
        if matches!(card_face, CardFace::Receipt { .. }) {
            return card
                .when_some(chat, |c, chat| {
                    c.child(desk_footer(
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

        let items = if inline {
            vec![Item::refused(
                "Send back",
                Icon::Left,
                "Send back is available when there are blockers.",
            )]
        } else {
            Vec::new()
        };
        let primary = Self::far_approval_controls(project, p, name, &card_face, button_face, t, cx);
        card.child(desk_footer(
            "far-pull",
            &id,
            primary,
            items,
            chat,
            t,
            cx.weak_entity(),
        ))
        .child(note)
    }

    fn far_approval_controls(
        project: &Project,
        p: &Pull,
        name: &str,
        card_face: &CardFace,
        button_face: Face,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let button_id = SharedString::from(format!("far-approve-{}-{}", project.key, p.number));
        let button_label = format!("Approve on {name}");
        let mut button = kit::primary(t, button_id, button_label, button_face)
            .min_w(px(206.))
            .flex_none();
        if *card_face == CardFace::Ready {
            let project_key = project.key.clone();
            let pull_url = p.url.clone();
            button =
                button
                    .key_context("FarApprove")
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        cx.stop_propagation();
                        shell.activate_signed_far_approval(&project_key, &pull_url, cx);
                    }));
        }
        let pair_windows = matches!(card_face, CardFace::Setup | CardFace::Unpaired).then(|| {
            let pair_id = SharedString::from(format!("far-pair-{}-{}", project.key, p.number));
            let recording = name.to_owned();
            kit::secondary(t, pair_id, "Pair windows".into(), Face::Rest)
                .map(crate::hit!("Pair windows"))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell.pairing_open(&recording);
                    cx.notify();
                }))
        });
        let unknown_refresh = (*card_face == CardFace::Unknown).then(|| {
            let refresh_id =
                SharedString::from(format!("far-approve-refresh-{}-{}", project.key, p.number));
            kit::secondary(t, refresh_id, "Refresh".into(), Face::Rest).on_click(cx.listener(
                |shell, _, _, cx| {
                    shell.refresh_machine_view(cx);
                },
            ))
        });

        row()
            .flex_wrap()
            .child(button)
            .children(pair_windows)
            .children(unknown_refresh)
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
                    Some(kit::primary(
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
        let Some(op) = p.fix_op().filter(|_| online) else {
            return (card, None);
        };
        let (label, click) = if retry {
            ("Send again", Click::Retry)
        } else if op == "send_back" {
            ("Send back", Click::Fix(op))
        } else {
            ("Retry notice", Click::Fix(op))
        };
        let fix = kit::primary(t, id, label.into(), Face::Rest).on_click(cx.listener(
            move |shell, _, _, cx| {
                shell.far_click(&key, &reviewed, click.clone(), cx);
            },
        ));
        (card, Some(fix))
    }
}
