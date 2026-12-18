use super::{Verdict, decode, pull_identity, valid_head};
use crate::{Repository, coordinator::Config, forge::Remote};
use docket_platform::{checkout, expand_home};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

/// One configured checkout, bound to one pull. No fallback between stores.
#[derive(Debug)]
pub struct Store<'a> {
    checkout: PathBuf,
    base: PathBuf,
    watched: bool,
    target_branch: Option<String>,
    url: &'a str,
    slug: &'a str,
    number: u64,
}

fn matches_origin(path: &Path, slug: &str) -> Result<bool, Verdict> {
    let target = match Repository::code_link(path) {
        Some(link) => match link.checkout {
            Ok(code) => code,
            Err(_) => return Ok(false),
        },
        None => path.to_path_buf(),
    };
    let mut git = Repository::checkout_git(&target);
    git.args(["remote", "get-url", "--all", "origin"]);
    let output = checkout::run(&target, None, Duration::from_secs(3), 65536, git)
        .map_err(|_error| Verdict::Unavailable)?;
    if output.status.code() == Some(2) {
        return Ok(false); // No origin configured.
    }
    if !output.status.success() {
        return Err(Verdict::Unavailable);
    }
    let urls = String::from_utf8(output.stdout).map_err(|_error| Verdict::Unavailable)?;
    let matched = urls.lines().any(|url| matches_url(url, slug));
    if matched && urls.lines().count() != 1 {
        return Err(Verdict::Ambiguous);
    }
    Ok(matched)
}

fn matches_url(url: &str, slug: &str) -> bool {
    let remote = url.trim().to_ascii_lowercase();
    let Remote::Hosted(repo) = Remote::parse(&remote) else {
        return false;
    };
    // Narrow the display parser to the guard's three origin spellings.
    let home = repo.home();
    let Some(host) = home
        .strip_prefix("https://")
        .and_then(|s| s.split_once('/').map(|(host, _)| host))
    else {
        return false;
    };
    let remote = remote.strip_suffix('/').unwrap_or(&remote);
    let origin = remote.strip_suffix(".git").unwrap_or(remote);
    repo.slug().eq_ignore_ascii_case(slug)
        && (origin == home
            || origin == format!("git@{host}:{}", repo.slug())
            || origin == format!("ssh://git@{host}/{}", repo.slug()))
}

impl<'a> Store<'a> {
    /// # Errors
    /// Requires one distinct matching checkout. A tracked checkout also listed
    /// under watch is tracked, not a second chance to find permission.
    pub fn resolve(url: &'a str, config: &Config) -> Result<Self, Verdict> {
        let (slug, _) = pull_identity(url).ok_or(Verdict::WrongPull)?;
        let mut roots = BTreeMap::new();
        for (paths, tracked) in [(&config.watch, false), (&config.repos, true)] {
            for path in paths {
                let root = expand_home(path.clone());
                if !root.is_absolute() {
                    return Err(Verdict::Unavailable);
                }
                if root
                    .join(".git")
                    .try_exists()
                    .map_err(|_error| Verdict::Unavailable)?
                {
                    roots.insert(
                        root.canonicalize().map_err(|_error| Verdict::Unavailable)?,
                        tracked,
                    );
                }
            }
        }
        let mut found = None;
        for (root, tracked) in roots {
            if matches_origin(&root, slug)? {
                if found.is_some() {
                    return Err(Verdict::Ambiguous);
                }
                found = Some((root, tracked));
            }
        }
        let (checkout, tracked) = found.ok_or(Verdict::Unconfigured)?;
        Self::local(url, &checkout, !tracked)
    }

    /// Bind the window's displayed checkout. Guards must use `resolve` instead.
    /// # Errors
    /// Invalid URL or unavailable storage root.
    pub fn local(url: &'a str, root: &Path, watched: bool) -> Result<Self, Verdict> {
        let (slug, number) = pull_identity(url).ok_or(Verdict::WrongPull)?;
        let checkout = root.canonicalize().map_err(|_error| Verdict::Unavailable)?;
        let base = if watched {
            docket_platform::data_dir().map_err(|_error| Verdict::Unavailable)?
        } else {
            Repository::common_dir(&checkout)
                .map_err(|_error| Verdict::Unavailable)?
                .join(crate::store_paths::ROOT)
        };
        let target_branch = Repository::code_link(&checkout).map(|link| link.branch);
        Ok(Self {
            checkout,
            base,
            watched,
            target_branch,
            url,
            slug,
            number,
        })
    }

    #[must_use]
    pub fn checkout(&self) -> &Path {
        &self.checkout
    }

