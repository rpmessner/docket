//! Calendar facts from the current checkout and a single ticket history walk.
use crate::{ParseError, Repository, Status, Ticket, codec, parse};
use jiff::civil::Date;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

#[derive(Debug, Serialize)]
pub struct Age<'a> {
    #[serde(flatten)]
    pub ticket: &'a Ticket,
    pub last_commit: Option<String>,
    pub commits: Option<usize>,
    pub last_note: Option<&'a str>,
    pub status_since: Option<String>,
    pub idle_days: Option<i32>,
    pub effective_idle_days: Option<i32>,
    pub idle_basis: Option<IdleBasis>,
    pub age_days: i32,
    pub ready: bool,
    pub dirty: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum IdleBasis {
    Commit,
    Note,
    Created,
}

/// Owner triage queue. An owner reaffirmation resets idleness
/// even before the commit, without guessing idle days for other untracked files.
pub fn triage_order(today: &str, ages: &mut Vec<Age<'_>>) {
    ages.retain(|a| a.ticket.status() != Status::Closed);
    for age in &mut *ages {
        if let Some(days) = notes(&age.ticket.body)
            .filter(|(_, text)| *text == "owner: still wanted")
            .last()
            .and_then(|(date, _)| days_ago(today, date))
            && age.effective_idle_days.is_none_or(|idle| days < idle)
        {
            age.effective_idle_days = Some(days);
            age.idle_basis = Some(IdleBasis::Note);
        }
    }
    ages.sort_by_key(|a| {
        (
            a.ticket.is_backlogged(),
            std::cmp::Reverse(a.effective_idle_days),
            a.ticket.priority,
        )
    });
}

fn effective_idle(
    commits: Option<usize>,
    idle: Option<i32>,
    note: Option<i32>,
    age: i32,
) -> (Option<i32>, Option<IdleBasis>) {
    match (commits, note) {
        (Some(1), Some(days)) => (Some(days), Some(IdleBasis::Note)),
        (Some(1), None) => (Some(age), Some(IdleBasis::Created)),
        _ => (idle, idle.map(|_| IdleBasis::Commit)),
    }
}

fn last_note(body: &str) -> Option<&str> {
    notes(body).last().map(|(date, _)| date)
}

pub(crate) fn notes(body: &str) -> impl Iterator<Item = (&str, &str)> {
    body.lines()
        .skip_while(|line| line.trim_end() != "## Notes")
        .skip(1)
        .take_while(|line| !line.starts_with("## ") && !line.starts_with("# "))
        .filter_map(|line| {
            let (date, rest) = line.strip_prefix("- ")?.split_once(' ')?;
            let (author, _) = rest.split_once(':')?;
            (!author.trim().is_empty() && codec::date(date.into(), "note").is_ok())
                .then_some((date, rest))
        })
}

#[derive(Debug)]
struct Revision<'a> {
    date: &'a str,
    status: Option<Status>,
}

#[derive(Debug, Default)]
struct History<'a> {
    head: String,
    revisions: Vec<Revision<'a>>,
}

impl History<'_> {
    fn status_since(&self, status: Status, created: &str) -> Option<String> {
        // Newest first. A lone imported status is not evidence of its start date.
        let mut since = None;
        for revision in &self.revisions {
            if revision.status? != status {
                return since.map(str::to_owned);
            }
            since = Some(revision.date);
        }
        since.filter(|date| *date == created).map(str::to_owned)
    }
}

fn complete_log(root: &Path) -> Option<String> {
    let main = if root.join(".git").is_file() {
        let Ok(main) = Repository::main_checkout(root) else {
            return None;
        };
        main
    } else {
        root.to_owned()
    };
    if main.join(".git/shallow").try_exists().unwrap_or(true) {
        return None;
    }
    log(root, &[])
}

fn log(root: &Path, revisions: &[&str]) -> Option<String> {
    ticket_log(root, "%x00%cs", revisions, ["tickets/*.md"])
}

