//! Recorded pull requests for projects whose work branch is not the default branch.
//!
//! A pull request counts as from Docket when its head branch follows
//! `<kind>/<prefix>-<ticket id>-<slug>` and names an existing ticket in the
//! ticket folder, or when the owner deliberately recorded its canonical URL
//! in the committed `recorded-pulls.txt` file in the ticket folder.
use super::{receipt::Verdict, rules::Rules};
use crate::{
    Repository, RepositoryError,
    forge::pull_identity,
    repository::{invalid, io as repo_io},
};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Write as _},
    path::{Path, PathBuf},
};

pub const FILE: &str = "recorded-pulls.txt";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recorded {
    urls: BTreeSet<String>,
    prefix: Option<String>,
    tickets: BTreeSet<String>,
}

pub(super) fn main_root(root: &Path) -> Result<PathBuf, Verdict> {
    if root.join(".git").is_file() {
        Repository::main_checkout(root).map_err(|_error| Verdict::Unavailable)
    } else {
        Ok(root.to_path_buf())
    }
}

fn parse_committed(bytes: &[u8]) -> Result<BTreeSet<String>, Verdict> {
    let text = std::str::from_utf8(bytes).map_err(|_error| Verdict::Malformed)?;
    let body = text.strip_suffix('\n').unwrap_or(text);
    if body.is_empty() {
        return Ok(BTreeSet::new());
    }
    let mut urls = BTreeSet::new();
    for line in body.split('\n') {
        if line.is_empty() || line.trim() != line || pull_identity(line).is_none() {
            return Err(Verdict::Malformed);
        }
        urls.insert(line.to_ascii_lowercase());
    }
    Ok(urls)
}

/// The revision whose committed `recorded-pulls.txt` counts. Linked projects and
/// projects whose work branch is the default read the main checkout's `HEAD`. Another
/// unlinked work branch reads its own local ref, so the checkout's branch cannot hide
/// a record. A missing local ref has no committed records (`None`); it never falls back
/// to `HEAD`.
fn record_revision(main: &Path) -> Result<Option<String>, Verdict> {
    match Rules::resolve(main) {
        Rules::WorkBranch {
            branch,
            linked: false,
            ..
        } => {
            let reference = format!("refs/heads/{branch}");
            let exists = Repository::checkout_git(main)
                .args(["show-ref", "--verify", "--quiet", &reference])
                .status()
                .map_err(|_error| Verdict::Unavailable)?;
            Ok(exists.success().then_some(reference))
        }
        Rules::Unresolved(_) => Err(Verdict::WorkBranchUnresolved),
        Rules::Open | Rules::OpenConfigured { .. } | Rules::WorkBranch { linked: true, .. } => {
            Ok(Some("HEAD".to_owned()))
        }
    }
}

fn read_committed_bytes(main: &Path, rev: &str) -> Result<Option<Vec<u8>>, Verdict> {
    let entry = Repository::checkout_git(main)
        .args(["ls-tree", "--full-tree", rev, "--", FILE])
        .output()
        .map_err(|_error| Verdict::Unavailable)?;
    if !entry.status.success() {
        return Err(Verdict::Unavailable);
    }
    if entry.stdout.is_empty() {
        return Ok(None);
    }
    let line = std::str::from_utf8(&entry.stdout).map_err(|_error| Verdict::Malformed)?;
    let mut fields = line.split_whitespace();
    let (Some("100644" | "100755"), Some("blob"), Some(oid)) =
        (fields.next(), fields.next(), fields.next())
    else {
        return Err(Verdict::Malformed);
    };
    let blob = Repository::checkout_git(main)
        .args(["cat-file", "blob", oid])
        .output()
        .map_err(|_error| Verdict::Unavailable)?;
    if !blob.status.success() {
        return Err(Verdict::Unavailable);
    }
    Ok(Some(blob.stdout))
}

