use crate::{Repository, config};
use std::{
    collections::BTreeSet,
    path::{Component, Path, PathBuf},
    process::{Command, Output},
};

pub(crate) const NEW_PYTHON: &str = "new .py files require allow_python = true in docket.toml";

fn python_suffix(path: &[u8]) -> bool {
    path.ends_with(b".py")
}

fn git(dir: &Path, args: &[&str]) -> Result<Output, String> {
    Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|err| format!("cannot inspect Python paths with Git: {err}"))
}

fn paths(dir: &Path, args: &[&str]) -> Result<BTreeSet<String>, String> {
    let out = git(dir, args)?;
    if !out.status.success() {
        return Err(format!(
            "cannot inspect Python paths: Git returned {}",
            out.status
        ));
    }
    out.stdout
        .split(|byte| *byte == 0)
        .filter(|path| python_suffix(path))
        .map(|path| {
            String::from_utf8(path.to_vec())
                .map_err(|err| format!(".py path is not valid UTF-8 ({err}): {path:?}"))
        })
        .collect()
}

fn opted_in(root: &Path) -> Result<bool, String> {
    config::allows_python(root).map_err(|err| err.to_string())
}

pub(crate) fn additions(root: &Path, all: bool) -> Result<BTreeSet<String>, String> {
    if opted_in(root)? {
        return Ok(BTreeSet::new());
    }
    let mut added = staged(root, &[])?;
    if all {
        added.extend(new_untracked(root, root, false, &[])?);
    }
    Ok(added)
}

fn staged(dir: &Path, specs: &[&str]) -> Result<BTreeSet<String>, String> {
    let mut args = vec![
        "diff",
        "--cached",
        "--name-only",
        "--no-renames",
        "--no-ext-diff",
        "--ita-visible-in-index",
        "--diff-filter=A",
        "-z",
        "--",
    ];
    args.extend_from_slice(specs);
    paths(dir, &args)
}

fn new_untracked(
    root: &Path,
    dir: &Path,
    force: bool,
    specs: &[&str],
) -> Result<BTreeSet<String>, String> {
    let mut args = vec!["ls-files", "--others", "--full-name", "-z"];
    if !force {
        args.push("--exclude-standard");
    }
    args.push("--");
    args.extend_from_slice(specs);
    let mut untracked = paths(dir, &args)?;
    // A staged removal can leave an untracked worktree copy of an existing file.
    if !untracked.is_empty()
        && git(root, &["rev-parse", "--verify", "-q", "HEAD"])?
            .status
            .success()
    {
        let committed = paths(root, &["ls-tree", "-r", "--name-only", "-z", "HEAD"])?;
        untracked.retain(|path| !committed.contains(path));
    }
    Ok(untracked)
}

fn first_denial(paths: BTreeSet<String>) -> Result<(), String> {
    paths
        .into_iter()
        .next()
        .map_or(Ok(()), |path| Err(format!("{path}: {NEW_PYTHON}")))
}