fn ticket_log(
    root: &Path,
    format: &str,
    revisions: &[&str],
    paths: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>,
) -> Option<String> {
    // Full-context hunks give us both HEAD bytes and historical frontmatter,
    // without a git show or a dirty check per ticket.
    let Ok(output) = Repository::checkout_git(root)
        .args([
            "-c",
            "diff.suppressBlankEmpty=false",
            "log",
            &format!("--format={format}"),
            "--no-color",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            "--no-show-signature",
            "-U1000000",
        ])
        .args(revisions)
        .arg("--")
        .args(paths)
        .output()
    else {
        return None;
    };
    if !output.status.success() {
        return None;
    }
    let Ok(text) = String::from_utf8(output.stdout) else {
        return None;
    };
    Some(text)
}

fn postimage(patch: &str) -> String {
    patch_image(patch, '+')
}

fn patch_image(patch: &str, side: char) -> String {
    let mut text = String::new();
    let mut added = false;
    for line in patch
        .split_terminator('\n')
        .skip_while(|line| !line.starts_with("@@ "))
    {
        if added && line.starts_with('\\') {
            text.pop();
        }
        added = line.starts_with([' ', side]);
        if let Some(content) = line.strip_prefix([' ', side]) {
            text.push_str(content);
            text.push('\n');
        }
    }
    text
}

fn patches(commit: &str) -> impl Iterator<Item = (&str, &str)> {
    commit
        .split("\ndiff --git a/tickets/")
        .skip(1)
        .filter_map(|patch| {
            let (id, _) = patch.split_once(".md b/tickets/")?;
            Some((id, patch))
        })
}

// Check needs only the newest image, not every historical ticket's status.
pub(crate) fn ticket_heads(root: &Path) -> Option<BTreeMap<String, String>> {
    // Follow merge results, not competing side-branch versions. An unborn
    // HEAD has no images: even the first ticket can be overdue.
    let log = log(root, &["--first-parent", "--ignore-missing", "HEAD"])?;
    let mut heads = BTreeMap::new();
    for (id, patch) in log.split('\0').flat_map(patches) {
        // A permissions-only change has no blob change. Keep looking for the bytes.
        if patch.contains("\nold mode ") && !patch.contains("\nindex ") {
            continue;
        }
        heads
            .entry(id.to_owned())
            .or_insert_with(|| postimage(patch));
    }
    Some(heads)
}

fn histories(log: &str) -> BTreeMap<&str, History<'_>> {
    let mut files = BTreeMap::<_, History<'_>>::new();
    for commit in log.split('\0').skip(1) {
        let Some(date) = commit.lines().next() else {
            continue;
        };
        for (id, patch) in patches(commit) {
            let history = files.entry(id).or_default();
            let text = postimage(patch);
            let status = parse(&text).map_or(None, |ticket| Some(ticket.status()));
            if history.revisions.is_empty() {
                history.head = text;
            }
            history.revisions.push(Revision { date, status });
        }
    }
    files
}

/// First-parent Git positions for the current closures of the requested tickets.
/// The committer clock interleaves projects; position preserves order within one
/// project even if several commits share a second or its clock went backwards.
/// Uncommitted closures have no position.
#[must_use]
pub fn closure_order(repo: &Repository, days: &[&str]) -> BTreeMap<String, (i64, usize)> {
    let candidates: BTreeMap<_, _> = repo
        .list(Some("closed"), None)
        .into_iter()
        .filter(|ticket| ticket.ticket_type != crate::TicketType::Epic)
        .filter_map(|ticket| {
            let day = ticket.closed.as_deref()?;
            days.contains(&day).then_some((ticket.id.as_str(), day))
        })
        .collect();
    closure_order_for(&repo.root, &candidates)
}

