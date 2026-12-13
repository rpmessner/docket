use super::{Action, CliError, Questions, change, usage};
pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<(), CliError> {
    let [id] = args else {
        return Err(usage("expected withdraw <id>").into());
    };
    change(store, id, Action::Withdraw, false, json)
}
