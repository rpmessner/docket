use super::{Epic, Repository, State};
use crate::Decision;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EpicGroup {
    Active,
    CrossBlocked,
    Idle,
    Finished,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutsideBlocker {
    pub ticket: String,
    pub title: Option<String>,
    pub epic: Option<String>,
    pub epic_title: Option<String>,
    pub repo: Option<String>,
    pub resolved: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Summary {
    pub blockers: Vec<OutsideBlocker>,
    pub group: EpicGroup,
    pub closed: usize,
    pub total: usize,
    pub ready: usize,
    pub go: usize,
}

fn group(done: bool, building: bool, ready: usize, go: usize, outside: bool) -> EpicGroup {
    if done {
        EpicGroup::Finished
    } else if building || ready > 0 || go > 0 {
        EpicGroup::Active
    } else if outside {
        EpicGroup::CrossBlocked
    } else {
        EpicGroup::Idle
    }
}

impl Epic<'_> {
    fn outside_blockers(&self, repo: &Repository) -> Vec<OutsideBlocker> {
        let mut seen = BTreeSet::new();
        let mut blockers = Vec::new();
        for node in self.nodes.iter().filter(|n| n.state != State::Closed) {
            for id in &node.ticket.blocked_by {
                if !seen.insert(id) || id == self.id {
                    continue;
                }
                let resolved = repo.blocker_closed(node.ticket, id);
                if resolved {
                    continue;
                }
                let (title, epic, project) = if let Some(t) = repo.get(id) {
                    if t.parent.as_deref() == Some(self.id) {
                        continue;
                    }
                    (
                        Some(t.title.clone()),
                        t.blocking_epic(repo)
                            .map(|e| (e.id.clone(), e.title.clone())),
                        None,
                    )
                } else if let Some(edge) = node.ticket.foreign_blockers.get(id) {
                    let name = edge
                        .repo
                        .as_deref()
                        .and_then(std::path::Path::file_name)
                        .and_then(|s| s.to_str())
                        .unwrap_or("unresolved");
                    (edge.title.clone(), edge.epic.clone(), Some(name.to_owned()))
                } else {
                    continue;
                };
                let (epic, epic_title) = epic.unzip();
                blockers.push(OutsideBlocker {
                    ticket: id.clone(),
                    title,
                    epic,
                    epic_title,
                    repo: project,
                    resolved,
                });
            }
        }
        blockers
    }

    #[must_use]
    pub fn summary(&self, repo: &Repository) -> Summary {
        let total = self.nodes.len();
        let count = |state| self.nodes.iter().filter(|n| n.state == state).count();
        let closed = count(State::Closed);
        let ready = count(State::Ready);
        let remaining = || self.nodes.iter().filter(|n| n.state != State::Closed);
        let go = remaining()
            .filter(|n| matches!(n.ticket.decision(), Decision::Go(_)))
            .count();
        let blockers = self.outside_blockers(repo);
        Summary {
            group: group(
                closed == total,
                count(State::Building) > 0,
                ready,
                go,
                !blockers.is_empty(),
            ),
            blockers,
            closed,
            total,
            ready,
            go,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EpicGroup, group};

    #[test]
    fn outside_tickets_in_first_seen_order() {
        use std::{fs, io::Write as _};
        let dir = tempfile::tempdir().expect("fixture");
        let local = dir.path().join("rail");
        let foreign = dir.path().join("port");
        for root in [&local, &foreign] {
            fs::create_dir_all(root.join("tickets")).expect("tickets");
        }
        for (id, parent, deps, closed) in [
            ("a-1", "epic", "", false),
            ("a-2", "epic", "", false),
            ("a-3", "null", "", false),
            ("a-2.1", "a-2", "", false),
            ("a-2.2", "a-2", "", true),
            ("b-1", "epic", "", false),
            ("b-1.1", "b-1", "", false),
            ("b-1.2", "b-1", "", true),
            ("a-1.1", "a-1", "a-2.2 a-2.1 b-1.1 b-1.2 a-3", false),
            ("a-1.2", "a-1", "a-1.1 a-2.1 a-2", false),
            ("a-1.3", "a-1", "b-1", true),
        ] {
            let root = if id.starts_with('a') {
                &local
            } else {
                &foreign
            };
            let mut text = include_str!("../../tests/fixtures/canonical.ticket")
                .replace("test-1", id)
                .replace("Read me", id)
                .replace(
                    "blocked_by: []",
                    &format!(
                        "blocked_by: [{}]",
                        deps.split_whitespace()
                            .map(|x| format!("\"{x}\""))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                );
            text = if parent == "epic" {
                text.replace("type: task", "type: epic")
            } else {
                text.replace("parent: null", &format!("parent: {parent}"))
            };
            if closed {
                text = text
                    .replace("status: open", "status: closed")
                    .replace("closed: null", "closed: 2026-12-13")
                    .replace("close_reason: null", "close_reason: Done");
            }
            fs::File::create_new(root.join(format!("tickets/{id}.md")))
                .expect("new")
                .write_all(text.as_bytes())
                .expect("write");
        }
        let repo = crate::Repository::load_with(&local, Some(&[foreign])).expect("load");
        let graph = crate::graph::build(&repo, Some("a-1"), None).expect("graph");
        let summary = graph.epics.first().expect("page").summary(&repo);
        assert_eq!(summary.group, EpicGroup::CrossBlocked);
        assert_eq!(
            summary
                .blockers
                .iter()
                .map(|b| (
                    b.ticket.as_str(),
                    b.epic.as_deref(),
                    b.repo.as_deref(),
                    b.resolved
                ))
                .collect::<Vec<_>>(),
            [
                ("a-2.1", Some("a-2"), None, false),
                ("a-3", None, None, false),
                ("b-1.1", Some("b-1"), Some("port"), false),
                ("a-2", Some("a-2"), None, false),
            ]
        );
    }

    #[test]
    fn epic_group_precedence() {
        for (done, building, ready, go, outside, expected) in [
            (true, false, 0, 0, false, EpicGroup::Finished),
            (false, true, 0, 0, true, EpicGroup::Active),
            (false, false, 1, 0, true, EpicGroup::Active),
            (false, false, 0, 1, true, EpicGroup::Active),
            (false, false, 0, 0, true, EpicGroup::CrossBlocked),
            (false, false, 0, 0, false, EpicGroup::Idle),
        ] {
            assert_eq!(group(done, building, ready, go, outside), expected);
        }
    }
}