/// Read only Git history, using the caller's snapshot of current closures.
#[must_use]
pub fn closure_order_for(
    root: &Path,
    candidates: &BTreeMap<&str, &str>,
) -> BTreeMap<String, (i64, usize)> {
    if candidates.is_empty() {
        return BTreeMap::new();
    }
    let log = ticket_log(
        root,
        "%x00%ct",
        &[
            "--first-parent",
            "--diff-merges=first-parent",
            "-G^(closed|status):",
            "--ignore-missing",
            "HEAD",
        ],
        candidates.keys().map(|id| format!("tickets/{id}.md")),
    );
    let mut clocks = BTreeMap::<&str, i64>::new();
    let mut out = BTreeMap::new();
    for (index, commit) in log
        .as_deref()
        .unwrap_or_default()
        .split('\0')
        .skip(1)
        .enumerate()
    {
        let Some(line) = commit.lines().next() else {
            continue;
        };
        let Ok(at) = line.parse::<i64>() else {
            continue;
        };
        for (id, patch) in patches(commit) {
            let Some(&day) = candidates.get(id).filter(|_| !out.contains_key(id)) else {
                continue;
            };
            let closed_on_day = |mark| {
                parse(&patch_image(patch, mark)).is_ok_and(|ticket| {
                    ticket.status() == Status::Closed && ticket.closed.as_deref() == Some(day)
                })
            };
            if closed_on_day('+') && !closed_on_day('-') {
                let latest = clocks.entry(day).or_insert(at);
                *latest = at.min(*latest);
                out.insert(id.to_owned(), (*latest, usize::MAX.saturating_sub(index)));
            }
        }
    }
    out
}

/// Project a note or status date onto the same calendar as `Repository::ages`.
#[must_use]
pub fn days_ago(today: &str, date: &str) -> Option<i32> {
    let Ok(count) = today.parse().and_then(|today| days(today, date)) else {
        return None;
    };
    Some(count)
}

fn days(today: Date, date: &str) -> Result<i32, jiff::Error> {
    Ok(today.since(date.parse::<Date>()?)?.get_days())
}

