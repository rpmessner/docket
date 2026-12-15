use super::{Verdict, pull_identity, valid_head, validate};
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
    url: &'a str,
    slug: &'a str,
    number: u64,
}

fn matches_origin(path: &Path, slug: &str) -> Result<bool, Verdict> {
    let mut git = Repository::checkout_git(path);
    git.args(["remote", "get-url", "--all", "origin"]);
    let output = checkout::run(path, None, Duration::from_secs(3), 65536, git)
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
        let (slug, number) = pull_identity(url).ok_or(Verdict::WrongPull)?;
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
        let base = if tracked {
            Repository::common_dir(&checkout)
                .map_err(|_error| Verdict::Unavailable)?
                .join("docket")
        } else {
            docket_platform::data_dir().map_err(|_error| Verdict::Unavailable)?
        };
        Ok(Self {
            checkout,
            base,
            url,
            slug,
            number,
        })
    }

    #[must_use]
    pub fn checkout(&self) -> &Path {
        &self.checkout
    }

    fn directory(&self) -> Result<PathBuf, Verdict> {
        let mut dir = PathBuf::new();
        let (owner, repo) = self.slug.split_once('/').ok_or(Verdict::WrongPull)?;
        for part in [
            &self.base,
            Path::new("approvals"),
            Path::new(owner),
            Path::new(repo),
            Path::new(&self.number.to_string()),
        ] {
            dir.push(part);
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
        if !valid_head(head) {
            return Verdict::Unavailable;
        }
        let dir = match self.directory() {
            Ok(dir) => dir,
            Err(reason) => return reason,
        };
        self.scan(&dir, head).unwrap_or(Verdict::Unavailable)
    }

    fn scan(&self, dir: &Path, head: &str) -> io::Result<Verdict> {
        let mut result = Verdict::Missing;
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(key) = name
                .to_str()
                .and_then(|s| s.strip_suffix(".json"))
                .filter(|s| valid_head(s))
            else {
                return Ok(Verdict::Malformed);
            };
            if !entry.file_type()?.is_file() {
                return Ok(Verdict::Malformed);
            }
            let verdict = validate(self.url, Some(key), &fs::read(entry.path())?);
            if verdict == Verdict::Stale {
                return Ok(Verdict::Ambiguous);
            }
            if verdict != Verdict::OwnerApproved {
                return Ok(verdict);
            }
            if key == head {
                result = Verdict::OwnerApproved;
            } else if result == Verdict::Missing {
                result = Verdict::Stale;
            }
        }
        Ok(result)
    }
}
