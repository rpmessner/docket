mod board;
use crate::{CliError, output};
use board::Board;
use docket_core::{
    Repository,
    coordinator::Config,
    forge::{self, pull_identity},
    herdr,
    question::Questions,
    slots::{
        JobKind,
        collision::{Footprint, PullPin, PullRoster, Settlement, Target},
        history::{GrantLapses, LapseSummary, lapse_label},
        reading::{self, Standing},
    },
    stalled::{Accounted, Evidence, Slotted},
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
    #[serde(default)]
    head_ref_oid: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    files: Option<Vec<ChangedFile>>,
    #[serde(default, deserialize_with = "forge::optional_evidence")]
    changed_files: Option<u64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChangedFile {
    path: String,
    #[serde(default, deserialize_with = "forge::optional_evidence")]
    change_type: Option<String>,
}

pub(super) fn reviews(root: &Path) -> Option<BTreeMap<String, u64>> {
    pull_index(root).map(|index| index.mentions)
}

/// The open pull request that reviews `ticket`, read the way `docket stalled`
/// reads it (one forge listing). `Ok(None)` is no such pull request, or no
/// forge remote to ask. `Err` is a forge read that failed.
pub(super) fn open_review(ticket: &str) -> Result<Option<String>, String> {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let root = Repository::discover(&cwd).map_err(|e| e.to_string())?;
    let root = root.as_path();
    let Some(remote) = Repository::code_remote(root) else {
        return Ok(None);
    };
    let Some(repo) = remote.repo() else {
        return Ok(None);
    };
    let index = pull_index(root).ok_or_else(|| "Pull request read skipped.".to_owned())?;
    Ok(index.mentions.get(ticket).map(|number| repo.pull(*number)))
}

pub(super) struct PullIndex {
    pub mentions: BTreeMap<String, u64>,
    pub roster: Option<PullRoster>,
    branches: Option<BTreeSet<String>>,
}

pub(super) fn pull_index(root: &Path) -> Option<PullIndex> {
    let remote = Repository::code_remote(root)?;
    let repo = remote.repo()?;
    let at = jiff::Timestamp::now();
    let request = forge::open_pulls(repo);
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
    let mut files = BTreeMap::new();
    let mut branches = (pulls.len() < forge::MAX_ROWS).then(BTreeSet::new);
    for p in pulls {
        if pull_identity(&p.url)?.1 != p.number || !seen.insert(p.number) {
            return None;
        }
        let sent_back = !p.head_ref_oid.is_empty()
            && matches!(
                docket_core::pull::sent_back::read(&p.url, &p.head_ref_oid),
                Ok(Some(_))
            );
        if let Some(paths) = &p.files
            && let Some(footprint) = Footprint::from_forge(
                p.changed_files,
                paths.iter().map(|f| {
                    (
                        f.path.as_str(),
                        f.change_type.as_deref().unwrap_or_default(),
                    )
                }),
            )
        {
            files.insert(p.number, footprint);
        }
        if !sent_back {
            for id in forge::review_tickets(&p.head_ref_name, &p.body) {
                reviews.insert(id, p.number);
            }
        }
        if let Some(names) = &mut branches {
            names.insert(p.head_ref_name);
        }
    }
    // A malformed collision-only pin must not erase the existing review lookup.
    let roster = branches.as_ref().and_then(|_| {
        let Ok(open) = serde_json::from_slice::<Vec<PullPin>>(&bytes) else {
            return None;
        };
        open.iter()
            .all(|p| repo.pull(p.number).eq_ignore_ascii_case(&p.url))
            .then(|| PullRoster {
                repo: repo.slug().to_ascii_lowercase(),
                at,
                open,
                files,
            })
    });
    Some(PullIndex {
        mentions: reviews,
        roster,
        branches,
    })
}

/// Only used for open pins that disappeared. A bounded listing can confirm
/// rows it returns; omitted rows are not closure evidence.
pub(super) fn settlements(root: &Path, target: &Target) -> BTreeMap<u64, Settlement> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Outcome {
        #[serde(flatten)]
        pin: PullPin,
        state: String,
        merge_commit: Option<Merge>,
    }
    #[derive(Deserialize)]
    struct Merge {
        oid: String,
    }
    let Some(request) = forge::collision_outcomes(&target.repo) else {
        return BTreeMap::new();
    };
    let Ok(bytes) = forge::response(checkout::run(
        root,
        None,
        Duration::from_secs(5),
        forge::LIST_LIMIT,
        request,
    )) else {
        return BTreeMap::new();
    };
    let Ok(outcomes) = serde_json::from_slice::<Vec<Outcome>>(&bytes) else {
        return BTreeMap::new();
    };
    outcomes
        .into_iter()
        .filter_map(|row| {
            let (repo, number) = pull_identity(&row.pin.url)?;
            if !repo.eq_ignore_ascii_case(&target.repo) || number != row.pin.number {
                return None;
            }
            let result = match row.state.as_str() {
                "CLOSED" => Settlement::Closed,
                "MERGED" if !row.pin.base_ref_name.is_empty() => Settlement::Merged {
                    commit: row.merge_commit?.oid,
                    pin: row.pin,
                },
                _ => return None,
            };
            Some((number, result))
        })
        .collect()
}

