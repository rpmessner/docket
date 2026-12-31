mod cherry_pick;
mod merge;
mod move_paths;
mod patch;
mod stash;
mod tree_paths;

use super::shell::{COMPUTED, is_computed};

pub(super) use tree_paths::restore_index_only;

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

#[derive(Clone, Copy)]
enum PolicyInput {
    Index,
    Head,
    Worktree,
}

fn policy(root: &Path, input: PolicyInput) -> Result<bool, String> {
    let source = match input {
        PolicyInput::Index => ":docket.toml",
        PolicyInput::Head => "HEAD:docket.toml",
        PolicyInput::Worktree => {
            if !root
                .join("docket.toml")
                .symlink_metadata()
                .is_ok_and(|meta| meta.is_file())
            {
                return Ok(false);
            }
            return config::local_python_policy(root)
                .map(|setting| setting.unwrap_or(false))
                .map_err(|err| err.to_string());
        }
    };
    let out = git(root, &["cat-file", "blob", source])?;
    if !out.status.success() {
        return Ok(false);
    }
    let text = std::str::from_utf8(&out.stdout).map_err(|err| format!("{source}: {err}"))?;
    config::python_policy(text).map_err(|err| format!("{source}: {err}"))
}

pub(crate) fn additions(root: &Path, all: bool) -> Result<BTreeSet<String>, String> {
    let mut added = staged(root, &[])?;
    if !added.is_empty() && policy(root, PolicyInput::Index)? {
        added.clear();
    }
    if all && !opted_in(root)? {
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

enum CommitPaths<'a> {
    DryRun,
    Staged,
    All,
    Include(Vec<&'a str>),
    Only(Vec<&'a str>),
    Unresolved,
}

fn commit_paths<'a>(args: &[&'a str]) -> CommitPaths<'a> {
    // An unquoted expansion can supply options as well as path arguments.
    if args.iter().any(|arg| arg.contains(COMPUTED)) {
        return CommitPaths::Unresolved;
    }
    // A single opaque word is safe as an operand, not as an option or a pathspec.
    let mut args = args.iter().copied();
    let mut paths = Vec::new();
    let mut all_files = false;
    let mut include_paths = false;
    let mut dry_run = false;
    while let Some(arg) = args.next() {
        match arg {
            "--" => {
                paths.extend(args);
                break;
            }
            "--dry-run" => dry_run = true,
            "--no-dry-run" => dry_run = false,
            "--all" => all_files = true,
            "--no-all" => all_files = false,
            "--include" => include_paths = true,
            "--no-include" => include_paths = false,
            "--patch" | "--interactive" => return CommitPaths::Unresolved,
            "--message" | "--file" | "--reuse-message" | "--reedit-message" | "--template"
            | "--author" | "--date" | "--fixup" | "--squash" | "--cleanup" | "--trailer" => {
                args.next();
            }
            "--only"
            | "--amend"
            | "--edit"
            | "--no-edit"
            | "--signoff"
            | "--no-signoff"
            | "--quiet"
            | "--verbose"
            | "--no-verify"
            | "--no-gpg-sign"
            | "--allow-empty"
            | "--allow-empty-message"
            | "--gpg-sign" => {}
            long if long.starts_with("--") => {
                let key = long.split_once('=').map(|(key, _)| key);
                if !matches!(
                    key,
                    Some(
                        "--message"
                            | "--file"
                            | "--reuse-message"
                            | "--reedit-message"
                            | "--template"
                            | "--author"
                            | "--date"
                            | "--fixup"
                            | "--squash"
                            | "--cleanup"
                            | "--trailer"
                            | "--gpg-sign"
                    )
                ) {
                    return CommitPaths::Unresolved;
                }
            }
            short if short.starts_with('-') && short != "-" => {
                let mut letters = short.chars().skip(1).peekable();
                while let Some(letter) = letters.next() {
                    match letter {
                        'a' => all_files = true,
                        'i' => include_paths = true,
                        'e' | 'n' | 'o' | 'q' | 's' | 'v' => {}
                        'm' | 'F' | 'C' | 'c' | 't' => {
                            if letters.peek().is_none() {
                                args.next();
                            }
                            break;
                        }
                        'S' => break, // An optional key ID is attached, never a separate argument.
                        _ => return CommitPaths::Unresolved,
                    }
                }
            }
            path if !is_computed(path) => paths.push(path),
            _ => return CommitPaths::Unresolved,
        }
    }
    if paths.iter().any(|arg| is_computed(arg)) {
        CommitPaths::Unresolved
    } else if dry_run {
        CommitPaths::DryRun
    } else if all_files && include_paths {
        CommitPaths::Unresolved
    } else if all_files {
        CommitPaths::All
    } else if paths.is_empty() {
        CommitPaths::Staged
    } else if include_paths {
        CommitPaths::Include(paths)
    } else {
        CommitPaths::Only(paths)
    }
}

