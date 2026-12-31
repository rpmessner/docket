mod git_alias;
mod launchers;
mod syntax;

use super::python;
use std::path::{Path, PathBuf};

pub(super) const COMPUTED: char = '\0';
// Still opaque, but known to contribute exactly one argument with its surrounding word.
const COMPUTED_SINGLE: char = '\u{1}';
const PROCESS_KILL: &str =
    "pkill -f, pkill --full and killall match by name or command line; use kill <pid>.";
const RESTORE: &str =
    "broad git checkout/restore can discard local changes; name the files explicitly.";
const PUSH_FORM: &str = "push a named feature branch with its destination spelled out: git push [-u] <remote> <branch>:<branch>.";
const PROTECTED_PUSH: &str =
    "main and master are protected; push a feature branch and open a pull request.";

pub(super) fn is_computed(word: &str) -> bool {
    word.contains([COMPUTED, COMPUTED_SINGLE])
}

fn computed_path(path: &Path) -> bool {
    path.as_os_str()
        .as_encoded_bytes()
        .iter()
        .any(|byte| matches!(*byte, 0 | 1))
}

#[derive(Default, PartialEq, Eq)]
enum GitWrites {
    #[default]
    None,
    WithoutIndexCheck,
    WithIndexCheck,
}

#[derive(Default, PartialEq, Eq)]
enum IndexPolicy {
    #[default]
    Unchanged,
    MayChange,
}

#[derive(Default, PartialEq, Eq)]
enum AliasConfig {
    #[default]
    Known,
    MayChange,
}

#[derive(Default)]
struct Batch {
    git_writes: GitWrites,
    index_policy: IndexPolicy,
    alias_config: AliasConfig,
    unchecked_effects: bool,
    head_may_change: bool,
    directory_changes: usize,
    ambiguous_checkout: bool,
}

impl Batch {
    fn record_git_write(&mut self, action: python::GitPreflight) -> Result<(), String> {
        use python::GitPreflight::{
            Checked, OptedInCommit, PolicyPreservingAdd, Skipped, UncheckedWrite,
        };
        if matches!(action, OptedInCommit) && self.index_policy == IndexPolicy::MayChange {
            return Err("run git commit separately from earlier writes that might change the selected docket.toml".into());
        }
        if matches!(action, Checked) {
            if self.head_may_change {
                return Err(
                    "run further Git writes in a separate call after commands that may change HEAD"
                        .into(),
                );
            }
            self.git_writes = GitWrites::WithIndexCheck;
        } else if self.git_writes == GitWrites::None {
            self.git_writes = GitWrites::WithoutIndexCheck;
        }
        self.unchecked_effects |= matches!(action, UncheckedWrite | PolicyPreservingAdd);
        if !matches!(action, Skipped | PolicyPreservingAdd) {
            self.index_policy = IndexPolicy::MayChange;
        }
        Ok(())
    }

    fn unchecked_mutation(&mut self) {
        self.unchecked_effects = true;
        self.index_policy = IndexPolicy::MayChange;
        self.alias_config = AliasConfig::MayChange;
    }

