//! Records-only merges (docket-0my): a pull request whose every changed path is under
//! `tickets/` or `builds/` may merge into the work branch once its required checks pass, without
//! the owner's Approve, where the project turned it on. Everything else keeps its verdict.
use super::receipt::CheckRollup;
use serde::Deserialize;

/// GitHub's pull request file listing stops here; a longer pull request cannot be read in full.
pub const MAX_FILES: u64 = 3000;
/// Entries per page requested from the listing.
pub const PAGE_SIZE: u64 = 100;
/// Record trees (owner decision docket-q-1accdba2dd1b728a): tickets and build documents.
const RECORDS: [&str; 2] = ["tickets", CHANGE_DOCUMENTS];
const CHANGE_DOCUMENTS: &str = "builds";

/// One entry of the pull request's REST file listing. A rename names both paths.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ChangedFile {
    pub filename: String,
    #[serde(default)]
    pub previous_filename: Option<String>,
    /// Lines added and removed in this file, as GitHub reports them. Absent when the listing
    /// did not carry them, which makes the pull request's size unknown.
    #[serde(default)]
    pub additions: Option<u64>,
    #[serde(default)]
    pub deletions: Option<u64>,
}

/// The pull request's complete file list, or the knowledge that it could not be read in full.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileList {
    Complete(Vec<ChangedFile>),
    Unreadable,
}

impl FileList {
    /// Read `changed` entries page by page (1-based). Every page but the last must be
    /// full, the last must hold the remainder, and the total must equal `changed`.
    /// An unknown count, a count above GitHub's cap or any failed page is unreadable.
    pub fn read(
        changed: Option<u64>,
        mut page: impl FnMut(u64) -> Option<Vec<ChangedFile>>,
    ) -> Self {
        let Some(changed) = changed.filter(|n| *n <= MAX_FILES) else {
            return Self::Unreadable;
        };
        let mut files = Vec::new();
        let mut remaining = changed;
        for number in 1..=changed.div_ceil(PAGE_SIZE) {
            let expected = remaining.min(PAGE_SIZE);
            let Some(entries) = page(number) else {
                return Self::Unreadable;
            };
            if u64::try_from(entries.len()) != Ok(expected) {
                return Self::Unreadable;
            }
            files.extend(entries);
            remaining = remaining.saturating_sub(expected);
        }
        Self::Complete(files)
    }
}

/// A path inside `tickets/` or `builds/`, without empty, `.` or `..` components.
#[must_use]
pub fn is_record(path: &str) -> bool {
    under_any(path, &RECORDS)
}

/// A path inside `builds/`: the change documents `closeout.py publish` adds to every pull
/// request. They are not part of the change, so the size risk leaves them out.
#[must_use]
pub fn is_change_document(path: &str) -> bool {
    under_any(path, &[CHANGE_DOCUMENTS])
}

fn under_any(path: &str, roots: &[&str]) -> bool {
    let mut parts = path.split('/');
    parts.next().is_some_and(|top| roots.contains(&top))
        && path.contains('/')
        && parts.all(|part| !matches!(part, "" | "." | ".."))
}

/// Non-empty, and every changed path (both sides of a rename) is a record.
#[must_use]
pub fn only_records(files: &[ChangedFile]) -> bool {
    !files.is_empty()
        && files.iter().all(|file| {
            is_record(&file.filename) && file.previous_filename.as_deref().is_none_or(is_record)
        })
}

