use super::herdr::asker;
use super::{CliError, Questions, display, usage};
use docket_core::Repository;

pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<(), CliError> {
    let Some((id, mut rest)) = args.split_first() else {
        return Err(usage("review report requires a ticket ID").into());
    };
    let (mut title, mut ask, mut notes) = (None, None, Vec::new());
    while let [key, value, tail @ ..] = rest {
        if value.trim().is_empty() {
            return Err(usage("expected a nonempty review report value").into());
        }
        match key.as_str() {
            "--note" => notes.push(value.clone()),
            "--title" if title.is_none() => title = Some(value.clone()),
            "--ask" if ask.is_none() => ask = Some(value.clone()),
            _ => return Err(usage("unknown or repeated review report option").into()),
        }
        rest = tail;
    }
    if !rest.is_empty() {
        return Err(usage("missing review report value").into());
    }
    let title = match title {
        Some(title) => title,
        None => Repository::load(store.root())?
            .get(id)
            .map(|t| t.title.clone())
            .ok_or_else(|| usage("unknown ticket"))?,
    };
    let ask = ask.unwrap_or_else(|| format!("Results from {id}"));
    let question = store.report(id, title, ask, notes, asker())?;
    display(&question, json)
}
