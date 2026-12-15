use crate::journal::Journal;
use std::io::{Read as _, Write as _};

docket_fsm::machine! {
    states { Single, Paired }
    events { Next, Previous, Toggle, OpenAt }
    effects { NextImage, PreviousImage, NextChange, PreviousChange, FindChange, ResetZoom, Remember }
    refusals {}
    transitions {
        Single + Next => Single / [NextImage];
        Single + Previous => Single / [PreviousImage];
        Paired + Next => Paired / [NextChange];
        Paired + Previous => Paired / [PreviousChange];
        Single + Toggle => Paired / [ResetZoom, Remember];
        Paired + Toggle => Single / [ResetZoom, Remember];
        Single + OpenAt => Single;
        Paired + OpenAt => Paired / [FindChange];
    }
    refuse {}
}

const FILE: &str = "window-screenshot-mode";

pub(crate) fn load(journal: Option<&Journal>) -> State {
    let mut text = String::new();
    if let Some(j) = journal
        && docket_platform::journal_options()
            .read(true)
            .open(j.0.join(FILE))
            .and_then(|file| file.take(16).read_to_string(&mut text))
            .is_ok()
        && text.trim() == "paired"
    {
        State::Paired
    } else {
        State::Single
    }
}

pub(crate) fn save(journal: Option<&Journal>, state: State) {
    let Some(j) = journal else { return };
    let value = match state {
        State::Single => "single",
        State::Paired => "paired",
    };
    if let Err(e) = docket_platform::journal_options()
        .write(true)
        .create(true)
        .truncate(true)
        .open(j.0.join(FILE))
        .and_then(|mut file| writeln!(file, "{value}"))
    {
        drop(writeln!(
            std::io::stderr(),
            "docket screenshot preference: {e}"
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remembers_only_explicit_choices() {
        for row in TABLE {
            assert_eq!(
                row.result.unwrap().effects.contains(&Effect::Remember),
                row.event == Event::Toggle
            );
        }
        let dir = tempfile::tempdir().unwrap();
        let j = Journal(dir.path().to_owned());
        assert_eq!(load(Some(&j)), State::Single);
        for state in [State::Paired, State::Single] {
            save(Some(&j), state);
            assert_eq!(load(Some(&j)), state);
        }
    }
}