#[derive(Serialize)]
struct Row<'a> {
    id: &'a str,
    title: &'a str,
    accounted: Accounted,
    #[serde(skip_serializing_if = "Option::is_none")]
    pause: Option<&'a docket_core::pause::Pause>,
    #[serde(skip_serializing_if = "Option::is_none")]
    grant_lapses: Option<&'a LapseSummary>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    unreadable_hold: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    send_back: Option<output::SendBack<'a>>,
}
#[derive(Serialize)]
struct SlotWait<'a> {
    ticket: &'a str,
    job: JobKind,
}

fn slot_waits<'a>(
    repo: &'a Repository,
    slots: &Slotted,
    owns: &dyn Fn(&str) -> bool,
) -> Vec<SlotWait<'a>> {
    slots
        .iter()
        .filter_map(|(id, standing)| {
            let Standing::Waiting { job, .. } = standing else {
                return None;
            };
            repo.get(id)
                .filter(|_| owns(id) && (job.finishing() || repo.pause_for(id).is_none()))
                .map(|ticket| SlotWait {
                    ticket: &ticket.id,
                    job: *job,
                })
        })
        .collect()
}

#[derive(Default, Serialize)]
struct Report<'a> {
    #[serde(flatten)]
    board: Board<'a>,
    tickets: Vec<Row<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    project_grant_lapses: Option<&'a LapseSummary>,
    skipped: Vec<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    slot_waits: Vec<SlotWait<'a>>,
}

