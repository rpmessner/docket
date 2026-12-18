mod board;
use crate::{CliError, output};
use board::Board;
use docket_core::{
    Repository,
    coordinator::Config,
    forge::{self, mentions, pull_identity},
    herdr,
    question::Questions,
    stalled::{Accounted, Evidence, account},
    steps::Steps,
};
use docket_platform::checkout;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    path::Path,
    time::Duration,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pull {
    number: u64,
    url: String,
    head_ref_name: String,
    title: String,
    body: String,
}

pub(super) fn reviews(root: &Path) -> Option<BTreeMap<String, u64>> {
    pull_index(root).map(|index| index.mentions)
}

struct PullIndex {
    mentions: BTreeMap<String, u64>,
    branches: Option<BTreeSet<String>>,
}

fn pull_index(root: &Path) -> Option<PullIndex> {
    let remote = Repository::code_remote(root)?;
    let request = forge::open_pulls(remote.repo()?);
    let Ok(bytes) = forge::response(checkout::run(
        root,
        None,
        Duration::from_secs(12),
        forge::LIST_LIMIT,
        request,
    )) else {
        return None;
    };
    let Ok(pulls) = serde_json::from_slice::<Vec<Pull>>(&bytes) else {
        return None;
    };
    let mut seen = BTreeSet::new();
    let mut reviews = BTreeMap::new();
    let mut branches = (pulls.len() < forge::MAX_ROWS).then(BTreeSet::new);
    for p in pulls {
        if pull_identity(&p.url)?.1 != p.number || !seen.insert(p.number) {
            return None;
        }
        for text in [&p.head_ref_name, &p.title, &p.body] {
            for id in mentions(text) {
                reviews.insert(id, p.number);
            }
        }
        if let Some(names) = &mut branches {
            names.insert(p.head_ref_name);
        }
    }
    Some(PullIndex {
        mentions: reviews,
        branches,
    })
}

#[derive(Serialize)]
struct Row<'a> {
    id: &'a str,
    title: &'a str,
    accounted: Accounted,
}
#[derive(Serialize)]
struct Report<'a> {
    #[serde(flatten)]
    board: Board<'a>,
    tickets: Vec<Row<'a>>,
    skipped: Vec<&'static str>,
}

impl Report<'_> {
    fn human(&self, mut out: impl Write) -> io::Result<()> {
        for note in &self.skipped {
            writeln!(out, "{note}")?;
        }
        let mut groups = BTreeMap::new();
        let mut count = 0_usize;
        for row in &self.tickets {
            if let Some((root, why)) = row.accounted.problem(row.id) {
                groups.entry(root).or_insert_with(Vec::new).push((row, why));
                count = count.saturating_add(1);
            }
        }
        for (root, mut group) in groups {
            group.sort_by_key(|(row, _)| row.id != root);
            let grouped = group.len() > 1;
            if grouped && group.first().is_some_and(|(row, _)| row.id != root) {
                writeln!(out, "Blocked by {root}:")?;
            }
            for (row, why) in group {
                let indent = if grouped && row.id != root { "  " } else { "" };
                writeln!(out, "{indent}{} {} — {why}", row.id, row.title)?;
            }
        }
        writeln!(out, "{count} stalled")
    }
}

pub(super) fn read(repo: &Repository, json: bool, scope: Option<&str>) -> Result<(), CliError> {
    let mut skipped = Vec::new();
    let config = Config::read()?;
    if config.is_parked(&repo.root) {
        return show(
            &Report {
                board: Board::parked(),
                tickets: Vec::new(),
                skipped,
            },
            json,
        );
    }
    let holds = repo.observed_holds(&config.repos);
    let main = Repository::main_checkout(&repo.root)?;
    // Questions and steps live in the clone store, so a checkout folder says nothing.
    let (questions, steps) = if main.join("docket.toml").try_exists()? {
        (
            Questions::open(&repo.root)?.list()?,
            Steps::open(&main)?.list()?,
        )
    } else {
        (Vec::new(), Vec::new())
    };
    let pulls = pull_index(&repo.root).unwrap_or_else(|| {
        skipped.push("Pull request read skipped.");
        PullIndex {
            mentions: BTreeMap::new(),
            branches: None,
        }
    });
    let pull_skip = skipped.first().copied();
    let (terminals, capacity, live, owns) = match herdr::snapshot() {
        Ok(mut snapshot) => {
            snapshot.observe_repo(repo);
            let limits = docket_core::capacity::Limits::read(&docket_platform::window_config()?)?;
            let capacity = limits.capacity(repo.prefix(), repo.repo_limit, Some(&snapshot.builds));
            (
                Some(snapshot.ticket_terminals()),
                Some(capacity),
                Some(snapshot.building_ids()),
                output::queue_filter(repo, scope, Some(&snapshot))?,
            )
        }
        Err(_unavailable) => {
            skipped.push("Terminals were not read.");
            (None, None, None, output::queue_filter(repo, scope, None)?)
        }
    };
    let evidence = Evidence {
        terminals,
        capacity,
        questions: &questions,
        steps: &steps,
        holds: Some(&holds),
        pulls: pulls.mentions,
    };
    let (states, board) = if json {
        board::observe(
            repo,
            &main,
            &evidence,
            live.as_ref(),
            pulls.branches.as_ref(),
            pull_skip,
            &owns,
        )?
    } else {
        (account(repo, &evidence), Board::default())
    };
    let tickets = states
        .into_iter()
        .filter(|(id, _)| owns(id))
        .filter_map(|(id, accounted)| {
            let ticket = repo.get(&id)?;
            Some(Row {
                id: &ticket.id,
                title: &ticket.title,
                accounted,
            })
        })
        .collect();
    show(
        &Report {
            board,
            tickets,
            skipped,
        },
        json,
    )
}

fn show(report: &Report<'_>, json: bool) -> Result<(), CliError> {
    if json {
        output::json(report)
    } else {
        report.human(io::stdout().lock())
    }
    .map_err(CliError::Stdout)
}
