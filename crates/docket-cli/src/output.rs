//! All terminal output is written through locked handles with propagated errors.
use std::io::{self, Write};

use docket_core::{Repository, Ticket, TicketType, Tree};
use serde::Serialize;

/// Export only legal steps to the local installer. Missing pairs are refusals.
pub(crate) fn updater_table() -> io::Result<()> {
    use docket_core::updater::{TABLE, step};
    #[derive(Serialize)]
    struct Policy {
        version: u8,
        steps: std::collections::BTreeMap<String, (String, Vec<String>)>,
    }
    let mut steps = std::collections::BTreeMap::new();
    for row in TABLE {
        for &from in row.from {
            if let Ok(next) = step(from, row.event) {
                let effects: Vec<_> = next.effects.iter().map(|fx| format!("{fx:?}")).collect();
                steps.insert(
                    format!("{from:?}.{:?}", row.event),
                    (format!("{:?}", next.to), effects),
                );
            }
        }
    }
    json(&Policy { version: 1, steps })
}

/// Export only legal schedule and receipt-check steps. Missing pairs are refusals.
pub(crate) fn updater_schedule_table() -> io::Result<()> {
    use docket_core::updater_schedule::{TABLE, step};
    #[derive(Serialize)]
    struct Policy {
        version: u8,
        steps: std::collections::BTreeMap<String, (String, Vec<String>)>,
    }
    let mut steps = std::collections::BTreeMap::new();
    for row in TABLE {
        for &from in row.from {
            if let Ok(next) = step(from, row.event) {
                let effects: Vec<_> = next.effects.iter().map(|fx| format!("{fx:?}")).collect();
                steps.insert(
                    format!("{from:?}.{:?}", row.event),
                    (format!("{:?}", next.to), effects),
                );
            }
        }
    }
    json(&Policy { version: 1, steps })
}

/// Export only legal check-in reconciliation steps. Missing pairs are refusals.
pub(crate) fn updater_checkin_table() -> io::Result<()> {
    use docket_core::checkins::{TABLE, step};
    #[derive(Serialize)]
    struct Policy {
        version: u8,
        steps: std::collections::BTreeMap<String, (String, Vec<String>)>,
    }
    let mut steps = std::collections::BTreeMap::new();
    for row in TABLE {
        for &from in row.from {
            if let Ok(next) = step(from, row.event) {
                let effects: Vec<_> = next.effects.iter().map(|fx| format!("{fx:?}")).collect();
                steps.insert(
                    format!("{from:?}.{:?}", row.event),
                    (format!("{:?}", next.to), effects),
                );
            }
        }
    }
    json(&Policy { version: 1, steps })
}

pub(crate) fn updater_identity() -> io::Result<()> {
    #[derive(Serialize)]
    struct Identity {
        version: u8,
        revision: Option<&'static str>,
        build: Option<&'static str>,
        window: bool,
    }
    json(&Identity {
        version: 1,
        revision: option_env!("DOCKET_SOURCE_SHA"),
        build: option_env!("DOCKET_UPDATE_BUILD"),
        window: cfg!(feature = "window"),
    })
}

pub(crate) fn version() -> io::Result<()> {
    writeln!(io::stdout().lock(), "docket {}", env!("CARGO_PKG_VERSION"))
}
pub(crate) fn path(path: &std::path::Path, use_json: bool) -> io::Result<()> {
    if use_json {
        #[derive(Serialize)]
        struct Document<'a> {
            path: &'a std::path::Path,
        }
        return json(&Document { path });
    }
    writeln!(io::stdout().lock(), "{}", path.display())
}
pub(crate) fn initialized(prefix: &str, use_json: bool) -> io::Result<()> {
    #[derive(Serialize)]
    struct Setup<'a> {
        created: [&'static str; 2],
        prefix: &'a str,
    }
    if use_json {
        return json(&Setup {
            created: ["tickets/", "docket.toml"],
            prefix,
        });
    }
    writeln!(
        io::stdout().lock(),
        "Created tickets/ and docket.toml (prefix = \"{prefix}\")."
    )
}
pub(crate) fn setup(
    repo: &std::path::Path,
    config: &std::path::Path,
    added: bool,
    check_report: &docket_core::check::Report,
    use_json: bool,
) -> Result<(), crate::CliError> {
    #[derive(Serialize)]
    struct Setup<'a> {
        repo: &'a std::path::Path,
        config: &'a std::path::Path,
        added: bool,
        check: &'a docket_core::check::Report,
    }
    if use_json {
        return json(&Setup {
            repo,
            config,
            added,
            check: check_report,
        })
        .map_err(crate::CliError::Stdout);
    }
    let action = if added {
        "Added to"
    } else {
        "Already listed in"
    };
    writeln!(
        io::stdout().lock(),
        "{action} {}: {}",
        config.display(),
        repo.display()
    )
    .map_err(crate::CliError::Stdout)?;
    check(check_report, false)
}

