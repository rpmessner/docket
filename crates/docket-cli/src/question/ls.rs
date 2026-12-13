use super::{CliError, Questions, io, output, summary, usage};
pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<(), CliError> {
    if !args.is_empty() {
        return Err(usage("expected question ls").into());
    }
    let questions = store.list()?;
    if json {
        let rows = questions
            .iter()
            .map(super::json_question)
            .collect::<io::Result<Vec<_>>>()?;
        return output::json(&rows).map_err(CliError::Stdout);
    }
    let mut out = io::stdout().lock();
    for q in &questions {
        summary(&mut out, q).map_err(CliError::Stdout)?;
    }
    Ok(())
}
