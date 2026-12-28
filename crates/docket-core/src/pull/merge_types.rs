//! Merge policy from the owner's project registry and the shared factory's cached default.
use super::{
    receipt::{Allowed, ChangeCheck, Requirement, Verdict},
    records::FileList,
    valid_head,
};
use crate::{
    Repository,
    rules::{self, Allowance, Evidence as Met, Settings, Stage, Ticket, When},
};
use serde::Deserialize;
use std::{fs, io, path::Path, time::Duration};
use yaml_rust2::YamlLoader;

mod gate_carry;
pub(super) use gate_carry::{carried_gate_head, gate_carries};

pub(super) const SKILLS_ORIGIN: &str = "rpmessner/skills";

#[derive(Debug)]
pub(super) struct Policy {
    settings: Settings,
    protected: Vec<String>,
}

#[derive(Debug)]
pub(super) struct FactoryPolicy {
    policy: Policy,
}

/// The factory table on the skills checkout's cached default branch.
fn factory_doc(skills: &Path) -> Option<yaml_rust2::Yaml> {
    let reference = git(skills, &["symbolic-ref", "refs/remotes/origin/HEAD"])?;
    let reference = reference.trim_end_matches('\n');
    if !reference.starts_with("refs/remotes/origin/") {
        return None;
    }
    let text = blob(skills, reference, "factory/factory.yaml")?;
    let Ok(mut docs) = YamlLoader::load_from_str(&text) else {
        return None;
    };
    if docs.len() != 1 {
        return None;
    }
    docs.pop()
}

/// A merge type the factory table defines, with the words a person reads for its rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeType {
    pub key: String,
    pub name: String,
    /// Whether a pull request needs the owner's Approve under this type.
    pub owner_approve: bool,
    /// What a pull request needs before it merges, in plain words.
    pub rule: String,
    /// The same, completing "A pull request will need ...".
    pub needs: String,
}

impl MergeType {
    /// Production is always offered, even when the table cannot be read: it is the rule
    /// that applies when nothing else does.
    pub(crate) fn production() -> Self {
        Self::new("production", true, true, "full")
    }

    fn new(key: &str, owner_approve: bool, review: bool, gate: &str) -> Self {
        let mut name = key.to_owned();
        if let Some(first) = name.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        let gate_words = if gate == "full" {
            "the gate"
        } else {
            "build and tests"
        };
        let (rule, needs) = if owner_approve {
            (
                "Needs your Approve before it merges.".to_owned(),
                "your Approve".to_owned(),
            )
        } else if review {
            (
                format!(
                    "Merges once {gate_words} and a review pass at the latest head. No Approve needed."
                ),
                format!("{gate_words} and a review passing at the latest head"),
            )
        } else {
            (
                format!(
                    "Merges once {gate_words} pass at the latest head. No Approve or review needed."
                ),
                format!("{gate_words} passing at the latest head"),
            )
        };
        Self {
            key: key.to_owned(),
            name,
            owner_approve,
            rule,
            needs,
        }
    }
}

/// Types the factory table defines, in table order. A type docket's verdict could not
/// evaluate (a field missing or unknown) is left out, so it is never offered.
pub(crate) fn factory_types(skills: &Path) -> Option<Vec<MergeType>> {
    let doc = factory_doc(skills)?;
    let table = doc["x-house"]["merge-types"]["types"].as_hash()?;
    let mut types = Vec::new();
    for (key, rule) in table {
        let (Some(key), Some(owner_approve), Some(review), Some(gate)) = (
            key.as_str(),
            rule["owner_approve"].as_bool(),
            rule["review"].as_bool(),
            rule["gate"].as_str(),
        ) else {
            continue;
        };
        let plain =
            |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_');
        if !matches!(gate, "full" | "builds-and-tests") || key.is_empty() || !key.chars().all(plain)
        {
            continue;
        }
        types.push(MergeType::new(key, owner_approve, review, gate));
    }
    Some(types)
}

