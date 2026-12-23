//! Read pinned Git objects without updating refs, indexes, or fetching objects.
use super::{Claim, Footprint, PullRoster, RetainedPull, RosterMark, Settlement, Target, git_path};
use crate::{Repository, forge::Remote};
use jiff::Timestamp;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BuildFiles {
    pub footprint: Footprint,
    pub head: Option<String>,
    /// Clean checkout covered by a pinned open PR, or by the current target.
    pub handed_off: bool,
    pub clean: bool,
    pub(crate) launch_checkouts: Vec<LaunchCheckout>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LaunchCheckout {
    pub root: PathBuf,
    pub clean_head: Option<String>,
    pub base: Option<String>,
}

#[derive(Debug)]
struct Worktree {
    root: PathBuf,
    branch: Option<String>,
    head: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GitSnapshot {
    pub target: Option<Target>,
    pub tip: Option<String>,
    pub roster: Option<RosterMark>,
    pub previous_roster: Option<RosterMark>,
    pub pulls: Vec<Claim>,
    pub builds: BTreeMap<String, BuildFiles>,
    pub builds_read: bool,
    /// First-build preparations backed by the recorded Git checkout.
    pub(crate) preparations: BTreeMap<String, Timestamp>,
    /// Closed or retiring tickets with no checkout, local build branch, or open pull.
    /// The slot reader checks retained pulls and live terminals under its lock.
    pub(crate) retirements: BTreeSet<String>,
    pub(crate) retirement_history_len: Option<usize>,
}

impl GitSnapshot {
    /// Bind checkout absence to the journal prefix read before Git. Without
    /// that prefix, this snapshot cannot release a started claim.
    pub fn pin_retirements(&mut self, history_len: Option<usize>) {
        self.retirement_history_len = history_len.filter(|_| !self.retirements.is_empty());
    }

    /// A checkout not proved clean at its recorded base (or the launch tip
    /// when there is no recorded base for that checkout).
    #[must_use]
    pub fn launch_blocker(&self, ticket: &str, launch_tip: &str) -> Option<&Path> {
        self.builds
            .get(ticket)?
            .launch_checkouts
            .iter()
            .find(|tree| {
                tree.clean_head.as_deref() != Some(tree.base.as_deref().unwrap_or(launch_tip))
            })
            .map(|tree| tree.root.as_path())
    }
}

#[must_use]
pub fn snapshot(
    project: &Repository,
    roster: Option<&PullRoster>,
    previous: &BTreeMap<Target, RosterMark>,
    settle: impl FnOnce(&Target) -> BTreeMap<u64, Settlement>,
) -> GitSnapshot {
    let root = &project.root;
    let mut result = GitSnapshot::default();
    let Ok(branches) = Repository::branches(root) else {
        return result;
    };
    let code = branches.code_repo.as_deref().unwrap_or(root);
    let Some(remote) = run(code, &["remote", "get-url", "origin"])
        .and_then(|bytes| String::from_utf8(bytes).into_iter().next())
    else {
        return result;
    };
    let Remote::Hosted(repo) = Remote::parse(remote.trim_end()) else {
        return result;
    };
    let target = Target {
        repo: repo.slug().to_ascii_lowercase(),
        branch: branches.work_branch,
    };
    result.tip = oid(
        code,
        &[
            "rev-parse",
            "--verify",
            &format!("refs/remotes/origin/{}^{{commit}}", target.branch),
        ],
    );
    let prior = previous.get(&target);
    result.previous_roster = prior.cloned();
    let roster = roster.filter(|r| {
        r.current(&target, Timestamp::now()) && prior.is_none_or(|mark| mark.at <= r.at)
    });
    let Some(prefix) = project.prefix() else {
        return result;
    };
    let loop_read = loop_records(project);
    let empty = LoopRecords::default();
    let loop_records = loop_read.as_ref().unwrap_or(&empty);
    let branch_ticket = |branch| crate::pull::recorded::branch_ticket_id(branch, prefix);
    if let Some(roster) = roster {
        let retained = reconcile(code, &target, result.tip.as_deref(), roster, prior, settle);
        result.pulls.extend(retained.iter().map(|pull| {
            let pin = &pull.pin;
            Claim {
                source: pin.url.to_ascii_lowercase(),
                owners: if pin.cross_repo {
                    BTreeSet::new()
                } else {
                    branch_ticket(&pin.head_ref_name)
                        .into_iter()
                        .chain(
                            loop_records
                                .valid
                                .iter()
                                .filter(|(_, record)| {
                                    record
                                        .build_checkout()
                                        .is_some_and(|(_, branch, _)| branch == pin.head_ref_name)
                                })
                                .map(|(id, _)| (*id).to_owned()),
                        )
                        .collect()
                },
                target: target.clone(),
                active: false,
                footprint: pull_footprint(code, pull, roster).without_records(),
                head: crate::pull::valid_head(&pin.head_ref_oid).then(|| pin.head_ref_oid.clone()),
            }
        }));
        result.roster = Some(RosterMark {
            target: target.clone(),
            at: roster.at,
            pulls: Some(retained),
        });
    }
    if let Some(trees) = worktrees(code)
        && let Some(common_dir) = git_common_dir(code)
    {
        result.builds_read = true;
        result.builds = build_roster(
            project,
            &trees,
            &common_dir,
            prefix,
            &loop_records.valid,
            result.tip.as_deref(),
            roster,
        );
        result.preparations = preparations(loop_records, &result.builds);
        if let Some(roster) = roster
            && loop_read.is_some()
        {
            result.retirements = retirements(code, project, &trees, prefix, loop_records, roster);
        }
    }
    result.target = Some(target);
    result
}

#[derive(Default)]
struct LoopRecords<'a> {
    valid: BTreeMap<&'a str, crate::doc::LoopRecord>,
    unreadable: BTreeSet<&'a str>,
}

fn loop_records(project: &Repository) -> Option<LoopRecords<'_>> {
    let Ok(main) = Repository::main_checkout(&project.root) else {
        return None;
    };
    let mut read = LoopRecords::default();
    for ticket in project.list(None, None) {
        let id = ticket.id.as_str();
        let path = main.join("builds").join(id).join("loop.md");
        match path.symlink_metadata() {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Ok(_) => {
                if let Ok(record) = crate::doc::read_loop_in(&main, id) {
                    read.valid.insert(id, record);
                    continue;
                }
            }
            Err(_) => {}
        }
        read.unreadable.insert(id);
    }
    Some(read)
}

