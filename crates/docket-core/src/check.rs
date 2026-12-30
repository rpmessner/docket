//! Check tickets, legacy folders and either staged document additions or the working tree.
use crate::{Repository, RepositoryError, config::Config, layout};
use serde::Serialize;
use std::{collections::BTreeMap, fs, num::NonZeroUsize, path::Path, process::Command};

#[derive(Debug, Serialize)]
pub struct Finding {
    pub file: String,
    pub reason: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}
#[derive(Debug, Serialize)]
pub struct Report {
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub foreign_blockers: BTreeMap<String, crate::ForeignBlocker>,
    pub valid: bool,
    pub errors: Vec<Finding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legacy_skipped: Option<NonZeroUsize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}
fn ticket_error(root: &Path, error: RepositoryError) -> Finding {
    let (path, reason) = match error {
        RepositoryError::Io { path, source } => (path, source.to_string()),
        RepositoryError::Parse { path, source } => (path, source.to_string()),
        RepositoryError::Invalid { path, reason } => (path, reason),
    };
    Finding {
        file: path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string(),
        reason,
        command: None,
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Indexed,
    Added,
    Untracked,
}

fn git_documents(
    root: &Path,
    verb: &str,
    args: &[&str],
    include: impl Fn(&str) -> bool,
) -> Result<BTreeMap<String, Origin>, String> {
    let out = Command::new("git")
        .current_dir(root)
        .arg(verb)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("git {verb} exited {}", out.status));
    }
    Ok(out
        .stdout
        .split(|b| *b == 0)
        .filter_map(|entry| {
            // ls-files -t prefixes each path with a status letter and a space.
            let (bytes, origin) = match entry {
                [b'?', b' ', rest @ ..] if verb == "ls-files" => (rest, Origin::Untracked),
                [_, b' ', rest @ ..] if verb == "ls-files" => (rest, Origin::Indexed),
                _ => (entry, Origin::Added),
            };
            let mut parts = bytes.rsplitn(2, |b| *b == b'.');
            parts
                .next()
                .is_some_and(|ext| {
                    ext.eq_ignore_ascii_case(b"md") || ext.eq_ignore_ascii_case(b"html")
                })
                .then_some(())?;
            let stem = parts.next()?;
            if stem.is_empty() || stem.ends_with(b"/") {
                return None;
            }
            let Ok(path) = std::str::from_utf8(bytes) else {
                let invalid = format!("invalid UTF-8 document path: {bytes:?}");
                return include(&invalid).then_some((invalid, origin));
            };
            if !include(path) {
                return None;
            }
            // The index still lists unstaged deletions. Keep dangling symlinks.
            if origin == Origin::Indexed
                && let Err(e) = fs::symlink_metadata(root.join(path))
                && e.kind() == std::io::ErrorKind::NotFound
            {
                return None;
            }
            Some((path.to_owned(), origin))
        })
        .collect())
}
fn legacy_folder<'a>(config: &'a Config, file: &str) -> Option<&'a String> {
    config
        .docs
        .legacy
        .iter()
        .find(|dir| Path::new(file).starts_with(dir))
}

fn document_paths(
    root: &Path,
    all: bool,
    config: &Config,
) -> Result<BTreeMap<String, Origin>, String> {
    let legacy = !config.docs.legacy.is_empty();
    let mut paths = BTreeMap::new();
    if all || legacy {
        paths = git_documents(
            root,
            "ls-files",
            &["-t", "--cached", "--others", "--exclude-standard", "-z"],
            |file| all || legacy_folder(config, file).is_some(),
        )?;
    }
    if !all || legacy {
        // Index membership alone cannot distinguish HEAD paths from staged additions.
        let added = git_documents(
            root,
            "diff",
            &[
                "--cached",
                "--name-only",
                "-z",
                "--no-renames",
                "--diff-filter=A",
            ],
            |file| !all || paths.contains_key(file),
        )?;
        paths.extend(added);
    }
    Ok(paths)
}

