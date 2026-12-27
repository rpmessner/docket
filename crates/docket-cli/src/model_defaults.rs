use crate::{
    CliError,
    args::{Args, OWNER},
    output, usage,
};
use docket_core::model_defaults::{Catalog, Choices, Kind, Resolution, Store};
use serde::Serialize;
use std::{
    collections::BTreeSet,
    io::{self, Write},
    process::ExitCode,
};

#[derive(Serialize)]
struct Shown {
    version: u8,
    saved: Choices,
    next: Next,
}

#[derive(Serialize)]
struct Next {
    builds: Resolution,
    coordinators: Resolution,
    owner_chat: Resolution,
    issue_chat: Resolution,
}

pub(super) fn run(args: &Args<'_>) -> Result<ExitCode, CliError> {
    let set = args.cmd.path == "model-defaults set";
    if set && !args.options.contains_key(OWNER) {
        return Err(usage("Only the owner can change model defaults.").into());
    }
    let store = Store::open()?;
    let saved = store.read()?;
    let catalog = Catalog::discover();
    let saved = if set {
        let draft = edits(&saved, &args.words)?;
        store.save(&saved, &draft, &catalog)?;
        draft
    } else {
        saved
    };
    let shown = Shown {
        version: 1,
        next: Next {
            builds: catalog.resolve(Kind::Builds, &saved.builds, false),
            coordinators: catalog.resolve(Kind::Coordinators, &saved.coordinators, false),
            owner_chat: catalog.resolve(Kind::Chats, &saved.chats, false),
            issue_chat: catalog.resolve(Kind::Chats, &saved.chats, true),
        },
        saved,
    };
    if args.json {
        output::json(&shown)?;
    } else {
        let mut out = io::stdout().lock();
        for kind in Kind::ALL {
            writeln!(out, "{}: {}", kind.key(), shown.saved.get(kind))?;
        }
        if set {
            writeln!(
                out,
                "Model defaults saved. Running sessions keep their current model."
            )?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn edits(saved: &Choices, words: &[&str]) -> io::Result<Choices> {
    let mut draft = saved.clone();
    let mut seen = BTreeSet::new();
    for word in words {
        let (key, model) = word
            .split_once('=')
            .ok_or_else(|| usage("expected builds=MODEL, coordinators=MODEL or chats=MODEL"))?;
        let kind = Kind::ALL
            .into_iter()
            .find(|kind| kind.key() == key)
            .ok_or_else(|| usage("expected builds, coordinators or chats"))?;
        if !seen.insert(key) {
            return Err(usage("choose each session kind only once"));
        }
        draft.set(kind, model.to_owned());
    }
    Ok(draft)
}