    /// Return whether a pull request targeting `base_ref_name` may be approved
    /// in this checkout. Unlinked checkouts permit any target branch.
    #[must_use]
    pub fn allows_target(&self, base_ref_name: &str) -> bool {
        self.target_branch
            .as_deref()
            .is_none_or(|branch| branch == base_ref_name)
    }

    /// Watch-only receipts can be displayed but do not identify a merge target.
    #[must_use]
    pub fn tracked_checkout(&self) -> Option<&Path> {
        (!self.watched).then_some(self.checkout())
    }

    fn directory(&self, create: bool) -> Result<PathBuf, Verdict> {
        let mut dir = PathBuf::new();
        let (owner, repo) = self.slug.split_once('/').ok_or(Verdict::WrongPull)?;
        for part in [
            &self.base,
            Path::new(crate::store_paths::APPROVALS),
            Path::new(owner),
            Path::new(repo),
            Path::new(&self.number.to_string()),
        ] {
            dir.push(part);
            if create {
                if dir == self.base {
                    fs::create_dir_all(&dir).map_err(|_error| Verdict::Unavailable)?;
                } else if let Err(e) = fs::create_dir(&dir)
                    && e.kind() != io::ErrorKind::AlreadyExists
                {
                    return Err(Verdict::Unavailable);
                }
            }
            match dir.symlink_metadata() {
                Ok(meta) if meta.is_dir() => (),
                Ok(_) => return Err(Verdict::Malformed),
                Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(Verdict::Missing),
                Err(_) => return Err(Verdict::Unavailable),
            }
        }
        Ok(dir)
    }

    /// Only an exact key can pass. Validate sibling keys too: a conflicting
    /// claim must not be ignored just because the live file sorted first.
    #[must_use]
    pub fn check(&self, head: &str) -> Verdict {
        self.approved_at(head)
            .map_or_else(|reason| reason, |_| Verdict::OwnerApproved)
    }

    /// Return whether a pull request in this checkout is recorded (either by its
    /// build branch pattern naming an existing ticket or by committed `recorded-pulls.txt`).
    /// Unlinked checkouts permit all pull requests.
    /// # Errors
    /// Fails closed on malformed/symlinked `HEAD:recorded-pulls.txt` or unreadable git/tickets.
    pub fn is_recorded(&self, head_ref_name: &str) -> Result<bool, Verdict> {
        if self.target_branch.is_none() {
            return Ok(true);
        }
        let recorded = super::super::recorded::Recorded::load(&self.checkout)?;
        Ok(recorded.recognizes_pull(self.url, head_ref_name))
    }

    /// Check both recorded status and target branch for this checkout.
    /// # Errors
    /// Returns `Verdict::Unrecorded`, `Verdict::WrongTarget`, or a store read error.
    pub fn allows_pull(&self, head_ref_name: &str, base_ref_name: &str) -> Result<(), Verdict> {
        if !self.is_recorded(head_ref_name)? {
            return Err(Verdict::Unrecorded);
        }
        if !self.allows_target(base_ref_name) {
            return Err(Verdict::WrongTarget);
        }
        Ok(())
    }

    /// Check recorded status, permitted target branch, and exact head receipt.
    #[must_use]
    pub fn check_pull(&self, head: &str, head_ref_name: &str, base_ref_name: &str) -> Verdict {
        self.approved_at_pull(head, head_ref_name, base_ref_name)
            .map_or_else(|reason| reason, |_| Verdict::OwnerApproved)
    }

    /// Return the validated approval time for this exact head, refusing unrecorded or
    /// off-target pull requests in linked repositories even when a receipt exists.
    /// # Errors
    /// Returns `Verdict::Unrecorded`, `Verdict::WrongTarget`, or the same refusal as `approved_at`.
    pub fn approved_at_pull(
        &self,
        head: &str,
        head_ref_name: &str,
        base_ref_name: &str,
    ) -> Result<jiff::Timestamp, Verdict> {
        if !valid_head(head) {
            return Err(Verdict::Unavailable);
        }
        self.allows_pull(head_ref_name, base_ref_name)?;
        self.approved_at(head)
    }

    /// Check both the linked repository's permitted target branch and the exact head receipt.
    #[must_use]
    pub fn check_target(&self, head: &str, base_ref_name: &str) -> Verdict {
        self.approved_at_target(head, base_ref_name)
            .map_or_else(|reason| reason, |_| Verdict::OwnerApproved)
    }

