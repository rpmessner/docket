use crate::{
    catalog::{Command, Job},
    help, usage,
};
use std::{
    collections::BTreeMap,
    io::{self, IsTerminal, Write},
};

pub(super) const OWNER: &str = "--owner";
pub(super) const OWNER_ALIAS: &str = "--ryan";

pub(super) struct Args<'a> {
    pub cmd: &'static Command,
    pub json: bool,
    pub explicit_json: bool,
    pub words: Vec<&'a str>,
    pub pictures: Vec<&'a str>,
    pub step_evidence: Vec<String>,
    pub step_fields: Vec<(&'a str, &'a str)>,
    pub options: BTreeMap<&'a str, &'a str>,
}

pub(super) enum Request<'a> {
    Help(Option<&'static Command>),
    MigrationHelp,
    Skill,
    Version,
    Run(Args<'a>),
}

fn option_value<'a>(key: &str, value: &'a str) -> &'a str {
    if key == "--status" && value.eq_ignore_ascii_case("backlog") {
        "deferred"
    } else {
        value
    }
}
fn filter(arg: &str) -> bool {
    let key = arg.split_once('=').map_or(arg, |(key, _)| key);
    crate::catalog::FILTERS
        .iter()
        .any(|(flag, _, _)| *flag == key)
}

pub(super) fn parse(input: &[String]) -> io::Result<Request<'_>> {
    if matches!(input, [help, topic] if help == "help" && topic == "migration") {
        return Ok(Request::MigrationHelp);
    }
    let mut args = input.iter().map(String::as_str).peekable();
    let mut json = false;
    let mut prefix = Vec::new();
    let mut asking = false;
    let mut current: Option<&Command> = None;
    while let Some(word) = args.next() {
        match word {
            "--json" => json = true,
            "--help" => return Ok(Request::Help(current)),
            "help" if current.is_none() && !asking => asking = true,
            "--skill"
                if current.is_none() && !asking && prefix.is_empty() && args.peek().is_none() =>
            {
                return Ok(Request::Skill);
            }
            "--" if current.is_some_and(|cmd| cmd.job == Job::Write) => prefix.push(word),
            _ if current.is_some_and(|cmd| cmd.flags.iter().any(|(key, _, _)| *key == word)) => {
                prefix.push(word);
                // The machine name belongs to ui, not its subcommand lookup.
                if word == "--machine"
                    && current.is_some_and(|cmd| cmd.path == "ui")
                    && args.peek().is_some_and(|name| !name.starts_with("--"))
                {
                    break;
                }
            }
            "--version"
                if current.is_none()
                    && prefix.is_empty()
                    && !asking
                    && args.clone().all(|v| v == "--json") =>
            {
                return Ok(Request::Version);
            }
            _ if current.is_none() && filter(word) => {
                prefix.push(word);
                if !word.contains('=') {
                    prefix.push(
                        args.next()
                            .ok_or_else(|| help::error(None, &"filter needs a value"))?,
                    );
                }
            }
            _ => {
                let cmd = help::lookup(current, word)?;
                current = Some(cmd);
                if help::children(cmd.path).next().is_none() {
                    break;
                }
            }
        }
    }
    let Some(cmd) = current else {
        if prefix.is_empty() && (input.is_empty() || asking) {
            return Ok(Request::Help(None));
        }
        return Err(help::error(None, &"missing command"));
    };
    if asking && args.peek().is_none() {
        return Ok(Request::Help(current));
    }
    if asking {
        return Err(help::error(current, &"unexpected help argument"));
    }
    if !matches!(cmd.path, "ui" | "capacity" | "connect")
        && help::children(cmd.path).next().is_some()
    {
        return Err(help::error(current, &"missing subcommand"));
    }
    if prefix.first().is_some_and(|word| filter(word)) && !matches!(cmd.path, "ls" | "ready") {
        return Err(help::error(
            current,
            &"filters before the command require ls or ready",
        ));
    }
    // Question commands historically strip --json even between an option
    // and its value. Writes instead preserve every word after --.
    if cmd.job == Job::Questions {
        let mut tail: Vec<_> = args.collect();
        json |= tail.contains(&"--json");
        tail.retain(|arg| *arg != "--json");
        return options(cmd, json, tail.into_iter());
    }
    options(cmd, json, prefix.into_iter().chain(args))
}

