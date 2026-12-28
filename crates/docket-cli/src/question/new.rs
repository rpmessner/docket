use super::herdr::asker;
use super::{CliError, Questions, display_filed, output, usage};
use docket_core::{
    ask::{Outcome, Scope},
    question::{Draft, Kind},
};
use std::io::{self, Write};

pub(crate) fn requests_pull_approval(
    title: Option<&str>,
    ask: Option<&str>,
    evidence: &[String],
) -> bool {
    let wording = title.into_iter().chain(ask);
    wording.clone().any(crate::pull::wording::approval_verb)
        && wording
            .chain(evidence.iter().map(String::as_str))
            .any(docket_core::forge::contains_pull_url)
}

fn once<T>(slot: &mut Option<T>, value: T) -> io::Result<()> {
    if slot.replace(value).is_some() {
        return Err(usage("duplicate question option"));
    }
    Ok(())
}
pub(super) fn run(store: &Questions, mut args: &[String], json: bool) -> Result<(), CliError> {
    let (mut ticket, mut title, mut kind, mut ask, mut recommendation) =
        (None, None, None, None, None);
    let (mut design_options, mut supersedes) = (None, None);
    let mut options = Vec::new();
    let mut evidence = Vec::new();
    let mut one_ask = false;
    while let [first, rest @ ..] = args {
        if first == "--one-ask" {
            one_ask = true;
            args = rest;
            continue;
        }
        let [key, value, rest @ ..] = args else {
            break;
        };
        if value.trim().is_empty() {
            return Err(usage("expected a nonempty question value").into());
        }
        match key.as_str() {
            "--ticket" => once(&mut ticket, value.clone())?,
            "--title" => once(&mut title, value.clone())?,
            "--ask" => once(&mut ask, value.clone())?,
            "--kind" => once(
                &mut kind,
                match value.as_str() {
                    "confirm" => Kind::Confirm,
                    "choice" => Kind::Choice,
                    "design" => Kind::Design,
                    "multi" => Kind::Multi,
                    "text" => Kind::Text,
                    _ => {
                        return Err(usage("expected confirm, choice, design, multi or text").into());
                    }
                },
            )?,
            "--option" => options.push(value.clone()),
            "--design-options" => once(
                &mut design_options,
                serde_json::from_str(value).map_err(|error| usage(&error.to_string()))?,
            )?,
            "--supersedes" => once(&mut supersedes, value.clone())?,
            "--recommendation" | "--recommend" => once(&mut recommendation, value.clone())?,
            "--evidence" => evidence.push(value.clone()),
            _ => return Err(usage("unknown question new option").into()),
        }
        args = rest;
    }
    if !args.is_empty() {
        return Err(usage("missing question new value").into());
    }
    if requests_pull_approval(title.as_deref(), ask.as_deref(), &evidence) {
        return Err(crate::refusal(crate::RefusalCode::NotAllowed, super::PULL_REFUSAL).into());
    }
    let draft = Draft {
        ticket: Some(ticket.ok_or_else(|| usage("missing --ticket"))?),
        pull: None,
        title: title.ok_or_else(|| usage("missing --title"))?,
        kind: kind.ok_or_else(|| usage("missing --kind"))?,
        ask: ask.ok_or_else(|| usage("missing --ask"))?,
        asked_by: asker(),
        options,
        evidence,
        recommendation,
    };
    if draft.evidence.is_empty() {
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
    let design = match (draft.kind, design_options, supersedes) {
        (Kind::Design, Some(mapping), previous) => Some((mapping, previous)),
        (Kind::Design, None, _) => return Err(usage("missing --design-options").into()),
        (_, None, None) => None,
        _ => return Err(usage("--design-options and --supersedes require --kind design").into()),
    };
    let ticket = draft.ticket.clone().unwrap_or_default();
    let lookup = || crate::stalled::open_review(&ticket);
    let scope = if one_ask {
        Scope::One(&lookup)
    } else {
        Scope::Many
    };
    match store.file_or_reuse(draft, design, scope)? {
        Outcome::Filed(q) => display_filed(&q, json, false),
        Outcome::Reused(q) => display_filed(&q, json, true),
        Outcome::Pull(url) => output::pull_is_the_ask(&url, json).map_err(CliError::Stdout),
        Outcome::Conflict { kind, id } => Err(output::one_ask_conflict(&ticket, kind, &id)),
        Outcome::Refused(reason) => Err(output::one_ask_refused(&reason)),
    }
}
