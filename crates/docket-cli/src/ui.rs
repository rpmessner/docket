use crate::{CliError, usage};

pub(super) fn run(json: bool) -> Result<(), CliError> {
    if json {
        return Err(usage("ui does not support --json").into());
    }
    Ok(docket_window::run()?)
}
