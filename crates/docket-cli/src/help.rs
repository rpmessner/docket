use crate::catalog::{COMMANDS, Command, Job};
use docket_core::consumer_contract::RefusalCode;
use std::io::{self, Write};

pub(super) fn children(parent: &str) -> impl Iterator<Item = &'static Command> + '_ {
    COMMANDS
        .iter()
        .filter(move |cmd| cmd.path.rsplit_once(' ').map_or("", |(p, _)| p) == parent)
}

pub(super) fn usage(cmd: Option<&Command>) -> String {
    cmd.map_or_else(
        || "Usage: docket <command> [options]".into(),
        |c| {
            format!("Usage: docket {} {}", c.path, c.syntax)
                .trim_end()
                .to_owned()
        },
    )
}

pub(super) fn error(cmd: Option<&Command>, problem: &impl std::fmt::Display) -> io::Error {
    crate::usage(&diagnostic(cmd, problem))
}

pub(super) fn diagnostic(cmd: Option<&Command>, problem: &impl std::fmt::Display) -> String {
    let hint = cmd.map_or_else(
        || "docket help".into(),
        |c| format!("docket {} --help", c.path),
    );
    format!("{problem}\n{}\nTry: {hint}", usage(cmd))
}

// One row of edit distances. Command names are short, even for long input.
fn distance(word: &str, name: &str) -> usize {
    let mut row: Vec<_> = (0..=name.len()).collect();
    for ch in word.chars() {
        let mut left = 0_usize;
        let mut diagonal = 0_usize;
        for (cell, letter) in row
            .iter_mut()
            .zip(std::iter::once(None).chain(name.chars().map(Some)))
        {
            let next = if letter == Some(ch) {
                diagonal
            } else if letter.is_none() {
                cell.saturating_add(1)
            } else {
                diagonal.min(left).min(*cell).saturating_add(1)
            };
            diagonal = *cell;
            *cell = next;
            left = next;
        }
    }
    row.last().copied().unwrap_or_default()
}

pub(super) fn lookup(parent: Option<&Command>, word: &str) -> io::Result<&'static Command> {
    let path = parent.map_or("", |c| c.path);
    let name = |c: &Command| c.path.rsplit_once(' ').map_or(c.path, |(_, name)| name);
    if let Some(cmd) = children(path).find(|c| name(c) == word) {
        return Ok(cmd);
    }
    if let Some(cmd) = children(path).min_by_key(|c| distance(word, name(c))) {
        return Err(RefusalCode::UnknownCommand.error(
            io::ErrorKind::InvalidInput,
            diagnostic(
                parent,
                &format!(
                    "unknown command '{word}'. Did you mean 'docket {}'?",
                    cmd.path
                ),
            ),
        ));
    }
    Err(error(parent, &format!("unexpected '{word}'")))
}

fn entry(out: &mut impl Write, c: &Command) -> io::Result<()> {
    writeln!(out, "  {:20} {}", c.path, c.purpose)
}

pub(super) fn root() -> io::Result<()> {
    writeln!(
        io::stdout().lock(),
        "{}
Read tickets
  ready, ls, show       Find unblocked work, list tickets or read one ticket.
  ages, tree, graph     See idle time, ticket families or dependencies.
Change tickets
  new, update, note     Create a ticket, edit it or add a note.
  close, reopen         Close a ticket with a reason or reopen it.
  stage, dep, doc path  Set a stage, manage blockers or find a document path.
Questions and steps for the owner
  inbox, message        Open the Needs you inbox, or file or read a message.
  question, step        Ask for a decision or request an action.
  step create           Group instructions with --action, --run and --expect.
Approval
  go                    Give or remove approval as the owner.
  triage                Review idle work or park a ticket in Backlog.
  park, unpark          Pause this whole project or bring it back as the owner.
  pull                  Check pull request approvals and requests for fixes.
Builds and capacity
  branch, work-branch   Show the target branch or register it as the owner.
  instruction           Record or read build instructions, stops and abandon.
  capacity, build-limit Check available slots or set a limit as the owner.
  stalled, coordinator  Find stalled work or its coordinator.
  pause, resume         Stop or resume new builds without changing approval.
  hold, release         Record why work is waiting or lift a hold.
Setup
  init, repo            Run docket init --prefix app or add a repo locally.
  registry adopt        Copy Foreman's project registry without overwriting.
  check, ui             Validate tickets or use the Docket window.

Run docket help <command> for examples or docket help migration for repairs.
Run docket --skill for the agent guide or docket --version for the version.",
        usage(None)
    )
}