impl Report<'_> {
    fn parked() -> Self {
        Self {
            board: Board::parked(),
            ..Self::default()
        }
    }

    fn human(&self, mut out: impl Write) -> io::Result<()> {
        for note in &self.skipped {
            writeln!(out, "{note}")?;
        }
        let mut groups = BTreeMap::new();
        let mut count = 0_usize;
        for row in &self.tickets {
            if row.pause.is_none()
                && let Some((root, why)) = row.accounted.problem(row.id)
            {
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
        if let Some(summary) = self.project_grant_lapses {
            let noun = if summary.count == 1 {
                "grant"
            } else {
                "grants"
            };
            writeln!(
                out,
                "{} {noun} ran out unused in this project",
                summary.count
            )?;
            if let Some(reason) = &summary.launch_failure_reason {
                writeln!(out, "Launcher refused: {reason}")?;
            }
        }
        for row in &self.tickets {
            if row.unreadable_hold {
                writeln!(
                    out,
                    "{} {} — held: {}",
                    row.id,
                    row.title,
                    docket_core::pickup::HOLD_UNREADABLE
                )?;
            }
            if let Some(send_back) = &row.send_back {
                send_back.human(&mut out, &format!("{}: ", row.id))?;
            }
        }
        writeln!(out, "{count} stalled")
    }
}

pub(super) fn read(repo: &Repository, json: bool, scope: Option<&str>) -> Result<(), CliError> {
    let config = Config::read()?;
    if config.is_parked(&repo.root) {
        return show(&Report::parked(), json);
    }
    let mut skipped = Vec::new();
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
    let index = pull_index(&repo.root);
    let pulls_unknown = index.is_none();
    let pulls = index.unwrap_or_else(|| {
        skipped.push("Pull request read skipped.");
        PullIndex {
            mentions: BTreeMap::new(),
            roster: None,
            branches: None,
        }
    });
    let pull_skip = skipped.first().copied();
    let (terminals, capacity, live, owns) = match herdr::snapshot() {
        Ok(mut snapshot) => {
            snapshot.observe_repo(repo);
            snapshot.inspect_usage_limits(repo);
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
    let foreign_asks = docket_core::stalled::foreign_asks(repo);
    let evidence = Evidence {
        terminals,
        capacity,
        questions: &questions,
        steps: &steps,
        holds: Some(&holds),
        pulls: pulls.mentions,
        pulls_unknown,
        foreign_asks: foreign_asks.into(),
    };
    // A job waiting in the wait history waits for a slot, prepared or not.
    let limits = docket_core::capacity::Limits::read(&docket_platform::window_config()?)?;
    let (slots, lapses) = match crate::slots::pickup_history(&limits) {
        Ok(history) => (
            reading::standings(&history, jiff::Timestamp::now()),
            GrantLapses::read(&history),
        ),
        Err(_unreadable) => (BTreeMap::new(), GrantLapses::default()),
    };
    let prefix = repo.prefix().unwrap_or_default();
    let (states, board, slot_waits) = if json {
        let (states, mut board) = board::observe(
            repo,
            &main,
            &evidence,
            live.as_ref(),
            (pulls.branches.as_ref(), pull_skip),
            &owns,
            &slots,
        )?;
        board.observe_parked_holds(&holds, &config, evidence.terminals.is_some(), &owns);
        (states, board, slot_waits(repo, &slots, &owns))
    } else {
        (
            docket_core::stalled::account_slotted(repo, &evidence, jiff::Timestamp::now(), &slots),
            Board::default(),
            Vec::new(),
        )
    };
    let tickets = ticket_rows(repo, states, &owns, &questions, live.as_ref(), &lapses);
    show(
        &Report {
            board,
            tickets,
            project_grant_lapses: lapses.project(prefix),
            skipped,
            slot_waits,
        },
        json,
    )
}

fn ticket_rows<'a>(
    repo: &'a Repository,
    states: BTreeMap<String, Accounted>,
    owns: &dyn Fn(&str) -> bool,
    questions: &'a [docket_core::question::Question],
    live: Option<&BTreeSet<String>>,
    lapses: &'a GrantLapses,
) -> Vec<Row<'a>> {
    let prefix = repo.prefix().unwrap_or_default();
    states
        .into_iter()
        .filter(|(id, _)| owns(id))
        .filter_map(|(id, mut accounted)| {
            let ticket = repo.get(&id)?;
            let pause = repo.pause_for(&id);
            let grant_lapses = lapses.ticket(prefix, &id).filter(|_| {
                pause.is_none()
                    && !ticket.is_backlogged()
                    && !live.is_some_and(|live| live.contains(&id))
                    && (matches!(&accounted, Accounted::WaitingForSlot { .. })
                        || matches!(&accounted, Accounted::Stalled { root, .. } if root == &id))
            });
            if let Some(lapse) = grant_lapses {
                accounted = Accounted::Stalled {
                    root: id.clone(),
                    why: lapse_label(lapse.count),
                };
            }
            Some(Row {
                id: &ticket.id,
                title: &ticket.title,
                accounted,
                pause,
                grant_lapses,
                unreadable_hold: repo.unreadable_hold(&id),
                send_back: output::SendBack::for_ticket(questions, &id),
            })
        })
        .collect()
}

fn show(report: &Report<'_>, json: bool) -> Result<(), CliError> {
    if json {
        output::json(report)
    } else {
        report.human(io::stdout().lock())
    }
    .map_err(CliError::Stdout)
}

#[cfg(test)]
mod tests {
    use super::{Report, Row, board};
    use docket_core::{
        Repository,
        herdr::{Build, Turn},
        stalled::{Evidence, GATE_STALL_LIMIT_SECS, GateActivity, GateHolder, GateStallKind},
    };
    use serde::Deserialize;
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs,
        io::Write,
    };

    #[derive(Deserialize)]
    struct JsonReport {
        board: String,
        needs_attention: Vec<AttentionRow>,
        skipped_builds: Vec<AttentionRow>,
        tickets: Vec<TicketRow>,
    }

    #[derive(Deserialize)]
    struct AttentionRow {
        id: String,
        kind: String,
        terminal: String,
        stall: Option<String>,
        elapsed_minutes: Option<i64>,
        holder: Option<HolderRow>,
    }

    #[derive(Deserialize)]
    struct HolderRow {
        pid: u32,
        command: String,
        worktree: Option<String>,
    }

    #[derive(Deserialize)]
    struct TicketRow {
        id: String,
        accounted: AccountedRow,
    }

    #[derive(Deserialize)]
    struct AccountedRow {
        kind: String,
    }

    fn write_repo(root: &std::path::Path) -> Repository {
        fs::create_dir_all(root.join("tickets")).unwrap();
        let ticket = include_str!("../../docket-core/tests/fixtures/complete.ticket")
            .replace("status: open", "status: in_progress")
            .replace(
                "close_reason: null",
                "close_reason: null\ngo: {by: owner, at: '2026-12-18T01:00:00Z'}",
            );
        fs::File::create_new(root.join("tickets/test-1.md"))
            .unwrap()
            .write_all(ticket.as_bytes())
            .unwrap();
        Repository::load_with(root, Some(&[])).unwrap()
    }

    fn build_report<'a>(
        repo: &'a Repository,
        states: BTreeMap<String, docket_core::stalled::Accounted>,
        board_state: board::Board<'a>,
        skipped: Vec<&'static str>,
    ) -> Report<'a> {
        let tickets = states
            .into_iter()
            .filter_map(|(id, accounted)| {
                let row = repo.get(&id)?;
                Some(Row {
                    id: &row.id,
                    title: &row.title,
                    accounted,
                    pause: None,
                    grant_lapses: None,
                    unreadable_hold: repo.unreadable_hold(&id),
                    send_back: None,
                })
            })
            .collect();
        Report {
            board: board_state,
            tickets,
            project_grant_lapses: None,
            skipped,
            slot_waits: Vec::new(),
        }
    }

    #[test]
    fn gate_stalled_build_surfaces_in_needs_attention_and_human_report_even_when_pulls_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let repo = write_repo(root);

        let started = 1_797_600_000_i64;
        let evidence = Evidence {
            terminals: Some(BTreeMap::from([(
                "test-1".into(),
                Build {
                    terminal: "t8".into(),
                    turn: Turn::Building,
                    gate: Some(GateActivity {
                        kind: GateStallKind::BlockedOnLock,
                        started_at_secs: started,
                        holder: GateHolder {
                            pid: 77777,
                            command: "sleep 30".into(),
                            worktree: Some("/tmp/holder-wt".into()),
                        },
                    }),
                    usage_limit: None,
                },
            )])),
            ..Evidence::default()
        };
        let live = BTreeSet::from(["test-1".into()]);
        let owns = |_: &str| true;
        let past_limit = started + GATE_STALL_LIMIT_SECS + 120;

        let (states, board_state) = board::observe_at_secs(
            &repo,
            root,
            &evidence,
            Some(&live),
            (None, Some("Pull request read skipped.")),
            &owns,
            past_limit,
        )
        .unwrap();
        let report = build_report(
            &repo,
            states,
            board_state,
            vec!["Pull request read skipped."],
        );

        let json: JsonReport =
            serde_json::from_slice(&serde_json::to_vec(&report).unwrap()).unwrap();
        assert_eq!(json.board, "work");
        assert!(json.skipped_builds.is_empty());
        assert_eq!(json.needs_attention.len(), 1);
        let item = &json.needs_attention[0];
        assert_eq!(item.id, "test-1");
        assert_eq!(item.kind, "gate_stalled");
        assert_eq!(item.terminal, "t8");
        assert_eq!(item.stall.as_deref(), Some("blocked_on_lock"));
        assert_eq!(item.elapsed_minutes, Some(47));
        let holder = item.holder.as_ref().expect("holder details");
        assert_eq!(holder.pid, 77777);
        assert_eq!(holder.command, "sleep 30");
        assert_eq!(holder.worktree.as_deref(), Some("/tmp/holder-wt"));
        assert_eq!(json.tickets[0].id, "test-1");
        assert_eq!(json.tickets[0].accounted.kind, "gate_stalled");

        let mut human = Vec::new();
        report.human(&mut human).unwrap();
        let text = String::from_utf8(human).unwrap();
        assert!(text.contains("test-1"), "{text}");
        assert!(text.contains("77777"), "{text}");
        assert!(text.contains("sleep 30"), "{text}");
        assert!(text.contains("/tmp/holder-wt"), "{text}");
        assert!(text.contains("1 stalled"), "{text}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn real_flock_observation_reaches_needs_attention_after_limit() {
        use std::{process::Command, thread, time::Duration};

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let lock = root.join("gate.lock");
        let holder_wt = root.join("holder-wt");
        fs::create_dir(&holder_wt).unwrap();
        let repo = write_repo(root);

        let mut holder = Command::new("flock")
            .arg(&lock)
            .args(["sleep", "5"])
            .current_dir(&holder_wt)
            .spawn()
            .unwrap();
        thread::sleep(Duration::from_millis(150));
        let mut waiter = Command::new("flock")
            .arg(&lock)
            .args(["true"])
            .current_dir(root)
            .spawn()
            .unwrap();
        thread::sleep(Duration::from_millis(150));

        let observed = docket_platform::gate_locks::inspect(&[waiter.id()]);
        drop(waiter.kill());
        drop(holder.kill());
        drop(waiter.wait());
        drop(holder.wait());

        let raw = observed
            .get(&waiter.id())
            .cloned()
            .expect("expected Linux flock detection");
        drop(
            Command::new("kill")
                .arg(raw.holder.pid.to_string())
                .status(),
        );
        let activity = GateActivity::from_platform(raw);
        let holder_pid = activity.holder.pid;
        let started = activity.started_at_secs;
        let evidence = Evidence {
            terminals: Some(BTreeMap::from([(
                "test-1".into(),
                Build {
                    terminal: "t8".into(),
                    turn: Turn::Building,
                    gate: Some(activity),
                    usage_limit: None,
                },
            )])),
            ..Evidence::default()
        };
        let live = BTreeSet::from(["test-1".into()]);
        let owns = |_: &str| true;
        let (states, board_state) = board::observe_at_secs(
            &repo,
            root,
            &evidence,
            Some(&live),
            (None, Some("Pull request read skipped.")),
            &owns,
            started + GATE_STALL_LIMIT_SECS + 60,
        )
        .unwrap();
        let report = build_report(&repo, states, board_state, vec![]);
        let json: JsonReport =
            serde_json::from_slice(&serde_json::to_vec(&report).unwrap()).unwrap();
        assert_eq!(json.board, "work");
        assert_eq!(json.needs_attention.len(), 1);
        let holder_row = json.needs_attention[0].holder.as_ref().unwrap();
        assert_eq!(holder_row.pid, holder_pid);
        assert!(
            holder_row.command.contains("sleep 5"),
            "{}",
            holder_row.command
        );
        assert_eq!(
            holder_row.worktree.as_deref(),
            Some(holder_wt.to_str().unwrap())
        );
    }
}
