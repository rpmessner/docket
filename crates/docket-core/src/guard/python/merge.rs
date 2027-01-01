use super::{deny_new_python_at, first_denial, git, staged, tree_paths};
use std::path::Path;

pub(super) fn check(root: &Path, args: &[&str]) -> Result<bool, String> {
    if matches!(args, ["--abort" | "--quit" | "-h"]) {
        return Ok(false);
    }
    let incoming = revisions(args)?;
    first_denial(staged(root, &[])?)?;
    for reference in incoming {
        if reference == "FETCH_HEAD" {
            return Err(
                "merge explicit fetched revisions so docket can check each incoming tree".into(),
            );
        }
        let Some(commit) = tree_paths::resolve_object(root, reference, "commit")? else {
            return Err(format!(
                "cannot check Python paths from merge input {reference}; use an explicit revision"
            ));
        };
        check_incoming(root, &commit)?;
    }
    Ok(true)
}

fn check_incoming(root: &Path, commit: &str) -> Result<(), String> {
    let out = git(root, &["merge-base", "--all", "HEAD", commit])?;
    if out.status.code() == Some(1) {
        // An unrelated history has no common paths to discount.
        return tree_paths::check_added_paths(root, commit, &[]);
    }
    if !out.status.success() || out.stdout.is_empty() {
        return Err(format!("cannot find the merge base for {commit}"));
    }
    let bases = std::str::from_utf8(&out.stdout).map_err(|err| err.to_string())?;
    // A path removed on our side is not imported if the incoming side left it unchanged.
    for base in bases.lines() {
        for path in tree_paths::python_diff(root, base, commit, "AMT", &[])? {
            deny_new_python_at(root, Path::new(&path))?;
        }
    }
    Ok(())
}

fn revisions<'a>(args: &[&'a str]) -> Result<Vec<&'a str>, String> {
    let mut refs = Vec::new();
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        if arg == "--" {
            refs.extend(args.map(|arg| if arg == "-" { "@{-1}" } else { arg }));
            break;
        }
        if arg == "-" {
            refs.push("@{-1}");
        } else if !arg.starts_with('-') {
            refs.push(arg);
        } else if arg.starts_with("--") {
            long_option(arg, &mut args)?;
        } else {
            short_options(arg, &mut args)?;
        }
    }
    if refs.is_empty() {
        refs.push("@{upstream}");
    }
    Ok(refs)
}

fn long_option<'a>(arg: &str, args: &mut impl Iterator<Item = &'a str>) -> Result<(), String> {
    let (name, inline) = arg
        .split_once('=')
        .map_or((arg, None), |(name, value)| (name, Some(value)));
    match name {
        "--stat"
        | "--no-stat"
        | "--summary"
        | "--no-summary"
        | "--compact-summary"
        | "--no-compact-summary"
        | "--no-log"
        | "--squash"
        | "--no-squash"
        | "--commit"
        | "--no-commit"
        | "--edit"
        | "--no-edit"
        | "--no-cleanup"
        | "--ff"
        | "--no-ff"
        | "--ff-only"
        | "--rerere-autoupdate"
        | "--no-rerere-autoupdate"
        | "--verify-signatures"
        | "--no-verify-signatures"
        | "--no-message"
        | "--no-into-name"
        | "--verbose"
        | "--no-verbose"
        | "--quiet"
        | "--no-quiet"
        | "--allow-unrelated-histories"
        | "--no-allow-unrelated-histories"
        | "--progress"
        | "--no-progress"
        | "--no-gpg-sign"
        | "--autostash"
        | "--no-autostash"
        | "--overwrite-ignore"
        | "--no-overwrite-ignore"
        | "--signoff"
        | "--no-signoff"
        | "--verify"
        | "--no-verify"
            if inline.is_none() => {}
        "--log" | "--gpg-sign" => {}
        "--cleanup" | "--message" | "--file" | "--into-name" => {
            inline
                .or_else(|| args.next())
                .ok_or_else(|| format!("missing git merge option value: {name}"))?;
        }
        _ => return Err(unknown(arg)),
    }
    Ok(())
}

fn short_options<'a>(arg: &str, args: &mut impl Iterator<Item = &'a str>) -> Result<(), String> {
    let mut letters = arg.chars().skip(1).peekable();
    while let Some(letter) = letters.next() {
        match letter {
            'n' | 'e' | 'v' | 'q' => {}
            'm' | 'F' => {
                if letters.peek().is_none() && args.next().is_none() {
                    return Err(format!("missing git merge option value: -{letter}"));
                }
                break;
            }
            'S' => break,
            _ => return Err(unknown(arg)),
        }
    }
    Ok(())
}

fn unknown(arg: &str) -> String {
    format!(
        "docket cannot check git merge option {arg}; use explicit revisions with the default merge strategy"
    )
}
