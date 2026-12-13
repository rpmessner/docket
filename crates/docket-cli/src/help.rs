use crate::catalog::{COMMANDS, Command, Job};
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
    let hint = cmd.map_or_else(
        || "docket help".into(),
        |c| format!("docket {} --help", c.path),
    );
    crate::usage(&format!("{problem}\n{}\nTry: {hint}", usage(cmd)))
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
        return Err(error(
            parent,
            &format!(
                "unknown command '{word}'. Did you mean 'docket {}'?",
                cmd.path
            ),
        ));
    }
    Err(error(parent, &format!("unexpected '{word}'")))
}

fn entry(out: &mut impl Write, c: &Command) -> io::Result<()> {
    writeln!(out, "  {:20} {}", c.path, c.purpose)
}

pub(super) fn root() -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "docket tracks tickets, dependencies and decisions in Markdown files.\n\n{}",
        usage(None)
    )?;
    for job in [
        Job::Read,
        Job::Write,
        Job::Documents,
        Job::Questions,
        Job::Window,
    ] {
        writeln!(out, "\n{job:?}")?;
        for c in COMMANDS.iter().filter(|c| c.job == job) {
            entry(&mut out, c)?;
        }
    }
    writeln!(
        out,
        "\nNew Git repo? Run docket init --prefix app, then docket new 'First task'.\nFor existing tickets, run docket ready, then docket show <id>.\nRun docket help <command> or docket <command> --help for examples.\nPipes get JSON except doc path (bare path). --json forces JSON.\nUse docket --version for the version. Agents: run docket --skill."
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
    for (flag, value, description) in c.flags {
        let label = format!("{flag} {value}");
        writeln!(out, "  {:23} {description}", label.trim_end())?;
    }
    if c.job == Job::Write {
        writeln!(
            out,
            "  --                      Treat remaining words as literal arguments."
        )?;
    }
    if matches!(c.job, Job::Write | Job::Read)
        && c.flags.iter().any(|(_, value, _)| !value.is_empty())
    {
        writeln!(out, "  Value options also accept --name=value.")?;
    }
    if c.job != Job::Window {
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
    use super::{COMMANDS, Job, lookup, page};
    #[test]
    fn every_parser_entry_has_help_examples_and_all_its_flags() {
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
                assert!(text.contains(&format!("  {flag} ")) && !description.is_empty());
            }
            assert!(text.contains("  --help "));
            if c.job != Job::Window {
                assert!(text.contains("  --json "));
            }
        }
    }
}