pub(crate) fn check(
    report: &docket_core::check::Report,
    use_json: bool,
) -> Result<(), crate::CliError> {
    if use_json {
        return json(report).map_err(crate::CliError::Stdout);
    }
    let mut err = io::stderr().lock();
    for warning in &report.warnings {
        writeln!(err, "warning: {warning}")?;
    }
    for issue in &report.errors {
        writeln!(err, "{}: {}", issue.file, issue.reason)?;
        if let Some(command) = &issue.command {
            writeln!(err, "  {command}")?;
        }
    }
    if let Some(count) = report.legacy_skipped {
        writeln!(io::stdout().lock(), "Legacy documents skipped: {count}")
            .map_err(crate::CliError::Stdout)?;
    }
    if report.valid {
        writeln!(io::stdout().lock(), "tickets valid").map_err(crate::CliError::Stdout)?;
    }
    Ok(())
}
pub(crate) fn repo_status(status: &str, next: Option<&str>, use_json: bool) -> io::Result<()> {
    #[derive(Serialize)]
    struct Report<'a> {
        status: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        next: Option<&'a str>,
    }
    if use_json {
        return json(&Report { status, next });
    }
    let mut out = io::stdout().lock();
    writeln!(out, "{status}")?;
    if let Some(line) = next {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

pub(crate) fn json(value: &impl Serialize) -> io::Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, value)?;
    writeln!(out)
}
/// A filed or reused ask: the record's own fields plus `reused`.
#[derive(Serialize)]
struct Filed<'a, T: Serialize> {
    #[serde(flatten)]
    record: &'a T,
    /// Only present when true, so a freshly filed record is byte-for-byte what `show` prints.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    reused: bool,
}
pub(crate) fn json_filed(record: &impl Serialize, reused: bool) -> io::Result<()> {
    json(&Filed { record, reused })
}
/// The ticket waits on this pull request, which is the ask; nothing was filed.
pub(crate) fn pull_is_the_ask(url: &str, as_json: bool) -> io::Result<()> {
    if as_json {
        #[derive(Serialize)]
        struct Pull<'a> {
            id: &'a str,
            #[serde(rename = "pull")]
            url: &'a str,
            reused: bool,
        }
        return json(&Pull {
            id: url,
            url,
            reused: true,
        });
    }
    writeln!(
        io::stdout().lock(),
        "The ticket waits on {url}; that pull request is the ask. Nothing was filed."
    )
}
/// `--one-ask` found a different open ask: the refusal and exit code `ask.py` gives.
pub(crate) fn one_ask_conflict(ticket: &str, kind: &str, id: &str) -> crate::CliError {
    crate::CliError::Refused {
        message: format!(
            "refused: {ticket} already has open {kind} {id}; withdraw it with \
             `docket {kind} withdraw {id}`, then file one ask that covers both"
        ),
        exit: 2,
        reason: docket_core::consumer_contract::RefusalCode::AskConflict,
    }
}
/// `--one-ask` could not judge the ticket: `ask.py`'s other refusal.
pub(crate) fn one_ask_refused(reason: &str) -> crate::CliError {
    crate::CliError::Refused {
        message: format!("refused: {reason}"),
        exit: 1,
        reason: docket_core::consumer_contract::RefusalCode::DocketFailed,
    }
}
pub(crate) fn reuse_note(id: &str) -> io::Result<()> {
    writeln!(
        io::stderr().lock(),
        "reused open ask {id}; nothing new was filed"
    )
}
pub(crate) fn sent_back(
    out: &mut impl Write,
    r: docket_core::pull::sent_back::Record,
) -> io::Result<()> {
    writeln!(out, "{} {} at {} · {:?}", r.at, r.pull, r.head, r.delivery)?;
    if let Some(base) = r.conflicts_with {
        writeln!(out, "  conflicts with {base:?}")?;
    }
    for check in r.checks {
        writeln!(
            out,
            "  {:?}: {:?} {:?}",
            check.name,
            check.conclusion,
            check.link.unwrap_or_default()
        )?;
    }
    for gap in r.design_gaps {
        writeln!(out, "  {}", gap.replace(char::is_control, " "))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn ready_json_keeps_the_fields_dispatch_reads() {
        // Only sometimes emitted; `ready_json_declares_every_field_it_can_emit` covers them.
        const SOMETIMES: [&str; 12] = [
            "foreign_blockers",
            "go",
            "go_from",
            "held_by",
            "kind",
            "pause",
            "provenance",
            "pulls_checked",
            "send_back",
            "stage",
            "started_by",
            "unreadable_hold",
        ];
        let text = include_str!("../../docket-core/tests/fixtures/complete.ticket");
        let mut ticket = docket_core::parse(text).unwrap();
        ticket.labels.push("wayfinder:map".into());
        let hold = serde_json::from_str(
            r#"{"reason":"Waiting","waits_on":"owner","by":"test","at":"","approved_at":""}"#,
        )
        .unwrap();
        let bytes = serde_json::to_vec(&super::Ready {
            ticket: &ticket,
            stale_claim: true,
            pickup: Some(docket_core::pickup::Pickup::Held),
            why: Some(super::Why::Design("missing")),
            held_by: None,
            hold: Some(&hold),
            pause: None,
            unreadable_hold: false,
            pulls_checked: None,
            send_back: None,
        })
        .unwrap();
        let row: std::collections::BTreeMap<String, Option<serde::de::IgnoredAny>> =
            serde_json::from_slice(&bytes).unwrap();
        let contract: docket_core::consumer_contract::Contract =
            serde_json::from_str(docket_core::consumer_contract::JSON).unwrap();
        for key in contract.launcher_fields.get("ready --go").unwrap() {
            if SOMETIMES.contains(&key.as_str()) {
                continue;
            }
            assert!(row.contains_key(key), "ready --go no longer reports {key}");
        }
    }

    /// docket-n0r.12: every key a `ready --go` row can carry is declared for the launcher.
    #[test]
    fn ready_json_declares_every_field_it_can_emit() {
        let text = include_str!("../../docket-core/tests/fixtures/complete.ticket");
        let ticket = docket_core::parse(text).unwrap();
        let hold = serde_json::from_str(
            r#"{"reason":"Waiting","waits_on":"owner","by":"test","at":"","approved_at":""}"#,
        )
        .unwrap();
        let verdict = docket_core::slots::collision::CollisionVerdict::Clear;
        let bytes = serde_json::to_vec(&super::Ready {
            ticket: &ticket,
            stale_claim: true,
            pickup: Some(docket_core::pickup::Pickup::Held),
            why: Some(super::Why::Design("missing")),
            held_by: Some(&verdict),
            hold: Some(&hold),
            pause: Some(&docket_core::pause::Pause {
                ticket: ticket.id.clone(),
                by: docket_core::pause::Owner::Owner,
                at: jiff::Timestamp::UNIX_EPOCH,
                until: None,
            }),
            unreadable_hold: true,
            pulls_checked: Some(true),
            send_back: Some(super::SendBack {
                question: "q-1",
                reviewed: "builds/x/report.md",
            }),
        })
        .unwrap();
        let row: std::collections::BTreeMap<String, Option<serde::de::IgnoredAny>> =
            serde_json::from_slice(&bytes).unwrap();
        let contract: docket_core::consumer_contract::Contract =
            serde_json::from_str(docket_core::consumer_contract::JSON).unwrap();
        let declared = contract.launcher_fields.get("ready --go").unwrap();
        for key in row.keys() {
            assert!(declared.contains(key), "ready --go emits undeclared {key}");
        }
    }

    /// Decision 20: a design round joins when the design is missing,
    /// incomplete or not approved; never while the owner's pick is pending.
    #[test]
    fn a_pending_pick_is_not_a_design_round() {
        let text = include_str!("../../docket-core/tests/fixtures/complete.ticket");
        let ticket = docket_core::parse(text).unwrap();
        for (reason, round) in [
            ("missing", true),
            ("incomplete", true),
            ("not_approved", true),
            ("pending", false),
        ] {
            let facts = super::Facts {
                designs: [(ticket.id.clone(), reason)].into(),
                ..super::Facts::default()
            };
            assert_eq!(facts.design_round(&ticket), round, "{reason}");
        }
        assert!(!super::Facts::default().design_round(&ticket));
    }

    fn at_stage(stage: &str) -> docket_core::Ticket {
        let text = include_str!("../../docket-core/tests/fixtures/complete.ticket");
        let mut ticket = docket_core::parse(text).unwrap();
        ticket.stage = Some(stage.into());
        ticket
    }

    /// A failed pull request read is unknown, never empty: the published stage still
    /// says the pull request is open.
    #[test]
    fn a_failed_pull_read_at_merge_approval_is_not_unclaimed() {
        use docket_core::pickup::Pickup;
        let ticket = at_stage("merge-approval");
        let failed = super::Facts {
            pulls_unknown: true,
            ..super::Facts::default()
        };
        assert_eq!(failed.base_pickup(&ticket), Pickup::InReview);
    }

    #[test]
    fn a_working_pull_read_at_merge_approval_reads_in_review() {
        use docket_core::pickup::Pickup;
        let ticket = at_stage("merge-approval");
        let facts = super::Facts {
            reviews: Some([(ticket.id.clone(), 600)].into()),
            ..super::Facts::default()
        };
        assert_eq!(facts.base_pickup(&ticket), Pickup::InReview);
        let empty = super::Facts {
            reviews: Some(std::collections::BTreeMap::new()),
            ..super::Facts::default()
        };
        assert_eq!(empty.base_pickup(&ticket), Pickup::Unclaimed);
    }

    #[test]
    fn a_failed_pull_read_without_a_published_pull_still_reads_unclaimed() {
        use docket_core::pickup::Pickup;
        let failed = super::Facts {
            pulls_unknown: true,
            ..super::Facts::default()
        };
        for stage in ["build", "publish"] {
            assert_eq!(failed.base_pickup(&at_stage(stage)), Pickup::Unclaimed);
        }
        let text = include_str!("../../docket-core/tests/fixtures/complete.ticket");
        let mut bare = docket_core::parse(text).unwrap();
        bare.stage = None;
        assert_eq!(failed.base_pickup(&bare), Pickup::Unclaimed);
    }

    #[test]
    fn ready_explains_why_a_design_pick_keeps_the_ticket_out_of_line() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("tickets")).unwrap();
        let repo = super::Repository::load_with(dir.path(), Some(&[])).unwrap();
        let text = include_str!("../../docket-core/tests/fixtures/complete.ticket");
        let ticket = docket_core::parse(text).unwrap();
        let facts = super::Facts {
            designs: [(ticket.id.clone(), "pending")].into(),
            ..super::Facts::default()
        };
        let mut out = Vec::new();
        super::write_ticket_status(&mut out, &repo, &facts, &ticket, None).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.lines()
                .any(|line| line
                    == "  Out of the slot line: waiting for the owner to pick a design."),
            "{text}"
        );
    }

    #[test]
    fn only_design_records_gain_gaps() {
        let original = r#"{"pull":"https://github.com/demo/app/pull/42","head":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","at":"2026-12-14T00:00:00Z","conflicts_with":"main","checks":[],"delivery":"local"}"#;
        let mut r: docket_core::pull::sent_back::Record = serde_json::from_str(original).unwrap();
        assert_eq!(serde_json::to_string(&r).unwrap(), original);
        let text = "2026-12-14T00:00:00Z https://github.com/demo/app/pull/42 at aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa · Local\n  conflicts with \"main\"\n";
        let mut out = Vec::new();
        super::sent_back(&mut out, r.clone()).unwrap();
        assert_eq!(out, text.as_bytes());
        r.design_gaps = vec![
            "test-1: missing Design".into(),
            "test-1/badge: missing After".into(),
        ];
        assert_eq!(
            serde_json::to_value(&r).unwrap()["design_gaps"],
            serde_json::json!(r.design_gaps)
        );
        out.clear();
        super::sent_back(&mut out, r).unwrap();
        assert_eq!(
            out,
            format!("{text}  test-1: missing Design\n  test-1/badge: missing After\n").as_bytes()
        );
    }
}