fn read_ticket_ids(main: &Path) -> Result<BTreeSet<String>, Verdict> {
    let dir = main.join("tickets");
    match dir.symlink_metadata() {
        Ok(meta) if meta.is_dir() => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Ok(_) | Err(_) => return Err(Verdict::Unavailable),
    }
    let mut ids = BTreeSet::new();
    for entry in fs::read_dir(&dir).map_err(|_error| Verdict::Unavailable)? {
        let entry = entry.map_err(|_error| Verdict::Unavailable)?;
        let kind = entry.file_type().map_err(|_error| Verdict::Unavailable)?;
        if !kind.is_file() {
            continue;
        }
        let name = entry.file_name();
        if let Some(id) = name
            .to_str()
            .and_then(|s| s.strip_suffix(".md"))
            .filter(|id| crate::valid_id(id))
        {
            ids.insert(id.to_owned());
        }
    }
    Ok(ids)
}

fn ticket_prefix(main: &Path) -> Result<Option<String>, Verdict> {
    Ok(match Repository::code_link(main) {
        Some(link) => link.prefix,
        // The project is its own ticket folder.
        None => {
            crate::config::Config::load(main)
                .map_err(|_error| Verdict::Unavailable)?
                .prefix
        }
    })
}

/// The ticket file a head branch names (`<kind>/<prefix>-<ticket id>-<slug>`), whether or not
/// it exists, or `None` when the branch names no ticket.
/// # Errors
/// The main checkout or its prefix cannot be read.
pub(crate) fn branch_ticket(root: &Path, branch: &str) -> Result<Option<PathBuf>, Verdict> {
    let main = main_root(root)?;
    Ok(ticket_prefix(&main)?
        .and_then(|prefix| branch_ticket_id(branch, &prefix))
        .map(|id| main.join("tickets").join(format!("{id}.md"))))
}

/// Ticket named by a recorded head branch, with no title or body fallback.
#[must_use]
pub fn branch_ticket_id(branch: &str, prefix: &str) -> Option<String> {
    let (kind, rest) = branch.split_once('/')?;
    if kind.is_empty() || !kind.bytes().all(|b| b.is_ascii_lowercase()) || rest.contains('/') {
        return None;
    }
    let after_prefix = rest.strip_prefix(prefix)?.strip_prefix('-')?;
    let (code, slug) = after_prefix.split_once('-')?;
    if slug.is_empty()
        || slug.starts_with('-')
        || slug.ends_with('-')
        || slug.contains("..")
        || !slug.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_' | b'.')
        })
    {
        return None;
    }
    let id = format!("{prefix}-{code}");
    crate::valid_id(&id).then_some(id)
}

impl Recorded {
    /// Construct from already-loaded parts.
    #[must_use]
    pub const fn from_parts(
        prefix: Option<String>,
        tickets: BTreeSet<String>,
        urls: BTreeSet<String>,
    ) -> Self {
        Self {
            urls,
            prefix,
            tickets,
        }
    }

    /// Load committed recorded URLs, repo prefix, and existing ticket IDs from the ticket folder.
    /// # Errors
    /// Fails closed on a malformed or symlinked committed `recorded-pulls.txt` (on `HEAD`, or on
    /// an unlinked work branch's ref), an unresolved work branch, or unreadable git/tickets. A
    /// missing work-branch ref has no committed records.
    pub fn load(root: &Path) -> Result<Self, Verdict> {
        let main = main_root(root)?;
        let prefix = ticket_prefix(&main)?;
        let urls = match record_revision(&main)? {
            Some(rev) => match read_committed_bytes(&main, &rev)? {
                Some(bytes) => parse_committed(&bytes)?,
                None => BTreeSet::new(),
            },
            None => BTreeSet::new(),
        };
        let tickets = read_ticket_ids(&main)?;
        Ok(Self {
            urls,
            prefix,
            tickets,
        })
    }

    #[must_use]
    pub fn matches_branch(&self, branch: &str) -> bool {
        let Some(prefix) = self.prefix.as_deref() else {
            return false;
        };
        branch_ticket_id(branch, prefix).is_some_and(|id| self.tickets.contains(&id))
    }

    #[must_use]
    pub fn contains_url(&self, url: &str) -> bool {
        self.urls.contains(&url.to_ascii_lowercase())
    }

    #[must_use]
    pub fn recognizes_pull(&self, url: &str, head_ref_name: &str) -> bool {
        self.contains_url(url) || self.matches_branch(head_ref_name)
    }

    #[must_use]
    pub fn recognizes_target(&self, base_ref_name: &str) -> bool {
        self.matches_branch(base_ref_name)
    }

    pub fn insert_url(&mut self, url: &str) {
        self.urls.insert(url.to_ascii_lowercase());
    }
}