fn preparations(
    records: &LoopRecords<'_>,
    builds: &BTreeMap<String, BuildFiles>,
) -> BTreeMap<String, Timestamp> {
    records
        .valid
        .iter()
        .filter_map(|(&id, record)| {
            let at = record.prepared_at()?;
            let (path, _, _) = record.build_checkout()?;
            let build = builds.get(id)?;
            let [checkout] = build.launch_checkouts.as_slice() else {
                return None;
            };
            (checkout.root == path && checkout.base.is_some() && build.head.is_some())
                .then(|| (id.to_owned(), at))
        })
        .collect()
}

fn build_roster(
    project: &Repository,
    trees: &[Worktree],
    common_dir: &[u8],
    prefix: &str,
    loop_records: &BTreeMap<&str, crate::doc::LoopRecord>,
    tip: Option<&str>,
    roster: Option<&PullRoster>,
) -> BTreeMap<String, BuildFiles> {
    let mut builds = BTreeMap::<String, BuildFiles>::new();
    for tree in trees {
        let mut ids: BTreeSet<_> = tree
            .branch
            .as_deref()
            .and_then(|branch| crate::pull::recorded::branch_ticket_id(branch, prefix))
            .into_iter()
            .collect();
        ids.extend(
            loop_records
                .iter()
                .filter(|(_, record)| {
                    record.build_checkout().is_some_and(|(path, branch, _)| {
                        path == tree.root && tree.branch.as_deref() == Some(branch)
                    })
                })
                .map(|(id, _)| (*id).to_owned()),
        );
        for id in ids.into_iter().filter(|id| project.get(id).is_some()) {
            let record = loop_records.get(id.as_str());
            let mut build = build_files(tree, common_dir, tip, record, roster);
            let base = record
                .and_then(crate::doc::LoopRecord::build_checkout)
                .filter(|(path, branch, _)| {
                    *path == tree.root && tree.branch.as_deref() == Some(*branch)
                })
                .map(|(_, _, base)| base.to_owned());
            build.launch_checkouts.push(LaunchCheckout {
                root: tree.root.clone(),
                clean_head: build.head.clone().filter(|_| build.clean),
                base,
            });
            match builds.entry(id) {
                std::collections::btree_map::Entry::Occupied(mut entry) => {
                    let prior = entry.get_mut();
                    prior.footprint.add(&build.footprint);
                    prior.handed_off &= build.handed_off;
                    prior.clean &= build.clean;
                    prior.head = None;
                    prior.launch_checkouts.append(&mut build.launch_checkouts);
                }
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(build);
                }
            }
        }
    }
    builds
}

