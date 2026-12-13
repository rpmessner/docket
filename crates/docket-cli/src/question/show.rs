use super::{CliError, Questions, display, usage};
pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<(), CliError> {
    let [id] = args else {
        return Err(usage("expected question show <id>").into());
    };
    display(&store.show(id)?, json)?;
    Ok(())
}