impl FactoryPolicy {
    pub(super) fn load(skills: &Path, kind: &str, mut protected: Vec<String>) -> Option<Self> {
        let doc = factory_doc(skills)?;
        let config = &doc["x-house"]["merge-types"];
        let rule = &config["types"][kind];
        let owner_approve = rule["owner_approve"].as_bool()?;
        // Dispatch selects the commands according to this field; the stage log attests their pass.
        if !matches!(rule["gate"].as_str()?, "full" | "builds-and-tests") {
            return None;
        }
        let settings = Settings::from_factory_type(owner_approve, rule["review"].as_bool()?);
        for path in config["protectedPaths"].as_vec()? {
            protected.push(path.as_str()?.to_owned());
        }
        protected
            .iter()
            .all(|path| path_valid(path.strip_suffix('/').unwrap_or(path)))
            .then_some(Self {
                policy: Policy {
                    settings,
                    protected,
                },
            })
    }

    pub(super) const fn settings(&self) -> Settings {
        self.policy.settings
    }

    /// The same protected folders, judged under the project's own settings.
    pub(super) fn under(&self, settings: Settings) -> Policy {
        Policy {
            settings,
            protected: self.policy.protected.clone(),
        }
    }

    pub(super) fn into_typed(self) -> Option<Policy> {
        (self.policy.settings.approve != When::Always).then_some(self.policy)
    }

    pub(super) fn needs_review(&self) -> bool {
        self.policy.needs_review()
    }
}

impl Policy {
    pub(super) fn needs_review(&self) -> bool {
        rules::answer(&self.settings, Ticket::default(), None).applies(Stage::Review)
    }

    /// Safety requires a readable door and complete files. Check both sides of renames.
    pub(super) fn check_changes(&self, body: Option<&str>, files: &FileList) -> ChangeCheck {
        if body.is_some_and(|body| body.lines().any(|line| line.trim() == "**Door:** one-way")) {
            return ChangeCheck::OneWay;
        }
        let FileList::Complete(files) = files else {
            return ChangeCheck::Unreadable;
        };
        if files.is_empty() {
            return ChangeCheck::Unreadable;
        }
        let mut unreadable = body.is_none();
        for path in files.iter().flat_map(|file| {
            [
                Some(file.filename.as_str()),
                file.previous_filename.as_deref(),
            ]
            .into_iter()
            .flatten()
        }) {
            if !path_valid(path) {
                unreadable = true;
            } else if self.protects_path(path) {
                return ChangeCheck::ProtectedPath;
            }
        }
        if unreadable {
            ChangeCheck::Unreadable
        } else {
            ChangeCheck::Clear
        }
    }

    fn protects_path(&self, path: &str) -> bool {
        self.protected.iter().any(|protected| {
            let root = protected.strip_suffix('/').unwrap_or(protected);
            path == root
                || path
                    .strip_prefix(root)
                    .is_some_and(|suffix| suffix.starts_with('/'))
                || root
                    .strip_prefix(path)
                    .is_some_and(|suffix| suffix.starts_with('/'))
        })
    }
}

fn path_valid(path: &str) -> bool {
    path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

#[derive(Debug)]
pub(super) struct Evidence<'a> {
    pub(super) policy: &'a Policy,
    pub(super) gate_head: &'a str,
    pub(super) review_clean: bool,
    pub(super) changes: ChangeCheck,
}

/// Owner (exact or carried) wins. Otherwise the type may approve the *current* head,
/// or the owner's original refusal stands for the next rule to consider.
pub(super) fn verdict(
    approval: Result<Allowed, Verdict>,
    head: &str,
    evidence: Option<Evidence<'_>>,
) -> Result<Allowed, Verdict> {
    let refused = match approval {
        Ok(allowed) => return Ok(allowed),
        Err(reason @ (Verdict::Missing | Verdict::Stale)) => reason,
        Err(reason) => return Err(reason),
    };
    let Some(evidence) = evidence else {
        return Err(refused);
    };
    let met = |met| if met { Met::Met } else { Met::Unmet };
    // The new-dependency and size facts are not read yet, so they match no risk.
    let (one_way, named_folders) = evidence.changes.facts();
    let pull = rules::Pull {
        one_way,
        named_folders,
        gate: met(evidence.gate_head == head),
        review: met(evidence.review_clean),
        ..rules::Pull::default()
    };
    // A merge rests on the project's rules only after the owner's Approve is out of the way.
    let answer = rules::answer(&evidence.policy.settings, Ticket::default(), Some(&pull));
    match answer.approval.without_owner {
        Some(Allowance::GateAndReview) => Ok(Allowed::Personal),
        Some(Allowance::GateOnly) => Ok(Allowed::Prototyping),
        None => Err(refused),
    }
}

