//! Read the window's local record stores, without its notification or observation effects.
mod pulls;
#[cfg(test)]
pub(super) use pulls::read_with;
pub(super) use pulls::{Details, picture};

use docket_core::{Repository, coordinator::Config, question, steps};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Group {
    Questions,
    Steps,
    Pulls,
}
impl Group {
    pub(super) const ALL: [Self; 3] = [Self::Questions, Self::Steps, Self::Pulls];

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Questions => "Questions",
            Self::Steps => "Your steps",
            Self::Pulls => "Pull requests",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Key {
    root: PathBuf,
    pub(super) group: Group,
    id: String,
}

// Revision data stays separate from display text, including fields not rendered.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Record {
    Question(Box<question::Question>),
    Step(Box<steps::OwnerStep>),
    Pull(Box<Details>),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Item {
    pub(super) key: Key,
    project: String,
    pub(super) record: Record,
}
impl Item {
    pub(super) fn new(root: &Path, project: &str, record: Record) -> Self {
        let (group, id) = match &record {
            Record::Question(q) => (Group::Questions, q.header.id.clone()),
            Record::Step(s) => (Group::Steps, s.id.clone()),
            Record::Pull(p) => (Group::Pulls, format!("#{}", p.number)),
        };
        Self {
            key: Key {
                root: root.to_owned(),
                group,
                id,
            },
            project: project.into(),
            record,
        }
    }

    pub(super) fn root(&self) -> &Path {
        &self.key.root
    }

    pub(super) fn title(&self) -> &str {
        match &self.record {
            Record::Question(q) => &q.header.title,
            Record::Step(s) => &s.instruction,
            Record::Pull(p) => &p.title,
        }
    }

    pub(super) fn identity(&self) -> String {
        format!("{} · {}", self.project, self.key.id)
    }

    pub(super) fn desktop_only(&self) -> bool {
        matches!(&self.record, Record::Question(q) if q.header.kind == question::Kind::Design)
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Snapshot {
    pub(super) items: Vec<Item>,
    failed: BTreeSet<Group>,
    checked: BTreeSet<Group>,
}
impl Snapshot {
    pub(super) fn unavailable() -> Self {
        Self {
            failed: Group::ALL.into(),
            ..Self::default()
        }
    }

    pub(super) fn incomplete(&self) -> bool {
        !self.failed.is_empty()
    }

    pub(super) fn total_failure(&self) -> bool {
        self.incomplete() && self.checked.is_empty()
    }

    pub(super) fn health(&self, group: Group) -> &'static str {
        match (self.checked.contains(&group), self.failed.contains(&group)) {
            (true, true) => "incomplete",
            (false, true) => "unavailable",
            (_, false) => "checked",
        }
    }

    pub(super) fn status(&self) -> &'static str {
        if !self.items.is_empty() {
            "blocked"
        } else if self.incomplete() {
            "error"
        } else {
            "idle"
        }
    }

    fn add(&mut self, group: Group, checked: bool, incomplete: bool) {
        if checked {
            self.checked.insert(group);
        }
        if incomplete {
            self.failed.insert(group);
        }
    }

    fn questions(&mut self, root: &Path, project: &str) {
        let Ok(display) =
            question::Questions::open(root).and_then(|store| store.read_for_display())
        else {
            self.add(Group::Questions, false, true);
            return;
        };
        self.add(Group::Questions, true, !display.unreadable.is_empty());
        self.items.extend(
            display
                .questions
                .into_iter()
                .filter(|q| {
                    q.header.kind != question::Kind::Review
                        && matches!(
                            q.header.status,
                            question::State::Open | question::State::SetAside
                        )
                })
                .map(|q| Item::new(root, project, Record::Question(Box::new(q)))),
        );
    }

    fn steps(&mut self, root: &Path, project: &str) {
        let Ok(display) = steps::Steps::open(root).and_then(|store| store.read_for_display())
        else {
            self.add(Group::Steps, false, true);
            return;
        };
        self.add(Group::Steps, true, !display.unreadable.is_empty());
        self.items.extend(
            display
                .steps
                .into_iter()
                .filter(|s| s.state == steps::State::Open)
                .map(|s| Item::new(root, project, Record::Step(Box::new(s)))),
        );
    }

    fn pulls(&mut self, root: &Path, project: &str, configured: &[PathBuf]) {
        let Ok((rows, incomplete)) = pulls::read(root, configured) else {
            self.add(Group::Pulls, false, true);
            return;
        };
        self.add(Group::Pulls, !incomplete || !rows.is_empty(), incomplete);
        self.items.extend(
            rows.into_iter()
                .map(|row| Item::new(root, project, Record::Pull(Box::new(row)))),
        );
    }
}

#[cfg(test)]
impl Snapshot {
    /// A complete, checked pull-request read of one project, for transition tests.
    pub(super) fn of_pulls(root: &Path, project: &str, rows: Vec<Details>) -> Self {
        let mut snapshot = Self::default();
        snapshot.add(Group::Pulls, true, false);
        snapshot.items.extend(
            rows.into_iter()
                .map(|row| Item::new(root, project, Record::Pull(Box::new(row)))),
        );
        snapshot
    }
}

pub(super) fn read() -> Snapshot {
    let Ok(config) = Config::read() else {
        return Snapshot::unavailable();
    };
    let mut queue = Snapshot::default();
    let mut seen = BTreeSet::new();
    for configured in config
        .repos
        .iter()
        .cloned()
        .map(docket_platform::expand_home)
    {
        let Ok(root) =
            Repository::main_checkout(&configured).and_then(|path| Repository::discover(&path))
        else {
            queue.failed.extend(Group::ALL);
            continue;
        };
        if !seen.insert(root.clone()) {
            continue;
        }
        let project = root.file_name().map_or_else(
            || root.display().to_string(),
            |s| s.to_string_lossy().into_owned(),
        );
        queue.questions(&root, &project);
        queue.steps(&root, &project);
        queue.pulls(&root, &project, &config.repos);
    }
    queue.items.sort_by(|a, b| {
        (a.key.group, &a.project, &a.key.root, &a.key.id).cmp(&(
            b.key.group,
            &b.project,
            &b.key.root,
            &b.key.id,
        ))
    });
    queue
}