pub(super) fn git_write(cwd: &Path, subcommand: &str, args: &[&str]) -> Result<(), String> {
    let Ok(root) = Repository::discover(cwd) else {
        return Ok(()); // Git cannot stage or commit files outside a checkout.
    };
    if opted_in(&root)? {
        return Ok(());
    }
    if subcommand == "commit" {
        if args
            .iter()
            .take_while(|arg| **arg != "--")
            .any(|arg| *arg == "--dry-run")
        {
            return Ok(());
        }
        return first_denial(staged(&root, &[])?);
    }
    let mut specs = Vec::new();
    let (mut force, mut all, mut update, mut positional) = (false, false, false, false);
    for arg in args {
        match *arg {
            path if positional => specs.push(path),
            "--" => positional = true,
            "--dry-run" => return Ok(()),
            "--update" | "--edit" | "--patch" => update = true,
            "--force" => force = true,
            "--all" | "--no-ignore-removal" | "--interactive" => all = true,
            flag if flag.starts_with("--pathspec-from-file") => {
                return Err(
                    "use explicit git add paths so docket can check for new .py files".into(),
                );
            }
            flag if flag.starts_with("--") => {}
            flag if flag.starts_with('-') && flag != "-" => {
                if flag.contains('n') {
                    return Ok(());
                }
                update |= flag.contains(['u', 'e', 'p']);
                force |= flag.contains('f');
                all |= flag.contains(['A', 'i']);
            }
            path => specs.push(path),
        }
    }
    if specs.is_empty() && !all && !update {
        return Ok(());
    }
    let dir = if specs.is_empty() {
        root.as_path()
    } else {
        cwd
    };
    first_denial(staged(dir, &specs)?)?;
    if !update || all {
        first_denial(new_untracked(&root, dir, force, &specs)?)?;
        // An explicit filename can be created earlier in the same shell call.
        for spec in specs {
            if python_suffix(spec.as_bytes())
                && !spec.starts_with(':')
                && !spec.contains(['*', '?', '['])
                && dir
                    .join(spec)
                    .symlink_metadata()
                    .is_err_and(|err| err.kind() == std::io::ErrorKind::NotFound)
            {
                write_path(dir, spec)?;
            }
        }
    }
    Ok(())
}

fn resolve_path(cwd: &Path, raw: &str) -> Result<PathBuf, String> {
    if let Some(uri) = raw.strip_prefix("file://") {
        let path = uri
            .strip_prefix("localhost/")
            .map_or_else(|| uri.to_owned(), |rest| format!("/{rest}"));
        let path = percent_encoding::percent_decode_str(&path)
            .decode_utf8()
            .map_err(|err| err.to_string())?;
        if !path.starts_with('/') {
            return Err("file:// path must name a local absolute path".into());
        }
        return Ok(PathBuf::from(path.as_ref()));
    }
    if let Some(relative) = raw.strip_prefix("~/") {
        return std::env::home_dir()
            .map(|home| home.join(relative))
            .ok_or_else(|| "cannot resolve home directory".into());
    }
    Ok(cwd.join(raw))
}

fn resolve_ancestor(path: &Path) -> Result<PathBuf, String> {
    // Real existing ancestors resolve symlinks; the remaining suffix may not exist yet.
    for ancestor in path.ancestors() {
        if let Ok(mut absolute) = ancestor.canonicalize() {
            for part in path
                .strip_prefix(ancestor)
                .map_err(|err| err.to_string())?
                .components()
            {
                match part {
                    Component::ParentDir => {
                        absolute.pop();
                    }
                    Component::CurDir => {}
                    Component::Normal(_) | Component::Prefix(_) | Component::RootDir => {
                        absolute.push(part);
                    }
                }
            }
            return Ok(absolute);
        }
    }
    Err(format!("cannot resolve write path {}", path.display()))
}

pub(super) fn write_path(cwd: &Path, raw: &str) -> Result<(), String> {
    let path = resolve_path(cwd, raw)?;
    let resolved = resolve_ancestor(&path)?;
    let python_name = |path: &Path| {
        path.file_name()
            .is_some_and(|name| python_suffix(name.as_encoded_bytes()))
    };
    if !python_name(&path) && !python_name(&resolved) {
        return Ok(());
    }
    let Some(dir) = resolved
        .parent()
        .and_then(|path| path.ancestors().find(|dir| dir.is_dir()))
    else {
        return Ok(());
    };
    let Ok(root) = Repository::discover(dir) else {
        return Ok(());
    };
    if opted_in(&root)? {
        return Ok(());
    }
    let relative = resolved
        .strip_prefix(&root)
        .map_err(|err| err.to_string())?;
    let tracked = git(
        &root,
        &["cat-file", "-e", &format!("HEAD:{}", relative.display())],
    )?;
    if tracked.status.success() {
        return Ok(());
    }
    Err(format!("{}: {NEW_PYTHON}", relative.display()))
}
