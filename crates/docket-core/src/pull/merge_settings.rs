//! The merge answer for a project that follows its settings (docket-n0r.3): the rules a build
//! started under, combined with the settings as they are saved now, applied to this pull
//! request. Pure; `receipt::Store` reads the files and the stage log and calls in.

use super::records::{FileList, is_change_document};
use crate::rules::{
    self, Allowance, Fact, Pull, Settings, Stage, Ticket, Why, exception::Exception,
};

/// Dependency manifests and lockfiles. A pull request that touches one may add an outside
/// dependency; the file list has no line counts, so touching one is the whole signal.
const DEPENDENCY_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "package.json",
    "package-lock.json",
    "npm-shrinkwrap.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "bun.lock",
    "bun.lockb",
    "mix.exs",
    "mix.lock",
    "go.mod",
    "go.sum",
    "pyproject.toml",
    "poetry.lock",
    "uv.lock",
    "Pipfile",
    "Pipfile.lock",
    "setup.py",
    "setup.cfg",
    "Gemfile",
    "Gemfile.lock",
    "composer.json",
    "composer.lock",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "Package.swift",
    "Package.resolved",
    "deps.edn",
];

fn is_dependency_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    DEPENDENCY_FILES.contains(&name)
        || name.ends_with(".rockspec")
        || (name.starts_with("requirements")
            && std::path::Path::new(name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("txt")))
}

/// Whether the pull request may add an outside dependency: it touches a dependency manifest
/// or lockfile (either side of a rename). A file list that can't be read in full is unreadable.
pub(super) fn touches_dependencies(files: &FileList) -> Fact {
    let FileList::Complete(files) = files else {
        return Fact::Unreadable;
    };
    Fact::Known(files.iter().any(|file| {
        is_dependency_file(&file.filename)
            || file
                .previous_filename
                .as_deref()
                .is_some_and(is_dependency_file)
    }))
}

/// The pull request's size: lines added plus lines removed across every file, as GitHub
/// reports them, leaving out change documents under `builds/` (both sides of a rename). A file
/// list that can't be read in full, or a counted file without counts, is unreadable.
pub(super) fn changed_lines(files: &FileList) -> Fact<u64> {
    let FileList::Complete(files) = files else {
        return Fact::Unreadable;
    };
    let mut total = 0_u64;
    for file in files {
        if is_change_document(&file.filename)
            && file
                .previous_filename
                .as_deref()
                .is_none_or(is_change_document)
        {
            continue;
        }
        let (Some(added), Some(removed)) = (file.additions, file.deletions) else {
            return Fact::Unreadable;
        };
        total = total.saturating_add(added).saturating_add(removed);
    }
    Fact::Known(total)
}

/// A merge the settings allow without the owner's Approve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsAllowed {
    /// What the merge rests on instead.
    pub allowance: Allowance,
    /// The rule that decided: the Approve setting, its value and the risks that matched.
    pub why: Why,
    /// The ticket record evaluated at this head. Display caches must not reuse the answer after it changes.
    pub ticket_rules: Vec<Exception>,
}

/// What the combined settings say about this pull request: whether they allow it, and the
/// rule that decided either way.
pub(super) struct SettingsAnswer {
    pub allowance: Option<Allowance>,
    pub why: Why,
    pub ticket_rules: Vec<Exception>,
}

/// `None` when the rules are missing (no rule copy, or settings that can't be read and have
/// no last good copy), which means the owner's Approve is needed.
pub(super) fn answer(
    copy: Option<Settings>,
    current: Option<Settings>,
    ticket: Ticket,
    pull: &Pull,
    exceptions: &[Exception],
) -> Option<SettingsAnswer> {
    let rules = copy?.stricter(current?);
    let answer = rules::answer_with_exceptions(&rules, ticket, Some(pull), exceptions);
    let approve = answer
        .stages
        .iter()
        .find(|stage| stage.stage == Stage::MergeApproval)?;
    let review = answer
        .stages
        .iter()
        .find(|stage| stage.stage == Stage::Review)?;
    let mut why = if approve.why.ticket_exception.is_none()
        && review.why.ticket_exception.is_some()
        && answer.approval.review_needed != (rules.review != rules::When::Never)
        && pull.review != rules::Evidence::Met
        && !answer.approval.owner_needed
    {
        &review.why
    } else {
        &approve.why
    }
    .clone();
    if answer.approval.without_owner.is_some()
        && why.ticket_exception.is_some()
        && rules::answer(&rules, ticket, Some(pull))
            .approval
            .without_owner
            .is_some()
    {
        // The exception changed a setting, but the project already allowed this merge.
        why.ticket_exception = None;
    }
    Some(SettingsAnswer {
        allowance: answer.approval.without_owner,
        why,
        ticket_rules: exceptions.to_vec(),
    })
}

#[cfg(test)]
mod tests;