fn documents(
    paths: BTreeMap<String, Origin>,
    config: &Config,
    prefix: Option<&str>,
    errors: &mut Vec<Finding>,
) -> Option<NonZeroUsize> {
    let allow = match layout::allowances(&config.docs.allow) {
        Ok(set) => set,
        Err(reason) => {
            errors.push(Finding {
                file: "docs.allow".into(),
                reason,
                command: None,
            });
            return None;
        }
    };
    let mut skipped = 0_usize;
    for (file, origin) in paths {
        let parts = file.split('/').collect::<Vec<_>>();
        if layout::allowed(&parts) || allow.is_match(&file) {
            continue;
        }
        let reason = if let Some(dir) = legacy_folder(config, &file) {
            if origin == Origin::Indexed {
                skipped = skipped.saturating_add(1);
                continue;
            }
            format!("{dir} is a legacy folder: existing files can be edited, new files are refused")
        } else {
            "not a document layout path".into()
        };
        errors.push(Finding {
            command: Some(layout::suggest(&parts, prefix)),
            file,
            reason,
        });
    }
    NonZeroUsize::new(skipped)
}
fn calls_foreman(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|text| {
        text.lines().any(|line| {
            let command = line.split('#').next().unwrap_or_default();
            let mut words = command.split_whitespace();
            words.any(|w| {
                Path::new(w)
                    .file_name()
                    .is_some_and(|name| name == "foreman")
            }) && words.next() == Some("check")
        })
    })
}
fn foreman_hook(root: &Path) -> bool {
    let hook = Command::new("git")
        .current_dir(root)
        .args([
            "rev-parse",
            "--path-format=absolute",
            "--git-path",
            "hooks/pre-commit",
        ])
        .output();
    hook.is_ok_and(|out| {
        out.status.success()
            && String::from_utf8(out.stdout)
                .is_ok_and(|path| calls_foreman(Path::new(path.trim_end_matches('\n'))))
    }) || ["lefthook.yml", "lefthook.yaml", ".lefthook.yml"]
        .iter()
        .any(|file| calls_foreman(&root.join(file)))
}
/// Validate the current checkout without changing the working tree or index.
#[must_use]
pub fn check(root: &Path) -> Report {
    validate(root, false, false)
}

/// Include tracked and non-ignored untracked documents on disk.
#[must_use]
pub fn check_all(root: &Path) -> Report {
    validate(root, true, false)
}

/// Include advisory Herdr diagnostics only for an explicit CLI check.
#[must_use]
pub fn check_claims(root: &Path, all: bool) -> Report {
    validate(root, all, true)
}

#[must_use]
pub fn finished_notice(id: &str, count: usize) -> String {
    let work = if count == 1 {
        "1 ticket is".to_owned()
    } else {
        format!("all {count} tickets are")
    };
    format!("epic {id}: {work} closed; close it or add work")
}

fn check_proposals(repo: &Repository, errors: &mut Vec<Finding>, warnings: &mut Vec<String>) {
    for ticket in repo.list(None, None) {
        if let Some(mut problem) = crate::work_approval::incomplete(ticket) {
            if let Some(reason) = problem.take_visual_line_error() {
                errors.push(Finding {
                    file: format!("tickets/{}.md", ticket.id),
                    reason: reason.into(),
                    command: None,
                });
            }
            if !problem.gaps.is_empty() && repo.waiting_for_approval(ticket) {
                warnings.push(problem.to_string());
            }
        }
        if !repo.board_active() && ticket.unmarked() {
            warnings.push(format!(
                "ticket {} has no Go; run docket park-unmarked",
                ticket.id
            ));
        }
    }
}

fn warn_closed_parents(repo: &Repository, warnings: &mut Vec<String>) {
    for child in repo.list(None, None) {
        if matches!(
            child.status(),
            crate::Status::Open | crate::Status::InProgress
        ) && let Some(parent) = child.parent.as_deref().and_then(|id| repo.get(id))
            && parent.status() == crate::Status::Closed
            && parent.ticket_type != crate::TicketType::Epic
        {
            warnings.push(format!(
                "open ticket {} has closed parent {}",
                child.id, parent.id
            ));
        }
    }
}

