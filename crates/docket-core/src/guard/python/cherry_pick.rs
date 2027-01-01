use super::{
    GitPreflight, PolicyInput, check_commit, deny_new_python_in_snapshot, git, paths, policy,
};
use std::{fs, io::ErrorKind, path::Path};

pub(super) fn check(root: &Path, args: &[&str]) -> Result<bool, String> {
    if matches!(args, ["--abort" | "--quit" | "-h"]) {
        return Ok(false);
    }
    check_paths(root, revisions(args)?, "HEAD")?;
    Ok(true)
}

pub(super) fn continue_sequence(root: &Path) -> Result<GitPreflight, String> {
    let current = check_commit(root, root, &[])?;
    let pending = remaining_picks(root)?;
    if pending.is_empty() {
        return Ok(current);
    }
    if matches!(current, GitPreflight::OptedInCommit) && policy(root, PolicyInput::Head)? {
        return Ok(current);
    }
    check_paths(root, pending.iter().map(String::as_str), "")?;
    Ok(GitPreflight::Checked)
}

fn remaining_picks(root: &Path) -> Result<Vec<String>, String> {
    let todo = git(
        root,
        &[
            "rev-parse",
            "--path-format=absolute",
            "--git-path",
            "sequencer/todo",
        ],
    )?;
    if !todo.status.success() {
        return Err("cannot locate git cherry-pick sequencer".into());
    }
    let path = std::str::from_utf8(&todo.stdout)
        .map_err(|err| err.to_string())?
        .trim_end_matches('\n');
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(format!("cannot read git cherry-pick sequencer: {err}")),
    };
    let mut picks = Vec::new();
    for line in bytes.split(|byte| *byte == b'\n') {
        let mut fields = line
            .split(u8::is_ascii_whitespace)
            .filter(|word| !word.is_empty());
        let Some(action) = fields.next() else {
            continue;
        };
        if action.starts_with(b"#") {
            continue;
        }
        if !matches!(action, b"pick" | b"p") {
            return Err("docket cannot check a non-pick instruction in the Git sequencer".into());
        }
        let oid = fields
            .next()
            .filter(|oid| (4..=64).contains(&oid.len()) && oid.iter().all(u8::is_ascii_hexdigit))
            .ok_or("docket cannot read a commit in the Git sequencer")?;
        picks.push(
            std::str::from_utf8(oid)
                .map_err(|err| err.to_string())?
                .to_owned(),
        );
    }
    let head = git(root, &["rev-parse", "--verify", "-q", "CHERRY_PICK_HEAD"])?;
    let head = if head.status.success() {
        Some(
            std::str::from_utf8(&head.stdout)
                .map_err(|err| err.to_string())?
                .trim_end_matches('\n'),
        )
    } else {
        None
    };
    // Git leaves the interrupted pick at the front; its result is already in the resolved index.
    if let Some(head) = head
        && picks.first().is_some_and(|pick| head.starts_with(pick))
    {
        return Ok(picks.into_iter().skip(1).collect());
    }
    Ok(picks)
}

fn check_paths<'a>(
    root: &Path,
    commits: impl IntoIterator<Item = &'a str>,
    baseline: &str,
) -> Result<(), String> {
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
        deny_new_python_in_snapshot(root, Path::new(&path), baseline)?;
    }
    Ok(())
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