const STAGE_PREFIX: &str = "- Stage log: ";
pub(super) const LIMIT: u64 = 1_048_576;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum LogEntry {
    Stage {
        from: String,
        to: String,
        graph: String,
        head: Option<String>,
    },
    Check {
        check: CheckKind,
        head: String,
        result: String,
        #[serde(default, deserialize_with = "present_tested")]
        tested: Option<String>,
    },
    Event {},
}

fn present_tested<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    String::deserialize(input).map(Some)
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum CheckKind {
    Gate,
    Review,
}

#[derive(Debug)]
enum GateCheck {
    Passed { tested: Option<String> },
    Failed,
    Unreadable,
}

#[derive(Debug, Default)]
pub(super) struct Stages {
    gate: Option<String>,
    review: Option<String>,
    gate_check: Option<GateCheck>,
    review_check: Option<Requirement>,
}

impl Stages {
    pub(super) const fn has_gate_check(&self) -> bool {
        self.gate_check.is_some()
    }

    pub(super) fn gate(
        &self,
        head: &str,
        verify_carry: impl FnOnce(&str) -> Requirement,
    ) -> Requirement {
        match &self.gate_check {
            Some(GateCheck::Passed { tested }) => match tested.as_deref() {
                Some(tested) if !valid_head(tested) => Requirement::Unreadable,
                Some(tested) if tested != head => verify_carry(tested),
                _ => Requirement::Satisfied,
            },
            Some(GateCheck::Unreadable) => Requirement::Unreadable,
            None if self.gate.as_deref() == Some(head) => Requirement::Satisfied,
            Some(GateCheck::Failed) | None => Requirement::Unmet,
        }
    }

    pub(super) fn review(
        &self,
        head: &str,
        verify_carry: impl FnOnce(&str) -> Requirement,
    ) -> Requirement {
        self.review_check
            .unwrap_or_else(|| match self.review.as_deref() {
                Some(review) if review == head => Requirement::Satisfied,
                Some(review) => verify_carry(review),
                None => Requirement::Unmet,
            })
    }

    pub(super) fn load(main: &Path, id: &str, branch: &str, live_head: &str) -> Option<Self> {
        let path = format!("builds/{id}/loop.md");
        let text = match local_record(main, id) {
            Ok(Some(text)) => text,
            Ok(None) => match records_copy(main, id, &path) {
                Ok(Some(text)) => text,
                Ok(None) => return Some(Self::default()),
                Err(_) => return None,
            },
            Err(_) => return None,
        };
        let tickets = text
            .lines()
            .find_map(|line| line.strip_prefix("- Tickets: "))?;
        let recorded_branch = text
            .lines()
            .find_map(|line| line.strip_prefix("- Branch: "))?;
        if tickets.split_whitespace().next() != Some(id) || recorded_branch != branch {
            return None;
        }
        let mut stages = Self::default();
        for line in text
            .lines()
            .filter_map(|line| line.strip_prefix(STAGE_PREFIX))
        {
            let Ok(entry) = serde_json::from_str::<LogEntry>(line) else {
                return None;
            };
            let (from, to, graph, head) = match entry {
                LogEntry::Stage {
                    from,
                    to,
                    graph,
                    head,
                } => (from, to, graph, head),
                LogEntry::Check {
                    check,
                    head,
                    result,
                    tested,
                } if head == live_head => {
                    match check {
                        CheckKind::Gate => {
                            stages.gate_check = Some(match result.as_str() {
                                "pass" => GateCheck::Passed { tested },
                                "fail" => GateCheck::Failed,
                                _ => GateCheck::Unreadable,
                            });
                        }
                        CheckKind::Review => {
                            stages.review_check = Some(match (result.as_str(), tested) {
                                ("pass", None) => Requirement::Satisfied,
                                ("findings" | "sent-back", None) => Requirement::Unmet,
                                _ => Requirement::Unreadable,
                            });
                        }
                    }
                    continue;
                }
                LogEntry::Check { .. } | LogEntry::Event {} => continue,
            };
            if from == "start" {
                stages = Self::default();
            }
            if graph != "allowed" {
                continue;
            }
            let head = head.filter(|head| valid_head(head));
            match (from.as_str(), to.as_str()) {
                ("build", "review") => stages.gate = head,
                ("review", "publish") => stages.review = head,
                _ => {}
            }
        }
        Some(stages)
    }
}

