use super::{Filter, Kind, Shell};
use docket_core::{
    message, question,
    stalled::{self, ledger::Row as Work},
    steps,
};
use jiff::Timestamp;
use std::path::Path;

pub(super) struct Entry<'a> {
    pub(super) kind: Kind,
    pub(super) root: &'a Path,
    pub(super) id: &'a str,
    pub(super) title: &'a str,
    pub(super) meta: String,
    pub(super) at: Timestamp,
    civil: Option<jiff::civil::Date>,
    pub(super) unread: bool,
}
impl<'a> Entry<'a> {
    fn new(
        kind: Kind,
        root: &'a Path,
        id: &'a str,
        title: &'a str,
        created: &str,
        meta: String,
    ) -> Self {
        let (at, civil) = if let Ok(date) = created.parse::<jiff::civil::Date>() {
            (
                format!("{date}T00:00:00Z")
                    .parse()
                    .unwrap_or(Timestamp::MIN),
                Some(date),
            )
        } else {
            (created.parse().unwrap_or(Timestamp::MIN), None)
        };
        Self {
            kind,
            root,
            id,
            title,
            meta,
            at,
            civil,
            unread: false,
        }
    }

    fn dated(mut self, now: &jiff::Zoned) -> Self {
        if self.at != Timestamp::MIN {
            let date = self.civil.map_or_else(
                || crate::answered::date(self.at, now, false),
                |date| {
                    date.strftime(if date.year() == now.year() {
                        "%m-%d"
                    } else {
                        "%F"
                    })
                    .to_string()
                },
            );
            if !self.meta.is_empty() {
                self.meta.push_str(" · ");
            }
            self.meta.push_str(&date);
        }
        self
    }
}

fn metadata(ticket: Option<&str>, status: Option<&str>) -> String {
    ticket
        .into_iter()
        .chain(status)
        .collect::<Vec<_>>()
        .join(" · ")
}

fn ask<'a>(root: &'a Path, q: &'a question::Question) -> Entry<'a> {
    let h = &q.header;
    let status = (h.status != question::State::Open).then_some(match h.status {
        question::State::Answered => "Answered",
        question::State::Withdrawn => "Withdrawn",
        question::State::NeedsEvidence => "Waiting for evidence",
        question::State::SetAside => "Set aside",
        question::State::Open => "Open",
        question::State::Absent => "Unavailable",
    });
    let pictures = h.design_options.as_ref().map_or(0, |options| {
        h.options
            .iter()
            .filter_map(|option| options.filed(option))
            .flatten()
            .flat_map(|(_, urls)| urls)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    });
    let detail = match pictures {
        0 => None,
        1 => Some("1 picture".into()),
        n => Some(format!("{n} pictures")),
    };
    let reopen = h.status == question::State::Open
        && q.history
            .iter()
            .any(|entry| entry.action == question::Action::Reopen);
    let date = if h.status == question::State::SetAside {
        q.history
            .iter()
            .rev()
            .find(|entry| entry.action == question::Action::SetAside)
            .map_or(h.created.as_str(), |entry| entry.at.as_str())
    } else {
        &h.created
    };
    Entry::new(
        Kind::Question,
        root,
        &h.id,
        &h.title,
        date,
        metadata(
            h.ticket.as_deref(),
            status
                .or(reopen.then_some("Reopened"))
                .or(detail.as_deref()),
        ),
    )
}

fn steps<'a>(
    shell: &'a Shell,
    index: usize,
    root: &'a Path,
    done: bool,
) -> impl Iterator<Item = Entry<'a>> {
    shell
        .owner_rows(index)
        .iter()
        .filter(move |step| (step.state != steps::State::Open) == done)
        .map(move |step| {
            Entry::new(
                Kind::Step,
                root,
                &step.id,
                &step.instruction,
                step.resolved.as_deref().unwrap_or(&step.created),
                metadata(
                    step.ticket.as_deref(),
                    match step.state {
                        steps::State::Open => None,
                        steps::State::Done => Some("Done"),
                        steps::State::CannotDo => Some("Cannot do"),
                        steps::State::Withdrawn => Some("Withdrawn"),
                    },
                ),
            )
        })
}

pub(super) fn listed_go(repo: &docket_core::Repository, id: &str) -> bool {
    repo.go_source(id).is_some() && repo.finished_epic(id).is_none()
}

