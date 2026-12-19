use super::{Options, usage};
use std::{env, io};

pub(super) fn actor(options: &Options<'_>) -> io::Result<String> {
    if options.keys().any(|key| *key != "--actor") {
        return Err(usage("note accepts only --actor"));
    }
    let actor = match options.get("--actor") {
        Some(value) => (*value).to_owned(),
        None => match env_actor("DOCKET_ACTOR")? {
            Some(actor) => actor,
            None => env_actor("FOREMAN_ACTOR")?.unwrap_or_else(|| "user".into()),
        },
    };
    Ok(actor)
}

// FOREMAN_ACTOR is the transition fallback until docket-TODO drops it.
fn env_actor(key: &str) -> io::Result<Option<String>> {
    match env::var(key) {
        Ok(value) => Ok(Some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(error @ env::VarError::NotUnicode(_)) => {
            Err(io::Error::new(io::ErrorKind::InvalidInput, error))
        }
    }
}