fn warn_finished(repo: &Repository, warnings: &mut Vec<String>) {
    let mut finished = repo
        .list(None, Some("epic"))
        .into_iter()
        .filter_map(|epic| {
            repo.finished_epic(&epic.id)
                .map(|count| finished_notice(&epic.id, count))
        })
        .peekable();
    if finished.peek().is_some() && Repository::is_main_checkout(&repo.root).unwrap_or(false) {
        warnings.extend(finished);
    }
}

fn warn_missing_steering(
    repo: &Repository,
    warnings: &mut Vec<String>,
) -> Result<(), RepositoryError> {
    for id in repo.unreadable_hold_ids() {
        warnings.push(format!(
            "hold for {id} is unreadable; update docket to read it"
        ));
    }
    if (repo.has_missing_steering() || repo.unknown_holds().next().is_some())
        && Repository::is_main_checkout(&repo.root)?
    {
        for id in repo.unknown_holds() {
            warnings.push(format!(
                "hold for missing ticket {id}; run docket release {id}"
            ));
        }
        for id in repo.unknown_go() {
            warnings.push(format!(
                "go mark for missing ticket {id}; owner can run docket check --clean-go --owner"
            ));
        }
    }
    Ok(())
}

fn warn_unpublished(root: &Path, warnings: &mut Vec<String>) {
    use std::time::{Duration, SystemTime};

    let Ok(main) = Repository::main_checkout(root) else {
        return;
    };
    let tickets = main.join("tickets");
    if !tickets.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return;
    }
    let Ok(entries) = fs::read_dir(tickets) else {
        return;
    };
    let now = SystemTime::now();
    let mut old = BTreeMap::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if let Some(id) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".md"))
            && crate::valid_id(id)
            && let Ok(meta) = entry.metadata()
            && meta.is_file()
            && let Ok(modified) = meta.modified()
            && let Ok(age) = now.duration_since(modified)
            && age > Duration::from_hours(24)
        {
            old.insert(id.to_owned(), (path, age));
        }
    }
    if old.is_empty() {
        return;
    }
    let Some(heads) = crate::ages::ticket_heads(&main) else {
        return;
    };
    for (id, (path, age)) in old {
        if let Ok(text) = fs::read_to_string(path)
            && heads.get(&id) != Some(&text)
        {
            let hours = age.as_secs() / 3600;
            warnings.push(format!("ticket {id} has been uncommitted for {hours} hours; publish it in a records pull request"));
        }
    }
}

fn check_branches(repo: &Repository, errors: &mut Vec<Finding>, warnings: &mut Vec<String>) {
    let root = &repo.root;
    let branches = Repository::branches(root);
    let policy = &repo.config.branch_policy;
    // Check the candidate config, not an older cached config that this edit may fix.
    let registered = if repo.config.work_branch.is_none()
        && !policy.release_branches.is_empty()
        && branches
            .as_ref()
            .map_or(true, |branches| branches.code_repo.is_none())
        && let Ok(Some((_, name))) = crate::repository::work_branch::registered(root)
    {
        Some(name)
    } else {
        None
    };
    let work = repo
        .config
        .work_branch
        .as_deref()
        .or(registered.as_deref())
        .or(match &branches {
            Ok(branches) => Some(branches.default_branch.as_str()),
            Err(_unresolved) => None,
        });
    if let Some(reason) = policy.problem(work) {
        errors.push(Finding {
            file: "docket.toml".into(),
            reason: reason.into(),
            command: None,
        });
    }
    if let Ok(branches) = branches {
        warnings.extend(branches.warnings_at(root, jiff::Timestamp::now()));
    }
}

