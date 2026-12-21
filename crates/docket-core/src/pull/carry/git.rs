//! The carry's commit graph read from a repository's local objects, never fetching.
//!
//! After resolving the objects and base ref, reads run in a throwaway repository that
//! borrows the real one's objects through `objects/info/alternates`. The re-merge uses
//! no repository, user or system configuration or attributes, and the merged trees it
//! writes never land in the real repository.
use super::{Commit, Graph, Merged};
use crate::{Repository, pull::valid_head};
use docket_platform::checkout;
use std::{
    collections::{BTreeSet, HashSet},
    fs,
    io::{self, Write as _},
    path::{Path, PathBuf},
    process::{Command, Output},
    time::Duration,
};

/// Git's empty tree: no `.gitattributes` from any tree applies.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
/// An empty file in the scratch repository.
const EMPTY: &str = "empty";
const TIMEOUT: Duration = Duration::from_secs(10);
const SMALL: u64 = 1 << 20;
const LARGE: u64 = 1 << 24;

#[derive(Debug)]
pub struct GitGraph {
    scratch: tempfile::TempDir,
    base: String,
    line: Option<HashSet<String>>,
}

fn unreadable(what: &str) -> io::Error {
    io::Error::other(format!("cannot read {what}"))
}

fn text(output: Output, what: &str) -> io::Result<String> {
    if !output.status.success() {
        return Err(unreadable(what));
    }
    String::from_utf8(output.stdout).map_err(|_error| unreadable(what))
}

fn oid(line: &str) -> io::Result<String> {
    if valid_head(line) {
        Ok(line.to_owned())
    } else {
        Err(unreadable("object ID"))
    }
}

fn create(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::File::create_new(path)?.write_all(bytes)
}

fn carry_git(root: &Path) -> Command {
    let mut git = Repository::checkout_git(root);
    git.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_ATTR_NOSYSTEM", "1");
    git
}

impl GitGraph {
    /// Borrow `repo`'s objects for the commit `head` and resolve the cached
    /// `origin/<base_ref_name>`.
    /// # Errors
    /// The repository, its objects, `head` or the cached base ref cannot be read.
    pub fn open(repo: &Path, base_ref_name: &str, head: &str) -> io::Result<Self> {
        // One process first: most heads that carry nothing are not local commits at all.
        let mut git = carry_git(repo);
        git.env("GIT_NO_REPLACE_OBJECTS", "1")
            .args([
                "rev-parse",
                "--path-format=absolute",
                "--git-path",
                "objects",
            ])
            .arg(format!("{}^{{commit}}", oid(head)?));
        let found = text(checkout::run(repo, None, TIMEOUT, SMALL, git)?, "head")?;
        let objects = PathBuf::from(found.lines().next().unwrap_or_default());
        let mut git = carry_git(repo);
        git.args(["show-ref", "--verify", "--hash"])
            .arg(format!("refs/remotes/origin/{base_ref_name}"));
        let base =
            oid(text(checkout::run(repo, None, TIMEOUT, SMALL, git)?, "base ref")?.trim_end())?;
        if !objects.is_absolute() || !objects.is_dir() {
            return Err(unreadable("objects"));
        }
        let scratch = tempfile::Builder::new().prefix("docket-carry").tempdir()?;
        let root = scratch.path();
        fs::create_dir(root.join("refs"))?;
        fs::create_dir_all(root.join("objects/info"))?;
        create(&root.join("HEAD"), b"ref: refs/heads/carry\n")?;
        // Stands in for the global config and attributes files.
        create(&root.join(EMPTY), b"")?;
        let mut alternates = objects.into_os_string().into_encoded_bytes();
        alternates.push(b'\n');
        create(&root.join("objects/info/alternates"), &alternates)?;
        Ok(Self {
            scratch,
            base,
            line: None,
        })
    }

    fn git(&self, limit: u64, args: &[&str]) -> io::Result<Output> {
        let root = self.scratch.path();
        let empty = root.join(EMPTY);
        let mut git = carry_git(root);
        git.env("GIT_CONFIG_GLOBAL", &empty)
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("GIT_ATTR_SOURCE", EMPTY_TREE)
            .arg(format!("--git-dir={}", root.display()))
            .arg("-c")
            .arg(format!("core.attributesFile={}", empty.display()))
            .args(args);
        checkout::run(root, None, TIMEOUT, limit, git)
    }

