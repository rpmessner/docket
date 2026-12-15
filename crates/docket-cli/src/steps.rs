use crate::{Args, CliError, output, usage};
use docket_core::{
    Role,
    steps::{Action, OwnerStep, State, Steps},
};
use std::{
    env,
    io::{self, Write},
};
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
pub(super) fn run(args: &Args<'_>) -> Result<(), CliError> {
    let store = Steps::open(&env::current_dir()?)?;
    let option = |key: &str| args.options.get(key).copied();
    let asker = || env::var("HC_TERMINAL_ID").map_err(|_error| usage("run in a Herdr terminal"));
    let row = match (args.cmd.path, args.words.as_slice()) {
        ("step list", []) => {
            let mut rows = store.list()?;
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
            store.create_with_evidence(
                option("--ticket"),
                instruction,
                option("--then").ok_or_else(|| usage("missing --then"))?,
                option("--copy"),
                &asker()?,
                args.step_evidence.clone(),
            )?
        }
        ("step show", [id]) => store
            .list()?
            .into_iter()
            .find(|s| s.id == *id)
            .ok_or_else(|| usage("unknown step"))?,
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