fn selects_config(
    root: &Path,
    cwd: &Path,
    specs: &[&str],
    include_head: bool,
) -> Result<bool, String> {
    let mut args = vec!["ls-files", "--cached", "--full-name", "-z"];
    if include_head
        && git(root, &["rev-parse", "--verify", "-q", "HEAD"])?
            .status
            .success()
    {
        // A path-only commit also knows about paths removed from the index but still in HEAD.
        args.push("--with-tree=HEAD");
    }
    args.push("--");
    args.extend_from_slice(specs);
    let out = git(cwd, &args)?;
    if !out.status.success() {
        return Err(format!(
            "cannot check if Git selects docket.toml: {}",
            out.status
        ));
    }
    Ok(out
        .stdout
        .split(|byte| *byte == 0)
        .any(|path| path == b"docket.toml"))
}

fn check_commit(root: &Path, cwd: &Path, args: &[&str]) -> Result<GitPreflight, String> {
    use PolicyInput::{Head, Index, Worktree};
    let mode = commit_paths(args);
    let can_add_untracked = matches!(mode, CommitPaths::Unresolved);
    let (allowed, selection) = match mode {
        CommitPaths::DryRun => return Ok(GitPreflight::Skipped),
        CommitPaths::Staged => (policy(root, Index)?, None),
        CommitPaths::All => {
            let input = if selects_config(root, root, &["docket.toml"], false)? {
                Worktree
            } else {
                Index
            };
            (policy(root, input)?, None)
        }
        CommitPaths::Include(specs) => {
            let input = if selects_config(root, cwd, &specs, false)? {
                Worktree
            } else {
                Index
            };
            (policy(root, input)?, None)
        }
        CommitPaths::Only(specs) => {
            let input = if selects_config(root, cwd, &specs, true)? {
                Worktree
            } else {
                Head
            };
            (policy(root, input)?, Some(specs))
        }
        CommitPaths::Unresolved => (
            policy(root, Index)? && policy(root, Head)? && policy(root, Worktree)?,
            None,
        ),
    };
    if allowed {
        return Ok(GitPreflight::OptedInCommit);
    }
    let mut paths = match selection {
        Some(specs) => staged(cwd, &specs)?,
        None => staged(root, &[])?,
    };
    // Interactive commit can run add's menu and stage files not yet in the index.
    if can_add_untracked {
        paths.extend(new_untracked(root, root, false, &[])?);
    }
    first_denial(paths)?;
    Ok(GitPreflight::Checked)
}

#[derive(Clone, Copy)]
pub(super) enum GitPreflight {
    Checked,
    Skipped,
    UncheckedWrite,
    PolicyPreservingAdd,
    OptedInCommit,
}

fn ordinary_add(args: &[&str]) -> bool {
    args.iter().take_while(|arg| **arg != "--").all(|arg| {
        !arg.starts_with('-')
            || matches!(
                *arg,
                "-A" | "--all" | "-u" | "--update" | "-f" | "--force" | "-v" | "--verbose"
            )
    })
}

pub(super) fn git_write(
    cwd: &Path,
    subcommand: &str,
    args: &[&str],
) -> Result<GitPreflight, String> {
    let Ok(root) = Repository::discover(cwd) else {
        // Git will fail here unless an earlier command changes the checkout.
        return Ok(GitPreflight::Checked);
    };
    if subcommand == "commit" {
        return check_commit(&root, cwd, args);
    }
    if subcommand == "merge" && args == ["--continue"] {
        return check_commit(&root, cwd, &[]);
    }
    if subcommand == "cherry-pick" && args == ["--continue"] {
        return cherry_pick::continue_sequence(&root);
    }
    let allowed = if matches!(subcommand, "am" | "cherry-pick" | "merge") {
        policy(&root, PolicyInput::Head)?
    } else {
        opted_in(&root)?
    };
    if allowed {
        // An ordinary add between two opted-in snapshots cannot toggle the policy.
        // It can still introduce paths a later commit must not take under another policy.
        return Ok(
            if subcommand == "add"
                && ordinary_add(args)
                && policy(&root, PolicyInput::Index).is_ok_and(|allowed| allowed)
                && policy(&root, PolicyInput::Worktree).is_ok_and(|allowed| allowed)
            {
                GitPreflight::PolicyPreservingAdd
            } else {
                GitPreflight::UncheckedWrite
            },
        );
    }
    let checked = match subcommand {
        "am" => mailbox_import(args),
        "update-index" => direct_index_write(args),
        "mv" => move_paths::check(cwd, &root, args),
        "apply" => patch::check(cwd, &root, args),
        "cherry-pick" => cherry_pick::check(&root, args),
        "merge" => merge::check(&root, args),
        "stash" => stash::check(&root, args),
        "checkout" | "reset" | "restore" => tree_paths::check(cwd, subcommand, args),
        _ => check_add(cwd, &root, args),
    }?;
    Ok(if checked {
        GitPreflight::Checked
    } else if matches!(subcommand, "add" | "mv") {
        GitPreflight::Skipped
    } else {
        GitPreflight::UncheckedWrite
    })
}

