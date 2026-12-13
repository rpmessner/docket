use super::herdr::asker;
use super::{CliError, Questions, display, usage};
use docket_core::question::{Draft, Kind};
use std::io::{self, Write};
fn once<T>(slot: &mut Option<T>, value: T) -> io::Result<()> {
    if slot.replace(value).is_some() {
        return Err(usage("duplicate question option"));
    }
    Ok(())
}
pub(super) fn run(store: &Questions, mut args: &[String], json: bool) -> Result<(), CliError> {
    let (mut ticket, mut title, mut kind, mut ask, mut recommendation) =
        (None, None, None, None, None);
    let mut pull = None;
    let mut options = Vec::new();
    let mut evidence = Vec::new();
    while let [key, value, rest @ ..] = args {
        if value.trim().is_empty() {
            return Err(usage("expected a nonempty question value").into());
        }
        match key.as_str() {
            "--pull" => once(&mut pull, value.clone())?,
            "--ticket" => once(&mut ticket, value.clone())?,
            "--title" => once(&mut title, value.clone())?,
            "--ask" => once(&mut ask, value.clone())?,
            "--kind" => once(
                &mut kind,
                match value.as_str() {
                    "confirm" => Kind::Confirm,
                    "choice" => Kind::Choice,
                    "multi" => Kind::Multi,
                    "text" => Kind::Text,
                    _ => return Err(usage("expected confirm, choice, multi or text").into()),
                },
            )?,
            "--option" => options.push(value.clone()),
            "--recommendation" | "--recommend" => once(&mut recommendation, value.clone())?,
            "--evidence" => evidence.push(value.clone()),
            _ => return Err(usage("unknown question new option").into()),
        }
        args = rest;
    }
    if !args.is_empty() {
        return Err(usage("missing question new value").into());
    }
    if ticket.is_some() == pull.is_some() {
        return Err(usage("provide exactly one of --ticket or --pull").into());
    }
    if let Some(url) = &pull
        && (kind != Some(Kind::Confirm) || docket_core::question::pull_identity(url).is_none())
    {
        return Err(usage(
            "--pull requires --kind confirm and https://github.com/OWNER/REPO/pull/NUMBER",
        )
        .into());
    }
    let draft = Draft {
        ticket,
        pull,
        title: title.ok_or_else(|| usage("missing --title"))?,
        kind: kind.ok_or_else(|| usage("missing --kind"))?,
        ask: ask.ok_or_else(|| usage("missing --ask"))?,
        asked_by: asker(),
        options,
        evidence,
        recommendation,
    };
    if draft.pull.is_none() && draft.evidence.is_empty() {
        writeln!(
            io::stderr().lock(),
            "warning: missing evidence (--evidence)"
        )?;
    }
    if draft.recommendation.is_none() {
        writeln!(
            io::stderr().lock(),
            "warning: missing recommendation (--recommendation)"
        )?;
    }
    display(&store.create(draft)?, json)?;
    Ok(())
}