impl Repository {
    /// Enrich a normal list without changing its order or consulting live sessions.
    /// # Errors
    /// Returns a date error for an invalid reference day.
    pub fn ages(
        &self,
        today: &str,
        status: Option<&str>,
        kind: Option<&str>,
    ) -> Result<Vec<Age<'_>>, ParseError> {
        self.ages_with_live(today, status, kind, None)
    }

    /// # Errors
    /// Returns a parse error for an invalid date.
    pub fn ages_with_live(
        &self,
        today: &str,
        status: Option<&str>,
        kind: Option<&str>,
        live: Option<&BTreeSet<String>>,
    ) -> Result<Vec<Age<'_>>, ParseError> {
        let today = codec::date(today.into(), "--today")?
            .parse::<Date>()
            .map_err(|error| ParseError::new("--today", &error.to_string()))?;
        let offset = |date: &str| {
            let Ok(count) = days(today, date) else {
                return None;
            };
            Some(count)
        };
        let log = complete_log(&self.root);
        let files = histories(log.as_deref().unwrap_or_default());
        let ready: BTreeSet<_> = self
            .ready_with_live(None, None, live)
            .into_iter()
            .map(|ticket| &ticket.id)
            .collect();
        self.list(status, kind)
            .into_iter()
            .map(|ticket| {
                let history = files
                    .get(ticket.id.as_str())
                    .filter(|file| !file.head.is_empty());
                let last = history.and_then(|file| file.revisions.first());
                let commits = history.map(|file| file.revisions.len());
                let last_note = last_note(&ticket.body);
                let age_days = days(today, &ticket.created)
                    .map_err(|error| ParseError::new("created", &error.to_string()))?;
                let idle_days = last.and_then(|rev| offset(rev.date));
                let note_days = last_note.and_then(offset);
                let (effective_idle_days, idle_basis) =
                    effective_idle(commits, idle_days, note_days, age_days);
                Ok(Age {
                    ticket,
                    last_commit: last.map(|rev| rev.date.into()),
                    commits,
                    last_note,
                    status_since: history
                        .and_then(|file| file.status_since(ticket.status(), &ticket.created)),
                    idle_days,
                    effective_idle_days,
                    idle_basis,
                    age_days,
                    ready: ready.contains(&ticket.id),
                    dirty: history.and_then(|file| {
                        let path = self.root.join("tickets").join(format!("{}.md", ticket.id));
                        fs::read_to_string(path).map_or(None, |text| Some(text != file.head))
                    }),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    #[test]
    fn closure_order_follows_closes_not_numbers_or_later_edits() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let git = |args: &[&str]| {
            let output = Repository::checkout_git(root)
                .args([
                    "-c",
                    "user.name=Example",
                    "-c",
                    "user.email=example@example.invalid",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .env("GIT_COMMITTER_DATE", "2026-12-28T14:00:00Z")
                .env("GIT_AUTHOR_DATE", "2026-12-28T14:00:00Z")
                .output()
                .unwrap();
            assert!(output.status.success(), "{args:?}: {:?}", output.stderr);
        };
        git(&["init", "--initial-branch=main"]);
        fs::create_dir(root.join("tickets")).unwrap();
        let write = |id: &str, closed: bool, title: &str| {
            let mut ticket = include_str!("../tests/fixtures/complete.ticket")
                .replace("test-1", id)
                .replace("Read me", title);
            if closed {
                ticket = ticket
                    .replace("status: open", "status: closed")
                    .replace("closed: null", "closed: 2026-12-28")
                    .replace("close_reason: null", "close_reason: Shipped");
            }
            fs::File::create(root.join("tickets").join(format!("{id}.md")))
                .unwrap()
                .write_all(ticket.as_bytes())
                .unwrap();
        };
        let commit = |message| {
            git(&["add", "tickets"]);
            git(&["commit", "-m", message]);
        };
        write("test-1", false, "First ticket");
        write("test-9", false, "Ninth ticket");
        commit("Seed tickets");
        write("test-9", true, "Ninth ticket");
        commit("Close ninth");
        git(&["switch", "-c", "close-first"]);
        write("test-1", true, "First ticket");
        commit("Close first");
        git(&["switch", "main"]);
        git(&["merge", "--no-ff", "-m", "Merge the close", "close-first"]);
        write("test-9", true, "Edited ninth title");
        commit("Edit the older closure");
        write("test-2", true, "Not committed");
        let repo = Repository::load(root).unwrap();
        let order = closure_order(&repo, &["2026-12-28"]);
        let mut ids: Vec<_> = order.into_iter().collect();
        ids.sort_by_key(|(_, order)| std::cmp::Reverse(*order));
        assert_eq!(
            ids.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(),
            ["test-1", "test-9"]
        );
    }

    #[test]
    fn only_a_single_commit_defers_to_note_or_creation() {
        use IdleBasis::{Commit, Created, Note};
        assert_eq!(
            effective_idle(Some(1), Some(2), Some(14), 21),
            (Some(14), Some(Note))
        );
        assert_eq!(
            effective_idle(Some(1), Some(2), Some(1), 21),
            (Some(1), Some(Note))
        );
        assert_eq!(
            effective_idle(Some(1), Some(2), None, 21),
            (Some(21), Some(Created))
        );
        assert_eq!(
            effective_idle(Some(2), Some(2), Some(14), 21),
            (Some(2), Some(Commit))
        );
        assert_eq!(effective_idle(None, None, Some(14), 21), (None, None));
    }

    #[test]
    fn notes_use_file_order_and_stop_at_next_section() {
        let body = "## Notes\n- 2026-04-02 Jo: first\n- 2026-03-31 A B: last\n- 2026-02-29 Jo: invalid\n## Other\n- 2026-04-03 Jo: ignored";
        assert_eq!(last_note(body), Some("2026-03-31"));
        assert_eq!(last_note("- 2026-03-31 Jo: outside"), None);
    }

    #[test]
    fn full_context_keeps_only_new_bytes_and_respects_missing_newline() {
        let log = "\x002026-03-01\n\ndiff --git a/tickets/a-1.md b/tickets/a-1.md\n--- a/tickets/a-1.md\n+++ b/tickets/a-1.md\n@@ -1,2 +1,2 @@\n first\n-old\n+new\n\\ No newline at end of file\n";
        let files = histories(log);
        let file = files.get("a-1").expect("ticket patch");
        assert_eq!(file.head, "first\nnew");
        assert_eq!(file.status_since(Status::Open, "2026-03-01"), None);
    }
}
