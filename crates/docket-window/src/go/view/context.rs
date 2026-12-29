use super::{GoText, Shell, Theme, awaiting::ancestor_epic, column, epic};
use docket_core::{
    Provenance, Repository, SourceKind, Status, Ticket, TicketType,
    slots::reading::{Forecast, Reading},
    work_approval,
};
use gpui::{Div, div, prelude::*, px, rgb};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Local<'a> {
    pub(super) repo: &'a Repository,
    queue: Option<&'a Reading>,
    progress: BTreeMap<&'a str, (usize, usize)>,
    unblocks: BTreeMap<&'a str, Vec<&'a str>>,
}

impl<'a> Local<'a> {
    pub(super) fn new(
        repo: &'a Repository,
        queue: Option<&'a Reading>,
        loaded: impl Iterator<Item = &'a Repository>,
    ) -> Self {
        let mut progress = BTreeMap::<_, (usize, usize)>::new();
        let mut unblocks = BTreeMap::<_, Vec<_>>::new();
        // Match the graph's immediate nodes, excluding their subtrees.
        for child in repo.list(None, None) {
            if let Some(parent) = child.parent.as_deref() {
                let (closed, total) = progress.entry(parent).or_default();
                *total = total.saturating_add(1);
                if child.status() == Status::Closed {
                    *closed = closed.saturating_add(1);
                }
            }
            if child.status() != Status::Closed {
                for blocker in child.blocked_by.iter().collect::<BTreeSet<_>>() {
                    unblocks
                        .entry(blocker.as_str())
                        .or_default()
                        .push(child.title.as_str());
                }
            }
        }
        for other in loaded.filter(|other| other.root != repo.root) {
            for child in other
                .list(None, None)
                .into_iter()
                .filter(|t| t.status() != Status::Closed)
            {
                for (id, edge) in &child.foreign_blockers {
                    if edge.repo.as_ref() == Some(&repo.root) {
                        unblocks
                            .entry(id.as_str())
                            .or_default()
                            .push(child.title.as_str());
                    }
                }
            }
        }
        Self {
            repo,
            queue,
            progress,
            unblocks,
        }
    }

    pub(super) fn render(&self, ticket: &Ticket, t: Theme, cx: &Context<Shell>) -> Option<Div> {
        let epic = self.epic(ticket, t, cx);
        let waits = self.waits(ticket);
        let unblocks = self.unblocks.get(ticket.id.as_str());
        let queue = self.queue(ticket);
        let source = ticket
            .discovered_from
            .as_deref()
            .and_then(|id| self.repo.get(id));
        render(
            t,
            [
                epic,
                (!waits.is_empty())
                    .then(|| fact(ticket, "Waits on", waits.join(", "), None, t, cx)),
                unblocks.map(|names| fact(ticket, "Unblocks", names.join(", "), None, t, cx)),
                queue.map(|(value, hint)| fact(ticket, "Queue", value, hint, t, cx)),
                origin(ticket, source, t, cx),
            ],
        )
    }

    /// The Queue counts, and for an unapproved ticket what approving it now would do.
    fn queue(&self, ticket: &Ticket) -> Option<(String, Option<String>)> {
        let reading = self.queue?;
        let free = reading.free;
        if let Some(queued) = reading
            .waiting
            .iter()
            .find(|row| row.ticket == ticket.id && self.repo.prefix() == Some(row.project.as_str()))
        {
            return Some((format!("#{} in line · {free} free", queued.place), None));
        }
        (ticket.status() != Status::Closed && self.repo.go_source(&ticket.id).is_none()).then(
            || {
                let hint = reading
                    .forecast
                    .get(&ticket.id)
                    .map(|outcome| match outcome {
                        Forecast::Starts => "If approved now: slot available".to_owned(),
                        Forecast::Place(place) => format!("If approved now: #{place} in line"),
                        Forecast::Blocked => "If approved now: still blocked".to_owned(),
                    });
                (
                    format!("{} waiting · {free} free", reading.waiting.len()),
                    hint,
                )
            },
        )
    }

