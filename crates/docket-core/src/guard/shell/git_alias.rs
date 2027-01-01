use std::{
    path::Path,
    process::{Command, Output},
};

pub(super) fn resolve(
    cwd: &Path,
    prefix: &[&str],
    verb: &str,
    uncertain: bool,
) -> Result<Option<Vec<String>>, String> {
    if !verb
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    {
        return Err("use a literal Git command name so docket can check its alias".into());
    }
    let key = format!("alias.{verb}");
    let value = git(cwd, prefix, &["config", "--null", "--get", &key])?;
    if value.status.code() == Some(1) && !uncertain {
        return Ok(None);
    }
    if !value.status.success() && value.status.code() != Some(1) {
        return Err(format!(
            "cannot read Git alias {verb}: Git returned {}",
            value.status
        ));
    }
    // Git prefers its own commands and external Git executables over a same-named alias.
    let commands = git(cwd, prefix, &["--list-cmds=builtins,main,others"])?;
    if !commands.status.success() {
        return Err(format!("cannot check whether Git alias {verb} is shadowed"));
    }
    if commands
        .stdout
        .split(|byte| *byte == b'\n')
        .any(|name| name == verb.as_bytes())
    {
        return Ok(None);
    }
    if uncertain {
        return Err(format!(
            "run git {verb} separately after commands that might change Git aliases"
        ));
    }
    let raw = value
        .stdout
        .strip_suffix(&[0])
        .ok_or("cannot read a NUL-terminated Git alias")?;
    let text =
        std::str::from_utf8(raw).map_err(|err| format!("Git alias {verb} is not UTF-8: {err}"))?;
    if text.trim_start().starts_with('!') {
        return Err(format!(
            "git {verb} is a shell alias; call the underlying command explicitly"
        ));
    }
    split_words(text)
        .map(Some)
        .map_err(|reason| format!("cannot read Git alias {verb}: {reason}"))
}

fn git(cwd: &Path, prefix: &[&str], args: &[&str]) -> Result<Output, String> {
    Command::new("git")
        .current_dir(cwd)
        .args(prefix)
        .args(args)
        .output()
        .map_err(|err| format!("cannot read Git alias configuration: {err}"))
}

fn split_words(text: &str) -> Result<Vec<String>, &'static str> {
    // Git splits ordinary aliases into arguments. They do not expand variables or run a shell.
    let mut words = Vec::new();
    let mut word = String::new();
    let mut present = false;
    let mut quote = None;
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' && quote != Some('\'') {
            word.push(chars.next().ok_or("trailing backslash")?);
            present = true;
        } else if matches!(ch, '\'' | '"') && (quote.is_none() || quote == Some(ch)) {
            quote = if quote.is_none() { Some(ch) } else { None };
            present = true;
        } else if ch.is_ascii_whitespace() && quote.is_none() {
            if present {
                words.push(std::mem::take(&mut word));
                present = false;
            }
        } else {
            word.push(ch);
            present = true;
        }
    }
    if quote.is_some() {
        return Err("unclosed quote");
    }
    if present {
        words.push(word);
    }
    if words.is_empty() {
        return Err("empty alias");
    }
    Ok(words)
}