fn summary(out: &mut impl Write, ticket: &Ticket, indent: &str) -> io::Result<()> {
    writeln!(
        out,
        "{indent}{}  [{} P{}] {}",
        ticket.id,
        ticket.status().label(),
        ticket.priority,
        ticket.title
    )
}
pub(crate) fn ticket(ticket: &Ticket, use_json: bool) -> io::Result<()> {
    if use_json {
        return json(ticket);
    }
    let mut out = io::stdout().lock();
    summary(&mut out, ticket, "")?;
    writeln!(
        out,
        "Type: {}  Created: {}",
        ticket.ticket_type.as_str(),
        ticket.created
    )?;
    if let docket_core::Decision::Go(approval) = ticket.decision() {
        match approval {
            docket_core::Approval::Own { go } => {
                let source = if ticket.owner_request().is_some() {
                    "from your message"
                } else {
                    "Owner"
                };
                writeln!(out, "Go: {source} at {}", go.at)?;
            }
            docket_core::Approval::Inherited { go_from } => writeln!(out, "Go: via {go_from}")?,
            docket_core::Approval::Settings { .. } => writeln!(out, "Started by: settings")?,
        }
    }
    if let Some(stage) = &ticket.stage {
        writeln!(out, "Stage: {stage}")?;
    }
    if let Some(parent) = &ticket.parent {
        writeln!(out, "Parent: {parent}")?;
    }
    if !ticket.blocked_by.is_empty() {
        writeln!(
            out,
            "Blocked by: {}",
            ticket
                .blocked_by
                .iter()
                .map(|id| ticket.blocker_label(id))
                .collect::<Vec<_>>()
                .join(", ")
        )?;
    }
    writeln!(out, "\n{}", ticket.body)
}
pub(super) fn show(repo: &Repository, ticket: &Ticket, json_output: bool) -> io::Result<()> {
    let foreman = crate::connect::view(repo, &ticket.id).unwrap_or(None);
    if json_output {
        #[derive(serde::Serialize)]
        struct Shown<'a> {
            #[serde(flatten)]
            ticket: &'a Ticket,
            proposal_complete: bool,
            visual: Option<&'static str>,
            visual_quote: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            foreman: Option<crate::connect::RunView>,
        }
        use docket_core::work_approval::{Visual, check};
        let proposal = check(ticket);
        let (visual, visual_quote) = match proposal.visual {
            Some(Visual::Yes) => (Some("yes"), None),
            Some(Visual::No) => (Some("no"), None),
            Some(Visual::Specified(quote)) => (Some("specified"), Some(quote)),
            None => (None, None),
        };
        return json(&Shown {
            ticket,
            proposal_complete: proposal.gaps.is_empty(),
            visual,
            visual_quote,
            foreman,
        });
    }
    self::ticket(ticket, false)?;
    if let Some(run) = foreman.filter(crate::connect::RunView::is_open) {
        let connection = if run.connected {
            "connected"
        } else {
            "not connected"
        };
        writeln!(
            io::stdout().lock(),
            "Foreman ({connection}): {:?} {}",
            run.state,
            run.stage.join(" / ")
        )?;
    }
    Ok(())
}

pub(crate) fn live_labels(
    repo: &Repository,
) -> io::Result<Option<std::collections::BTreeSet<String>>> {
    Ok(observe()?.map(|s| s.building_ids_for(repo)))
}