    fn waits<'b>(&'b self, ticket: &'b Ticket) -> Vec<&'b str> {
        ticket
            .blocked_by
            .iter()
            .filter(|id| !self.repo.blocker_closed(ticket, id))
            .map(|id| {
                self.repo
                    .get(id)
                    .map(|t| t.title.as_str())
                    .or_else(|| ticket.foreign_blockers.get(id)?.title.as_deref())
                    .unwrap_or_else(|| ticket.blocker_label(id))
            })
            .collect()
    }

    fn epic(&self, ticket: &Ticket, t: Theme, cx: &Context<Shell>) -> Option<Div> {
        let (parent, label) = match epic(self.repo, ticket) {
            Some(parent) => (parent, "Epic"),
            None if ticket.ticket_type == TicketType::Epic => (ticket, "Epic progress"),
            None => return None,
        };
        let (closed, total) = self.progress.get(parent.id.as_str())?;
        let progress = format!("{closed}\u{a0}of\u{a0}{total}\u{a0}done");
        let value = if parent.id == ticket.id {
            progress
        } else {
            format!("{} · {progress}", parent.title)
        };
        Some(fact(ticket, label, value, goal(parent), t, cx))
    }
}

pub(super) struct Far<'a>(BTreeMap<&'a str, &'a Ticket>);

impl<'a> Far<'a> {
    pub(super) fn new(rows: &'a [docket_core::remote::Work]) -> Self {
        Self(
            rows.iter()
                .filter_map(docket_core::remote::Work::ticket)
                .map(|ticket| (ticket.id.as_str(), ticket))
                .collect(),
        )
    }

    pub(super) fn render(&self, ticket: &Ticket, t: Theme, cx: &Context<Shell>) -> Option<Div> {
        // The remote approvals roster is not the graph or the ranked slot read.
        let epic = ancestor_epic(ticket, |id| self.0.get(id).copied());
        let waits: Vec<_> = ticket
            .blocked_by
            .iter()
            .filter_map(|id| self.0.get(id.as_str()))
            .filter(|blocker| blocker.status() != Status::Closed)
            .map(|blocker| blocker.title.as_str())
            .collect();
        let source = ticket
            .discovered_from
            .as_deref()
            .and_then(|id| self.0.get(id).copied());
        render(
            t,
            [
                epic.map(|parent| fact(ticket, "Epic", parent.title.clone(), goal(parent), t, cx)),
                (!waits.is_empty())
                    .then(|| fact(ticket, "Waits on", waits.join(", "), None, t, cx)),
                origin(ticket, source, t, cx),
            ],
        )
    }
}

fn goal(epic: &Ticket) -> Option<String> {
    let (_, answer) = work_approval::check(epic)
        .answers
        .into_iter()
        .find(|(label, _)| *label == "## For you")?;
    let flattened = answer.split_whitespace().collect::<Vec<_>>().join(" ");
    for (i, _) in flattened.match_indices(' ') {
        if let Some(prefix) = flattened.get(..i)
            && prefix
                .trim_end_matches(['"', '”', '\'', '’', ')'])
                .ends_with(['.', '!', '?'])
        {
            return Some(prefix.to_owned());
        }
    }
    Some(flattened)
}

fn origin(ticket: &Ticket, source: Option<&Ticket>, t: Theme, cx: &Context<Shell>) -> Option<Div> {
    const FROM: &str = "From ";
    if let Some(provenance) = &ticket.provenance {
        return Some(raised(ticket, provenance, t, cx));
    }
    let mut recorded = Vec::new();
    if let Some(source) = source {
        recorded.push(format!("{FROM}{} · {}", source.id, source.title));
    }
    if ticket.owner_request().is_some() {
        recorded.push("Your request".into());
    }
    if let Ok(date) = ticket.created.parse::<jiff::civil::Date>() {
        recorded.push(format!("Filed {}", date.strftime("%b %-d")));
    }
    if recorded.is_empty() {
        return None;
    }
    let value = recorded.join(" · ");
    let runs = source.map(|source| {
        let style = gpui::TextStyle {
            color: rgb(t.foreground).into(),
            font_family: crate::theme::ui_font(cx).into(),
            ..Default::default()
        };
        let mut id = style.to_run(source.id.len());
        id.font.family = crate::theme::mono(cx).into();
        id.color = rgb(t.muted).into();
        vec![
            style.to_run(FROM.len()),
            id,
            style.to_run(
                value
                    .len()
                    .saturating_sub(FROM.len())
                    .saturating_sub(source.id.len()),
            ),
        ]
    });
    let text = fact_text(ticket, &value, t.foreground).child(GoText.styled(
        cx,
        value.into(),
        runs,
        std::convert::identity,
    ));
    Some(fact_row(ticket, "Origin", text, None, t))
}

