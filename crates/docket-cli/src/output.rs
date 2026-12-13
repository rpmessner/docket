//! All terminal output is written through locked handles with propagated errors.
use std::io::{self, Write};

use docket_core::{Repository, Ticket, TicketType, Tree};
use serde::Serialize;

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
    if report.valid {
        writeln!(io::stdout().lock(), "tickets valid").map_err(crate::CliError::Stdout)?;
    }
    Ok(())
}
pub(crate) fn json(value: &impl Serialize) -> io::Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, value)?;
    writeln!(out)
}
fn summary(out: &mut impl Write, ticket: &Ticket, indent: &str) -> io::Result<()> {
    writeln!(
        out,
        "{indent}{}  [{} P{}] {}",
        ticket.id,
        ticket.status.as_str(),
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
    if let Some(mark) = &ticket.go {
        writeln!(out, "Go: Owner at {}", mark.at)?;
    }
    if let Some(stage) = &ticket.stage {
        writeln!(out, "Stage: {stage}")?;
    }
    if let Some(parent) = &ticket.parent {
        writeln!(out, "Parent: {parent}")?;
    }
    if !ticket.blocked_by.is_empty() {
        writeln!(out, "Blocked by: {}", ticket.blocked_by.join(", "))?;
    }
    writeln!(out, "\n{}", ticket.body)
}
#[derive(Clone, Copy)]
pub(crate) enum List {
    All,
    Ready,
    Go,
}
pub(crate) fn tickets(
    repo: &Repository,
    status: Option<&str>,
    kind: Option<&str>,
    list: List,
    use_json: bool,
) -> io::Result<()> {
    let tickets = match list {
        List::Go => repo.ready_go(status, kind),
        List::Ready => repo.ready(status, kind),
        List::All => repo.list(status, kind),
    };
    if use_json {
        return json(&tickets);
    }
    let mut out = io::stdout().lock();
    if tickets.is_empty() {
        let filters = [
            status.map(|s| format!("status={s}")),
            kind.map(|k| format!("type={k}")),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
        if matches!(list, List::Go) {
            return writeln!(out, "No matching approved work is ready.");
        }
        if matches!(list, List::Ready) {
            // Count by type, independent of the status filter. An open epic is
            // a container, not blocked work. Reuse the core eligibility rule.
            let open = repo
                .list(Some("open"), kind)
                .into_iter()
                .filter(|t| t.ticket_type != TicketType::Epic)
                .count();
            let blocked = open.saturating_sub(repo.ready(None, kind).len());
            let active = repo.list(Some("in_progress"), kind).len();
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
        return writeln!(out, "No tickets match {filters}.");
    }
    for ticket in tickets {
        summary(&mut out, ticket, "")?;
    }
    Ok(())
}
fn branch(out: &mut impl Write, tree: &Tree<'_>, indent: &str) -> io::Result<()> {
    summary(out, tree.ticket, indent)?;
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
pub(crate) fn error(error: &impl std::fmt::Display) -> io::Result<()> {
    writeln!(io::stderr().lock(), "error: {error}")
}
