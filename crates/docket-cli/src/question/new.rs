use super::herdr::asker;
use super::{CliError, Questions, display, usage};
use docket_core::question::{Draft, Kind};
use std::io::{self, Write};

fn requests_pull_approval(title: Option<&str>, ask: Option<&str>, evidence: &[String]) -> bool {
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
    while let [key, value, rest @ ..] = args {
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
                serde_json::from_str(value).map_err(io::Error::other)?,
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
        return Err(usage(super::PULL_REFUSAL).into());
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
    if let Some(ticket) = &draft.ticket
        && draft.kind != Kind::Review
    {
        let questions = store.list()?;
        if docket_core::question::review::waiting_review(&questions, ticket).is_some() {
            return Err(usage(&format!(
                "nothing saved. {ticket} has results waiting for the owner's review.\nQuestions about research results wait until the owner accepts them. The review\nitself is the owner's question; do not ask a second one."
            ))
            .into());
        }
    }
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
    let question = match (draft.kind, design_options, supersedes) {
        (Kind::Design, Some(mapping), previous) => store.create_design(draft, mapping, previous)?,
        (Kind::Design, None, _) => return Err(usage("missing --design-options").into()),
        (_, None, None) => store.create(draft)?,
        _ => return Err(usage("--design-options and --supersedes require --kind design").into()),
    };
    display(&question, json)
}
