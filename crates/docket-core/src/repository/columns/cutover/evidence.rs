//! The live-worker, handoff and forge evidence from column preview. A claim or
//! legacy scheduling permission alone is never enough to start a board card.
use crate::{
    Repository, RepositoryError, Status, Ticket,
    column::Column,
    doc::read_loop_in,
    forge,
    herdr::{self, Build, Turn},
    owner_ops::pull_listing::parse_open_pulls,
};
use std::{collections::BTreeMap, io, path::Path, time::Duration};

pub(super) struct Evidence {
    live: Option<BTreeMap<String, Build>>,
    pulls: Option<BTreeMap<String, Vec<String>>>,
}

pub(super) struct Placement<'a> {
    pub(super) column: Column,
    pub(super) reason: &'static str,
    pub(super) pull: Option<&'a str>,
    pub(super) uncertain: Option<&'static str>,
}

pub(super) fn read(repo: &Repository) -> Evidence {
    if repo
        .list(None, None)
        .into_iter()
        .all(|ticket| !ticket.on_board() || ticket.status() == Status::Closed)
    {
        return Evidence {
            live: Some(BTreeMap::new()),
            pulls: Some(BTreeMap::new()),
        };
    }
    let live = match herdr::snapshot() {
        Ok(snapshot) => Some(snapshot.terminals_for(repo)),
        Err(_unavailable) => None,
    };
    Evidence {
        live,
        pulls: open_pulls(&repo.root),
    }
}

impl Evidence {
    pub(super) fn placement(&self, ticket: &Ticket, root: &Path) -> Placement<'_> {
        let place = |column, reason| Placement {
            column,
            reason,
            pull: None,
            uncertain: None,
        };
        if ticket.status() == Status::Closed {
            return place(Column::Done, "Closed ticket");
        }
        if !ticket.schedulable() {
            return place(Column::Backlog, "Decision card");
        }
        if matches!(ticket.id.as_str(), "docket-nwi.70" | "docket-nwi.71") {
            return place(Column::Backlog, "Owner placed this ticket aside");
        }
        let turn = self
            .live
            .as_ref()
            .and_then(|builds| builds.get(&ticket.id))
            .map(|build| build.turn);
        let journal = loop_state(root, &ticket.id);
        if turn == Some(Turn::Building)
            && !matches!(journal, LoopState::Finishing | LoopState::Retired)
        {
            return place(Column::InProgress, "Live worker");
        }
        let pull = self.pulls.as_ref().and_then(|pulls| pulls.get(&ticket.id));
        if let Some([url]) = pull.map(Vec::as_slice) {
            return Placement {
                pull: Some(url),
                ..place(Column::Review, "Open pull request")
            };
        }
        if journal != LoopState::Retired && matches!(turn, Some(Turn::Building | Turn::Ended)) {
            return place(Column::Review, "Live worker in review or handoff");
        }
        let uncertain = if pull.is_some_and(|urls| urls.len() > 1) {
            Some("More than one open pull request refers to this ticket")
        } else if journal == LoopState::Retired {
            Some("Build retired but ticket remains open")
        } else if self.pulls.is_none() {
            Some("Pull request evidence is unavailable")
        } else if self.live.is_none() {
            Some("Live build evidence is unavailable")
        } else if journal == LoopState::Unreadable {
            Some("The build loop could not be read")
        } else if ticket.status() == Status::InProgress
            || turn.is_some()
            || journal == LoopState::Finishing
        {
            Some("Legacy claim has no confirmed live worker or handoff")
        } else {
            None
        };
        Placement {
            uncertain,
            ..place(Column::Backlog, "Not confirmed running or in review")
        }
    }
}

fn open_pulls(root: &Path) -> Option<BTreeMap<String, Vec<String>>> {
    let Some(remote) = Repository::code_remote(root) else {
        return Some(BTreeMap::new());
    };
    let repo = remote.repo()?;
    let Ok(bytes) = forge::response(docket_platform::checkout::run(
        root,
        None,
        Duration::from_secs(12),
        forge::LIST_LIMIT,
        forge::open_pulls(repo),
    )) else {
        return None;
    };
    let Ok(rows) = parse_open_pulls(&bytes) else {
        return None;
    };
    if rows.len() >= forge::MAX_ROWS {
        return None;
    }
    let mut pulls: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in rows {
        let p = &row.metadata;
        if !repo.pull(p.number).eq_ignore_ascii_case(&p.url) {
            return None;
        }
        for id in forge::review_tickets(&p.head_ref_name, &row.body) {
            pulls.entry(id).or_default().push(p.url.clone());
        }
    }
    Some(pulls)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoopState {
    Other,
    Finishing,
    Retired,
    Unreadable,
}

fn loop_state(root: &Path, id: &str) -> LoopState {
    match read_loop_in(root, id) {
        Ok(record) if record.abandoned() => LoopState::Retired,
        Ok(record) => match record.current_stage() {
            Some(("end", _)) => LoopState::Retired,
            Some(("review" | "try-it" | "publish" | "merge-approval" | "integrate", _)) => {
                LoopState::Finishing
            }
            None if record.report_at(root).is_some() => LoopState::Finishing,
            Some(_) | None => LoopState::Other,
        },
        Err(RepositoryError::Io { source, .. }) if source.kind() == io::ErrorKind::NotFound => {
            LoopState::Other
        }
        Err(_) => LoopState::Unreadable,
    }
}
