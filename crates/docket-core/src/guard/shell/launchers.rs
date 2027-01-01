use super::{Batch, inline, invocation, is_computed, shell_args};
use std::path::Path;

pub(super) fn check(
    program: &str,
    mut args: &[&str],
    cwd: &Path,
    depth: usize,
    batch: &mut Batch,
) -> Result<(), String> {
    // Launchers may open a log file, switch users, or read code from stdin.
    batch.unchecked_mutation();
    let mut run_as_user = false;
    let mut group = false;
    while let Some((&flag, tail)) = args.split_first() {
        let current = args;
        args = tail;
        if flag == "--" {
            break;
        }
        if is_computed(flag) {
            return Err(format!(
                "use literal {program} options so docket can check the command"
            ));
        }
        if let Some(long) = flag.strip_prefix("--") {
            let (name, attached) = long
                .split_once('=')
                .map_or((long, None), |(name, value)| (name, Some(value)));
            let matches = |option: &str| !name.is_empty() && option.starts_with(name);
            if matches("command")
                || (matches!(program, "su" | "runuser") && matches("session-command"))
            {
                inline(
                    option_value(program, attached, &mut args)?,
                    cwd,
                    depth,
                    batch,
                )?;
                continue;
            }
            if program == "runuser" && matches("user") {
                option_value(program, attached, &mut args)?;
                run_as_user = true;
                continue;
            }
            if long_value_options(program)
                .iter()
                .any(|option| matches(option))
            {
                option_value(program, attached, &mut args)?;
            }
        } else if let Some(short) = flag.strip_prefix('-').filter(|short| !short.is_empty()) {
            // A short option that takes a value consumes the rest of its cluster, or the next word.
            let value_options = if program == "script" {
                "cIOBTmEot"
            } else {
                "cwgGsu"
            };
            if let Some((option, attached)) = short.split_once(|ch| value_options.contains(ch)) {
                let option = short
                    .get(option.len()..)
                    .and_then(|suffix| suffix.chars().next());
                if program == "script" && option == Some('t') {
                    continue; // Deprecated -t accepts only an attached, optional value.
                }
                let value = option_value(
                    program,
                    Some(attached).filter(|value| !value.is_empty()),
                    &mut args,
                )?;
                if option == Some('c') {
                    inline(value, cwd, depth, batch)?;
                }
                if program == "runuser" && option == Some('u') {
                    run_as_user = true;
                }
            }
        } else if run_as_user {
            args = current;
            break;
        } else if matches!(program, "sg" | "newgrp") {
            if group {
                inline(flag, cwd, depth, batch)?;
            }
            group = true;
        }
    }
    if program == "script" && !args.is_empty() {
        // util-linux passes the joined command arguments to the shell.
        return inline(&args.join(" "), cwd, depth, batch);
    }
    if run_as_user {
        let args = args.strip_prefix(&["--"]).unwrap_or(args);
        if let Some((command, tail)) = args.split_first() {
            return invocation(command, tail, &mut cwd.to_owned(), depth, batch);
        }
    } else if matches!(program, "su" | "runuser") {
        if let Some((_, shell_options)) = args.split_first() {
            return shell_args(shell_options, cwd, depth, batch);
        }
    } else if matches!(program, "sg" | "newgrp")
        && !group
        && let [_, command, ..] = args
    {
        return inline(command, cwd, depth, batch);
    }
    Ok(())
}

fn long_value_options(program: &str) -> &'static [&'static str] {
    if program == "script" {
        &[
            "log-in",
            "log-out",
            "log-io",
            "log-timing",
            "logging-format",
            "echo",
            "output-limit",
        ]
    } else {
        &["group", "supp-group", "shell", "whitelist-environment"]
    }
}

fn option_value<'a>(
    program: &str,
    attached: Option<&'a str>,
    args: &mut &[&'a str],
) -> Result<&'a str, String> {
    if let Some(value) = attached {
        return Ok(value);
    }
    let (value, tail) = args
        .split_first()
        .ok_or_else(|| format!("missing {program} option value"))?;
    *args = tail;
    Ok(value)
}