fn observe() -> io::Result<Option<docket_core::herdr::Snapshot>> {
    match docket_core::herdr::snapshot() {
        Ok(snapshot) => Ok(Some(snapshot)),
        Err(_unavailable) => {
            writeln!(
                io::stderr().lock(),
                "warning: Herdr unavailable; build liveness unknown, using in_progress status."
            )?;
            Ok(None)
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum List {
    All,
    Ready,
    Unmarked,
    Go { unclaimed: bool },
}
#[derive(Serialize)]
#[serde(untagged)]
enum Why {
    Slot(docket_core::capacity::SlotWait),
    Design(&'static str),
    Collision(String),
}

#[derive(Serialize)]
struct Ready<'a> {
    #[serde(flatten)]
    ticket: &'a Ticket,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    stale_claim: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pickup: Option<docket_core::pickup::Pickup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    why: Option<Why>,
    #[serde(skip_serializing_if = "Option::is_none")]
    held_by: Option<&'a docket_core::slots::collision::CollisionVerdict>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hold: Option<&'a docket_core::pickup::Hold>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pause: Option<&'a docket_core::pause::Pause>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    unreadable_hold: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pulls_checked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    send_back: Option<SendBack<'a>>,
}

#[derive(Serialize)]
pub(super) struct SendBack<'a> {
    question: &'a str,
    reviewed: &'a str,
}

impl<'a> SendBack<'a> {
    pub(super) fn for_ticket(
        questions: &'a [docket_core::question::Question],
        id: &str,
    ) -> Option<Self> {
        use docket_core::question::review::{Decision, latest, verdict};
        let review = latest(questions, id)?;
        if verdict(review)?.decision != Decision::SendBack {
            return None;
        }
        let build = std::path::Path::new("builds").join(id);
        let report = review
            .evidence
            .iter()
            .filter_map(|item| {
                let path = std::path::Path::new(item);
                if path.parent()? != build {
                    return None;
                }
                let round = docket_core::doc::report_round(path.file_name()?.to_str()?)?;
                Some((round, item))
            })
            .max_by_key(|(round, _)| *round)
            .map(|(_, item)| item);
        Some(Self {
            question: &review.header.id,
            reviewed: report.or_else(|| review.evidence.first())?,
        })
    }

    pub(super) fn human(&self, mut out: impl Write, indent: &str) -> io::Result<()> {
        writeln!(out, "{indent}Research sent back ({})", self.question)
    }
}

#[derive(Default)]
pub(super) struct Facts {
    reviews: Option<std::collections::BTreeMap<String, u64>>,
    /// The pull request read was tried and failed: open pulls are unknown, not absent.
    pulls_unknown: bool,
    waits: std::collections::BTreeMap<String, docket_core::capacity::SlotWait>,
    terminals: std::collections::BTreeMap<String, docket_core::herdr::Build>,
    holds: std::collections::BTreeMap<String, docket_core::pickup::Hold>,
    unreadable_holds: std::collections::BTreeSet<String>,
    pub(super) pauses: std::collections::BTreeSet<String>,
    questions: Vec<docket_core::question::Question>,
    designs: std::collections::BTreeMap<String, &'static str>,
    steps: std::collections::BTreeSet<String>,
    /// Where jobs stand in the machine's wait history, read without ranking.
    standings: std::collections::BTreeMap<String, docket_core::slots::reading::Standing>,
    collision_waits:
        std::collections::BTreeMap<String, docket_core::slots::collision::CollisionVerdict>,
}
impl Facts {
    pub(super) fn read(
        repo: &Repository,
        snapshot: Option<&docket_core::herdr::Snapshot>,
    ) -> io::Result<Self> {
        Self::read_with_reviews(repo, snapshot, crate::stalled::reviews)
    }
    pub(super) fn read_with_reviews(
        repo: &Repository,
        snapshot: Option<&docket_core::herdr::Snapshot>,
        reviews: impl FnOnce(&std::path::Path) -> Option<std::collections::BTreeMap<String, u64>>,
    ) -> io::Result<Self> {
        let holds = repo
            .active_holds(&docket_core::coordinator::Config::read()?.repos)
            .map_err(io::Error::other)?;
        Self::read_pickup(repo, snapshot, reviews, holds)
    }

    pub(super) fn read_passive(
        repo: &Repository,
        roots: &[std::path::PathBuf],
        reviews: impl FnOnce(&std::path::Path) -> Option<std::collections::BTreeMap<String, u64>>,
    ) -> io::Result<Self> {
        Self::read_pickup(repo, None, reviews, repo.observed_holds(roots))
    }

    fn read_pickup(
        repo: &Repository,
        snapshot: Option<&docket_core::herdr::Snapshot>,
        reviews: impl FnOnce(&std::path::Path) -> Option<std::collections::BTreeMap<String, u64>>,
        holds: std::collections::BTreeMap<String, docket_core::pickup::Hold>,
    ) -> io::Result<Self> {
        let terminals = match snapshot {
            Some(observed) => observed.terminals_for(repo),
            None => std::collections::BTreeMap::new(),
        };
        let main = Repository::main_checkout(&repo.root).map_err(io::Error::other)?;
        let steps = if docket_core::steps::Steps::may_have_records(&main) {
            docket_core::steps::Steps::open(&main)
                .and_then(|s| s.list())
                .map_err(io::Error::other)?
                .into_iter()
                .filter(|s| s.state == docket_core::steps::State::Open)
                .filter_map(|s| s.ticket)
                .collect()
        } else {
            std::collections::BTreeSet::new()
        };
        let questions = if main.join("docket.toml").is_file() {
            questions(repo)?
        } else {
            Vec::new()
        };
        let mut facts = Self {
            reviews: None,
            pulls_unknown: false,
            waits: std::collections::BTreeMap::new(),
            terminals,
            holds,
            unreadable_holds: repo.unreadable_hold_ids().cloned().collect(),
            pauses: repo.paused_ids(),
            designs: design_waits(&repo.list(None, None), &questions)?,
            questions,
            steps,
            standings: std::collections::BTreeMap::new(),
            collision_waits: std::collections::BTreeMap::new(),
        };
        // A pull can only change an unclaimed pickup. Keep fully held queues offline.
        if repo
            .ready_go_with_live(None, None, Some(&std::collections::BTreeSet::new()))
            .into_iter()
            .any(|t| facts.base_pickup(t) == docket_core::pickup::Pickup::Unclaimed)
        {
            facts.reviews = reviews(&repo.root);
            facts.pulls_unknown = facts.reviews.is_none();
        }
        Ok(facts)
    }
    pub(super) fn with_slots(
        mut self,
        repo: &Repository,
        capacity: &docket_core::capacity::Capacity,
    ) -> Self {
        self.waits = capacity.slot_waits(repo, |t| {
            self.base_pickup(t) == docket_core::pickup::Pickup::Unclaimed
        });
        self
    }
    pub(super) fn pickup(&self, ticket: &Ticket) -> docket_core::pickup::Pickup {
        use docket_core::{pickup::Pickup, slots::reading::Standing};
        if self.pauses.contains(&ticket.id)
            && !self.terminal(ticket)
            && self.base_pickup(ticket) != Pickup::InReview
            && !self
                .standings
                .get(&ticket.id)
                .is_some_and(|standing| match standing {
                    Standing::Waiting { job, .. } | Standing::Granted(job) => job.finishing(),
                    Standing::SelfBuild => true,
                })
        {
            return Pickup::Paused;
        }
        if self.unreadable_holds.contains(&ticket.id) {
            return Pickup::Held;
        }
        if let Some(pickup) = self.standing(ticket) {
            return pickup;
        }
        if self.waits.contains_key(&ticket.id) {
            return Pickup::WaitingForSlot;
        }
        self.base_pickup(ticket)
    }
    /// The pickup the wait history gives a job that may wait: a new start,
    /// a design round (not while the owner's pick is pending), or finishing
    /// work after a stopped turn or in review. A running `--self` build is building.
    fn standing(&self, ticket: &Ticket) -> Option<docket_core::pickup::Pickup> {
        use docket_core::{pickup::Pickup, slots::reading::Standing};
        let standing = *self.standings.get(&ticket.id)?;
        let job = match standing {
            Standing::SelfBuild => return Some(Pickup::Building),
            Standing::Waiting { job, .. } | Standing::Granted(job) => job,
        };
        if self.pauses.contains(&ticket.id) && !job.finishing() {
            return None;
        }
        let may_wait = match self.base_pickup(ticket) {
            Pickup::Unclaimed | Pickup::TurnEnded | Pickup::BuildBlocked | Pickup::BuildError => {
                true
            }
            // Only finishing work waits on a ticket in review.
            Pickup::InReview => job.finishing(),
            Pickup::NeedsDesign => self.design_round(ticket),
            Pickup::Building
            | Pickup::Held
            | Pickup::WaitingOnYou
            | Pickup::WaitingForSlot
            | Pickup::Granted
            | Pickup::WaitingForUndo
            | Pickup::Paused
            | Pickup::Map => false,
        };
        match standing {
            _ if !may_wait => None,
            Standing::Waiting { .. } => Some(Pickup::WaitingForSlot),
            Standing::Granted(_) => Some(Pickup::Granted),
            Standing::SelfBuild => Some(Pickup::Building),
        }
    }
    fn owner_wait<'a>(
        &'a self,
        repo: &'a Repository,
        ticket: &Ticket,
        live: Option<&std::collections::BTreeSet<String>>,
    ) -> Option<&'a docket_core::pickup::Hold> {
        repo.owner_hold(&ticket.id, live).or_else(|| {
            self.holds
                .get(&ticket.id)
                .filter(|h| docket_core::pickup::ask_id(&h.waits_on))
        })
    }
    fn recheck_hold(&self, ticket: &Ticket) -> Option<&docket_core::pickup::Hold> {
        use docket_core::pickup::HoldKind;
        self.holds
            .get(&ticket.id)
            .filter(|hold| hold.kind().is_some_and(HoldKind::requires_recheck))
    }
    pub(super) fn available_offline(&self, repo: &Repository, ticket: &Ticket) -> bool {
        self.pauses.contains(&ticket.id)
            || !docket_core::graph::building(ticket, None)
            || self.unreadable_holds.contains(&ticket.id)
            || self.owner_wait(repo, ticket, None).is_some()
            || self.recheck_hold(ticket).is_some()
    }
    pub(super) fn observed(
        repo: &Repository,
        evidence: &docket_core::stalled::Evidence<'_>,
    ) -> io::Result<Self> {
        let mut facts = Self {
            reviews: Some(evidence.pulls.clone()),
            pulls_unknown: evidence.pulls_unknown,
            terminals: evidence.terminals.clone().unwrap_or_default(),
            holds: evidence.holds.cloned().unwrap_or_default(),
            unreadable_holds: repo.unreadable_hold_ids().cloned().collect(),
            pauses: repo.paused_ids(),
            questions: evidence.questions.to_vec(),
            designs: design_waits(&repo.list(None, None), evidence.questions)?,
            steps: evidence
                .steps
                .iter()
                .filter(|step| step.state == docket_core::steps::State::Open)
                .filter_map(|step| step.ticket.clone())
                .collect(),
            waits: std::collections::BTreeMap::new(),
            standings: std::collections::BTreeMap::new(),
            collision_waits: std::collections::BTreeMap::new(),
        };
        if let Some(capacity) = &evidence.capacity {
            facts = facts.with_slots(repo, capacity);
        }
        Ok(facts)
    }
    pub(super) fn confirmed_owner_stops(&self) -> impl Iterator<Item = &String> {
        self.holds.iter().filter_map(|(id, hold)| {
            (hold.kind() == Some(docket_core::pickup::HoldKind::Instruction)
                && self
                    .terminals
                    .get(id)
                    .is_none_or(|build| build.turn == docket_core::herdr::Turn::Ended))
            .then_some(id)
        })
    }
    pub(super) fn design(&self, ticket: &Ticket) -> Option<&'static str> {
        self.designs.get(&ticket.id).copied()
    }
    /// A design ticket with no design wait has a current approved pick unless
    /// the owner specified the look instead.
    pub(super) fn design_pick_approved(&self, ticket: &Ticket) -> bool {
        ticket.labels.iter().any(|label| label == "design")
            && self.design(ticket).is_none()
            && !matches!(
                docket_core::work_approval::check(ticket).visual,
                Some(docket_core::work_approval::Visual::Specified(_))
            )
    }
    /// A build terminal is open for the ticket, whatever its turn.
    pub(super) fn terminal(&self, ticket: &Ticket) -> bool {
        self.terminals.contains_key(&ticket.id)
    }
    /// The ticket needs a design round: its design is missing, incomplete or
    /// not approved, with no open owner step. A pending pick is not one.
    pub(super) fn design_round(&self, ticket: &Ticket) -> bool {
        matches!(
            self.design(ticket),
            Some("missing" | "incomplete" | "not_approved")
        ) && !self.steps.contains(&ticket.id)
    }
    fn why(&self, ticket: &Ticket) -> Option<Why> {
        if self.pickup(ticket) == docket_core::pickup::Pickup::Paused {
            return None;
        }
        // A wait in the history keeps the per-repo pass's reason when it has one.
        match self.standing(ticket) {
            Some(docket_core::pickup::Pickup::WaitingForSlot) => {
                if let Some(why) = self.collision_why(ticket) {
                    return Some(Why::Collision(why));
                }
                return Some(Why::Slot(
                    self.waits
                        .get(&ticket.id)
                        .copied()
                        .unwrap_or(docket_core::capacity::SlotWait::InLine),
                ));
            }
            Some(_) => return None,
            None => {}
        }
        if let Some(wait) = self.waits.get(&ticket.id) {
            return Some(Why::Slot(*wait));
        }
        let reason = self.designs.get(&ticket.id)?;
        (self.pickup(ticket) == docket_core::pickup::Pickup::NeedsDesign)
            .then_some(Why::Design(reason))
    }
    fn collision_hold(
        &self,
        ticket: &Ticket,
    ) -> Option<&docket_core::slots::collision::CollisionVerdict> {
        let verdict = self.collision_waits.get(&ticket.id)?;
        (self.standing(ticket) == Some(docket_core::pickup::Pickup::WaitingForSlot))
            .then_some(verdict)
    }
    fn collision_why(&self, ticket: &Ticket) -> Option<String> {
        use docket_core::slots::collision::{CollisionVerdict, Missing};
        let verdict = self.collision_hold(ticket)?;
        match verdict {
            CollisionVerdict::Clear => None,
            CollisionVerdict::ExactOverlap { .. } => Some(format!(
                "Overlapping edits: {}",
                crate::capacity::collision_reason(verdict)
            )),
            CollisionVerdict::UnknownFootprint { .. } => Some(format!(
                "Unknown footprint: {}",
                crate::capacity::collision_reason(verdict)
            )),
            CollisionVerdict::UnavailableRoster { missing } => {
                let inputs = missing
                    .iter()
                    .map(|source| match source {
                        Missing::Target => "the target branch",
                        Missing::TargetTip => "the target tip",
                        Missing::PullRoster => "the forge PR roster",
                        Missing::BuildRoster => "the build roster",
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                Some(format!("Could not read {inputs}"))
            }
        }
    }
    fn queue(
        repo: &Repository,
        snapshot: Option<&docket_core::herdr::Snapshot>,
    ) -> io::Result<Self> {
        let mut facts = Self::read(repo, snapshot)?;
        let limits = docket_core::capacity::Limits::read(&docket_platform::window_config()?)?;
        // Capacity reads rank into the wait history; pickups read where jobs stand there.
        if let Ok(lines) = crate::slots::pickup_history(&limits) {
            facts.standings =
                docket_core::slots::reading::standings(&lines, jiff::Timestamp::now());
            facts.collision_waits = docket_core::slots::reading::collision_waits(&lines)
                .into_iter()
                .map(|(id, verdict)| (id.to_owned(), verdict.clone()))
                .collect();
        }
        let Some(observed) = snapshot else {
            return Ok(facts);
        };
        let capacity = limits.capacity(repo.prefix(), repo.repo_limit, Some(&observed.builds));
        Ok(facts.with_slots(repo, &capacity))
    }
    /// Attach the live terminals from a snapshot taken after `read`.
    pub(super) fn observe(&mut self, repo: &Repository, snapshot: &docket_core::herdr::Snapshot) {
        self.terminals = snapshot.terminals_for(repo);
    }
    /// The pickup before any slot wait.
    pub(super) fn base_pickup(&self, ticket: &Ticket) -> docket_core::pickup::Pickup {
        if self.unreadable_holds.contains(&ticket.id) {
            return docket_core::pickup::Pickup::Held;
        }
        let hold = self.holds.get(&ticket.id);
        let turn = self.terminals.get(&ticket.id).map(|build| build.turn);
        let reviewed = self
            .reviews
            .as_ref()
            .is_some_and(|map| map.contains_key(&ticket.id))
            || (self.pulls_unknown && docket_core::pickup::pull_by_stage(ticket));
        docket_core::pickup::dispatch(
            turn,
            docket_core::pickup::building(ticket, hold, false),
            hold.map(|h| h.waits_on.as_str()),
            self.designs.get(&ticket.id).copied(),
            self.steps.contains(&ticket.id)
                || docket_core::pickup::open_question(&self.questions, &ticket.id).is_some(),
            turn.is_none() && reviewed,
        )
        .for_ticket(ticket)
    }
}
fn questions(repo: &Repository) -> io::Result<Vec<docket_core::question::Question>> {
    docket_core::question::Questions::list_for(repo).map_err(io::Error::other)
}

fn design_waits(
    tickets: &[&Ticket],
    rows: &[docket_core::question::Question],
) -> io::Result<std::collections::BTreeMap<String, &'static str>> {
    let mut waits = std::collections::BTreeMap::new();
    for t in tickets {
        if let Some(reason) = docket_core::question::design_wait(t, rows)? {
            waits.insert(t.id.clone(), reason);
        }
    }
    Ok(waits)
}

