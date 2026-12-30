//! All terminal output is written through locked handles with propagated errors.
use std::io::{self, Write};

use docket_core::{Repository, Ticket, Tree};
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

fn board_ready(
    repo: &Repository,
    status: Option<&str>,
    kind: Option<&str>,
    scope: Option<&str>,
    use_json: bool,
) -> io::Result<()> {
    let mut tickets = repo.ready_cards(status, kind);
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
    if matches!(list, List::Ready) {
        return board_ready(repo, status, kind, scope, use_json);
    }
    let mut tickets = repo.list(status, kind);
    if scope.is_some() {
        let owns = queue_filter(repo, scope, observe()?.as_ref())?;
        tickets.retain(|ticket| owns(&ticket.id));
    }
    if use_json {
        return json(&tickets);
    }
    let mut out = io::stdout().lock();
    if tickets.is_empty() {
        let filters = [status, kind]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        return if filters.is_empty() {
            writeln!(out, "No tickets.")
        } else {
            writeln!(out, "No tickets match {filters}.")
        };
    }
    for ticket in tickets {
        summary(&mut out, ticket, "")?;
        if ticket.column() == docket_core::column::Column::Blocked
            && let Some(reason) = ticket
                .column_move()
                .and_then(docket_core::column::Move::public_reason)
        {
            writeln!(out, "  {reason}")?;
        }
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
