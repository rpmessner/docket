use super::{Action, CliError, Questions, change, usage};
pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<(), CliError> {
    let [id, flag] = args else {
        return Err(usage("expected reopen <id> --ryan").into());
    };
    change(store, id, Action::Reopen, flag == "--ryan", json)
}
