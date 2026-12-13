use super::{Action, CliError, Questions, change, usage};
pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<(), CliError> {
    let [id, flag] = args else {
        return Err(usage("expected reopen <id> --owner").into());
    };
    change(
        store,
        id,
        Action::Reopen,
        (flag == "--owner").then_some(docket_core::Role::Owner),
        json,
    )
}