fn filter_description(status: Option<&str>, kind: Option<&str>) -> String {
    [
        status.map(|s| format!("status={}", if s == "deferred" { "Backlog" } else { s })),
        kind.map(|k| format!("type={k}")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ")
}

// Count by type, independent of the status filter. Open epics are containers.
fn ready_counts(
    repo: &Repository,
    kind: Option<&str>,
    live: Option<&std::collections::BTreeSet<String>>,
) -> (usize, usize) {
    use docket_core::graph::{State, state};
    let mut blocked = 0_usize;
    let mut active = 0_usize;
    for ticket in repo.list(None, kind) {
        match state(repo, ticket, live) {
            State::Building => active = active.saturating_add(1),
            State::Blocked if ticket.ticket_type != TicketType::Epic && !ticket.is_backlogged() => {
                blocked = blocked.saturating_add(1);
            }
            State::Closed | State::Ready | State::Blocked | State::Stalled => (),
        }
    }
    (blocked, active)
}

/// Says why a listing is empty, in the terms of the list that was asked for.
fn nothing(
    out: &mut impl Write,
    repo: &Repository,
    status: Option<&str>,
    kind: Option<&str>,
    list: List,
    live: Option<&std::collections::BTreeSet<String>>,
) -> io::Result<()> {
    let filters = filter_description(status, kind);
    if matches!(list, List::Unmarked) {
        return writeln!(out, "Nothing is waiting for your Go.");
    }
    if matches!(list, List::Go { .. }) {
        return writeln!(out, "No matching approved work is ready.");
    }
    if matches!(list, List::Ready) {
        let (blocked, active) = ready_counts(repo, kind, live);
        let scope = if filters.is_empty() {
            String::new()
        } else {
            format!(" matching {filters}")
        };
        return writeln!(
            out,
            "Nothing ready{scope}: {blocked} blocked, {active} in progress."
        );
    }
    if filters.is_empty() {
        return writeln!(out, "No tickets.");
    }
    writeln!(out, "No tickets match {filters}.")
}

fn omit_designs(repo: &Repository, tickets: &mut Vec<&Ticket>) -> io::Result<Vec<String>> {
    let mut omitted = Vec::new();
    if tickets
        .iter()
        .any(|t| t.labels.iter().any(|l| l == "design"))
    {
        let waits = design_waits(tickets, &questions(repo)?)?;
        tickets.retain(|t| {
            if let Some(reason) = waits.get(&t.id) {
                omitted.push(format!(
                    "Not ready: {} needs design approval ({reason})",
                    t.id
                ));
                return false;
            }
            true
        });
    }
    Ok(omitted)
}

// Compute coverage once, from the same live observation used for pickup. A
// conflict or an absent coordinator leaves that initiative in the repo queue.
pub(super) fn queue_filter<'a>(
    repo: &'a Repository,
    scope: Option<&'a str>,
    snapshot: Option<&docket_core::herdr::Snapshot>,
) -> io::Result<impl Fn(&str) -> bool + use<'a>> {
    let routes = if scope == Some("repo")
        && let Some(live) = snapshot
    {
        let main = Repository::main_checkout(&repo.root).map_err(io::Error::other)?;
        docket_core::coordinator::Config::read()?.initiatives(&main, live)
    } else {
        std::collections::BTreeMap::new()
    };
    Ok(move |id: &str| match scope {
        None => true,
        Some("repo") => repo
            .initiative(id)
            .and_then(|epic| routes.get(epic))
            .is_none_or(|route| route.own_address().is_none()),
        Some(epic) => repo.initiative(id) == Some(epic),
    })
}