fn validate(root: &Path, all: bool, claims: bool) -> Report {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut foreign_blockers = BTreeMap::new();
    let repo = match Repository::load(root) {
        Ok(repo) => {
            check_branches(&repo, &mut errors, &mut warnings);
            for ticket in repo.list(None, None) {
                foreign_blockers.extend(ticket.foreign_blockers.clone());
            }
            for (id, reason) in &repo.dependency_errors {
                errors.push(Finding {
                    file: format!("tickets/{id}.md"),
                    reason: reason.clone(),
                    command: None,
                });
            }
            if let Err(e) = repo.check_records() {
                errors.push(ticket_error(root, e));
            }
            if let Err(e) = warn_missing_steering(&repo, &mut warnings) {
                errors.push(ticket_error(root, e));
            }
            warn_unpublished(root, &mut warnings);
            warn_finished(&repo, &mut warnings);
            check_proposals(&repo, &mut errors, &mut warnings);
            warn_closed_parents(&repo, &mut warnings);
            for (closed, blocker) in repo.review_edges() {
                warnings.push(format!("closed ticket {closed} has open blocker {blocker}"));
            }
            for id in &repo.conflicts {
                warnings.push(format!("Backlog ticket {id} has a Go mark; owner can run docket go {id} --clear --owner"));
            }
            for id in repo.stale_go() {
                warnings.push(format!("stale go mark on closed ticket {id}. Coordinators only: once closed in the main checkout, run docket check --clean-closed {id} there to remove only this mark."));
            }
            Some(repo)
        }
        Err(e) => {
            errors.push(ticket_error(root, e));
            None
        }
    };
    if claims && let Some(repo) = repo.as_ref().filter(|repo| !repo.board_active()) {
        let claimed = repo.list(Some("in_progress"), None);
        let snapshot = crate::herdr::snapshot();
        let ids = snapshot.as_ref().map(|s| s.building_ids_for(repo));
        let marks = match &ids {
            Ok(live) => repo.ready_go_with_live(None, None, Some(live)).len(),
            Err(_) => repo.ready_go(None, None).len(),
        };
        let name = root
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("this repo");
        match crate::coordinator::Config::read() {
            Ok(config) => {
                let route = config.resolve(root, &snapshot);
                if let Some(warning) = route.warning(name, marks, 0) {
                    warnings.push(warning);
                }
            }
            Err(e) => warnings.push(format!("Cannot read coordinator config: {e}")),
        }
        if !claimed.is_empty() {
            match ids {
                Ok(ids) => warnings.extend(
                    claimed
                        .into_iter()
                        .filter(|ticket| crate::graph::stale_claim(ticket, Some(&ids)))
                        .map(|ticket| format!("{}: claimed, nothing running", ticket.id)),
                ),
                Err(_) => {
                    warnings.push("Herdr unavailable; build liveness unknown".into());
                }
            }
        }
    }
    let stage = repo
        .as_ref()
        .is_some_and(|repo| repo.list(None, None).iter().any(|t| t.stage.is_some()));
    if stage && foreman_hook(root) {
        warnings.push("foreman check rejects the stage key; switch hooks to docket check".into());
    }
    let legacy_skipped = check_documents(root, all, repo.as_ref(), &mut errors, &mut warnings);
    Report {
        legacy_skipped,
        foreign_blockers,
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}

fn check_documents(
    root: &Path,
    all: bool,
    repo: Option<&Repository>,
    errors: &mut Vec<Finding>,
    warnings: &mut Vec<String>,
) -> Option<NonZeroUsize> {
    let fallback;
    let (config, prefix) = if let Some(repo) = repo {
        (&repo.config, repo.prefix())
    } else {
        let Ok(config) = Config::load(root) else {
            // Repository::load already reported the failure.
            return None;
        };
        fallback = config;
        (&fallback, fallback.prefix.as_deref())
    };
    match document_paths(root, all, config) {
        Ok(paths) => return documents(paths, config, prefix, errors),
        Err(reason) if all => errors.push(Finding {
            file: ".".into(),
            reason,
            command: None,
        }),
        Err(reason) => warnings.push(format!("document layout check skipped: {reason}")),
    }
    None
}
