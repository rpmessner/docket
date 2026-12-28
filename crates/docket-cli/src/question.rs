mod answer;
mod evidence;
use docket_core::{coordinator::Route, question::delivery as herdr};
mod ls;
mod new;
pub(super) use new::requests_pull_approval;
pub(super) const PULL_REFUSAL: &str = "Pull requests are approved on the Pull requests tab. If the repo isn't listed, name the pull request to the owner in chat or ask for the repo to be added; do not file a question.";
mod reopen;
mod report;
mod show;
mod wait;
mod withdraw;

use crate::{CliError, output, usage};
use docket_core::question::{Action, Question, Questions};
use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

pub(super) fn run(path: &str, tail: &[String], json: bool) -> Result<ExitCode, CliError> {
    let store = Questions::open(&env::current_dir()?)?;
    match path.strip_prefix("question ").unwrap_or(path) {
        "new" => new::run(&store, tail, json)?,
        "ls" => ls::run(&store, tail, json)?,
        "show" => show::run(&store, tail, json)?,
        "answer" => answer::run(&store, tail, json)?,
        "evidence" => evidence::run(&store, tail, json)?,
        "reopen" => reopen::run(&store, tail, json)?,
        "withdraw" => withdraw::run(&store, tail, json)?,
        "wait" => return wait::run(&store, tail, json),
        "review report" => report::run(&store, tail, json)?,
        _ => return Err(usage("unknown question command").into()),
    }
    Ok(ExitCode::SUCCESS)
}
fn change(
    store: &Questions,
    id: &str,
    action: Action,
    role: Option<docket_core::Role>,
    json: bool,
) -> Result<(), CliError> {
    report_change(store, store.change(id, action, role)?, json)
}
fn report_change(
    store: &Questions,
    result: docket_core::question::Change,
    json: bool,
) -> Result<(), CliError> {
    let id = &result.question.header.id;
    if let Some(message) = result.notification {
        let route = docket_core::coordinator::Config::read()
            .map(|config| config.resolve(store.root(), &docket_core::herdr::snapshot()));
        let header = &result.question.header;
        let (target, delivery) = match &route {
            Ok(route) => herdr::answer(
                header.asked_by.as_ref(),
                Some(route),
                id,
                header.status,
                &message,
            ),
            Err(_) => (
                "coordinator".into(),
                Err("Cannot read coordinator config".into()),
            ),
        };
        if let Err(reason) = &delivery {
            if matches!(route, Ok(Route::NotConfigured)) {
                writeln!(io::stderr().lock(), "{reason}")?;
            } else {
                writeln!(
                    io::stderr().lock(),
                    "warning: saved but not delivered to {target}: {reason}"
                )?;
            }
        }
        if json {
            #[derive(serde::Serialize)]
            struct Receipt<'a> {
                #[serde(flatten)]
                question: JsonQuestion<'a>,
                delivered: bool,
            }
            return output::json(&Receipt {
                question: json_question(&result.question),
                delivered: delivery.is_ok(),
            })
            .map_err(CliError::Stdout);
        }
    }
    display(&result.question, json)
}
fn summary(out: &mut impl Write, q: &Question) -> io::Result<()> {
    let h = &q.header;
    writeln!(
        out,
        "{}  [{}] {}  ({})",
        h.id,
        h.status.as_str(),
        h.title,
        h.ticket
            .as_ref()
            .or(h.pull.as_ref())
            .ok_or_else(|| usage("missing question subject"))?
    )
}
fn response(action: &Action) -> String {
    match action {
        Action::Accept => "accepted".into(),
        Action::Write(text) => text.clone(),
        Action::Pick(items) => items.join(", "),
        Action::SetAside => "set aside".into(),
        Action::RequestEvidence => "requested evidence".into(),
        Action::AddEvidence(items) => format!("added evidence: {}", items.join(", ")),
        Action::Reopen => "reopened".into(),
        Action::Withdraw => "withdrawn".into(),
        Action::Review(verdict) => verdict_text(verdict),
    }
}
// The build reads a send-back here: each comment names its note and section.
fn verdict_text(v: &docket_core::question::review::Verdict) -> String {
    use docket_core::question::review::Decision;
    let head = match (v.decision, v.next) {
        (Decision::SendBack, _) => format!("sent back with {} comment(s)", v.comments.len()),
        (Decision::Accept, Some(next)) => format!("accepted · {}", next.name()),
        (Decision::Accept, None) => "accepted".into(),
    };
    let lines = v.comments.iter().map(|c| {
        let at = if c.section.is_empty() {
            c.note.clone()
        } else {
            format!("{} § {}", c.note, c.section)
        };
        format!("\n    - {at}: {}", c.text.replace('\n', "\n      "))
    });
    std::iter::once(head).chain(lines).collect()
}
fn display(q: &Question, json: bool) -> Result<(), CliError> {
    render(q, json).map_err(CliError::Stdout)
}
// Files omit the unused subject. CLI readers always get both keys.
#[derive(serde::Serialize)]
#[serde(untagged)]
enum JsonQuestion<'a> {
    Ticket {
        #[serde(flatten)]
        question: &'a Question,
        pull: (),
    },
    Pull {
        #[serde(flatten)]
        question: &'a Question,
        ticket: (),
    },
}
fn json_question(question: &Question) -> JsonQuestion<'_> {
    if question.header.pull.is_some() {
        JsonQuestion::Pull {
            question,
            ticket: (),
        }
    } else {
        JsonQuestion::Ticket { question, pull: () }
    }
}
/// A filing: `reused` says the open record already covered the ask.
fn display_filed(q: &Question, json: bool, reused: bool) -> Result<(), CliError> {
    if json {
        return output::json_filed(&json_question(q), reused).map_err(CliError::Stdout);
    }
    if reused {
        output::reuse_note(&q.header.id).map_err(CliError::Stdout)?;
    }
    render(q, false).map_err(CliError::Stdout)
}
fn render(q: &Question, json: bool) -> io::Result<()> {
    if json {
        return output::json(&json_question(q));
    }
    let mut out = io::stdout().lock();
    summary(&mut out, q)?;
    let h = &q.header;
    writeln!(out, "{:?} · {}\n\n{}", h.kind, h.created, q.ask)?;
    if let Some(asker) = &h.asked_by {
        writeln!(
            out,
            "Asked by: {} ({})",
            asker.name.as_deref().unwrap_or("unnamed"),
            asker.address
        )?;
    }
    if !h.options.is_empty() {
        writeln!(out, "Options: {}", h.options.join(", "))?;
    }
    if let Some(rec) = &h.recommendation {
        writeln!(out, "Recommendation: {rec}")?;
    }
    for item in &q.evidence {
        writeln!(out, "Evidence: {item}")?;
    }
    for entry in &q.history {
        let label = match entry.action {
            Action::Write(_) => "wrote: ",
            Action::Pick(_) => "picked: ",
            Action::Accept
            | Action::SetAside
            | Action::RequestEvidence
            | Action::AddEvidence(_)
            | Action::Reopen
            | Action::Withdraw
            | Action::Review(_) => "",
        };
        writeln!(out, "{}  {label}{}", entry.at, response(&entry.action))?;
    }
    Ok(())
}