fn write_ticket_status(
    out: &mut impl Write,
    repo: &Repository,
    facts: &Facts,
    ticket: &Ticket,
    live: Option<&std::collections::BTreeSet<String>>,
) -> io::Result<()> {
    summary(out, ticket, "")?;
    if let Some(pause) = repo.pause_for(&ticket.id) {
        writeln!(
            out,
            "  paused by the owner on {} until {}",
            pause.ticket,
            pause.until.as_deref().unwrap_or("the owner resumes it")
        )?;
    }
    if repo.unreadable_hold(&ticket.id) {
        writeln!(out, "  held: {}", docket_core::pickup::HOLD_UNREADABLE)?;
    } else if let Some(hold) = facts.owner_wait(repo, ticket, live) {
        writeln!(out, "  waiting on you: {}", hold.instruction())?;
    } else if let Some(hold) = facts.recheck_hold(ticket) {
        let label = hold.condition().map_or_else(
            || hold.waits_on.replacen("until:", "until ", 1),
            |kind| kind.as_str().to_owned(),
        );
        let suffix = if hold.clearable == Some(true) {
            ", clearable"
        } else {
            ""
        };
        writeln!(
            out,
            "  held by coordinator ({label}{suffix}): {}",
            hold.instruction()
        )?;
    } else if docket_core::graph::stale_claim(ticket, live) {
        writeln!(out, "  claimed, nothing running")?;
    }
    if matches!(facts.why(ticket), Some(Why::Design("pending"))) {
        writeln!(
            out,
            "  Out of the slot line: waiting for the owner to pick a design."
        )?;
    }
    if let Some(why) = facts.collision_why(ticket) {
        writeln!(out, "  held by collision: {why}")?;
    }
    if let Some(send_back) = SendBack::for_ticket(&facts.questions, &ticket.id) {
        send_back.human(out, "  ")?;
    }
    Ok(())
}

