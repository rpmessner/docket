//! docket-p9m.8: carry the owner's Approve across clean tip merges (merge-strategy decisions 9 and 12).
//!
//! A head H carries the Approve of an earlier head A when every commit on H's first-parent
//! chain back to A is a clean tip merge: exactly two parents, the first the previous commit on
//! the chain, the second on the base branch's first-parent line, and a tree equal to git's
//! default three-way merge of the two with no conflict. For a visual ticket, the merges must
//! also leave alone every path the pull request itself changes. Before approving a local
//! candidate, the merge verdict checks its second parents against GitHub's live base tip.
mod git;
pub use git::GitGraph;

use std::{collections::BTreeSet, io};

/// The longest first-parent chain walked from the head back to an approved head.
pub const MAX_CHAIN: usize = 64;

/// One commit as stored: its tree and its parents in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub tree: String,
    pub parents: Vec<String>,
}

/// Git's default three-way merge of two commits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Merged {
    Clean { tree: String },
    Conflict,
}

/// Why a head does not carry an earlier approval. Each names the commit that stopped the chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoCarry {
    /// An object, the base ref or a merge could not be read locally.
    Unreadable,
    /// No approved head within `MAX_CHAIN` first-parent commits.
    TooLong,
    /// A commit on the chain does not have exactly two parents.
    NotMerge(String),
    /// A merge's second parent is not on the base branch's first-parent line.
    OffBase(String),
    /// Git's default merge of the parents stops on a conflict.
    Conflict(String),
    /// The merge's tree differs from git's default merge of its parents.
    Edited(String),
    /// A visual ticket: the merges changed paths the pull request itself changes.
    Pictures(Vec<String>),
}

/// The commit graph the carry reads. `GitGraph` reads a repository; tests may supply their own.
/// Any error means the graph could not be read, and nothing carries.
pub trait Graph {
    /// The commit `oid`.
    /// # Errors
    /// It is missing or not a commit.
    fn commit(&mut self, oid: &str) -> io::Result<Commit>;
    /// Whether `oid` is on the base branch's first-parent line.
    /// # Errors
    /// The base branch's history cannot be read.
    fn on_base_line(&mut self, oid: &str) -> io::Result<bool>;
    /// Git's default three-way merge of `ours` and `theirs`.
    /// # Errors
    /// The merge cannot run.
    fn merge(&mut self, ours: &str, theirs: &str) -> io::Result<Merged>;
    /// Paths that differ between two commits, without rename detection.
    /// # Errors
    /// Either commit cannot be read.
    fn changed(&mut self, from: &str, to: &str) -> io::Result<BTreeSet<String>>;
    /// Paths the pull request changes at `approved`: from its merge base with the base tip.
    /// # Errors
    /// There is no merge base, or a commit cannot be read.
    fn own(&mut self, approved: &str) -> io::Result<BTreeSet<String>>;
}

/// A locally clean carry, not yet corroborated against the live base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carry {
    pub approved_head: String,
    pub second_parents: BTreeSet<String>,
}

/// The nearest approved head that `head` carries, walking first parents back from `head`.
/// `approved` says which heads the owner approved; `visual` is read only once the chain
/// is clean.
/// # Errors
/// The first reason the chain does not carry.
pub fn carry(
    graph: &mut impl Graph,
    head: &str,
    approved: impl Fn(&str) -> bool,
    visual: impl FnOnce() -> bool,
) -> Result<Carry, NoCarry> {
    let mut current = head.to_owned();
    let mut second_parents = BTreeSet::new();
    for _ in 0..MAX_CHAIN {
        let (first, second) = clean_tip_merge(graph, &current)?;
        second_parents.insert(second);
        if approved(&first) {
            if visual() {
                let merged = graph
                    .changed(&first, head)
                    .map_err(|_error| NoCarry::Unreadable)?;
                let own = graph.own(&first).map_err(|_error| NoCarry::Unreadable)?;
                let overlap: Vec<String> = merged.intersection(&own).cloned().collect();
                if !overlap.is_empty() {
                    return Err(NoCarry::Pictures(overlap));
                }
            }
            return Ok(Carry {
                approved_head: first,
                second_parents,
            });
        }
        current = first;
    }
    Err(NoCarry::TooLong)
}

/// Check that `oid` is a clean tip merge and return its parents in order.
fn clean_tip_merge(graph: &mut impl Graph, oid: &str) -> Result<(String, String), NoCarry> {
    let commit = graph.commit(oid).map_err(|_error| NoCarry::Unreadable)?;
    let [first, second] = commit.parents.as_slice() else {
        return Err(NoCarry::NotMerge(oid.to_owned()));
    };
    if !graph
        .on_base_line(second)
        .map_err(|_error| NoCarry::Unreadable)?
    {
        return Err(NoCarry::OffBase(oid.to_owned()));
    }
    match graph
        .merge(first, second)
        .map_err(|_error| NoCarry::Unreadable)?
    {
        Merged::Conflict => Err(NoCarry::Conflict(oid.to_owned())),
        Merged::Clean { tree } if tree != commit.tree => Err(NoCarry::Edited(oid.to_owned())),
        Merged::Clean { .. } => Ok((first.clone(), second.clone())),
    }
}

#[cfg(test)]
mod tests;
