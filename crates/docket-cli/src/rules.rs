//! `docket repo rules`: the answer of `docket_core::rules::answer` for one ticket, as data.
use crate::{CliError, output, pull, usage};
use docket_core::{
    Repository,
    pull::receipt::project_settings,
    rules::{self, Evidence, Fact, Stage, Ticket},
};
use serde::Serialize;
use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

#[derive(Serialize)]
struct Report<'a> {
    version: u8,
    project_type: Option<&'a str>,
    ticket: &'a str,
    /// Set with `--pull`.
    pull: Option<PullRead<'a>>,
    /// `None` when the project's rules cannot be read: the owner decides.
    answer: Option<rules::Answer>,
}

#[derive(Serialize)]
struct PullRead<'a> {
    url: &'a str,
    /// Why the pull request could not be read; every fact then counts as a match.
    unreadable: Option<docket_core::pull::receipt::Verdict>,
}

const fn unreadable() -> rules::Pull {
    rules::Pull {
        one_way: Fact::Unreadable,
        named_folders: Fact::Unreadable,
        new_dependency: Fact::Unreadable,
        size: Fact::Unreadable,
        gate: Evidence::Unreadable,
        review: Evidence::Unreadable,
    }
}

pub(super) fn run(args: &crate::args::Args<'_>) -> Result<ExitCode, CliError> {
    let root = Repository::discover(&env::current_dir()?)?;
    let repository = Repository::load(&root)?;
    let id = args
        .words
        .first()
        .copied()
        .ok_or_else(|| usage("missing ticket ID"))?;
    let ticket = repository
        .get(id)
        .ok_or_else(|| crate::refusal(crate::RefusalCode::NotFound, "ticket not found"))?;
    let ticket = Ticket::read(&repository, ticket);
    let url = args.options.get("--pull").copied();
    let (pull, pull_read) = match url {
        None => (None, None),
        Some(url) => match pull::rule_facts(url) {
            Ok(facts) => (
                Some(facts),
                Some(PullRead {
                    url,
                    unreadable: None,
                }),
            ),
            Err(reason) => (
                Some(unreadable()),
                Some(PullRead {
                    url,
                    unreadable: Some(reason),
                }),
            ),
        },
    };
    let settings = project_settings(&root);
    let answer = if let Some(store) = docket_core::settings::Store::following(&root) {
        followed_answer(&store, id, ticket, pull.as_ref())
    } else {
        settings
            .as_ref()
            .map(|(_, settings)| rules::answer(settings, ticket, pull.as_ref()))
    };
    let report = Report {
        version: 1,
        project_type: settings.as_ref().map(|(kind, _)| kind.as_str()),
        ticket: id,
        pull: pull_read,
        answer,
    };
    if args.json {
        output::json(&report).map_err(CliError::Stdout)?;
    } else {
        text(&report).map_err(CliError::Stdout)?;
    }
    Ok(ExitCode::SUCCESS)
}

fn followed_answer(
    store: &docket_core::settings::Store,
    id: &str,
    ticket: Ticket,
    pull: Option<&rules::Pull>,
) -> Option<rules::Answer> {
    use docket_core::settings::Effective;
    let (Effective::Current(values) | Effective::LastGood { values, .. }) =
        store.effective(jiff::Timestamp::now())?;
    let current = values.settings();
    let (Ok(copy), Ok(exceptions)) = (store.existing_copy(id), store.ticket_rules(id)) else {
        return None;
    };
    let baseline = copy.map_or(current, |copy| current.stricter(copy.values.settings()));
    Some(rules::answer_with_exceptions(
        &baseline,
        ticket,
        pull,
        exceptions.entries(),
    ))
}

const fn stage_name(stage: Stage) -> &'static str {
    match stage {
        Stage::Select => "select",
        Stage::Prepare => "prepare",
        Stage::Design => "design",
        Stage::Build => "build",
        Stage::Review => "review",
        Stage::TryIt => "try-it",
        Stage::Publish => "publish",
        Stage::MergeApproval => "merge-approval",
        Stage::Integrate => "integrate",
        Stage::Install => "install",
        Stage::CloseOut => "close-out",
    }
}

fn text(report: &Report<'_>) -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "Ticket {}, project type {}",
        report.ticket,
        report.project_type.unwrap_or("unknown")
    )?;
    if let Some(read) = &report.pull {
        match read.unreadable {
            None => writeln!(out, "Pull request {}", read.url)?,
            Some(reason) => writeln!(
                out,
                "Pull request {} could not be read ({reason:?}): every fact counts as a match",
                read.url
            )?,
        }
    }
    let Some(answer) = &report.answer else {
        return writeln!(
            out,
            "The project's rules cannot be read: the owner decides."
        );
    };
    writeln!(
        out,
        "Starts: {:?} ({})",
        answer.start, answer.start_why.value
    )?;
    for stage in &answer.stages {
        writeln!(
            out,
            "  {:<15} {:<8} {:?} {}",
            stage_name(stage.stage),
            if stage.applies { "applies" } else { "skipped" },
            stage.why.setting,
            stage.why.value
        )?;
    }
    let approval = &answer.approval;
    writeln!(
        out,
        "Owner's Approve: {}",
        if approval.owner_needed {
            "needed"
        } else {
            "not needed"
        }
    )?;
    for why in &approval.because {
        writeln!(
            out,
            "  because {:?} {} {:?}",
            why.setting, why.value, why.risks
        )?;
    }
    if let Some(allowance) = approval.without_owner {
        writeln!(out, "Merges without the owner on: {allowance:?}")?;
    }
    Ok(())
}