fn grouped_step_field(key: &str) -> bool {
    matches!(
        key,
        "--action" | "--run" | "--expect" | "--note" | "--warning" | "--image"
    )
}
fn options<'a>(
    cmd: &'static Command,
    json: bool,
    args: impl Iterator<Item = &'a str>,
) -> io::Result<Request<'a>> {
    let current = Some(cmd);
    let mut result = Args {
        cmd,
        explicit_json: json,
        json: false,
        words: Vec::new(),
        options: BTreeMap::new(),
        pictures: vec![],
        step_evidence: vec![],
        step_fields: vec![],
    };
    let mut tail = args.peekable();
    let mut warned = false;
    while let Some(arg) = tail.next() {
        match arg {
            "--help" => return Ok(Request::Help(current)),
            "--json" => result.explicit_json = true,
            "--" if cmd.job == Job::Write => {
                result.words.extend(tail);
                break;
            }
            _ if arg.starts_with("--") => {
                let (key, inline) = arg
                    .split_once('=')
                    .map_or((arg, None), |(k, v)| (k, Some(v)));
                if cmd.path == "question new" && key == "--pull" {
                    return Err(crate::refusal(
                        crate::RefusalCode::NotAllowed,
                        help::diagnostic(current, &crate::question::PULL_REFUSAL),
                    ));
                }
                let key = if arg == OWNER_ALIAS
                    && !cmd.path.starts_with("step ")
                    && cmd.flags.iter().any(|f| f.0 == OWNER)
                {
                    if !warned {
                        writeln!(
                            io::stderr().lock(),
                            "warning: {arg} is deprecated; use --owner"
                        )?;
                        warned = true;
                    }
                    OWNER
                } else {
                    key
                };
                let Some((_, metavar, _)) = cmd.flags.iter().find(|(flag, _, _)| *flag == key)
                else {
                    return Err(help::error(current, &format!("unknown option {arg}")));
                };
                if inline.is_some()
                    && (metavar.is_empty() || !matches!(cmd.job, Job::Read | Job::Write))
                {
                    return Err(help::error(current, &format!("invalid option {arg}")));
                }
                let value = if metavar.is_empty() {
                    ""
                } else {
                    inline
                        .or_else(|| {
                            tail.next_if(|v| {
                                cmd.job != Job::Write
                                    || !v.starts_with("--")
                                    || v.starts_with("---")
                            })
                        })
                        .ok_or_else(|| help::error(current, &format!("{key} needs {metavar}")))?
                };
                if cmd.job == Job::Questions {
                    result.words.push(key);
                    if !metavar.is_empty() {
                        result.words.push(value);
                    }
                    if key == "--pick" {
                        result.words.extend(tail);
                        break;
                    }
                } else if cmd.path == "step create" && grouped_step_field(key) {
                    result.step_fields.push((key, value));
                } else if key == "--picture" {
                    result.pictures.push(value);
                } else if key == "--evidence" && !cmd.path.starts_with("instruction ") {
                    result.step_evidence.push(value.to_owned());
                } else if result
                    .options
                    .insert(key, option_value(key, value))
                    .is_some()
                    && cmd.job == Job::Write
                {
                    return Err(help::error(current, &format!("duplicate option {key}")));
                }
            }
            _ if cmd.job == Job::Read && arg.starts_with('-') => {
                return Err(help::error(current, &format!("unknown option {arg}")));
            }
            _ => result.words.push(arg),
        }
    }
    result.finish()
}

impl<'a> Args<'a> {
    fn finish(mut self) -> io::Result<Request<'a>> {
        self.json = self.explicit_json
            || (!matches!(self.cmd.job, Job::Documents | Job::Window | Job::Inbox)
                && !io::stdout().is_terminal());
        self.validate()
            .map_err(|e| help::error(Some(self.cmd), &e))?;
        Ok(Request::Run(self))
    }

    fn validate(&self) -> io::Result<()> {
        let valid = match self.cmd.path {
            "repo add"
            | "repo request"
            | "repo status"
            | "repo withdraw"
            | "init"
            | "branch"
            | "capacity"
            | "stalled"
            | "ls"
            | "park"
            | "unpark"
            | "park-unmarked"
            | "copy-records"
            | "registry adopt"
            | "ages"
            | "ready"
            | "check"
            | "pull pair"
            | "ui"
            | "ui install-launcher"
            | "ui state"
            | "ui events"
            | "settings"
            | "settings show"
            | "settings history"
            | "settings preview"
            | "settings template-update"
            | "settings save"
            | "settings discard"
            | "settings sync"
            | "settings sync-status"
            | "model-defaults show" => self.words.is_empty(),
            "settings local" if self.options.contains_key("--save") => self.words.is_empty(),
            "settings connect" => self.words.len() == 2,
            "model-defaults set" | "ui send" => !self.words.is_empty(),
            "attach" => self.words.len() == 1 && !self.pictures.is_empty(),
            "pull check-body" | "pull record-gate" => self.words.len() >= 4,
            "tree" | "graph" | "pull sent-back" => self.words.len() <= 1,
            "go" if self.options.contains_key("--migrate") => {
                self.words.is_empty() && !self.options.contains_key("--clear")
            }
            "connect end" => self.words.len() == 1 && !self.options.contains_key("--schema"),
            "project-type" | "settings restore" | "settings rule-copy" | "pull verify-design"
            | "pull show" | "pull unpair" | "ui shot" | "show" | "update" | "reopen" | "go"
            | "close" | "score" | "slot self" | "slot release" => self.words.len() == 1,
            "stage" => {
                matches!(self.words.as_slice(), [_] if self.options.contains_key("--clear"))
                    || matches!(self.words.as_slice(), [_,_] if self.options.is_empty())
            }
            "new" => {
                self.words.len() == 1
                    || (self.words.is_empty() && self.options.contains_key("--title"))
            }
            "note" | "dep add" | "dep rm" | "slot ask" | "slot withdraw" | "slot launch-failed" => {
                self.words.len() == 2
            }
            "slot redeem" => self.words.len() == 3,
            "settings resolve" => matches!(self.words.len(), 2 | 3),
            _ => true,
        };
        if !valid {
            return Err(usage("wrong number of arguments"));
        }
        if self.cmd.path == "close" && !self.options.contains_key("--reason") {
            return Err(usage("close requires --reason"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