fn mailbox_import(args: &[&str]) -> Result<bool, String> {
    if matches!(
        args,
        ["--abort"
            | "--quit"
            | "--show-current-patch"
            | "--show-current-patch=raw"
            | "--show-current-patch=diff"
            | "-h"]
    ) {
        return Ok(false);
    }
    Err("git am can commit new file paths without a separate index check; use an explicit diff with git apply, or set allow_python = true in docket.toml if the repo opts in".into())
}

fn direct_index_write(args: &[&str]) -> Result<bool, String> {
    if matches!(
        args,
        ["--refresh" | "--really-refresh" | "--show-index-version" | "-h"]
    ) {
        return Ok(false);
    }
    Err("docket cannot check paths introduced by git update-index; use git add with explicit paths, or set allow_python = true in docket.toml if the repo opts in".into())
}

fn check_add(cwd: &Path, root: &Path, args: &[&str]) -> Result<bool, String> {
    let mut specs = Vec::new();
    let (mut force, mut all, mut update, mut positional, mut dry_run) =
        (false, false, false, false, false);
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        match arg {
            path if positional => specs.push(path),
            "--" => positional = true,
            "--dry-run" => dry_run = true,
            flag if flag.starts_with("--no-d") && "--no-dry-run".starts_with(flag) => {
                dry_run = false;
            }
            "--update" | "--edit" | "--patch" | "--renormalize" | "--resolved" => update = true,
            "--no-edit" | "--no-patch" | "--no-renormalize" | "--no-resolved" => update = false,
            flag if flag.starts_with("--no-u") && "--no-update".starts_with(flag) => update = false,
            "--force" => force = true,
            "--no-force" => force = false,
            "--all" | "--no-ignore-removal" | "--interactive" => all = true,
            flag if flag.starts_with("--pathspec-from-file") => {
                return Err(
                    "use explicit git add paths so docket can check for new .py files".into(),
                );
            }
            "--verbose"
            | "--no-verbose"
            | "--no-interactive"
            | "--auto-advance"
            | "--no-auto-advance"
            | "--intent-to-add"
            | "--no-intent-to-add"
            | "--no-all"
            | "--ignore-removal"
            | "--refresh"
            | "--no-refresh"
            | "--ignore-errors"
            | "--no-ignore-errors"
            | "--ignore-missing"
            | "--no-ignore-missing"
            | "--sparse"
            | "--no-sparse"
            | "--no-chmod" => {}
            "--chmod" | "--unified" | "--inter-hunk-context" => {
                args.next();
            }
            flag if flag.split_once('=').is_some_and(|(name, _)| {
                matches!(name, "--chmod" | "--unified" | "--inter-hunk-context")
            }) => {}
            flag if flag.starts_with('-') && flag != "-" => {
                let letters = flag.strip_prefix('-').unwrap_or(flag);
                let (options, context) = letters
                    .split_once('U')
                    .map_or((letters, None), |(opts, n)| (opts, Some(n)));
                if !options.bytes().all(|byte| b"nvipefuNA".contains(&byte))
                    || context.is_some_and(|n| !n.bytes().all(|byte| byte.is_ascii_digit()))
                {
                    return Err(format!(
                        "docket cannot check git add option {flag}; use unabbreviated options and explicit paths"
                    ));
                }
                if context == Some("") {
                    args.next();
                }
                dry_run |= options.contains('n');
                update |= options.contains(['u', 'e', 'p']);
                force |= options.contains('f');
                all |= options.contains(['A', 'i']);
            }
            path => specs.push(path),
        }
    }
    if dry_run {
        return Ok(false);
    }
    if specs.is_empty() && !all && !update {
        return Ok(true);
    }
    let dir = if specs.is_empty() { root } else { cwd };
    first_denial(staged(dir, &specs)?)?;
    if !update || all {
        first_denial(new_untracked(root, dir, force, &specs)?)?;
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
    Ok(true)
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
    if raw.starts_with("~/") {
        let expanded = docket_platform::expand_home(PathBuf::from(raw));
        return expanded
            .is_absolute()
            .then_some(expanded)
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
    deny_new_python_at(&root, relative)
}

fn deny_new_python_at(root: &Path, relative: &Path) -> Result<(), String> {
    deny_new_python_in_snapshot(root, relative, "HEAD")
}

fn deny_new_python_in_snapshot(root: &Path, relative: &Path, revision: &str) -> Result<(), String> {
    let path = relative.to_str().ok_or_else(|| {
        format!(
            ".py path is not valid UTF-8: {:?}",
            relative.as_os_str().as_encoded_bytes()
        )
    })?;
    let tracked = git(root, &["cat-file", "-e", &format!("{revision}:{path}")])?;
    if tracked.status.success() {
        return Ok(());
    }
    Err(format!("{path}: {NEW_PYTHON}"))
}
