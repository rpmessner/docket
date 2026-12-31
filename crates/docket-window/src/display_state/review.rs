//! Captions on a saved Review card are observations, not column decisions.
use super::{Display, StatusLabel};
use crate::Shell;
use docket_core::{
    Repository, Ticket,
    board_evidence::{MergeClock, Pull, Stage, Turn, failure},
    column::{Column, Move},
    slots::line::Slot,
};
use jiff::{SignedDuration, Timestamp};

const REVIEW_TIMEOUT: SignedDuration = SignedDuration::from_hours(2);

impl Shell {
    pub(super) fn review_display(&self, repo: &Repository, ticket: &Ticket) -> Display {
        let caption = self.review_caption(repo, ticket, self.ticket_clock());
        Display {
            status: StatusLabel::from_column(Column::Review),
            column: Some(Column::Review),
            reason: caption.as_ref().map(|caption| caption.text.clone()),
            #[cfg(test)]
            raw_reason: caption.map(|caption| caption.raw.into()),
        }
    }

    fn review_caption(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        now: Timestamp,
    ) -> Option<Caption> {
        if self.unreadable_record(repo, ticket).is_some() {
            return None;
        }
        let record = self.build_record(repo, ticket);
        let stage = record.and_then(|record| record.stage);
        let pending_gate = record.and_then(|record| record.pending_gate_at);
        let (build, observed_at) = self.status_herdr(&ticket.id).evidence(now);
        let turn = build.map(|build| build.turn);
        let stopped = failure(build, observed_at, pending_gate, now).is_some();
        if !stopped
            && turn == Some(Turn::Working)
            && matches!(
                stage,
                None | Some(Stage::Build | Stage::Design | Stage::Fix)
            )
        {
            return None;
        }
        let (pull, pull_as_of) =
            self.observed_pull(repo, ticket, ticket.column_move().and_then(Move::pull));
        if matches!(pull, Pull::Merged { .. }) {
            return Some(Caption::plain("Merged, not closed"));
        }
        if stopped
            || self.status_asks(repo, ticket).next().is_some()
            || matches!(pull, Pull::Waiting { .. } | Pull::Blocked { .. })
        {
            return None;
        }
        if let Pull::Ready { clock, conflict } = pull {
            return Caption::pull(clock, conflict, now, pull_as_of);
        }
        if self.status_slot(repo, &ticket.id) != Slot::None {
            return None;
        }
        let stage_at = record.and_then(super::BuildRecord::started_at);
        if let Some(reason) = stage.and_then(Stage::finishing_reason) {
            if pending_gate.is_some() {
                return Some(Caption::plain("Tests running"));
            }
            let since = record
                .and_then(|record| record.last_activity_at)
                .or(stage_at);
            return (turn == Some(Turn::Working) || !elapsed(observed_at, since, REVIEW_TIMEOUT))
                .then(|| Caption::plain(reason));
        }
        let release = self.latest_release(repo, ticket, record, stage_at);
        let since = release
            .into_iter()
            .chain(record.and_then(|record| record.report_at))
            .min();
        (turn != Some(Turn::Working)
            && (turn == Some(Turn::Ended) || since.is_some())
            && !elapsed(observed_at, since, SignedDuration::from_mins(30)))
        .then(|| Caption::plain("Finished, waiting for review"))
    }
}

pub(super) fn elapsed(
    now: Option<Timestamp>,
    since: Option<Timestamp>,
    limit: SignedDuration,
) -> bool {
    now.zip(since)
        .is_some_and(|(now, since)| now.duration_since(since) >= limit)
}

struct Caption {
    #[cfg(test)]
    raw: &'static str,
    text: String,
}

impl Caption {
    fn plain(reason: &'static str) -> Self {
        Self {
            #[cfg(test)]
            raw: reason,
            text: reason.into(),
        }
    }

    fn pull(
        clock: MergeClock,
        conflict: bool,
        now: Timestamp,
        observed_at: Option<Timestamp>,
    ) -> Option<Self> {
        let (reason, since) = match clock {
            MergeClock::Owner(at) => ("Approved", Some(at)),
            MergeClock::Exempt(at) => ("Ready to merge", at),
        };
        if elapsed(
            Some(observed_at.map_or(now, |at| at.min(now))),
            since,
            REVIEW_TIMEOUT,
        ) {
            return None;
        }
        let mut caption = Self::plain(reason);
        if let MergeClock::Owner(at) = clock {
            let secs = now.duration_since(at).as_secs().max(0);
            let age = super::caption_age(secs);
            caption.text = if age == "just now" {
                format!("Approved {age}")
            } else {
                format!("Approved {age} ago")
            };
        }
        if conflict {
            caption.text.push_str(" (conflict)");
        }
        Some(caption)
    }
}
