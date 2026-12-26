use crate::{Args, CliError, output, usage};
use docket_core::{
    Role,
    ask::{Outcome, Reuse, Scope},
    steps::{Action, Context, Details, Extras, Instruction, OwnerStep, State, Steps},
};
use std::{
    env,
    io::{self, Write},
};
fn extras(args: &Args<'_>) -> io::Result<Extras> {
    let mut details = Details {
        report: args.options.get("--report").map(|s| (*s).to_owned()),
        machine: args.options.get("--machine").map(|s| (*s).to_owned()),
        ..Details::default()
    };
    for &(key, value) in &args.step_fields {
        let n = details.actions.len();
        match key {
            "--action" => details.actions.push(Instruction {
                action: value.into(),
                ..Instruction::default()
            }),
            "--run" | "--expect" => {
                let action=details.actions.last_mut().ok_or_else(||usage(&format!("{key} needs a preceding --action TEXT. Use --action TEXT [--run COMMAND] --expect RESULT.")))?;
                if key == "--run" && action.run.is_none() {
                    action.run = Some(value.into());
                } else if key == "--expect" && action.expect.is_empty() && !value.trim().is_empty()
                {
                    action.expect = value.into();
                } else {
                    return Err(usage(&format!(
                        "Action {n}: supply one nonempty {key} value. Start another --action for the next instruction."
                    )));
                }
            }
            _ => {
                let context = details
                    .actions
                    .last_mut()
                    .map_or(&mut details.context, |a| &mut a.context);
                match key {
                    "--note" => context.notes.push(value.into()),
                    "--warning" => context.warnings.push(value.into()),
                    "--image" => context.images.push(value.into()),
                    _ => return Err(usage("unknown step field")),
                }
            }
        }
    }
    Ok(Extras {
        evidence: args.step_evidence.clone(),
        details: Some(details),
    })
}
/// A step that copies or runs something names the machine that does it.
fn require_machine(copy: Option<&str>, extras: &Extras) -> io::Result<()> {
    let details = extras.details.as_ref();
    let runs = details.is_some_and(|d| d.actions.iter().any(|a| a.run.is_some()));
    let named = details
        .and_then(|d| d.machine.as_deref())
        .is_some_and(|m| !m.trim().is_empty());
    if (copy.is_some() || runs) && !named {
        return Err(usage(
            "for --copy or --run add --machine <name>, for example --machine work_mac",
        ));
    }
    Ok(())
}
fn show_context(out: &mut impl Write, context: &Context) -> io::Result<()> {
    for (name, values) in [
        ("Note", &context.notes),
        ("Warning", &context.warnings),
        ("Image", &context.images),
    ] {
        for value in values {
            writeln!(out, "{name}: {value}")?;
        }
    }
    Ok(())
}
fn show(row: &OwnerStep) -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "{} [{:?}] {} · {} · {}",
        row.id,
        row.state,
        row.ticket.as_deref().unwrap_or(&row.repo),
        row.asked_by,
        row.created
    )?;
    writeln!(out, "{}\nThen: {}", row.instruction, row.then)?;
    if let Some(details) = &row.details {
        if let Some(name) = &details.machine {
            writeln!(out, "On: {name}")?;
        }
        show_context(&mut out, &details.context)?;
        for (n, a) in (1..).zip(&details.actions) {
            writeln!(out, "{n}. {}", a.action)?;
            show_context(&mut out, &a.context)?;
            if let Some(cmd) = &a.run {
                writeln!(out, "Run: {cmd}")?;
            }
            writeln!(out, "Expect: {}", a.expect)?;
        }
        if let Some(report) = &details.report {
            writeln!(out, "Report: {report}")?;
        }
    }
    if let Some(text) = &row.copy {
        writeln!(out, "Copy: {text}")?;
    }
    for item in &row.evidence {
        writeln!(out, "Evidence: {item}")?;
    }
    if let Some(result) = &row.result {
        writeln!(out, "Result: {result}")?;
    }
    if let Some(reason) = &row.reason {
        writeln!(out, "Reason: {reason}")?;
    }
    Ok(())
}
/// File a step, reusing the ticket's open ask or, with `--one-ask`, keeping one per ticket.
fn file(
    store: &Steps,
    args: &Args<'_>,
    instruction: &str,
    then: &str,
    asker: &str,
    extras: Extras,
) -> Result<Outcome<OwnerStep>, CliError> {
    let option = |key: &str| args.options.get(key).copied();
    let Some(ticket) = option("--ticket") else {
        // No ticket, no open ask to match.
        return Ok(Outcome::Filed(store.create_with_details(
            None,
            instruction,
            then,
            option("--copy"),
            asker,
            extras,
        )?));
    };
    let lookup = || crate::stalled::open_review(ticket);
    let scope = if option("--one-ask").is_some() {
        Scope::One(&lookup)
    } else {
        Scope::Many
    };
    Ok(store.file_or_reuse(
        Reuse { ticket, scope },
        instruction,
        then,
        option("--copy"),
        asker,
        extras,
    )?)
}
pub(super) fn run(args: &Args<'_>) -> Result<(), CliError> {
    let store = Steps::open(&env::current_dir()?)?;
    let option = |key: &str| args.options.get(key).copied();
    let asker = || env::var("HC_TERMINAL_ID").map_err(|_error| usage("run in a Herdr terminal"));
    let row = match (args.cmd.path, args.words.as_slice()) {
        ("step list", []) => {
            let display = store.read_for_display()?;
            for id in display.unreadable {
                writeln!(
                    io::stderr().lock(),
                    "warning: step {id:?} unreadable. Update docket to read it."
                )?;
            }
            let mut rows = display.steps;
            if option("--all").is_none() {
                rows.retain(|s| s.state == State::Open);
            }
            if args.json {
                return output::json(&rows).map_err(CliError::Stdout);
            }
            return rows.iter().try_for_each(show).map_err(CliError::Stdout);
        }
        ("step create", [instruction]) => {
            crate::pull::wording::check_instruction(instruction, option("--copy"))?;
            let extras = extras(args)?;
            require_machine(option("--copy"), &extras)?;
            let then = option("--then").ok_or_else(|| usage("missing --then"))?;
            let asker = asker()?;
            let outcome = file(&store, args, instruction, then, &asker, extras)?;
            let (row, reused) = match outcome {
                Outcome::Filed(row) => (row, false),
                Outcome::Reused(row) => (row, true),
                Outcome::Pull(url) => {
                    return output::pull_is_the_ask(&url, args.json).map_err(CliError::Stdout);
                }
                Outcome::Conflict { kind, id } => {
                    let ticket = option("--ticket").unwrap_or_default();
                    return Err(output::one_ask_conflict(ticket, kind, &id));
                }
                Outcome::Refused(reason) => return Err(output::one_ask_refused(&reason)),
            };
            if args.json {
                return output::json_filed(&row, reused).map_err(CliError::Stdout);
            }
            if reused {
                output::reuse_note(&row.id)?;
            }
            row
        }
        ("step show", [id]) => store.show(id)?,
        (path, [id]) => {
            let who;
            let action = match path {
                "step withdraw" => {
                    who = asker()?;
                    Action::Withdraw(&who)
                }
                "step done" => Action::Done(option("--result")),
                "step cannot-do" => {
                    Action::CannotDo(option("--reason").ok_or_else(|| usage("missing --reason"))?)
                }
                _ => return Err(usage("unexpected argument").into()),
            };
            let receipt = store.change(id, action, option("--owner").map(|_| Role::Owner))?;
            if let Some(reason) = &receipt.warning {
                writeln!(
                    io::stderr().lock(),
                    "warning: saved but not delivered to coordinator: {reason}"
                )?;
            }
            if args.json {
                return output::json(&receipt).map_err(CliError::Stdout);
            }
            receipt.record
        }
        _ => return Err(usage("wrong number of arguments").into()),
    };
    if args.json {
        output::json(&row)
    } else {
        show(&row)
    }
    .map_err(CliError::Stdout)
}