fn git_non_interactive(main: &Path) -> std::process::Command {
    let mut cmd = Repository::checkout_git(main);
    cmd.env("GIT_TERMINAL_PROMPT", "0")
        .stdin(std::process::Stdio::null());
    cmd
}

fn has_git_config(main: &Path, key: &str) -> bool {
    git_non_interactive(main)
        .args(["config", "--get", key])
        .output()
        .is_ok_and(|out| out.status.success() && !out.stdout.is_empty())
}

fn write_atomic(main: &Path, file: &Path, bytes: &[u8]) -> Result<(), RepositoryError> {
    let mut temp = tempfile::NamedTempFile::new_in(main).map_err(|e| repo_io(file, e))?;
    temp.write_all(bytes).map_err(|e| repo_io(file, e))?;
    temp.as_file().sync_all().map_err(|e| repo_io(file, e))?;
    drop(temp.persist(file).map_err(|e| repo_io(file, e.error))?);
    Ok(())
}

fn rollback(main: &Path, file: &Path, committed: Option<&[u8]>) {
    drop(
        git_non_interactive(main)
            .args(["reset", "-q", "HEAD", "--", FILE])
            .output(),
    );
    match committed {
        Some(bytes) => {
            drop(write_atomic(main, file, bytes));
        }
        None => {
            drop(fs::remove_file(file));
        }
    }
}

/// The main checkout's current branch, or `None` when detached.
fn current_branch(main: &Path) -> Result<Option<String>, RepositoryError> {
    let out = Repository::checkout_git(main)
        .args(["symbolic-ref", "--quiet", "--short", "HEAD"])
        .output()
        .map_err(|e| repo_io(main, e))?;
    if !out.status.success() {
        return Ok(None);
    }
    String::from_utf8(out.stdout)
        .map(|name| Some(name.trim_end_matches('\n').to_owned()))
        .map_err(|_encoding| invalid(main, "Cannot read the current branch"))
}

/// Where a record may land: `None` for a linked ticket checkout, or the work
/// branch an unlinked project's main checkout must be on.
fn record_target(main: &Path, slug: &str) -> Result<Option<String>, RepositoryError> {
    let (remote, work_branch) = match Repository::code_link(main) {
        Some(link) => (link.remote, None),
        None => match Rules::resolve(main) {
            Rules::WorkBranch { branch, .. } => (Repository::code_remote(main), Some(branch)),
            Rules::Open | Rules::OpenConfigured { .. } => {
                return Err(invalid(
                    main,
                    "Recording pull requests requires a work branch other than the default branch",
                ));
            }
            Rules::Unresolved(error) => {
                return Err(invalid(main, format!("Work branch unknown: {error}")));
            }
        },
    };
    let matches_remote = remote
        .as_ref()
        .and_then(crate::forge::Remote::repo)
        .is_some_and(|repo| repo.slug().eq_ignore_ascii_case(slug));
    if !matches_remote {
        return Err(invalid(
            main,
            if work_branch.is_some() {
                "Pull request does not match this project's origin"
            } else {
                "Pull request does not match the linked code repo"
            },
        ));
    }
    Ok(work_branch)
}

/// Never commit a record onto any branch but the work branch.
fn require_branch(main: &Path, branch: &str) -> Result<(), RepositoryError> {
    let head = current_branch(main)?;
    if head.as_deref() == Some(branch) {
        return Ok(());
    }
    // Short enough for the window's one-line error under Record.
    let on = head.map_or_else(|| "a detached HEAD".to_owned(), |name| format!("{name:?}"));
    Err(invalid(
        main,
        format!("On {on}, not work branch {branch:?}."),
    ))
}

