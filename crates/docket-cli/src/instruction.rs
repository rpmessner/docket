use crate::{CliError, args::Args, output, usage};
use docket_core::question::{Questions, delivery};
use std::path::Path;

#[derive(serde::Serialize)]
struct Filed {
    id: String,
}

pub(super) fn run(root: &Path, args: &Args<'_>) -> Result<(), CliError> {
    let store = Questions::open(root)?;
    match (args.cmd.path, args.words.as_slice()) {
        ("instruction abandon", [ticket]) => {
            let reason = args
                .options
                .get("--reason")
                .ok_or_else(|| usage("missing --reason"))?;
            let question = store.ask_abandonment(ticket, reason, delivery::asker())?;
            output::json(&Filed {
                id: question.header.id,
            })
        }
        ("instruction outcome", [id]) => {
            let acceptance = args
                .options
                .get("--acceptance")
                .ok_or_else(|| usage("missing --acceptance"))?;
            let detail = args
                .options
                .get("--detail")
                .ok_or_else(|| usage("missing --detail"))?;
            output::json(&store.record_abandonment_outcome(id, acceptance, detail)?)
        }
        ("instruction list", [] | [_]) => {
            let rows = store.abandonments(args.words.first().copied())?;
            output::json(&rows)
        }
        _ => return Err(usage("unexpected instruction arguments").into()),
    }
    .map_err(CliError::Stdout)
}
