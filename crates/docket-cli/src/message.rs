use crate::{Args, CliError, output, usage};
use docket_core::{
    Repository,
    message::{Draft, Message, Messages},
};
use std::{
    env, fs,
    io::{self, Write},
};
fn draft(args: &Args<'_>) -> io::Result<Draft> {
    let option = |k: &str| args.options.get(k).copied();
    let body = match (option("--body"), option("--body-file")) {
        (Some(text), None) => text.to_owned(),
        (None, Some("-")) => io::read_to_string(io::stdin().lock())?,
        (None, Some(path)) => fs::read_to_string(path)?,
        _ => return Err(usage("supply exactly one of --body or --body-file")),
    };
    Ok(Draft {
        body,
        title: option("--title")
            .ok_or_else(|| usage("missing --title"))?
            .into(),
        author: option("--from")
            .ok_or_else(|| usage("missing --from"))?
            .into(),
        ticket: option("--ticket").map(str::to_owned),
        asked: option("--asked").map(str::to_owned),
        evidence: args.step_evidence.clone(),
    })
}
fn display(row: &Message, full: bool) -> io::Result<()> {
    let mut out = io::stdout().lock();
    let text = &row.content;
    writeln!(
        out,
        "{} {:?} {} {}: {}",
        row.id, row.state, row.created, text.author, text.title
    )?;
    if full {
        if let Some(id) = &text.ticket {
            writeln!(out, "{id}")?;
        }
        if let Some(q) = &text.asked {
            writeln!(out, "You asked: {q}")?;
        }
        writeln!(out, "{}", text.body)?;
        for item in &text.evidence {
            writeln!(out, "Evidence: {item}")?;
        }
    }
    Ok(())
}
pub(super) fn run(args: &Args<'_>) -> Result<(), CliError> {
    let store = Messages::open(&Repository::discover(&env::current_dir()?)?)?;
    let row = match (args.cmd.path, args.words.as_slice()) {
        ("message new", []) => store.file(draft(args)?)?,
        ("message ls", []) | ("message show", [_]) => {
            let mail = store.list()?;
            if !mail.errors.is_empty() {
                return Err(usage(&mail.errors.join("\n")).into());
            }
            let Some(id) = args.words.first() else {
                return if args.json {
                    output::json(&mail.rows)
                } else {
                    mail.rows.iter().try_for_each(|r| display(r, false))
                }
                .map_err(CliError::Stdout);
            };
            mail.rows
                .into_iter()
                .find(|r| r.id == *id)
                .ok_or_else(|| usage("unknown message"))?
        }
        _ => return Err(usage("wrong number of arguments").into()),
    };
    if args.json {
        output::json(&row)
    } else {
        display(&row, true)
    }
    .map_err(CliError::Stdout)
}
