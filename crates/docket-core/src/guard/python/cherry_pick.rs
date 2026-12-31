use super::{deny_new_python_at, paths};
use std::path::Path;

pub(super) fn check(root: &Path, args: &[&str]) -> Result<bool, String> {
    if matches!(args, ["--abort" | "--quit" | "-h"]) {
        return Ok(false);
    }
    let commits = revisions(args)?;
    // Match Git's no-walk revision selection, including ranges. Check all parent diffs
    // for merges so selecting a different mainline cannot hide a Python destination.
    let mut inspect = vec![
        "log",
        "--no-walk=unsorted",
        "--format=",
        "--no-notes",
        "--root",
        "--diff-merges=separate",
        "--name-only",
        "-z",
        "--no-relative",
        "--no-color",
        "--no-ext-diff",
        "--no-renames",
        "--ignore-submodules=none",
        "--diff-filter=AMT",
        "--end-of-options",
    ];
    inspect.extend(commits);
    inspect.push("--");
    for path in paths(root, &inspect)? {
        deny_new_python_at(root, Path::new(&path))?;
    }
    Ok(true)
}

fn revisions<'a>(args: &[&'a str]) -> Result<Vec<&'a str>, String> {
    let mut commits = Vec::new();
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        if arg == "--" {
            commits.extend(args);
            break;
        }
        if !arg.starts_with('-') {
            commits.push(arg);
        } else if arg.starts_with("--") {
            long_option(arg, &mut args)?;
        } else {
            short_options(arg, &mut args)?;
        }
    }
    if commits.is_empty() {
        return Err(
            "give git cherry-pick explicit revisions so docket can check for new .py files".into(),
        );
    }
    Ok(commits)
}

fn long_option<'a>(arg: &str, args: &mut impl Iterator<Item = &'a str>) -> Result<(), String> {
    let (name, inline) = arg
        .split_once('=')
        .map_or((arg, None), |(name, value)| (name, Some(value)));
    match name {
        "--no-commit"
        | "--commit"
        | "--edit"
        | "--no-edit"
        | "--signoff"
        | "--no-signoff"
        | "--rerere-autoupdate"
        | "--no-rerere-autoupdate"
        | "--no-gpg-sign"
        | "--ff"
        | "--no-ff"
        | "--allow-empty"
        | "--no-allow-empty"
        | "--allow-empty-message"
        | "--no-allow-empty-message"
        | "--keep-redundant-commits"
        | "--no-keep-redundant-commits"
        | "--no-cleanup"
        | "--no-mainline"
            if inline.is_none() => {}
        "--gpg-sign" => {}
        "--cleanup" | "--empty" | "--mainline" => {
            inline
                .or_else(|| args.next())
                .ok_or_else(|| format!("missing git cherry-pick option value: {name}"))?;
        }
        _ => return Err(unknown(arg)),
    }
    Ok(())
}

fn short_options<'a>(arg: &str, args: &mut impl Iterator<Item = &'a str>) -> Result<(), String> {
    let mut letters = arg.chars().skip(1).peekable();
    if letters.peek().is_none() {
        return Err(unknown(arg));
    }
    while let Some(letter) = letters.next() {
        match letter {
            'n' | 'e' | 's' | 'x' => {}
            'm' => {
                if letters.peek().is_none() && args.next().is_none() {
                    return Err("missing git cherry-pick option value: -m".into());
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
        "docket cannot check git cherry-pick option {arg}; use explicit revisions with the default merge strategy"
    )
}
