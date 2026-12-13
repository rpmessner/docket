use crate::{CliError, usage};

pub(super) fn run(json: bool) -> Result<(), CliError> {
    if json {
        return Err(usage("ui does not support --json").into());
    }
    #[cfg(feature = "window")]
    {
        Ok(docket_window::run()?)
    }
    #[cfg(not(feature = "window"))]
    {
        Err(usage("ui requires the window feature; rebuild with default features").into())
    }
}
