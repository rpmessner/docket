use super::{first_denial, git, paths};
use std::{collections::BTreeSet, path::Path};

const COMMON: &[&str] = &[
    "quiet",
    "recurse-submodules",
    "patch",
    "auto-advance",
    "unified",
    "inter-hunk-context",
    "pathspec-from-file",
    "pathspec-file-nul",
];
const WORKTREE: &[&str] = &[
    "overlay",
    "progress",
    "merge",
    "conflict",
    "ours",
    "theirs",
    "ignore-skip-worktree-bits",
];
const RESTORE: &[&str] = &["source", "staged", "worktree", "ignore-unmerged"];
const CHECKOUT: &[&str] = &[
    "guess",
    "detach",
    "track",
    "force",
    "orphan",
    "overwrite-ignore",
    "ignore-other-worktrees",
];
const RESET: &[&str] = &[
    "mixed",
    "soft",
    "hard",
    "merge",
    "keep",
    "refresh",
    "intent-to-add",
];

#[derive(Default)]
struct Options<'a> {
    source: Option<&'a str>,
    positional: Vec<&'a str>,
    after_separator: Option<&'a [&'a str]>,
    staged: bool,
    worktree: Option<bool>,
    patch: bool,
    path_file: bool,
}

pub(in crate::guard) fn restore_index_only(args: &[&str]) -> Result<bool, String> {
    let options = parse("restore", args)?;
    Ok(options.staged && options.worktree != Some(true))
}

pub(super) fn check(cwd: &Path, verb: &str, args: &[&str]) -> Result<bool, String> {
    if args == ["-h"] {
        return Ok(false);
    }
    let options = parse(verb, args)?;
    let implicit_patch_path = verb != "restore"
        && options.patch
        && !options.path_file
        && options.after_separator.is_none()
        && options.positional.len() == 1;
    let (source, selected) = if verb == "restore" {
        if !options.staged {
            return Ok(false);
        }
        let mut selected = options.positional;
        selected.extend_from_slice(options.after_separator.unwrap_or_default());
        (options.source.unwrap_or("HEAD"), selected)
    } else if let Some((&source, paths)) = options.positional.split_first() {
        let mut selected = paths.to_vec();
        selected.extend_from_slice(options.after_separator.unwrap_or_default());
        if selected.is_empty() && !options.patch && !options.path_file {
            // A branch switch or a reset to a commit is not a path-limited index copy.
            return Ok(false);
        }
        (source, selected)
    } else {
        return Ok(false);
    };
    if source == "HEAD" {
        return Ok(true);
    }
    // For a path file or an interactive whole-tree selection, check every added path in the tree.
    let selected = if options.path_file {
        &[]
    } else {
        selected.as_slice()
    };
    let tree = match resolve_object(cwd, source, "tree")? {
        Some(tree) => tree,
        None if implicit_patch_path && !source.contains("...") && cwd.join(source).exists() => {
            // With no tree-ish, checkout/reset -p can take a path in the current checkout.
            return Ok(false);
        }
        None => return Err(format!("cannot check index paths from Git tree {source}")),
    };
    check_added_paths(cwd, &tree, selected)?;
    Ok(true)
}

pub(super) fn check_added_paths(cwd: &Path, tree: &str, selected: &[&str]) -> Result<(), String> {
    first_denial(python_diff(cwd, "HEAD", tree, "A", selected)?)
}

pub(super) fn python_diff(
    cwd: &Path,
    before: &str,
    after: &str,
    filter: &str,
    selected: &[&str],
) -> Result<BTreeSet<String>, String> {
    let filter = format!("--diff-filter={filter}");
    let mut diff = vec![
        "diff",
        "--name-only",
        "--no-renames",
        "--no-ext-diff",
        "--no-relative",
        "--ignore-submodules=none",
        &filter,
        "-z",
        before,
        after,
        "--",
    ];
    diff.extend_from_slice(selected);
    paths(cwd, &diff)
}

pub(super) fn resolve_object(
    cwd: &Path,
    source: &str,
    kind: &str,
) -> Result<Option<String>, String> {
    let out = git(
        cwd,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{source}^{{{kind}}}"),
        ],
    )?;
    let oid = std::str::from_utf8(&out.stdout)
        .map_err(|err| err.to_string())?
        .trim();
    if !out.status.success() {
        return Ok(None);
    }
    if !matches!(oid.len(), 40 | 64) || !oid.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("Git returned an invalid object name for {source}"));
    }
    Ok(Some(oid.to_owned()))
}