/// Deliberately record one pull request URL in the ticket folder's committed
/// `recorded-pulls.txt` file. Owner window action only. A linked project commits in
/// its ticket checkout. Any other project commits only while its main checkout is
/// on the resolved work branch, never onto the default branch.
/// # Errors
/// Fails closed if the work branch is the default branch or unresolved, the main
/// checkout of an unlinked project is not on the work branch, the URL doesn't match
/// the project's remote, `recorded-pulls.txt` is malformed/symlinked/dirty, or the
/// commit fails.
pub fn record_pull(root: &Path, url: &str) -> Result<(), RepositoryError> {
    let Some((slug, number)) = pull_identity(url) else {
        return Err(invalid(root, "Expected a canonical pull request URL"));
    };
    let main = Repository::main_checkout(root)?;
    let work_branch = record_target(&main, slug)?;
    let file = main.join(FILE);
    Repository::with_write_lock(&main, || {
        if let Some(branch) = &work_branch {
            require_branch(&main, branch)?;
        }
        let committed = read_committed_bytes(&main, "HEAD").map_err(|why| {
            invalid(
                &file,
                if why == Verdict::Malformed {
                    "recorded-pulls.txt is invalid"
                } else {
                    "Cannot read recorded-pulls.txt from Git"
                },
            )
        })?;
        let existing = match &committed {
            Some(bytes) => parse_committed(bytes)
                .map_err(|_why| invalid(&file, "recorded-pulls.txt is invalid"))?,
            None => BTreeSet::new(),
        };
        if existing.contains(&url.to_ascii_lowercase()) {
            return Ok(());
        }
        let disk = match file.symlink_metadata() {
            Ok(meta) if meta.is_file() => Some(fs::read(&file).map_err(|e| repo_io(&file, e))?),
            Ok(_) => return Err(invalid(&file, "recorded-pulls.txt must be a regular file")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(repo_io(&file, e)),
        };
        if disk != committed {
            return Err(invalid(&file, "recorded-pulls.txt has uncommitted changes"));
        }
        let staged = git_non_interactive(&main)
            .args(["diff", "--cached", "--quiet", "--", FILE])
            .status()
            .map_err(|e| repo_io(&file, e))?;
        if !staged.success() {
            return Err(invalid(&file, "recorded-pulls.txt has staged changes"));
        }

        let mut next = committed.clone().unwrap_or_default();
        if !next.is_empty() && !next.ends_with(b"\n") {
            next.push(b'\n');
        }
        next.extend_from_slice(url.as_bytes());
        next.push(b'\n');
        write_atomic(&main, &file, &next)?;

        let added = git_non_interactive(&main)
            .args(["add", "--", FILE])
            .output()
            .map_err(|e| {
                rollback(&main, &file, committed.as_deref());
                repo_io(&file, e)
            })?;
        if !added.status.success() {
            rollback(&main, &file, committed.as_deref());
            return Err(invalid(&file, "Could not stage recorded-pulls.txt"));
        }

        let mut commit = git_non_interactive(&main);
        if !has_git_config(&main, "user.name") {
            commit.args(["-c", "user.name=Docket"]);
        }
        if !has_git_config(&main, "user.email") {
            commit.args(["-c", "user.email=docket@local"]);
        }
        let message = format!("Record pull request #{number}");
        let result = commit
            .args(["commit", "--only", "-qm", &message, "--", FILE])
            .output()
            .map_err(|e| {
                rollback(&main, &file, committed.as_deref());
                repo_io(&file, e)
            })?;
        if !result.status.success() {
            rollback(&main, &file, committed.as_deref());
            return Err(invalid(&file, "Could not commit recorded-pulls.txt"));
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{os::unix::fs::symlink, process::Command};

    const URL9: &str = "https://github.com/silverleaf/darkroom/pull/9";
    const URL14: &str = "https://github.com/silverleaf/darkroom/pull/14";

    fn git(root: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(root)
            .env_clear()
            .env("HOME", root)
            .env("PATH", "/usr/bin:/bin")
            .args(args)
            .output()
            .expect("git");
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    fn put(path: &Path, text: &str) {
        fs::File::create(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }

    fn linked_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        git(root, &["init", "-q"]);
        fs::create_dir(root.join("tickets")).unwrap();
        put(
            &root.join("docket.toml"),
            "prefix = 'photo'\ncode_repo = './darkroom'\nwork_branch = 'develop'\n",
        );
        put(&root.join(".gitignore"), "darkroom/\n");
        put(&root.join("tickets/photo-3.md"), "ticket\n");
        put(&root.join("tickets/photo-kit.37.2.md"), "ticket\n");
        git(root, &["add", ".gitignore", "docket.toml", "tickets"]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "init",
            ],
        );
        let code = root.join("darkroom");
        fs::create_dir(&code).unwrap();
        git(&code, &["init", "-q"]);
        git(
            &code,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/silverleaf/darkroom.git",
            ],
        );
        dir
    }

    #[test]
    fn build_branch_pattern_matches_existing_tickets_only() {
        let dir = linked_repo();
        let root = dir.path();
        symlink(
            root.join("tickets/photo-3.md"),
            root.join("tickets/photo-99.md"),
        )
        .unwrap();
        let recorded = Recorded::load(root).expect("load");
        for good in [
            "feat/photo-3-album",
            "fix/photo-kit.37.2-scroll-padding",
            "chore/photo-3-cleanup_v2.1",
        ] {
            assert!(recorded.matches_branch(good), "should match: {good}");
            assert!(recorded.recognizes_pull(URL14, good));
            assert!(recorded.recognizes_target(good));
        }
        for bad in [
            "deps/image-decoder-3.2",
            "release/2.4-presets",
            "feat/photo-999-missing-ticket",
            "feat/photo-99-symlinked-ticket",
            "feat/photo-3",
            "feat/photo-3-",
            "feat/photo-3--double",
            "feat/photo-3-trailing-",
            "Feat/photo-3-album",
            "photo-3-album",
            "feat/photo-3-a/b",
            "feat/other-3-album",
            "develop",
        ] {
            assert!(!recorded.matches_branch(bad), "should reject: {bad}");
        }
    }

    #[test]
    fn record_pull_commits_only_recorded_file_and_ignores_uncommitted_edits() {
        let dir = linked_repo();
        let root = dir.path();
        // Uncommitted edit to recorded-pulls.txt must NOT count on load.
        put(&root.join(FILE), &format!("{URL9}\n"));
        let loaded = Recorded::load(root).expect("load");
        assert!(!loaded.contains_url(URL9));
        // Clean it up before testing record_pull.
        fs::remove_file(root.join(FILE)).unwrap();

        // Stage an unrelated file in the ticket repo to verify record_pull preserves it.
        put(&root.join("tickets/photo-4.md"), "new ticket\n");
        git(root, &["add", "tickets/photo-4.md"]);

        record_pull(root, URL9).expect("record");
        assert_eq!(
            git(root, &["show", "--name-only", "--format=", "HEAD"]).trim(),
            FILE
        );
        assert_eq!(
            git(root, &["status", "--short"]).trim(),
            "A  tickets/photo-4.md"
        );
        assert!(!root.join("darkroom/.git/docket").exists());
        assert!(!root.join("darkroom").join(FILE).exists());

        let loaded = Recorded::load(root).expect("load after record");
        assert!(loaded.contains_url(URL9));
        assert!(loaded.contains_url(&URL9.to_uppercase()));
        assert!(loaded.recognizes_pull(URL9, "deps/image-decoder-3.2"));

        // Recording the same URL a second time is idempotent and creates no extra commit.
        let before = git(root, &["rev-parse", "HEAD"]);
        record_pull(root, URL9).expect("idempotent");
        assert_eq!(git(root, &["rev-parse", "HEAD"]), before);

        // Recording a second URL appends a second committed line.
        record_pull(root, URL14).expect("record second");
        let text = fs::read_to_string(root.join(FILE)).unwrap();
        assert_eq!(text, format!("{URL9}\n{URL14}\n"));
    }

    #[test]
    fn record_pull_refuses_dirty_file_wrong_remote_and_malformed_committed_file() {
        let dir = linked_repo();
        let root = dir.path();
        assert!(
            record_pull(root, "https://github.com/other/repo/pull/9").is_err(),
            "wrong repo must fail"
        );

        // Dirty working-tree file refuses to overwrite or commit.
        put(
            &root.join(FILE),
            "https://github.com/silverleaf/darkroom/pull/1\n",
        );
        assert!(record_pull(root, URL9).is_err());

        // Malformed committed line fails closed on load.
        let mut f = fs::File::create(root.join(FILE)).unwrap();
        writeln!(f, "not a pull url").unwrap();
        git(root, &["add", FILE]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "bad",
            ],
        );
        assert_eq!(Recorded::load(root), Err(Verdict::Malformed));

        // Committed git symlink blob fails closed on load too.
        fs::remove_file(root.join(FILE)).unwrap();
        symlink("docket.toml", root.join(FILE)).unwrap();
        git(root, &["add", FILE]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "symlink",
            ],
        );
        assert_eq!(Recorded::load(root), Err(Verdict::Malformed));
    }
}