    fn checkout_boundary(
        &mut self,
        inspect: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<(), String> {
        let before = self.directory_changes;
        inspect(self)?;
        self.ambiguous_checkout |= self.directory_changes != before;
        Ok(())
    }
}

pub(super) fn check(source: &str, cwd: &Path) -> Result<(), String> {
    let mut batch = Batch::default();
    syntax::inspect(source, &mut cwd.to_owned(), 0, &mut batch)?;
    if batch.git_writes != GitWrites::None && batch.ambiguous_checkout {
        return Err("the checkout is ambiguous after a shell directory change; run the Git write separately with git -C <checkout>".into());
    }
    if batch.git_writes == GitWrites::WithIndexCheck && batch.unchecked_effects {
        return Err("run Git writes separately from commands that might change files or Git state; docket checks the current checkout and index".into());
    }
    Ok(())
}

fn limit(depth: usize) -> Result<(), String> {
    if depth >= 64 {
        return Err("shell command is too deeply nested to check".into());
    }
    Ok(())
}

fn invocation(
    name: &str,
    args: &[&str],
    cwd: &mut PathBuf,
    depth: usize,
    batch: &mut Batch,
) -> Result<(), String> {
    limit(depth)?;
    if is_computed(name) {
        return Err("use a literal executable name so docket can check the command".into());
    }
    let program = Path::new(name)
        .file_name()
        .and_then(|p| p.to_str())
        .unwrap_or(name);
    let depth = depth.saturating_add(1);
    match program {
        "rm" if name == "rm" => Err(
            "bare rm is blocked; use /usr/bin/rm only for explicit, intentional throwaway deletes."
                .into(),
        ),
        "killall" => Err(PROCESS_KILL.into()),
        "pkill"
            if flags(args)
                .any(|flag| flag == "--full" || short(flag, 'f') || is_computed(flag)) =>
        {
            Err(PROCESS_KILL.into())
        }
        "git" => git(args, cwd, depth, batch),
        "cd" if name == "cd" => {
            batch.directory_changes = batch.directory_changes.saturating_add(1);
            batch.ambiguous_checkout |= args
                .iter()
                .any(|arg| *arg == "-" || is_computed(arg) || arg.contains(['*', '?', '[']));
            let path = match args {
                [] => Some(docket_platform::expand_home(PathBuf::from("~")))
                    .filter(|path| path.is_absolute()),
                ["-"] => std::env::var_os("OLDPWD").map(PathBuf::from),
                _ => args
                    .iter()
                    .rfind(|arg| !arg.starts_with('-'))
                    .map(|path| cwd.join(path)),
            };
            if let Some(path) = path
                && (path.is_dir() || computed_path(&path))
            {
                *cwd = path;
            }
            Ok(())
        }
        "bash" | "sh" | "dash" | "zsh" | "ksh" => shell_args(args, cwd, depth, batch),
        "eval" => batch.checkout_boundary(|batch| inline(&args.join(" "), cwd, depth, batch)),
        "flock" => flock_args(args, cwd, depth, batch),
        "script" | "su" | "runuser" | "sg" | "newgrp" => {
            launchers::check(program, args, cwd, depth, batch)
        }
        "pushd" | "popd" | "source" | "." => {
            batch.ambiguous_checkout = true;
            batch.unchecked_mutation();
            Ok(())
        }
        "find" => {
            batch.unchecked_mutation();
            for (i, _) in args
                .iter()
                .enumerate()
                .filter(|(_, flag)| matches!(**flag, "-exec" | "-execdir" | "-ok" | "-okdir"))
            {
                let words = args.get(i.saturating_add(1)..).unwrap_or_default();
                let len = words
                    .iter()
                    .take_while(|arg| !matches!(**arg, ";" | "+"))
                    .count();
                if let Some((cmd, args)) = words.get(..len).and_then(<[_]>::split_first) {
                    invocation(cmd, args, &mut cwd.clone(), depth, batch)?;
                }
            }
            Ok(())
        }
        "command" | "exec" | "env" | "sudo" | "doas" | "nice" | "nohup" | "setsid" | "stdbuf"
        | "xargs" | "timeout" => wrapper(program, args, cwd, depth, batch),
        ":" | "true" | "false" | "pwd" | "printf" | "echo" | "cat" | "head" | "tail" | "wc"
        | "cut" | "tr" | "grep" | "ls" | "readlink" => Ok(()),
        "touch" => {
            // It may create a path but cannot change the contents of an existing policy file.
            batch.unchecked_effects = true;
            Ok(())
        }
        _ => {
            batch.unchecked_mutation();
            Ok(())
        }
    }
}

fn flock_args(
    mut args: &[&str],
    cwd: &Path,
    depth: usize,
    batch: &mut Batch,
) -> Result<(), String> {
    // A named lock can create a file before running the wrapped command.
    batch.unchecked_effects = true;
    while let Some((&flag, tail)) = args.split_first() {
        if flag == "--" {
            args = tail;
            break;
        }
        if !flag.starts_with('-') {
            break;
        }
        args = tail;
        if let Some(long) = flag.strip_prefix("--") {
            let (name, attached) = long
                .split_once('=')
                .map_or((long, false), |(name, _)| (name, true));
            if ["timeout", "wait", "conflict-exit-code", "start", "length"]
                .iter()
                .any(|option| !name.is_empty() && option.starts_with(name))
            {
                if !attached {
                    args = tail.get(1..).ok_or("missing flock option value")?;
                }
            } else if ![
                "shared",
                "exclusive",
                "unlock",
                "nb",
                "nonblocking",
                "close",
                "no-fork",
                "fcntl",
                "verbose",
                "help",
                "version",
            ]
            .iter()
            .any(|option| !name.is_empty() && option.starts_with(name))
            {
                return Err(format!(
                    "docket cannot check flock option {flag}; use unabbreviated options"
                ));
            }
        } else {
            let letters = flag.strip_prefix('-').unwrap_or(flag);
            let (options, value) = letters
                .split_once(['w', 'E'])
                .map_or((letters, None), |(opts, val)| (opts, Some(val)));
            if !options.bytes().all(|byte| b"sxunoFhV".contains(&byte)) {
                return Err(format!(
                    "docket cannot check flock option {flag}; use explicit options"
                ));
            }
            if value == Some("") {
                args = tail.get(1..).ok_or("missing flock option value")?;
            }
        }
    }
    match args {
        [_, "-c" | "--command", script, ..] => inline(script, cwd, depth, batch),
        [_, cmd, tail @ ..] => invocation(cmd, tail, &mut cwd.to_owned(), depth, batch),
        _ => Ok(()),
    }
}

fn shell_args(
    mut args: &[&str],
    cwd: &Path,
    depth: usize,
    batch: &mut Batch,
) -> Result<(), String> {
    while let Some((&flag, tail)) = args.split_first() {
        if flag == "--" || !flag.starts_with('-') {
            break;
        }
        if short(flag, 'c') {
            return inline(
                tail.first().ok_or("missing shell -c command")?,
                cwd,
                depth,
                batch,
            );
        }
        args = if matches!(flag, "-o" | "-O" | "--rcfile" | "--init-file") {
            tail.get(1..).unwrap_or_default()
        } else {
            tail
        };
    }
    batch.unchecked_mutation(); // A shell can read code from stdin or an on-disk script.
    Ok(())
}

fn inline(source: &str, cwd: &Path, depth: usize, batch: &mut Batch) -> Result<(), String> {
    if is_computed(source) {
        return Err("use literal shell text so docket can check the command".into());
    }
    syntax::inspect(source, &mut cwd.to_owned(), depth, batch)
}

fn wrapper(
    program: &str,
    args: &[&str],
    cwd: &Path,
    depth: usize,
    batch: &mut Batch,
) -> Result<(), String> {
    if program == "command"
        && flags(args)
            .take_while(|a| a.starts_with('-'))
            .any(|arg| matches!(arg, "-v" | "-V"))
    {
        return Ok(());
    }
    if program == "xargs" {
        batch.unchecked_mutation();
    }
    if matches!(program, "sudo" | "doas") {
        batch.alias_config = AliasConfig::MayChange;
    }
    let mut cwd = cwd.to_owned();
    let mut remaining = args;
    while let Some((&arg, rest)) = remaining.split_first() {
        let current = remaining;
        remaining = rest;
        if arg == "--" {
            break;
        }
        if program == "env" {
            if let Some(script) = arg
                .strip_prefix("--split-string=")
                .or_else(|| arg.strip_prefix("-S").filter(|rest| !rest.is_empty()))
            {
                return inline(script, &cwd, depth, batch);
            }
            if matches!(arg, "-S" | "--split-string") {
                return inline(
                    rest.first().ok_or("missing env --split-string value")?,
                    &cwd,
                    depth,
                    batch,
                );
            }
            if let Some(dir) = arg.strip_prefix("--chdir=") {
                cwd = cwd.join(dir);
                continue;
            }
            if matches!(arg, "-C" | "--chdir") {
                let (dir, tail) = rest.split_first().ok_or("missing env --chdir directory")?;
                cwd = cwd.join(dir);
                remaining = tail;
                continue;
            }
            if arg.contains('=') && !arg.starts_with('-') {
                if changes_git_env(arg) {
                    batch.unchecked_mutation();
                }
                continue;
            }
        }
        if !arg.starts_with('-') {
            remaining = current;
            break;
        }
        let takes_value = match program {
            "env" => matches!(arg, "-u" | "--unset"),
            "sudo" | "doas" => matches!(arg, "-u" | "--user" | "-g" | "--group" | "-C" | "-D"),
            "exec" => arg == "-a",
            "nice" => matches!(arg, "-n" | "--adjustment"),
            "stdbuf" => matches!(arg, "-i" | "-o" | "-e"),
            "timeout" => timeout_option_value(arg),
            "xargs" => matches!(arg, "-a" | "-d" | "-E" | "-I" | "-L" | "-n" | "-P" | "-s"),
            _ => false,
        };
        if takes_value && let Some((_, tail)) = remaining.split_first() {
            remaining = tail;
        }
    }
    if program == "timeout"
        && let Some((&duration, tail)) = remaining.split_first()
    {
        if is_computed(duration) {
            return Err(
                "use a literal timeout duration so docket can check the wrapped command".into(),
            );
        }
        remaining = tail;
    }
    if let Some((&cmd, args)) = remaining.split_first() {
        if program == "command" && cmd == "cd" {
            return batch.checkout_boundary(|batch| invocation(cmd, args, &mut cwd, depth, batch));
        }
        return invocation(cmd, args, &mut cwd, depth, batch);
    }
    Ok(())
}

fn timeout_option_value(arg: &str) -> bool {
    if let Some(option) = arg.strip_prefix("--") {
        // GNU timeout also accepts unambiguous long option abbreviations.
        !option.is_empty()
            && ["kill-after", "signal"]
                .iter()
                .any(|name| name.starts_with(option))
    } else {
        arg.strip_prefix('-')
            .and_then(|short| short.split_once(['k', 's']))
            .is_some_and(|(_, attached)| attached.is_empty())
    }
}

fn flags<'a>(args: &'a [&'a str]) -> impl Iterator<Item = &'a str> {
    args.iter().copied().take_while(|arg| *arg != "--")
}

fn short(flag: &str, letter: char) -> bool {
    flag.strip_prefix('-').is_some_and(|value| {
        value.contains(letter) && value.bytes().all(|byte| byte.is_ascii_alphabetic())
    })
}

fn long_git_option(flag: &str, full: &str) -> bool {
    flag.starts_with("--") && flag.len() > 2 && full.starts_with(flag)
}

fn changes_git_env(assignment: &str) -> bool {
    let key = assignment
        .split_once('=')
        .map_or(assignment, |(key, _)| key);
    matches!(
        key,
        "GIT_DIR"
            | "GIT_INDEX_FILE"
            | "GIT_WORK_TREE"
            | "GIT_COMMON_DIR"
            | "GIT_CONFIG"
            | "GIT_CONFIG_COUNT"
            | "GIT_CONFIG_GLOBAL"
            | "GIT_CONFIG_SYSTEM"
            | "GIT_CONFIG_NOSYSTEM"
            | "GIT_CONFIG_PARAMETERS"
            | "HOME"
    ) || key.starts_with("GIT_CONFIG_KEY_")
        || key.starts_with("GIT_CONFIG_VALUE_")
}

struct GitLocation<'a> {
    dir: PathBuf,
    global: &'a [&'a str],
    command: &'a [&'a str],
    other_checkout: bool,
}

