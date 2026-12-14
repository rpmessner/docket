//! Check tickets and either staged document additions or the working tree.
use crate::{Repository, RepositoryError, config::Config, layout};
use serde::Serialize;
use std::{fs, num::NonZeroUsize, path::Path, process::Command};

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
    pub foreign_blockers: std::collections::BTreeMap<String, crate::ForeignBlocker>,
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
fn document_paths(root: &Path, all: bool) -> Result<Vec<String>, String> {
    let (verb, args) = if all {
        (
            "ls-files",
            [
                "--cached",
                "--others",
                "--exclude-standard",
                "--deduplicate",
                "-z",
            ],
        )
    } else {
        (
            "diff",
            [
                "--cached",
                "--name-only",
                "-z",
                "--no-renames",
                "--diff-filter=A",
            ],
        )
    };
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
        .filter(|s| {
            let mut parts = s.rsplitn(2, |b| *b == b'.');
            parts.next().is_some_and(|ext| {
                ext.eq_ignore_ascii_case(b"md") || ext.eq_ignore_ascii_case(b"html")
            }) && parts
                .next()
                .is_some_and(|stem| !stem.is_empty() && !stem.ends_with(b"/"))
        })
        .filter_map(|bytes| {
            let Ok(path) = std::str::from_utf8(bytes) else {
                return Some(format!("invalid UTF-8 document path: {bytes:?}"));
            };
            // The index still lists unstaged deletions. Keep dangling symlinks.
            if all
                && let Err(e) = fs::symlink_metadata(root.join(path))
                && e.kind() == std::io::ErrorKind::NotFound
            {
                return None;
            }
            Some(path.to_owned())
        })
        .collect())
}
fn documents(
    paths: Vec<String>,
    config: &Config,
    prefix: Option<&str>,
    errors: &mut Vec<Finding>,
) -> Option<NonZeroUsize> {
    let allow = match layout::allowances(&config.docs.allow) {
        Ok(set) => set,
        Err(e) => {
            errors.push(Finding {
                file: "docs.allow".into(),
                reason: e.to_string(),
                command: None,
            });
            return None;
        }
    };
    let mut skipped = 0_usize;
    for file in paths {
        let parts = file.split('/').collect::<Vec<_>>();
        if layout::allowed(&parts) || allow.is_match(&file) {
            continue;
        }
        if config
            .docs
            .legacy
            .iter()
            .any(|dir| Path::new(&file).starts_with(dir))
        {
            skipped = skipped.saturating_add(1);
            continue;
        }
        errors.push(Finding {
            command: Some(layout::suggest(&parts, prefix)),
            file,
            reason: "not a document layout path".into(),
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

fn warn_missing_steering(
    repo: &Repository,
    warnings: &mut Vec<String>,
) -> Result<(), RepositoryError> {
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

fn validate(root: &Path, all: bool, claims: bool) -> Report {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut foreign_blockers = std::collections::BTreeMap::new();
    let repo = match Repository::load(root) {
        Ok(repo) => {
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
            if let Err(e) = warn_missing_steering(&repo, &mut warnings) {
                errors.push(ticket_error(root, e));
            }
            for id in repo.stale_go() {
                warnings.push(format!("stale go mark on closed ticket {id}; owner can run docket check --clean-go --owner"));
            }
            Some(repo)
        }
        Err(e) => {
            errors.push(ticket_error(root, e));
            None
        }
    };
    if claims && let Some(repo) = &repo {
        let claimed = repo.list(Some("in_progress"), None);
        let snapshot = crate::herdr::snapshot();
        let ids = snapshot
            .as_ref()
            .map(|s| crate::herdr::building_ids(&s.builds));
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
    let questions = root.join("questions").is_dir();
    if (stage || questions) && foreman_hook(root) {
        if stage {
            warnings
                .push("foreman check rejects the stage key; switch hooks to docket check".into());
        }
        if questions {
            warnings.push("foreman check rejects questions/; switch hooks to docket check".into());
        }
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
    let mut legacy_skipped = None;
    match document_paths(root, all) {
        Ok(paths) => {
            if let Some(repo) = repo {
                legacy_skipped = documents(paths, &repo.config, repo.prefix(), errors);
            } else if let Ok(config) = Config::load(root) {
                legacy_skipped = documents(paths, &config, config.prefix.as_deref(), errors);
            }
        }
        Err(reason) if all => errors.push(Finding {
            file: ".".into(),
            reason,
            command: None,
        }),
        Err(reason) => warnings.push(format!("document layout check skipped: {reason}")),
    }
    if !all && legacy_skipped.is_some() {
        warnings.push("New documents staged in legacy folders. Use `docket doc path` to choose their location.".into());
    }
    legacy_skipped
}
