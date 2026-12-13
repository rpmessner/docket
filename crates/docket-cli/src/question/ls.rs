use super::{CliError, Questions, io, output, summary, usage};
pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<(), CliError> {
    if !args.is_empty() {
        return Err(usage("expected question ls").into());
    }
    let questions = store.list()?;
    if json {
        return Ok(output::json(&questions)?);
    }
    let mut out = io::stdout().lock();
    for q in &questions {
        summary(&mut out, q)?;
    }
    Ok(())
}