    /// Return the validated approval time for this exact head, refusing off-target
    /// pull requests in linked repositories even when an earlier receipt exists.
    /// # Errors
    /// Returns `Verdict::WrongTarget` when a linked repo's `work_branch` differs
    /// from `base_ref_name`, or the same refusal as `approved_at`.
    pub fn approved_at_target(
        &self,
        head: &str,
        base_ref_name: &str,
    ) -> Result<jiff::Timestamp, Verdict> {
        if !valid_head(head) {
            return Err(Verdict::Unavailable);
        }
        if !self.allows_target(base_ref_name) {
            return Err(Verdict::WrongTarget);
        }
        self.approved_at(head)
    }

    /// Return the validated approval time for this exact head.
    /// # Errors
    /// Returns the same refusal as `check` if the head is not approved.
    pub fn approved_at(&self, head: &str) -> Result<jiff::Timestamp, Verdict> {
        if !valid_head(head) {
            return Err(Verdict::Unavailable);
        }
        match self.best(head)? {
            Some((key, at)) if key == head => Ok(at),
            Some(_) => Err(Verdict::Stale),
            None => Err(Verdict::Missing),
        }
    }

    /// Prefer the displayed head, otherwise show the newest earlier approval.
    /// # Errors
    /// Any malformed or unreadable entry invalidates the entire listing.
    pub fn for_display(&self, head: &str) -> Result<Option<String>, Verdict> {
        Ok(self.best(head)?.map(|(key, _)| key))
    }

    fn best(&self, head: &str) -> Result<Option<(String, jiff::Timestamp)>, Verdict> {
        let dir = match self.directory(false) {
            Err(Verdict::Missing) => return Ok(None),
            other => other?,
        };
        let unavailable = |_: io::Error| Verdict::Unavailable;
        let mut best = None;
        for entry in fs::read_dir(dir).map_err(unavailable)? {
            let entry = entry.map_err(unavailable)?;
            let name = entry.file_name();
            let Some(key) = name
                .to_str()
                .and_then(|s| s.strip_suffix(".json"))
                .filter(|s| valid_head(s))
            else {
                return Err(Verdict::Malformed);
            };
            if !entry.file_type().map_err(unavailable)?.is_file() {
                return Err(Verdict::Malformed);
            }
            let bytes = fs::read(entry.path()).map_err(unavailable)?;
            let at = match decode(self.url, key, &bytes) {
                Err(Verdict::Stale) => return Err(Verdict::Ambiguous),
                result => result?,
            };
            best = best.max(Some((key == head, at, key.to_owned())));
        }
        Ok(best.map(|(_, at, key)| (key, at)))
    }

    /// Publish the displayed head once, before notifying. The per-pull directory
    /// lock is shared across linked checkouts. Stage outside the scanned directory.
    /// # Errors
    /// Refuses changed origins, redirected stores, bad history or duplicate clicks.
    pub fn publish(&self, head: &str) -> Result<(), crate::RepositoryError> {
        self.publish_checked(head, || Ok(()))
    }

    /// Run the window's live evidence check inside the same locks as publication.
    /// # Errors
    /// As for `publish`, or if the displayed inputs are no longer current.
    pub fn publish_checked(
        &self,
        head: &str,
        check: impl FnOnce() -> io::Result<()>,
    ) -> Result<(), crate::RepositoryError> {
        let write = || {
            self.publish_locked(head, check)
                .map_err(|e| crate::repository::io(&self.base, e))
        };
        if self.watched {
            write()
        } else {
            let root = Repository::discover(&self.checkout)?;
            Repository::with_write_lock(&Repository::main_checkout(&root)?, write)
        }
    }

    fn publish_locked(&self, head: &str, check: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        if !valid_head(head) || matches_origin(&self.checkout, self.slug) != Ok(true) {
            return Err(io::Error::other("Cannot verify saved approval"));
        }
        if self.watched {
            super::super::outside_checkout(&self.checkout, &self.base)?;
        }
        let dir = self
            .directory(true)
            .map_err(|_error| io::Error::other("Cannot verify saved approval"))?;
        let lock = fs::File::open(&dir)?;
        lock.try_lock().map_err(io::Error::other)?;
        if !matches!(self.check(head), Verdict::Missing | Verdict::Stale) {
            return Err(io::Error::other("Cannot verify saved approval"));
        }
        check()?;
        let mut temp =
            tempfile::NamedTempFile::new_in(self.base.join(crate::store_paths::APPROVALS))?;
        serde_json::to_writer(
            &mut temp,
            &super::Receipt {
                version: 1,
                pull: self.url.into(),
                head: head.into(),
                by: "owner".into(),
                source: "window".into(),
                at: jiff::Timestamp::now().to_string(),
            },
        )?;
        temp.as_file().sync_all()?;
        drop(
            temp.persist_noclobber(dir.join(format!("{head}.json")))
                .map_err(|e| e.error)?,
        );
        lock.sync_all()
    }
}