fn git_location<'a>(original: &'a [&'a str], cwd: &Path) -> Result<GitLocation<'a>, String> {
    let mut args = original;
    let mut dir = cwd.to_owned();
    let mut other_checkout = false;
    while let Some((&flag, tail)) = args.split_first() {
        if !flag.starts_with('-') {
            break;
        }
        args = tail;
        match flag {
            "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace" | "--config-env" => {
                let (value, rest) = args.split_first().ok_or("missing Git option value")?;
                args = rest;
                if flag == "-C" {
                    if !value.is_empty() {
                        dir = dir.join(value);
                    }
                } else if !(matches!(flag, "-c" | "--config-env")
                    && (value.starts_with("user.") || value.starts_with("alias.")))
                {
                    other_checkout = true;
                }
            }
            "--" => break,
            "--no-pager" | "--paginate" | "-p" | "-P" | "--no-optional-locks" => {}
            _ => other_checkout = true,
        }
    }
    let global = original
        .get(..original.len().saturating_sub(args.len()))
        .unwrap_or_default();
    Ok(GitLocation {
        dir,
        global,
        command: args,
        other_checkout,
    })
}

fn git(args: &[&str], cwd: &Path, depth: usize, batch: &mut Batch) -> Result<(), String> {
    limit(depth)?;
    let GitLocation {
        dir,
        global,
        command,
        other_checkout,
    } = git_location(args, cwd)?;
    let Some((&verb, args)) = command.split_first() else {
        return Ok(());
    };
    let has =
        |long, letter| flags(args).any(|arg| long_git_option(arg, long) || short(arg, letter));
    let broad = args.iter().any(|arg| broad_pathspec(arg));
    let computed = args.iter().any(|arg| is_computed(arg));
    let refusal = match verb {
        "reset" if flags(args).any(|arg| long_git_option(arg, "--hard") || is_computed(arg)) => {
            "git reset --hard destroys worktree state."
        }
        "clean" if has("--force", 'f') || computed => {
            "git clean with force can delete untracked work."
        }
        "branch"
            if (has("--delete", 'd') && has("--force", 'f'))
                || flags(args).any(|arg| short(arg, 'D'))
                || computed =>
        {
            "git branch -D force-deletes branches."
        }
        "checkout" | "restore"
            if computed || (broad && (verb != "restore" || !python::restore_index_only(args)?)) =>
        {
            RESTORE
        }
        "push" => return push(args),
        "pull" if matches!(args, ["--dry-run" | "-h" | "--help"]) => return Ok(()),
        "pull" => {
            // Pull is permitted without inspecting revisions that have not been fetched yet.
            batch.unchecked_mutation();
            batch.head_may_change = true;
            return Ok(());
        }
        "stash" if matches!(args, ["list" | "show" | "-h" | "--help", ..]) => return Ok(()),
        "add" | "am" | "apply" | "checkout" | "cherry-pick" | "commit" | "merge" | "mv"
        | "reset" | "restore" | "stash" | "update-index" => {
            // Commit messages and their expansions do not change the staged paths.
            if other_checkout || computed_path(&dir) || (verb != "commit" && computed) {
                return Err("use a checkout directory (or git -C) and literal paths so docket can check for new .py files".into());
            }
            batch.record_git_write(python::git_write(&dir, verb, args)?)?;
            batch.head_may_change |= matches!(verb, "am" | "cherry-pick" | "commit" | "merge")
                || (verb == "stash" && matches!(args, ["branch", ..]));
            return Ok(());
        }
        _ if is_computed(verb) => "use a literal Git subcommand so docket can check the command.",
        "status" | "diff" | "log" | "show" | "rev-parse" | "ls-files" => return Ok(()),
        _ => {
            let uncertain = batch.alias_config == AliasConfig::MayChange
                || global
                    .iter()
                    .any(|flag| *flag == "--config-env" || flag.starts_with("--config-env="));
            if let Some(alias) = git_alias::resolve(cwd, global, verb, uncertain)? {
                let mut expanded = global.to_vec();
                expanded.extend(alias.iter().map(String::as_str));
                expanded.extend_from_slice(args);
                return git(&expanded, cwd, depth.saturating_add(1), batch);
            }
            batch.unchecked_mutation();
            return Ok(());
        }
    };
    Err(refusal.into())
}

fn broad_pathspec(arg: &str) -> bool {
    // A bare colon selects all paths. Long and short magic can anchor the
    // selection at the root or change how Git interprets the pattern.
    let (pattern, literal) = if let Some((magic, pattern)) =
        arg.strip_prefix(":(").and_then(|rest| rest.split_once(')'))
    {
        (pattern, magic.split(',').any(|word| word == "literal"))
    } else if arg == ":" {
        ("", false)
    } else {
        (arg.strip_prefix(":/").unwrap_or(arg), false)
    };
    let pattern = pattern.trim_start_matches("./");
    matches!(pattern, "" | ".") || (!literal && matches!(pattern, "*" | "**" | "**/*"))
}

fn push(args: &[&str]) -> Result<(), String> {
    let protected = |name: &str| {
        let branch = name
            .strip_prefix("refs/heads/")
            .or_else(|| name.strip_prefix("heads/"))
            .unwrap_or(name);
        matches!(branch, "main" | "master")
    };
    if args.iter().any(|arg| {
        protected(
            arg.trim_start_matches('+')
                .rsplit(':')
                .next()
                .unwrap_or_default(),
        )
    }) {
        return Err(PROTECTED_PUSH.into());
    }
    let args = if let ["-u" | "--set-upstream", args @ ..] = args {
        args
    } else {
        args
    };
    if let [remote, refspec] = args
        && !remote.is_empty()
        && !remote.starts_with('-')
        && remote
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        && let Some((from, to)) = refspec.split_once(':')
        && from == to
        && to != "HEAD"
        && !to.is_empty()
        && !to.starts_with('-')
        && to
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._/-".contains(&b))
    {
        return Ok(());
    }
    Err(PUSH_FORM.into())
}