fn include_paused<'a>(
    repo: &'a Repository,
    status: Option<&str>,
    kind: Option<&str>,
    tickets: &mut Vec<&'a Ticket>,
) {
    let listed: std::collections::BTreeSet<_> =
        tickets.iter().map(|ticket| ticket.id.as_str()).collect();
    let extra: Vec<_> = repo
        .list(status, kind)
        .into_iter()
        .filter(|ticket| {
            !listed.contains(ticket.id.as_str()) && repo.pause_for(&ticket.id).is_some()
        })
        .collect();
    tickets.extend(extra);
}

fn board_ready(
    repo: &Repository,
    status: Option<&str>,
    kind: Option<&str>,
    scope: Option<&str>,
    use_json: bool,
) -> io::Result<()> {
    let mut tickets = repo.ready(status, kind);
    if scope.is_some() {
        let owns = queue_filter(repo, scope, observe()?.as_ref())?;
        tickets.retain(|ticket| owns(&ticket.id));
    }
    if use_json {
        return json(&tickets);
    }
    let mut out = io::stdout().lock();
    if tickets.is_empty() {
        return writeln!(out, "No cards in Ready.");
    }
    for ticket in tickets {
        summary(&mut out, ticket, "")?;
    }
    Ok(())
}

pub(crate) fn tickets(
    repo: &Repository,
    status: Option<&str>,
    kind: Option<&str>,
    scope: Option<&str>,
    list: List,
    use_json: bool,
) -> io::Result<()> {
    if repo.board_active() && matches!(list, List::Ready) {
        return board_ready(repo, status, kind, scope, use_json);
    }
    let mut snapshot = if matches!(list, List::All) {
        None
    } else {
        observe()?
    };
    if let Some(observed) = &mut snapshot {
        observed.observe_repo(repo);
    }
    let ids = snapshot
        .as_ref()
        .map(docket_core::herdr::Snapshot::building_ids);
    let live = ids.as_ref();
    let mut tickets = match list {
        List::Unmarked => repo
            .waiting_go(live)
            .into_iter()
            .filter(|ticket| {
                status.is_none_or(|s| s == ticket.status().as_str())
                    && kind.is_none_or(|k| k == ticket.ticket_type.as_str())
            })
            .collect(),
        List::Go { .. } => repo.ready_go_with_live(
            status,
            kind,
            Some(live.unwrap_or(&std::collections::BTreeSet::new())),
        ),
        List::Ready => repo.ready_with_live(status, kind, live),
        List::All => repo.list(status, kind),
    };
    if matches!(list, List::Go { unclaimed: false }) {
        include_paused(repo, status, kind, &mut tickets);
    }
    let omitted = if matches!(list, List::Ready) {
        tickets.retain(|ticket| repo.pause_for(&ticket.id).is_none());
        omit_designs(repo, &mut tickets)?
    } else {
        Vec::new()
    };
    let facts = if matches!(list, List::Go { .. }) {
        Facts::queue(repo, snapshot.as_ref())?
    } else {
        Facts::default()
    };
    if scope.is_some() {
        let owns = queue_filter(repo, scope, snapshot.as_ref())?;
        tickets.retain(|ticket| owns(&ticket.id));
    }
    if matches!(list, List::Go { .. }) && live.is_none() {
        tickets.retain(|ticket| facts.available_offline(repo, ticket));
    }
    if matches!(list, List::Go { unclaimed: true }) {
        // A granted ticket is unclaimed work whose slot is reserved: start it.
        tickets.retain(|ticket| {
            repo.pause_for(&ticket.id).is_none()
                && matches!(
                    facts.pickup(ticket),
                    docket_core::pickup::Pickup::Unclaimed | docket_core::pickup::Pickup::Granted
                )
        });
    }
    if use_json {
        if matches!(list, List::All) {
            return json(&tickets);
        }
        return json(
            &tickets
                .iter()
                .map(|ticket| Ready {
                    ticket,
                    stale_claim: repo.pause_for(&ticket.id).is_none()
                        && docket_core::graph::stale_claim(ticket, live)
                        && facts.owner_wait(repo, ticket, live).is_none()
                        && facts.recheck_hold(ticket).is_none()
                        && !repo.unreadable_hold(&ticket.id),
                    pickup: matches!(list, List::Go { .. }).then(|| facts.pickup(ticket)),
                    why: facts.why(ticket),
                    held_by: facts.collision_hold(ticket),
                    hold: facts.holds.get(&ticket.id),
                    pause: repo.pause_for(&ticket.id),
                    unreadable_hold: repo.unreadable_hold(&ticket.id),
                    pulls_checked: matches!(list, List::Go { .. })
                        .then_some(facts.reviews.is_some()),
                    send_back: SendBack::for_ticket(&facts.questions, &ticket.id),
                })
                .collect::<Vec<_>>(),
        );
    }
    let mut out = io::stdout().lock();
    if tickets.is_empty() && omitted.is_empty() {
        return nothing(&mut out, repo, status, kind, list, live);
    }
    for ticket in tickets {
        write_ticket_status(&mut out, repo, &facts, ticket, live)?;
    }
    for line in omitted {
        writeln!(out, "{line}")?;
    }
    Ok(())
}
fn branch(out: &mut impl Write, tree: &Tree<'_>, indent: &str) -> io::Result<()> {
    summary(out, tree.ticket, indent)?;
    for edge in tree.ticket.foreign_blockers.values() {
        writeln!(out, "{indent}  Blocked by: {}", edge.label)?;
    }
    for child in &tree.children {
        branch(out, child, &format!("{indent}  "))?;
    }
    Ok(())
}
pub(crate) fn tree(tree: &Tree<'_>, use_json: bool) -> io::Result<()> {
    if use_json {
        return json(tree);
    }
    branch(&mut io::stdout().lock(), tree, "")
}
pub(crate) fn trees(trees: &[Tree<'_>], use_json: bool) -> io::Result<()> {
    if use_json {
        return json(&trees);
    }
    let mut out = io::stdout().lock();
    if trees.is_empty() {
        return writeln!(out, "No root tickets.");
    }
    for tree in trees {
        branch(&mut out, tree, "")?;
    }
    Ok(())
}
pub(crate) fn graph(graph: &docket_core::graph::Graph<'_>, use_json: bool) -> io::Result<()> {
    if use_json {
        return json(graph);
    }
    let mut out = io::stdout().lock();
    for epic in &graph.epics {
        writeln!(out, "{}  {}", epic.id, epic.title)?;
        for node in &epic.nodes {
            writeln!(
                out,
                "  {}:{}  {}  [{:?}] {}",
                node.layer, node.row, node.ticket.id, node.state, node.ticket.title
            )?;
        }
        for edge in &epic.edges {
            writeln!(out, "  {} -> {}", edge.from, edge.to)?;
        }
    }
    Ok(())
}
pub(crate) fn repair(
    command: &str,
    problem: &docket_core::work_approval::Incomplete,
    out: &mut impl Write,
) -> io::Result<()> {
    let id = &problem.id;
    let gaps = problem.diagnostics();
    if command == "new" {
        if problem.visual_line_error().is_some() {
            writeln!(out, "docket new: nothing saved. {id}: {gaps}")?;
        } else {
            writeln!(out, "docket new: nothing saved. {gaps}")?;
        }
        writeln!(
            out,
            "Retry the same command with --body containing these headings in order."
        )?;
    } else {
        writeln!(out, "docket {command} {id}: nothing saved. {gaps}")?;
        writeln!(
            out,
            "Read docket show {id}. Preserve Notes and existing labels. Both options replace their contents."
        )?;
        if command == "update" {
            writeln!(
                out,
                "Retry docket update {id} with the corrected --body and all intended options."
            )?;
        } else {
            writeln!(
                out,
                "Repair with docket update {id} --body TEXT [--labels NAMES], then retry the original action."
            )?;
        }
    }
    writeln!(
        out,
        "For Yes, include design in --labels. For No or Specified, the ticket must not be marked design.\nAfter Specified, quote the owner's words on the next lines, each starting with > and a space."
    )?;
    writeln!(
        out,
        "Put your answer below each heading. Replace the prompts, not the headings."
    )?;
    for (heading, prompt) in problem.required_parts() {
        writeln!(out, "{heading}\n{prompt}")?;
    }
    Ok(())
}

pub(crate) fn error(error: &impl std::fmt::Display) -> io::Result<()> {
    writeln!(io::stderr().lock(), "error: {error}")
}

/// The one warning line when the running window is older than this CLI; `None`
/// when they match, the window is newer, or either side's ordering is unknown.
#[must_use]
pub(crate) fn revision_warning_line(
    window: (Option<&str>, Option<u64>),
    cli: (&str, Option<u64>),
) -> Option<String> {
    if docket_wire::relation(window, cli) != docket_wire::Relation::CliNewer {
        return None;
    }
    Some(format!(
        "warning: the running docket window is older than this CLI (window {}, CLI {}): relaunch the window",
        window.0.map_or("unknown", docket_wire::short_sha),
        docket_wire::short_sha(cli.0)
    ))
}

/// Prints the revision warning, if any, to stderr. It never changes the exit
/// code or stdout.
pub(crate) fn revision_warning() {
    let Ok(Some(window)) = super::ui::probe_state() else {
        return;
    };
    let Some(cli_sha) = docket_wire::SOURCE_SHA else {
        return;
    };
    let receipt = match docket_platform::data_dir() {
        Ok(dir) => docket_wire::read_install_receipt(&dir.join("install-receipt.json")),
        Err(_) => None,
    };
    let cli_generation =
        receipt.and_then(|receipt| (receipt.source_sha == cli_sha).then_some(receipt.generation));
    if let Some(line) = revision_warning_line(
        (window.source_sha.as_deref(), window.generation),
        (cli_sha, cli_generation),
    ) {
        drop(writeln!(io::stderr().lock(), "{line}"));
    }
}

#[cfg(test)]
mod revision_warning_tests {
    use super::revision_warning_line;

    const OLD: &str = "1111111111111111111111111111111111111111";
    const NEW: &str = "2222222222222222222222222222222222222222";

    #[test]
    fn warns_once_only_when_the_window_is_older() {
        let line = revision_warning_line((Some(OLD), Some(1)), (NEW, Some(2))).expect("warning");
        assert_eq!(
            line,
            "warning: the running docket window is older than this CLI (window 1111111, CLI 2222222): relaunch the window"
        );
        assert!(!line.contains('\n'));
    }

    #[test]
    fn stays_quiet_when_matching_newer_or_unknown() {
        assert_eq!(
            revision_warning_line((Some(NEW), Some(2)), (NEW, Some(2))),
            None
        );
        assert_eq!(
            revision_warning_line((Some(OLD), Some(3)), (NEW, Some(2))),
            None
        );
        assert_eq!(
            revision_warning_line((Some(OLD), None), (NEW, Some(2))),
            None
        );
        assert_eq!(revision_warning_line((None, Some(1)), (NEW, Some(2))), None);
    }
}