/// A local loop overrides its cached copies. A symlink or unreadable file is not an absence.
pub(super) fn local_record(main: &Path, id: &str) -> io::Result<Option<String>> {
    let mut path = main.join("builds");
    for part in [id, "loop.md"] {
        match path.symlink_metadata() {
            Ok(meta) if meta.is_dir() => path.push(part),
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(err),
            Ok(_) => return Err(io::Error::other("expected a real build directory")),
        }
    }
    match path.symlink_metadata() {
        Ok(meta) if meta.is_file() && meta.len() <= LIMIT => fs::read_to_string(path).map(Some),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
        Ok(_) => Err(io::Error::other(
            "expected a regular loop record within the read limit",
        )),
    }
}

pub(super) fn records_copy(main: &Path, id: &str, path: &str) -> io::Result<Option<String>> {
    for reference in records_refs(main, id)? {
        if let Some(text) = committed_blob(main, &reference, path)? {
            return Ok(Some(text));
        }
        // New-route records may have no loop. Keep looking for the older loop, if any;
        // its review history still matters. A legacy records ref with no loop is unreadable.
        let gate = super::gate_record::path(id);
        if committed_blob(main, &reference, &gate)?.is_none() {
            return Err(io::Error::other("cannot read cached stage log"));
        }
    }
    Ok(None)
}

pub(super) fn records_refs(main: &Path, id: &str) -> io::Result<Vec<String>> {
    let stem = format!("refs/remotes/origin/chore/{id}-records");
    let refs = git(
        main,
        &[
            "for-each-ref",
            "--sort=-version:refname",
            "--format=%(refname)",
            &stem,
            &format!("{stem}-*"),
        ],
    )
    .ok_or_else(|| io::Error::other("cannot list cached records refs"))?;
    Ok(refs
        .lines()
        .filter(|name| {
            *name == stem
                || name
                    .strip_prefix(&stem)
                    .and_then(|s| s.strip_prefix('-'))
                    .is_some_and(|n| n.parse::<u64>().is_ok_and(|n| n > 1))
        })
        .map(str::to_owned)
        .collect())
}

fn blob(repo: &Path, reference: &str, path: &str) -> Option<String> {
    let Ok(Some(text)) = committed_blob(repo, reference, path) else {
        return None;
    };
    Some(text)
}

/// Pin the file to the listed regular blob (no symlink or second ref lookup).
pub(super) fn committed_blob(
    repo: &Path,
    reference: &str,
    path: &str,
) -> io::Result<Option<String>> {
    let entry = git(repo, &["ls-tree", "--full-tree", reference, "--", path])
        .ok_or_else(|| io::Error::other("cannot list committed records"))?;
    if entry.is_empty() {
        return Ok(None);
    }
    let mut fields = entry.split_whitespace();
    let (Some("100644" | "100755"), Some("blob"), Some(oid)) =
        (fields.next(), fields.next(), fields.next())
    else {
        return Err(io::Error::other("expected a regular committed record"));
    };
    git(repo, &["cat-file", "blob", oid])
        .map(Some)
        .ok_or_else(|| io::Error::other("cannot read committed record"))
}

fn git(repo: &Path, args: &[&str]) -> Option<String> {
    let mut command = Repository::checkout_git(repo);
    command.args(args);
    let Ok(output) =
        docket_platform::checkout::run(repo, None, Duration::from_secs(3), LIMIT, command)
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

#[cfg(test)]
mod baseline;
#[cfg(test)]
mod tests;