fn parse<'a>(verb: &str, mut remaining: &'a [&'a str]) -> Result<Options<'a>, String> {
    let mut options = Options::default();
    while let Some((&arg, rest)) = remaining.split_first() {
        remaining = rest;
        if arg == "--" {
            options.after_separator = Some(remaining);
            break;
        }
        if let Some(long) = arg.strip_prefix("--") {
            long_option(verb, arg, long, &mut remaining, &mut options)?;
        } else if let Some(short) = arg.strip_prefix('-').filter(|flags| !flags.is_empty()) {
            short_options(verb, arg, short, &mut remaining, &mut options)?;
        } else {
            options.positional.push(arg);
        }
    }
    Ok(options)
}

fn long_option<'a>(
    verb: &str,
    arg: &str,
    long: &'a str,
    rest: &mut &'a [&'a str],
    options: &mut Options<'a>,
) -> Result<(), String> {
    let (raw, inline) = long
        .split_once('=')
        .map_or((long, None), |(name, value)| (name, Some(value)));
    let key = raw.strip_prefix("no-").unwrap_or(raw);
    let active = raw == key;
    let name = long_name(verb, key).ok_or_else(|| unknown(verb, arg))?;
    match name {
        "source" => {
            options.source = if active {
                Some(option_value(verb, arg, inline, rest)?)
            } else {
                None
            }
        }
        "pathspec-from-file" => {
            if active {
                option_value(verb, arg, inline, rest)?;
            }
            options.path_file = active;
        }
        "staged" => options.staged = active,
        "worktree" => options.worktree = Some(active),
        "patch" => options.patch = active,
        "conflict" | "orphan" | "unified" | "inter-hunk-context" if active => {
            option_value(verb, arg, inline, rest)?;
        }
        _ => {}
    }
    Ok(())
}

fn long_name(verb: &str, key: &str) -> Option<&'static str> {
    let specific = match verb {
        "restore" => RESTORE,
        "checkout" => CHECKOUT,
        _ => RESET,
    };
    let worktree = if verb == "reset" { &[] } else { WORKTREE };
    let names = COMMON.iter().chain(specific).chain(worktree).copied();
    if let Some(exact) = names.clone().find(|name| *name == key) {
        return Some(exact);
    }
    let mut prefixes = names.filter(|name| !key.is_empty() && name.starts_with(key));
    let prefix = prefixes.next()?;
    prefixes.next().is_none().then_some(prefix)
}

fn short_options<'a>(
    verb: &str,
    arg: &str,
    short: &'a str,
    rest: &mut &'a [&'a str],
    options: &mut Options<'a>,
) -> Result<(), String> {
    let mut letters = short.chars();
    while let Some(letter) = letters.next() {
        match letter {
            'p' => options.patch = true,
            'S' if verb == "restore" => options.staged = true,
            'W' if verb == "restore" => options.worktree = Some(true),
            's' | 'U' | 'b' | 'B'
                if letter == 'U'
                    || (letter == 's' && verb == "restore")
                    || (matches!(letter, 'b' | 'B') && verb == "checkout") =>
            {
                let inline = Some(letters.as_str()).filter(|value| !value.is_empty());
                let value = option_value(verb, arg, inline, rest)?;
                if letter == 's' {
                    options.source = Some(value);
                }
                break;
            }
            'q' | 'm' | 'l' | 'd' | 't' | 'f' | '2' | '3' | 'N' => {}
            _ => return Err(unknown(verb, arg)),
        }
    }
    Ok(())
}

fn option_value<'a>(
    verb: &str,
    name: &str,
    inline: Option<&'a str>,
    rest: &mut &'a [&'a str],
) -> Result<&'a str, String> {
    if let Some(value) = inline {
        return Ok(value);
    }
    let Some((&value, tail)) = rest.split_first() else {
        return Err(format!("missing git {verb} option value: {name}"));
    };
    *rest = tail;
    Ok(value)
}

fn unknown(verb: &str, arg: &str) -> String {
    format!(
        "docket cannot check git {verb} option {arg}; use unabbreviated options and explicit paths"
    )
}