/// The checks that block: all but the names listed as advisory (decision 38).
#[must_use]
pub fn required_checks(
    checks: &[CheckRollup],
    advisory: &std::collections::BTreeSet<String>,
) -> Vec<CheckRollup> {
    checks
        .iter()
        .filter(|check| {
            !check
                .name
                .as_ref()
                .or(check.context.as_ref())
                .is_some_and(|name| !name.is_empty() && advisory.contains(name))
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, previous: Option<&str>) -> ChangedFile {
        ChangedFile {
            filename: name.into(),
            previous_filename: previous.map(Into::into),
            ..Default::default()
        }
    }

    #[test]
    fn only_paths_inside_tickets_or_builds_are_records() {
        for path in [
            "tickets/docket-1.md",
            "tickets/sub/x.md",
            "builds/docket-1/report.md",
            "builds/x.md",
        ] {
            assert!(is_record(path), "{path}");
        }
        for path in [
            "tickets",
            "tickets/",
            "Tickets/a.md",
            "ticketsx/a.md",
            "/tickets/a.md",
            "tickets//a.md",
            "tickets/../src/main.rs",
            "tickets/./a.md",
            "tickets/a/",
            "docs/tickets/a.md",
            "builds",
            "builds/",
            "Builds/a.md",
            "buildsx/a.md",
            "builds/../src/main.rs",
            "docs/builds/a.md",
            "src/main.rs",
        ] {
            assert!(!is_record(path), "{path}");
        }
    }

    #[test]
    fn a_rename_counts_both_paths_and_an_empty_list_is_not_records() {
        assert!(only_records(&[file("tickets/a.md", None)]));
        assert!(only_records(&[file("tickets/b.md", Some("tickets/a.md"))]));
        assert!(!only_records(&[file("tickets/a.md", Some("src/main.rs"))]));
        assert!(!only_records(&[file("src/main.rs", Some("tickets/a.md"))]));
        assert!(!only_records(&[
            file("tickets/a.md", None),
            file("README.md", None)
        ]));
        assert!(!only_records(&[]));
        // builds/ alone, or mixed with tickets/, qualifies; one other path disqualifies.
        assert!(only_records(&[file("builds/x-1/report.md", None)]));
        let mixed = [
            file("tickets/a.md", None),
            file("builds/x-1/pr.md", Some("builds/x-1/brief.md")),
        ];
        assert!(only_records(&mixed));
        assert!(!only_records(&[
            mixed[0].clone(),
            mixed[1].clone(),
            file("src/main.rs", None)
        ]));
        assert!(!only_records(&[file("builds/x-1/a.md", Some("docs/a.md"))]));
    }

    fn pages(sizes: &[usize]) -> impl FnMut(u64) -> Option<Vec<ChangedFile>> {
        let sizes = sizes.to_vec();
        move |n| {
            let index = usize::try_from(n).map_or(usize::MAX, |n| n.saturating_sub(1));
            let size = *sizes.get(index)?;
            Some(vec![file("tickets/a.md", None); size])
        }
    }

    #[test]
    fn the_list_must_be_read_in_full() {
        let complete = |list: FileList| match list {
            FileList::Complete(files) => Some(files.len()),
            FileList::Unreadable => None,
        };
        assert_eq!(complete(FileList::read(Some(1), pages(&[1]))), Some(1));
        assert_eq!(
            complete(FileList::read(Some(250), pages(&[100, 100, 50]))),
            Some(250)
        );
        assert_eq!(
            complete(FileList::read(Some(200), pages(&[100, 100]))),
            Some(200)
        );
        assert_eq!(complete(FileList::read(Some(0), pages(&[]))), Some(0));
        assert_eq!(
            complete(FileList::read(Some(3000), pages(&[100; 30]))),
            Some(3000)
        );
        for (changed, sizes) in [
            (None, &[1][..]),
            (Some(3001), &[100; 31][..]),
            (Some(250), &[100, 100][..]),
            (Some(250), &[100, 99, 51][..]),
            (Some(150), &[100, 51][..]),
            (Some(2), &[1, 1][..]),
        ] {
            assert_eq!(
                FileList::read(changed, pages(sizes)),
                FileList::Unreadable,
                "{changed:?} {sizes:?}"
            );
        }
    }

    #[test]
    fn advisory_checks_never_block_and_unnamed_checks_always_do() {
        let check = |name: Option<&str>, context: Option<&str>| CheckRollup {
            name: name.map(Into::into),
            context: context.map(Into::into),
            ..CheckRollup::default()
        };
        let advisory = ["mac".to_owned(), String::new()].into();
        let checks = [
            check(Some("mac"), None),
            check(None, Some("mac")),
            check(Some("Mac"), None),
            check(Some("tests"), None),
            check(None, None),
            check(Some(""), None),
        ];
        let required = required_checks(&checks, &advisory);
        assert_eq!(required, checks[2..].to_vec());
    }
}