fn retirements(
    code: &Path,
    project: &Repository,
    trees: &[Worktree],
    prefix: &str,
    records: &LoopRecords<'_>,
    roster: &PullRoster,
) -> BTreeSet<String> {
    let mut candidates = project
        .list(Some("closed"), None)
        .into_iter()
        .map(|ticket| ticket.id.as_str())
        .filter(|id| !records.unreadable.contains(id))
        .collect::<BTreeSet<_>>();
    candidates.extend(
        records
            .valid
            .iter()
            .filter_map(|(id, record)| record.retiring().then_some(*id)),
    );
    if candidates.is_empty() {
        return BTreeSet::new();
    }
    let Some(branches) = run(
        code,
        &["for-each-ref", "--format=%(refname:strip=2)", "refs/heads/"],
    ) else {
        return BTreeSet::new();
    };
    let Ok(branches) = String::from_utf8(branches) else {
        return BTreeSet::new();
    };
    let occupied_branches = branches
        .lines()
        .chain(trees.iter().filter_map(|tree| tree.branch.as_deref()))
        .chain(
            roster
                .open
                .iter()
                .filter(|pin| !pin.cross_repo)
                .map(|pin| pin.head_ref_name.as_str()),
        )
        .collect::<BTreeSet<_>>();
    for branch in &occupied_branches {
        if let Some(id) = crate::pull::recorded::branch_ticket_id(branch, prefix) {
            candidates.remove(id.as_str());
        }
    }
    let tree_paths = trees
        .iter()
        .map(|tree| tree.root.as_path())
        .collect::<BTreeSet<_>>();
    candidates
        .into_iter()
        .filter(|id| {
            records
                .valid
                .get(id)
                .and_then(|record| record.build_checkout())
                .is_none_or(|(path, branch, _)| {
                    !tree_paths.contains(path) && !occupied_branches.contains(branch)
                })
        })
        .map(str::to_owned)
        .collect()
}

fn reconcile(
    code: &Path,
    target: &Target,
    tip: Option<&str>,
    roster: &PullRoster,
    prior: Option<&RosterMark>,
    settle: impl FnOnce(&Target) -> BTreeMap<u64, Settlement>,
) -> Vec<RetainedPull> {
    let visible: BTreeSet<_> = roster.open.iter().map(|pin| pin.number).collect();
    let gone: Vec<_> = prior
        .and_then(|mark| mark.pulls.as_ref())
        .into_iter()
        .flatten()
        .filter(|pull| !visible.contains(&pull.pin.number))
        .collect();
    let outcomes = if prior.is_some_and(|mark| mark.at < roster.at)
        && gone.iter().any(|pull| pull.settlement.is_none())
    {
        settle(target)
    } else {
        BTreeMap::new()
    };
    let mut retained: Vec<_> = roster
        .open
        .iter()
        .filter(|pin| pin.base_ref_name == target.branch)
        .map(|pin| RetainedPull {
            pin: pin.clone(),
            settlement: None,
        })
        .collect();
    for previous in gone {
        let result = outcomes
            .get(&previous.pin.number)
            .or(previous.settlement.as_ref());
        match result {
            Some(Settlement::Closed) => {}
            Some(Settlement::Merged { commit, pin }) => {
                if pin.base_ref_name == target.branch
                    && !tip.is_some_and(|tip| ancestor(code, commit, tip))
                {
                    let mut pin = pin.clone();
                    // A closed row's base can already include the landed head.
                    // Use the actual launch tip until it contains the merge.
                    if let Some(tip) = tip {
                        tip.clone_into(&mut pin.base_ref_oid);
                    }
                    retained.push(RetainedPull {
                        pin,
                        settlement: result.cloned(),
                    });
                }
            }
            None => retained.push(previous.clone()),
        }
    }
    retained.sort_by_key(|pull| pull.pin.number);
    retained
}