fn go<'a>(shell: &'a Shell, repo: &'a docket_core::Repository, done: bool) -> Vec<Entry<'a>> {
    let root = &repo.root;
    if !done {
        return repo
            .new_tickets()
            .into_iter()
            .chain(repo.waiting_go(shell.live.as_ref()))
            .map(|ticket| {
                Entry::new(
                    Kind::Go,
                    root,
                    &ticket.id,
                    &ticket.title,
                    &ticket.created,
                    ticket.id.clone(),
                )
            })
            .collect();
    }
    let Some(evidence) = shell.work_evidence(repo) else {
        return Vec::new();
    };
    let accounts = stalled::account(repo, &evidence);
    let unreadable = shell
        .model
        .as_ref()
        .is_some_and(|m| m.unreadable_questions.contains(root));
    repo.list(None, None)
        .into_iter()
        .filter_map(|ticket| {
            let id = &ticket.id;
            if !listed_go(repo, id) {
                return None;
            }
            let status = match evidence.ledger_row(
                ticket,
                accounts.get(id),
                shell.live.as_ref(),
                unreadable,
            ) {
                Work::Owner(_) => "Waiting on you",
                Work::InHand(..) => "In hand",
                Work::Waiting(..) => "Blocked",
                Work::Stuck(_) if crate::go::named_map(repo, accounts.get(id)).is_some() => "Map",
                Work::Stuck(_) => "Stuck",
            };
            Some(Entry::new(
                Kind::Go,
                root,
                id,
                &ticket.title,
                &ticket.created,
                metadata(Some(id), Some(status)),
            ))
        })
        .collect()
}

fn decisions<'a>(shell: &'a Shell, entries: &mut Vec<Entry<'a>>, now: &jiff::Zoned) {
    let ledger = &shell.desk.needs_you;
    let done = ledger.filter == Filter::Done;
    let aside = ledger.filter == Filter::SetAside;
    let include = |kind| !aside && ledger.kind.is_none_or(|selected| selected == kind);
    for (index, checkout) in shell.ledger_checkouts() {
        let root = checkout.root.as_path();
        if include(Kind::Pull) && !done && checkout.lists_pulls() {
            entries.extend(
                shell
                    .pulls
                    .ledger_pulls(root)
                    .map(|(id, title, number, at)| {
                        Entry::new(Kind::Pull, root, id, title, at, format!("#{number}")).dated(now)
                    }),
            );
        }
        let Some(repo) = checkout.readable() else {
            continue;
        };
        if aside || (!done && include(Kind::Question)) {
            entries.extend(
                shell
                    .repo_questions(index)
                    .iter()
                    .filter(|q| {
                        if aside {
                            q.header.status == question::State::SetAside
                                && crate::questions::waiting(q)
                        } else {
                            crate::questions::open_decision(q)
                        }
                    })
                    .map(|q| ask(root, q).dated(now)),
            );
        }
        if include(Kind::Step) {
            entries.extend(
                steps(shell, index, root, done).map(|row| if done { row } else { row.dated(now) }),
            );
        }
        if !shell.saved_columns_view() && include(Kind::Go) {
            entries.extend(
                go(shell, repo, done)
                    .into_iter()
                    .map(|row| if done { row } else { row.dated(now) }),
            );
        }
    }
}

pub(super) fn entries(shell: &Shell) -> Vec<Entry<'_>> {
    let ledger = &shell.desk.needs_you;
    let now = jiff::Zoned::now();
    let mut entries = Vec::new();
    if matches!(
        ledger.filter,
        Filter::Open | Filter::Done | Filter::SetAside
    ) {
        decisions(shell, &mut entries, &now);
    }
    if matches!(
        ledger.filter,
        Filter::Open | Filter::Saved | Filter::Dismissed
    ) && ledger.kind.is_none_or(|kind| kind == Kind::Mail)
    {
        entries.extend(
            shell
                .letters_in(ledger.filter.folder())
                .into_iter()
                .map(|(root, mail)| {
                    let (status, unread) = match mail.state {
                        message::State::Read => ("Read", false),
                        message::State::Unread => ("Unread", true),
                        message::State::Saved => ("Saved", false),
                        message::State::Dismissed => ("Dismissed", false),
                        message::State::Absent => ("", false),
                    };
                    let mut row = Entry::new(
                        Kind::Mail,
                        root,
                        &mail.id,
                        &mail.content.title,
                        &mail.created,
                        status.into(),
                    )
                    .dated(&now);
                    row.unread = unread;
                    row
                }),
        );
    }
    entries
}