pub(super) fn migration(out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        "Migration and repair
Run these commands in the main checkout. Only the owner may use --owner.

Copy old records
  docket copy-records
    Copy questions and steps without replacing existing local records.
  docket go --migrate --owner
    Copy Go marks to the shared store and list ticket files to clean up.

Repair legacy tickets
  docket ready --unmarked
    List unmarked work except epics. Run docket check to include epics.
  docket park-unmarked
    Move all open tickets without Go to Backlog, including epics.
    Review and commit the ticket changes.

Remove stale Go marks
  docket check --clean-closed ID
    Coordinators only: once the ticket is closed in the main checkout,
    run there to remove only its stale Go mark.
  docket check --clean-go --owner
    Remove all marks for closed or missing tickets."
    )
}

fn migration_flag(path: &str, flag: &str) -> bool {
    matches!(
        (path, flag),
        ("go", "--migrate") | ("ready", "--unmarked") | ("check", "--clean-go" | "--owner")
    )
}

pub(super) fn page(c: &Command, out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "{}\n\n{}\n\n{}", c.purpose, usage(Some(c)), c.details)?;
    if c.job == Job::Window {
        writeln!(
            out,
            "\nAn open window may be the user's. The current repo does not select it.\nRun docket ui state first. Verify the PID and repo before capturing or\ndriving a window, and get permission if it isn't yours."
        )?;
    }
    for child in children(c.path) {
        entry(out, child)?;
    }
    writeln!(out, "\nOptions")?;
    let mut flags = c
        .flags
        .iter()
        .filter(|(flag, _, _)| !migration_flag(c.path, flag));
    for (flag, value, description) in flags.clone() {
        let label = format!("{flag} {value}");
        writeln!(out, "  {:23} {description}", label.trim_end())?;
    }
    if c.job == Job::Write {
        writeln!(
            out,
            "  --                      Treat remaining words as literal arguments."
        )?;
    }
    if matches!(c.job, Job::Write | Job::Read) && flags.any(|(_, value, _)| !value.is_empty()) {
        writeln!(out, "  Value options also accept --name=value.")?;
    }
    if !matches!(c.job, Job::Window | Job::Inbox) {
        writeln!(out, "  --json                  Force JSON output for data.")?;
    }
    writeln!(out, "  --help                  Show this page.\n\nExamples")?;
    for example in c.examples {
        writeln!(out, "  docket {example}")?;
    }
    let extra = if c.path == "question wait" {
        "; 124 timeout"
    } else {
        ""
    };
    writeln!(
        out,
        "\nOutput: {}\nExit: 0 success; 2 invalid arguments or failure{extra}.",
        c.output
    )
}

#[cfg(test)]
mod tests {
    use super::{COMMANDS, Job, lookup, migration, migration_flag, page};
    #[test]
    fn every_parser_entry_has_help_examples_and_all_its_flags() {
        let mut topic = Vec::new();
        migration(&mut topic).expect("render migration help");
        let repairs = String::from_utf8(topic).expect("text");
        for c in COMMANDS {
            let mut parent = None;
            for word in c.path.split_whitespace() {
                parent = Some(lookup(parent, word).expect("registered command"));
            }
            assert!(parent.is_some_and(|found| std::ptr::eq(found, c)));
            let mut bytes = Vec::new();
            page(c, &mut bytes).expect("render");
            let text = String::from_utf8(bytes).expect("text");
            assert!(!c.purpose.is_empty() && !c.details.is_empty() && !c.output.is_empty());
            assert!((2..=3).contains(&c.examples.len()));
            for example in c.examples {
                assert!(
                    text.contains(&format!("  docket {example}")) && example.starts_with(c.path)
                );
            }
            for (flag, _, description) in c.flags {
                assert_ne!(*description, "");
                if migration_flag(c.path, flag) {
                    assert!(
                        repairs
                            .lines()
                            .any(|line| line.starts_with(&format!("  docket {} ", c.path))
                                && line.split_whitespace().any(|word| word == *flag))
                    );
                } else {
                    assert!(text.contains(&format!("  {flag} ")));
                }
            }
            assert!(text.contains("  --help "));
            if !matches!(c.job, Job::Window | Job::Inbox) {
                assert!(text.contains("  --json "));
            }
        }
    }
}
