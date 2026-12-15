use super::{Options, usage};
use std::{env, io};

pub(super) fn actor(options: &Options<'_>) -> io::Result<String> {
    if options.keys().any(|key| *key != "--actor") {
        return Err(usage("note accepts only --actor"));
    }
    let actor = match options.get("--actor") {
        Some(value) => (*value).to_owned(),
        None => match env::var("FOREMAN_ACTOR") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => "user".into(),
            Err(error @ env::VarError::NotUnicode(_)) => {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, error));
            }
        },
    };
    Ok(actor)
}