    fn read(&self, limit: u64, args: &[&str]) -> io::Result<String> {
        text(self.git(limit, args)?, "git output")
    }

    pub(in crate::pull) fn subject(&self, id: &str) -> io::Result<String> {
        let subject = self.read(
            SMALL,
            &["show", "-s", "--format=%s", "--no-notes", &oid(id)?],
        )?;
        Ok(subject.trim_end_matches('\n').to_owned())
    }

    fn first_parent_line(&self, tip: &str) -> io::Result<HashSet<String>> {
        Ok(self
            .read(LARGE, &["rev-list", "--first-parent", &oid(tip)?])?
            .lines()
            .map(str::to_owned)
            .collect())
    }

    /// Check the whole candidate against the first-parent line rooted at GitHub's tip.
    /// # Errors
    /// The pinned tip or its history cannot be read from the local objects.
    pub(in crate::pull) fn on_live_base_line(
        &self,
        tip: &str,
        parents: &BTreeSet<String>,
    ) -> io::Result<bool> {
        let live_line;
        let line = match &self.line {
            Some(cached) if tip == self.base => cached,
            _ => {
                live_line = self.first_parent_line(tip)?;
                &live_line
            }
        };
        Ok(parents.iter().all(|parent| line.contains(parent)))
    }

    fn paths(&self, from: &str, to: &str) -> io::Result<BTreeSet<String>> {
        let out = self.read(
            LARGE,
            &[
                "diff-tree",
                "-r",
                "-z",
                "--name-only",
                "--no-renames",
                "--end-of-options",
                &oid(from)?,
                &oid(to)?,
            ],
        )?;
        Ok(out
            .split('\0')
            .filter(|path| !path.is_empty())
            .map(str::to_owned)
            .collect())
    }
}

impl Graph for GitGraph {
    fn commit(&mut self, id: &str) -> io::Result<Commit> {
        let raw = self.read(SMALL, &["cat-file", "commit", &oid(id)?])?;
        let mut tree = None;
        let mut parents = Vec::new();
        for line in raw.lines().take_while(|line| !line.is_empty()) {
            if let Some(value) = line.strip_prefix("tree ") {
                tree = Some(oid(value)?);
            } else if let Some(value) = line.strip_prefix("parent ") {
                parents.push(oid(value)?);
            }
        }
        Ok(Commit {
            tree: tree.ok_or_else(|| unreadable("commit"))?,
            parents,
        })
    }

    fn on_base_line(&mut self, id: &str) -> io::Result<bool> {
        let line = match self.line.take() {
            Some(line) => line,
            None => self.first_parent_line(&self.base)?,
        };
        let found = line.contains(id);
        self.line = Some(line);
        Ok(found)
    }

    fn merge(&mut self, ours: &str, theirs: &str) -> io::Result<Merged> {
        let output = self.git(
            SMALL,
            &[
                "merge-tree",
                "--write-tree",
                "--no-messages",
                &oid(ours)?,
                &oid(theirs)?,
            ],
        )?;
        match output.status.code() {
            Some(0) => {
                let out = text(output, "merge")?;
                Ok(Merged::Clean {
                    tree: oid(out.lines().next().unwrap_or_default())?,
                })
            }
            Some(1) => Ok(Merged::Conflict),
            Some(_) | None => Err(unreadable("merge")),
        }
    }

    fn changed(&mut self, from: &str, to: &str) -> io::Result<BTreeSet<String>> {
        self.paths(from, to)
    }

    fn own(&mut self, approved: &str) -> io::Result<BTreeSet<String>> {
        let bases = self.read(SMALL, &["merge-base", "--all", &oid(approved)?, &self.base])?;
        let mut own = BTreeSet::new();
        let mut found = false;
        for base in bases.lines() {
            own.extend(self.paths(base, approved)?);
            found = true;
        }
        if found {
            Ok(own)
        } else {
            Err(unreadable("merge base"))
        }
    }
}
