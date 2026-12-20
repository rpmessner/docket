//! The carry walk over an in-memory graph. Real repositories: `tests/carry.rs`.
use super::{Carry, Commit, Graph, MAX_CHAIN, Merged, NoCarry, carry};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};

fn missing() -> io::Error {
    io::Error::other("missing")
}

#[derive(Default)]
struct Fake {
    commits: BTreeMap<String, Commit>,
    line: BTreeSet<String>,
    merges: BTreeMap<(String, String), Merged>,
    changed: BTreeSet<String>,
    own: BTreeSet<String>,
}

impl Graph for Fake {
    fn commit(&mut self, oid: &str) -> io::Result<Commit> {
        self.commits.get(oid).cloned().ok_or_else(missing)
    }
    fn on_base_line(&mut self, oid: &str) -> io::Result<bool> {
        Ok(self.line.contains(oid))
    }
    fn merge(&mut self, ours: &str, theirs: &str) -> io::Result<Merged> {
        self.merges
            .get(&(ours.into(), theirs.into()))
            .cloned()
            .ok_or_else(missing)
    }
    fn changed(&mut self, _: &str, _: &str) -> io::Result<BTreeSet<String>> {
        Ok(self.changed.clone())
    }
    fn own(&mut self, _: &str) -> io::Result<BTreeSet<String>> {
        Ok(self.own.clone())
    }
}

impl Fake {
    /// `name` merges base commit `tip` into `first`, cleanly unless `tree` says otherwise.
    fn merge_commit(&mut self, name: &str, first: &str, tip: &str, tree: &str, merged: Merged) {
        self.commits.insert(
            name.into(),
            Commit {
                tree: tree.into(),
                parents: vec![first.into(), tip.into()],
            },
        );
        self.line.insert(tip.into());
        self.merges.insert((first.into(), tip.into()), merged);
    }
}

fn clean(tree: &str) -> Merged {
    Merged::Clean { tree: tree.into() }
}

fn walk(graph: &mut Fake, head: &str, visual: bool) -> Result<String, NoCarry> {
    carry(graph, head, |oid| oid == "A", || visual).map(|candidate| candidate.approved_head)
}

#[test]
fn one_and_several_clean_tip_merges_carry_the_nearest_approval() {
    let mut graph = Fake::default();
    graph.merge_commit("H1", "A", "m1", "t1", clean("t1"));
    assert_eq!(walk(&mut graph, "H1", false), Ok("A".into()));
    graph.merge_commit("H2", "H1", "m2", "t2", clean("t2"));
    assert_eq!(walk(&mut graph, "H2", true), Ok("A".into()));
    assert_eq!(
        carry(&mut graph, "H2", |oid| oid == "A" || oid == "H1", || false),
        Ok(Carry {
            approved_head: "H1".into(),
            second_parents: ["m2".into()].into(),
        })
    );
}

#[test]
fn each_broken_link_names_the_commit_that_stopped_the_chain() {
    let mut graph = Fake::default();
    graph.merge_commit("H", "A", "m", "edited", clean("merged"));
    assert_eq!(
        walk(&mut graph, "H", false),
        Err(NoCarry::Edited("H".into()))
    );
    graph.merge_commit("H", "A", "m", "t", Merged::Conflict);
    assert_eq!(
        walk(&mut graph, "H", false),
        Err(NoCarry::Conflict("H".into()))
    );
    graph.merge_commit("H", "A", "m", "t", clean("t"));
    graph.line.clear();
    assert_eq!(
        walk(&mut graph, "H", false),
        Err(NoCarry::OffBase("H".into()))
    );
    graph.commits.insert(
        "E".into(),
        Commit {
            tree: "t".into(),
            parents: vec!["A".into()],
        },
    );
    assert_eq!(
        walk(&mut graph, "E", false),
        Err(NoCarry::NotMerge("E".into()))
    );
    assert_eq!(walk(&mut graph, "gone", false), Err(NoCarry::Unreadable));
    graph.merges.clear();
    graph.line.insert("m".into());
    assert_eq!(walk(&mut graph, "H", false), Err(NoCarry::Unreadable));
}

#[test]
fn visual_overlap_refuses_only_for_a_visual_ticket() {
    let mut graph = Fake::default();
    graph.merge_commit("H", "A", "m", "t", clean("t"));
    graph.changed = ["src/a.rs", "src/b.rs"].map(String::from).into();
    graph.own = ["src/b.rs", "src/c.rs"].map(String::from).into();
    assert_eq!(walk(&mut graph, "H", false), Ok("A".into()));
    assert_eq!(
        walk(&mut graph, "H", true),
        Err(NoCarry::Pictures(vec!["src/b.rs".into()]))
    );
    graph.own = ["src/c.rs"].map(String::from).into();
    assert_eq!(walk(&mut graph, "H", true), Ok("A".into()));
}

#[test]
fn visual_is_read_only_after_the_chain_is_clean() {
    let mut graph = Fake::default();
    graph.merge_commit("H", "A", "m", "edited", clean("t"));
    let result = carry(
        &mut graph,
        "H",
        |oid| oid == "A",
        || panic!("visual read before the chain was checked"),
    );
    assert_eq!(result, Err(NoCarry::Edited("H".into())));
}

#[test]
fn the_walk_stops_after_max_chain_merges() {
    let mut graph = Fake::default();
    let mut previous = "A".to_owned();
    for n in 0..MAX_CHAIN {
        let name = format!("H{n}");
        graph.merge_commit(&name, &previous, &format!("m{n}"), "t", clean("t"));
        previous = name;
    }
    assert_eq!(walk(&mut graph, &previous, false), Ok("A".into()));
    graph.merge_commit("over", &previous, "m-over", "t", clean("t"));
    assert_eq!(walk(&mut graph, "over", false), Err(NoCarry::TooLong));
}
