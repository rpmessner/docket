use crate::{CliError, args::Args, output, usage};
use docket_core::{
    Repository,
    instruction::{self, Entry, Status},
    question::{Questions, delivery},
};
use std::{
    env,
    io::{self, Write},
    path::Path,
};

#[derive(serde::Serialize)]
struct Filed {
    id: String,
}

#[derive(serde::Serialize)]
struct Recorded<'a> {
    id: &'a str,
    ticket: &'a str,
}

#[derive(serde::Serialize)]
struct Moved<'a> {
    id: &'a str,
    ticket: &'a str,
    status: Status,
    written: bool,
    released: bool,
}

fn actor(args: &Args<'_>) -> io::Result<String> {
    match args.options.get("--actor") {
        Some(value) => Ok((*value).to_owned()),
        None => match env::var("DOCKET_ACTOR") {
            Ok(value) => Ok(value),
            Err(env::VarError::NotPresent) => Ok("user".into()),
            Err(error @ env::VarError::NotUnicode(_)) => {
                Err(io::Error::new(io::ErrorKind::InvalidInput, error))
            }
        },
    }
}

fn option<'a>(args: &Args<'a>, key: &str) -> io::Result<&'a str> {
    args.options
        .get(key)
        .copied()
        .ok_or_else(|| usage(&format!("missing {key}")))
}

fn status_word(word: &str, allowed: &[Status]) -> io::Result<Status> {
    Status::parse(word)
        .filter(|status| allowed.contains(status))
        .ok_or_else(|| usage("status must be seen, acting, paused or done"))
}

fn moved(args: &Args<'_>, ticket: &str, id: &str, done: &instruction::Moved) -> io::Result<()> {
    if args.json {
        return output::json(&Moved {
            id,
            ticket,
            status: done.status,
            written: done.written,
            released: done.released,
        });
    }
    writeln!(io::stdout().lock(), "{id} {}", done.status.word())
}

/// The instruction lifecycle over ticket notes. Read and write the same
/// `[instruction ID ...]` notes `instruct.py` keeps.
fn lifecycle(root: &Path, args: &Args<'_>) -> Result<(), CliError> {
    let actor = actor(args)?;
    let line = match (args.cmd.path, args.words.as_slice()) {
        ("instruction new", [ticket]) => {
            let stop = args.options.contains_key("--stop");
            let round = args.options.get("--round").copied();
            let terminal = args.options.get("--terminal").copied();
            let stop = match (stop, round, terminal) {
                (true, Some(round), Some(terminal)) => Some((round, terminal)),
                (true, ..) => return Err(usage("a stop needs --round and --terminal").into()),
                (false, None, None) => None,
                (false, ..) => return Err(usage("--round and --terminal need --stop").into()),
            };
            let entry = Entry {
                ticket,
                actor: &actor,
            };
            let id = instruction::record(root, &entry, option(args, "--text")?, stop)?;
            if args.json {
                output::json(&Recorded { id: &id, ticket })
            } else {
                writeln!(io::stdout().lock(), "recorded {id}")
            }
        }
        ("instruction resume", [ticket]) => {
            let entry = Entry {
                ticket,
                actor: &actor,
            };
            let text = instruction::resume_text(ticket);
            let id = instruction::record(root, &entry, &text, None)?;
            if args.json {
                output::json(&Recorded { id: &id, ticket })
            } else {
                writeln!(io::stdout().lock(), "recorded {id}")
            }
        }
        ("instruction outcome" | "instruction stop", [ticket, id, word]) => {
            let as_stop = args.cmd.path == "instruction stop";
            let allowed = [Status::Seen, Status::Acting, Status::Paused, Status::Done];
            let status = status_word(word, &allowed)?;
            let entry = Entry {
                ticket,
                actor: &actor,
            };
            let done = instruction::outcome(
                root,
                &entry,
                id,
                status,
                option(args, "--evidence")?,
                as_stop,
            )?;
            moved(args, ticket, id, &done)
        }
        ("instruction status", [ticket]) => {
            let repo = Repository::load(root)?;
            let found = repo
                .get(ticket)
                .ok_or_else(|| usage(&format!("ticket {ticket} not found")))?;
            let items = instruction::read(&found.id, &found.body).map_err(|m| usage(&m))?;
            let rows = instruction::rows(&items);
            if args.json {
                output::json(&rows)
            } else {
                let mut out = io::stdout().lock();
                rows.iter().try_for_each(|row| {
                    writeln!(out, "{} {} {}", row.id, row.kind.word(), row.status.word())
                })
            }
        }
        ("instruction pending", []) => {
            let repo = Repository::load(root)?;
            let rows = instruction::pending(repo.list(None, None)).map_err(|m| usage(&m))?;
            if args.json {
                output::json(&rows)
            } else {
                let mut out = io::stdout().lock();
                rows.iter().try_for_each(|row| {
                    writeln!(out, "{} {} {}", row.ticket, row.id, row.kind.word())
                })
            }
        }
        ("instruction check", tickets) if !tickets.is_empty() => {
            let repo = Repository::load(root)?;
            for ticket in tickets {
                let found = repo
                    .get(ticket)
                    .ok_or_else(|| usage(&format!("ticket {ticket} not found")))?;
                instruction::check_submission(&found.id, &found.body).map_err(|m| usage(&m))?;
            }
            if args.json {
                Ok(())
            } else {
                writeln!(io::stdout().lock(), "ok")
            }
        }
        _ => return Err(usage("unexpected instruction arguments").into()),
    };
    line.map_err(CliError::Stdout)
}

pub(super) fn run(root: &Path, args: &Args<'_>) -> Result<(), CliError> {
    match (args.cmd.path, args.words.len()) {
        ("instruction outcome", 1) | ("instruction abandon" | "instruction list", _) => {
            abandonment(root, args)
        }
        _ => lifecycle(root, args),
    }
}

fn abandonment(root: &Path, args: &Args<'_>) -> Result<(), CliError> {
    let store = Questions::open(root)?;
    match (args.cmd.path, args.words.as_slice()) {
        ("instruction abandon", [ticket]) => {
            let reason = args
                .options
                .get("--reason")
                .ok_or_else(|| usage("missing --reason"))?;
            let question = store.ask_abandonment(ticket, reason, delivery::asker())?;
            output::json(&Filed {
                id: question.header.id,
            })
        }
        ("instruction outcome", [id]) => {
            let acceptance = args
                .options
                .get("--acceptance")
                .ok_or_else(|| usage("missing --acceptance"))?;
            let detail = args
                .options
                .get("--detail")
                .ok_or_else(|| usage("missing --detail"))?;
            output::json(&store.record_abandonment_outcome(id, acceptance, detail)?)
        }
        ("instruction list", [] | [_]) => {
            let rows = store.abandonments(args.words.first().copied())?;
            output::json(&rows)
        }
        _ => return Err(usage("unexpected instruction arguments").into()),
    }
    .map_err(CliError::Stdout)
}