/// Two aligned lines, grouped without the usual gap between facts.
fn raised(ticket: &Ticket, p: &Provenance, t: Theme, cx: &Context<Shell>) -> Div {
    // The record validates raised_at; an unreadable one still shows the name.
    let by = match p.raised_at.parse::<jiff::Timestamp>() {
        Ok(at) => format!(
            "{} · {}",
            p.raised_by,
            at.to_zoned(jiff::tz::TimeZone::UTC).strftime("%b %-d")
        ),
        Err(_) => p.raised_by.clone(),
    };
    let (kind, reference) = match p.source_kind {
        SourceKind::OwnerChat => ("Owner chat", None),
        SourceKind::InboxMessage => ("Inbox message", None),
        SourceKind::BuildReport => (
            "Build report",
            p.source_ref.as_deref().map(|path| {
                path.strip_prefix("builds/")
                    .and_then(|rest| rest.split('/').next())
                    .unwrap_or(path)
            }),
        ),
        SourceKind::Ticket => ("Ticket", p.source_ref.as_deref()),
    };
    let value = reference.map_or_else(|| kind.to_owned(), |id| format!("{kind} · {id}"));
    let runs = reference.map(|id| {
        let style = gpui::TextStyle {
            color: rgb(t.foreground).into(),
            font_family: crate::theme::ui_font(cx).into(),
            ..Default::default()
        };
        let mut mono = style.to_run(id.len());
        mono.font.family = crate::theme::mono(cx).into();
        mono.color = rgb(t.muted).into();
        vec![style.to_run(value.len().saturating_sub(id.len())), mono]
    });
    let text = fact_text(ticket, &value, t.foreground).child(GoText.styled(
        cx,
        value.into(),
        runs,
        std::convert::identity,
    ));
    column()
        .gap_0()
        .child(fact(ticket, "Raised by", by, None, t, cx))
        .child(fact_row(ticket, "Source", text, None, t))
}

fn render<const N: usize>(t: Theme, facts: [Option<Div>; N]) -> Option<Div> {
    let mut facts = facts.into_iter().flatten().peekable();
    facts.peek()?;
    Some(
        column()
            .gap(px(2.))
            .mt(px(6.))
            .border_l_2()
            .border_color(rgb(t.border))
            .pl(px(10.))
            .text_size(px(12.))
            .line_height(px(17.))
            .children(facts),
    )
}

fn fact(
    ticket: &Ticket,
    label: &'static str,
    value: String,
    detail: Option<String>,
    t: Theme,
    cx: &Context<Shell>,
) -> Div {
    let text =
        |value: String, color| fact_text(ticket, &value, color).child(GoText.plain(cx, value));
    fact_row(
        ticket,
        label,
        text(value, t.foreground),
        detail.map(|detail| text(detail, t.muted)),
        t,
    )
}

fn fact_text(ticket: &Ticket, value: &str, color: u32) -> Div {
    let _: (&Ticket, &str) = (ticket, value);
    div()
        .min_w_0()
        .whitespace_normal()
        .text_color(rgb(color))
        .map(crate::hit!(format!("context {}: {value}", ticket.id)))
}

fn fact_row(
    ticket: &Ticket,
    label: &'static str,
    value: Div,
    detail: Option<Div>,
    t: Theme,
) -> Div {
    let _: &Ticket = ticket;
    div()
        .flex()
        .items_start()
        .min_w_0()
        .child(
            div()
                .w(px(86.))
                .flex_none()
                .text_color(rgb(t.muted))
                .map(crate::hit!(format!("context {label} {}", ticket.id)))
                .child(label),
        )
        .child(column().gap_0().flex_1().child(value).children(detail))
}
