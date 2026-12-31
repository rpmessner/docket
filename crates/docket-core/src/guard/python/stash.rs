use super::{
    deny_new_python_in_snapshot, paths,
    tree_paths::{python_diff, resolve_object},
};
use std::path::Path;

pub(super) fn check(root: &Path, args: &[&str]) -> Result<bool, String> {
    let (reference, on_branch) = match args {
        ["apply" | "pop", options @ ..] => (selected_stash(options)?, false),
        ["branch", _, options @ ..] => (selected_stash(options)?, true),
        []
        | [
            "push" | "save" | "store" | "create" | "drop" | "clear" | "export" | "import",
            ..,
        ] => return Ok(false),
        [flag, ..]
            if flag.starts_with('-')
                && !args
                    .iter()
                    .any(|arg| matches!(*arg, "apply" | "pop" | "branch")) =>
        {
            return Ok(false);
        }
        _ => {
            return Err(
                "use an explicit git stash subcommand so docket can identify a stash restore"
                    .into(),
            );
        }
    };
    let Some(stash) = resolve_object(root, &reference, "commit")? else {
        return Err(format!("cannot inspect Git stash {reference}"));
    };
    let base =
        stash_parent(root, &stash, 1)?.ok_or("cannot read the base commit of the Git stash")?;
    let index = stash_parent(root, &stash, 2)?.ok_or("cannot read the saved Git stash index")?;
    let baseline = if on_branch { base.as_str() } else { "HEAD" };
    // A stash saves its working tree and index separately, with an optional untracked tree.
    for snapshot in [&stash, &index] {
        for path in python_diff(root, &base, snapshot, "AMT", &[])? {
            deny_new_python_in_snapshot(root, Path::new(&path), baseline)?;
        }
    }
    if let Some(untracked) = stash_parent(root, &stash, 3)? {
        for path in paths(root, &["ls-tree", "-r", "--name-only", "-z", &untracked])? {
            deny_new_python_in_snapshot(root, Path::new(&path), baseline)?;
        }
    }
    Ok(true)
}

fn stash_parent(root: &Path, stash: &str, parent: u8) -> Result<Option<String>, String> {
    resolve_object(root, &format!("{stash}^{parent}"), "commit")
}

fn selected_stash(args: &[&str]) -> Result<String, String> {
    let mut input = args.iter().copied();
    let mut positional = false;
    let mut reference = None;
    while let Some(arg) = input.next() {
        match arg {
            "--" if !positional => positional = true,
            "-q" | "--quiet" | "--no-quiet" | "--index" | "--no-index" if !positional => {}
            "--label-ours" | "--label-theirs" | "--label-base" if !positional => {
                input
                    .next()
                    .ok_or_else(|| format!("missing Git stash option value: {arg}"))?;
            }
            option
                if !positional
                    && option.split_once('=').is_some_and(|(name, _)| {
                        matches!(name, "--label-ours" | "--label-theirs" | "--label-base")
                    }) => {}
            option if !positional && option.starts_with('-') => {
                return Err(format!(
                    "docket cannot check git stash option {option}; specify the stash and use unabbreviated options"
                ));
            }
            value => {
                if reference.replace(value).is_some() {
                    return Err(
                        "supply at most one stash revision so docket can check its paths".into(),
                    );
                }
            }
        }
    }
    let reference = reference.unwrap_or("refs/stash");
    if !reference.is_empty() && reference.bytes().all(|byte| byte.is_ascii_digit()) {
        return Ok(format!("stash@{{{reference}}}"));
    }
    Ok(reference.to_owned())
}