fn worktrees(root: &Path) -> Option<Vec<Worktree>> {
    let bytes = run(root, &["worktree", "list", "--porcelain", "-z"])?;
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return None;
    };
    if !text.ends_with("\0\0") {
        return None;
    }
    let mut trees = Vec::new();
    for record in text.trim_end_matches('\0').split("\0\0") {
        let mut fields = record.split('\0');
        let root = PathBuf::from(fields.next()?.strip_prefix("worktree ")?);
        if !root.is_absolute() {
            return None;
        }
        let mut branch = None;
        let mut head = None;
        for field in fields {
            if let Some(value) = field.strip_prefix("HEAD ") {
                head = Some(value.to_owned());
            } else if let Some(name) = field.strip_prefix("branch refs/heads/") {
                branch = Some(name.to_owned());
            }
        }
        if let Some(head) = head {
            trees.push(Worktree { root, branch, head });
        }
    }
    Some(trees)
}

fn git_common_dir(root: &Path) -> Option<Vec<u8>> {
    run(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
}

fn build_files(
    tree: &Worktree,
    common_dir: &[u8],
    tip: Option<&str>,
    record: Option<&crate::doc::LoopRecord>,
    roster: Option<&PullRoster>,
) -> BuildFiles {
    let root = &tree.root;
    // A prunable tree can still be listed by Git after another checkout reused its path.
    if !root.join(".git").exists() || git_common_dir(root).as_deref() != Some(common_dir) {
        return BuildFiles::default();
    }
    let Some(head) =
        oid(root, &["rev-parse", "--verify", "HEAD"]).filter(|head| head == &tree.head)
    else {
        return BuildFiles::default();
    };
    let mut dirty = Footprint::known(BTreeSet::new());
    for args in [
        &[
            "diff",
            "--name-only",
            "-z",
            "--no-renames",
            "--no-ext-diff",
            "--ignore-submodules=none",
            "--cached",
            &head,
            "--",
        ][..],
        &[
            "diff",
            "--name-only",
            "-z",
            "--no-renames",
            "--no-ext-diff",
            "--ignore-submodules=none",
            "--",
        ][..],
        &["ls-files", "-z", "--others", "--exclude-standard", "--"][..],
    ] {
        dirty.add(&paths(root, args).unwrap_or_default());
    }
    // Git can omit unstaged edits to these entries from `diff`.
    let hidden = run(root, &["ls-files", "-v", "-z"]).is_none_or(|bytes| {
        bytes.split(|byte| *byte == 0).any(|entry| {
            entry
                .first()
                .is_some_and(|flag| *flag == b'S' || flag.is_ascii_lowercase())
        })
    });
    dirty.complete &= !hidden;
    let clean = dirty.complete && dirty.paths.is_empty();
    let published = roster.into_iter().flat_map(|r| &r.open).any(|p| {
        !p.cross_repo
            && tree.branch.as_deref() == Some(p.head_ref_name.as_str())
            && ancestor(root, &head, &p.head_ref_oid)
    });
    let landed = tip.is_some_and(|tip| ancestor(root, &head, tip))
        && record
            .and_then(crate::doc::LoopRecord::build_checkout)
            .is_some_and(|(_, _, base)| head != base && ancestor(root, base, &head));
    let mut footprint = tip
        .and_then(|tip| committed(root, tip, &head))
        .unwrap_or_default();
    footprint.add(&dirty);
    if oid(root, &["rev-parse", "--verify", "HEAD"]).as_ref() != Some(&head) {
        return BuildFiles::default();
    }
    BuildFiles {
        footprint: footprint.without_records(),
        head: Some(head),
        handed_off: clean && (published || landed),
        clean,
        ..BuildFiles::default()
    }
}

fn ancestor(root: &Path, ancestor: &str, descendant: &str) -> bool {
    crate::pull::valid_head(ancestor)
        && crate::pull::valid_head(descendant)
        && run(root, &["merge-base", "--is-ancestor", ancestor, descendant]).is_some()
}

fn run(root: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let mut git = Repository::checkout_git(root);
    git.args(["--no-lazy-fetch", "--no-replace-objects"])
        .args(args);
    let Ok(out) = docket_platform::checkout::run(
        root,
        None,
        Duration::from_secs(2),
        crate::forge::LIST_LIMIT,
        git,
    ) else {
        return None;
    };
    out.status.success().then_some(out.stdout)
}

fn oid(root: &Path, args: &[&str]) -> Option<String> {
    let Ok(value) = String::from_utf8(run(root, args)?) else {
        return None;
    };
    let value = value.strip_suffix('\n')?;
    crate::pull::valid_head(value).then(|| value.to_owned())
}

fn pull_footprint(code: &Path, pull: &RetainedPull, roster: &PullRoster) -> Footprint {
    let pin = &pull.pin;
    if let Some(local) = committed(code, &pin.base_ref_oid, &pin.head_ref_oid) {
        return local;
    }
    if pull.settlement.is_some()
        || !crate::pull::valid_head(&pin.base_ref_oid)
        || !crate::pull::valid_head(&pin.head_ref_oid)
    {
        return Footprint::default();
    }
    roster.files.get(&pin.number).cloned().unwrap_or_default()
}

fn committed(root: &Path, base: &str, head: &str) -> Option<Footprint> {
    if !crate::pull::valid_head(base) || !crate::pull::valid_head(head) {
        return None;
    }
    // Refuse ambiguous multiple merge bases instead of making one look canonical.
    let fork = oid(root, &["merge-base", "--all", base, head])?;
    paths(
        root,
        &[
            "diff",
            "--name-only",
            "-z",
            "--no-renames",
            "--no-ext-diff",
            "--ignore-submodules=none",
            &fork,
            head,
            "--",
        ],
    )
}

fn paths(root: &Path, args: &[&str]) -> Option<Footprint> {
    let bytes = run(root, args)?;
    let mut paths = BTreeSet::new();
    let mut complete = true;
    for name in bytes.split_inclusive(|b| *b == 0) {
        match name
            .strip_suffix(&[0])
            .and_then(|name| std::str::from_utf8(name).into_iter().next())
            .filter(|name| git_path(name))
        {
            Some(name) => {
                paths.insert(name.to_owned());
            }
            None => complete = false,
        }
    }
    Some(Footprint { paths, complete })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn git(root: &Path, args: &[&str]) {
        let output = Repository::checkout_git(root)
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.test"])
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
    }

    #[test]
    fn a_home_relative_loop_claims_the_files_of_a_custom_branch() {
        let home = docket_platform::expand_home("~".into());
        let dir = tempfile::tempdir_in(&home).unwrap();
        let root = dir.path().join("repo");
        fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        git(&root, &["init", "-qb", "main"]);
        Repository::init(&root, "ex").unwrap();
        let tickets = root.join("tickets");
        docket_platform::write_private_atomic(
            &tickets,
            &tickets.join("ex-42.md"),
            b"---\nid: ex-42\ntitle: Build\ntype: task\nstatus: open\npriority: 2\nparent: null\n\
             blocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\n\
             created: 2026-12-20\nclosed: null\nclose_reason: null\n---\n",
        )
        .unwrap();
        git(&root, &["add", "docket.toml", "tickets"]);
        git(&root, &["commit", "--no-gpg-sign", "-qm", "base"]);
        git(
            &root,
            &["remote", "add", "origin", "https://github.com/example/test"],
        );
        git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(&root, &["remote", "set-head", "origin", "main"]);
        let tree = root.with_file_name("build");
        git(
            &root,
            &["worktree", "add", "-qb", "custom-branch", "../build"],
        );
        docket_platform::write_private_atomic(&tree, &tree.join("shared.rs"), b"dirty file\n")
            .unwrap();
        let project = Repository::load(&root).unwrap();
        let folder = root.join("builds/ex-42");
        fs::create_dir_all(&folder).unwrap();
        let loop_path = folder.join("loop.md");
        let relative = dir.path().strip_prefix(&home).unwrap().join("build");
        let base = oid(&root, &["rev-parse", "HEAD"]).unwrap();
        for worktree in [
            tree.display().to_string(),
            format!("~/{}", relative.display()),
        ] {
            let text = format!(
                "# Loop: ex-42\n- Build name: build\n- Tickets: ex-42\n- Worktree: {worktree}\n\
                 - Branch: custom-branch\n- Base SHA: {base}\n- Coordinator: t1\n- Author: coordinator\n"
            );
            docket_platform::write_private_atomic(&folder, &loop_path, text.as_bytes()).unwrap();
            let seen = snapshot(&project, None, &BTreeMap::new(), |_| BTreeMap::new());
            let build = seen
                .builds
                .get("ex-42")
                .unwrap_or_else(|| panic!("no claim for {worktree}"));
            assert_eq!(
                build.footprint,
                Footprint::known(BTreeSet::from(["shared.rs".into()]))
            );
            assert_eq!(fs::read_to_string(&loop_path).unwrap(), text);
        }
    }
}
