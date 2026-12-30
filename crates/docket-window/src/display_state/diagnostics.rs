//! Observations supplement the saved column; they never select a new column.
use super::{Display, StatusLabel, caption_age};
use crate::Shell;
use docket_core::{
    Repository, Ticket,
    board_evidence::{MergeClock, Pull, Stage, Turn, failure},
    column::{Column, Move},
    slots::line::Slot,
};
use jiff::SignedDuration;

impl Shell {
    pub(super) fn column_display(&self, repo: &Repository, ticket: &Ticket) -> Display {
        let column = ticket.column();
        if column == Column::Review {
            return self.review_display(repo, ticket);
        }
        let (raw, reason) = match column {
            Column::Backlog | Column::Review => (None, None),
            Column::Done => plain(ticket.closed.as_deref()),
            Column::Blocked => plain(ticket.column_move().and_then(Move::public_reason)),
            Column::Ready => match self.status_slot(repo, &ticket.id) {
                Slot::Granted { .. } => plain(Some("Starting")),
                Slot::Queued { place, continues } => (
                    Some(if continues {
                        "Continues a build"
                    } else {
                        "Waiting for a slot"
                    }),
                    Some(super::line_caption(place, continues)),
                ),
                Slot::None | Slot::Lapsed { .. } => (None, None),
            },
            Column::InProgress => self.build_caption(repo, ticket),
        };
        let _: Option<&str> = raw;
        Display {
            status: StatusLabel::from_column(column),
            column: Some(column),
            reason,
            #[cfg(test)]
            raw_reason: raw.map(str::to_owned),
        }
    }

    fn build_caption(
        &self,
        repo: &Repository,
        ticket: &Ticket,
    ) -> (Option<&'static str>, Option<String>) {
        let now = self.ticket_clock();
        let (build, as_of) = self.status_herdr(&ticket.id).evidence(now);
        let record = self.build_record(repo, ticket);
        if !build.is_some_and(|b| b.turn == Turn::Working)
            || self.unreadable_record(repo, ticket).is_some()
            || failure(build, as_of, record.and_then(|r| r.pending_gate_at), now).is_some()
        {
            return (None, None);
        }
        match record.and_then(|r| r.stage) {
            Some(Stage::Design) => plain(Some("Designing")),
            Some(Stage::Fix) => {
                let text = record.and_then(|r| r.round).filter(|n| *n > 1).map_or_else(
                    || "Fixing".into(),
                    |n| {
                        let round = format!("Fix round {n}");
                        record.and_then(super::BuildRecord::started_at).map_or_else(
                            || round.clone(),
                            |at| {
                                format!(
                                    "{round} · {}",
                                    caption_age(now.duration_since(at).as_secs().max(0))
                                )
                            },
                        )
                    },
                );
                (Some("Fixing"), Some(text))
            }
            None | Some(Stage::Build) => (Some("Building"), None),
            Some(_) => (None, None),
        }
    }

    pub(super) fn card_is_stuck(&self, repo: &Repository, ticket: &Ticket) -> bool {
        let column = ticket.column();
        if column == Column::Done || self.unreadable_record(repo, ticket).is_some() {
            return false;
        }
        let now = self.ticket_clock();
        let (build, as_of) = self.status_herdr(&ticket.id).evidence(now);
        let turn = build.map(|b| b.turn);
        let record = self.build_record(repo, ticket);
        let stage = record.and_then(|r| r.stage);
        let pending_gate = record.and_then(|r| r.pending_gate_at);
        let failure = failure(build, as_of, pending_gate, now).is_some();
        if turn == Some(Turn::Working)
            && !failure
            && matches!(
                stage,
                None | Some(Stage::Build | Stage::Design | Stage::Fix)
            )
        {
            return false;
        }
        let (pull, pull_as_of) =
            self.observed_pull(repo, ticket, ticket.column_move().and_then(Move::pull));
        if matches!(pull, Pull::Merged { .. } | Pull::Waiting { .. })
            || self.status_asks(repo, ticket).next().is_some()
            || (column == Column::Blocked
                && ticket.column_move().and_then(Move::wait_target).is_some())
        {
            return false;
        }
        if failure {
            return true;
        }
        match pull {
            Pull::Blocked { .. } => return false,
            Pull::Ready { clock, .. } if column == Column::Review => {
                let since = match clock {
                    MergeClock::Owner(at) => Some(at),
                    MergeClock::Exempt(at) => at,
                };
                return super::review::elapsed(
                    Some(pull_as_of.map_or(now, |at| at.min(now))),
                    since,
                    SignedDuration::from_hours(2),
                );
            }
            Pull::None | Pull::Ready { .. } | Pull::Merged { .. } | Pull::Waiting { .. } => {}
        }
        match self.status_slot(repo, &ticket.id) {
            Slot::Lapsed { .. } if column == Column::Ready => return true,
            Slot::None | Slot::Lapsed { .. } => {}
            Slot::Granted { .. } | Slot::Queued { .. } => return false,
        }
        if !matches!(column, Column::Review | Column::InProgress) || turn == Some(Turn::Working) {
            return false;
        }
        let stage_at = record.and_then(super::BuildRecord::started_at);
        if stage.and_then(Stage::finishing_reason).is_some() {
            let since = record.and_then(|r| r.last_activity_at).or(stage_at);
            return super::review::elapsed(as_of, since, SignedDuration::from_hours(2));
        }
        let release = self.latest_release(repo, ticket, record, stage_at);
        let since = release
            .into_iter()
            .chain(record.and_then(|r| r.report_at))
            .min();
        super::review::elapsed(
            as_of,
            since.or_else(|| record.and_then(|r| r.claimed_at)),
            SignedDuration::from_mins(30),
        )
    }
}

fn plain(reason: Option<&str>) -> (Option<&str>, Option<String>) {
    (reason, reason.map(str::to_owned))
}
