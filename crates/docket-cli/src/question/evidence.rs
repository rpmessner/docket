use super::{Action, CliError, Questions, change, usage};
pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<(), CliError> {
    let [id, items @ ..] = args else {
        return Err(usage("expected evidence <id> <entries...>").into());
    };
    change(store, id, Action::AddEvidence(items.to_vec()), false, json)
}
