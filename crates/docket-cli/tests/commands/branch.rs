use super::fixture::{Check, Repo, descendants};
use crate::fixture_io::write;
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

const PREFIX: &str = "prefix = \"test\"\n";
const STAGING: &str = "prefix = \"test\"\nwork_branch = \"team/next\"\n";
const UNRECORDED: &str = "work branch team/next has no epic and end condition: set work_branch_epic and work_branch_until in docket.toml";

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct BranchReport {
    work_branch: String,
    default_branch: String,
    warnings: Vec<String>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct LinkedBranch {
    work_branch: String,
    default_branch: String,
    code_repo: PathBuf,
    warnings: Vec<String>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Registration {
    work_branch: Option<String>,
}

fn branch(work_branch: &str, warnings: &[&str]) -> BranchReport {
    BranchReport {
        work_branch: work_branch.into(),
        default_branch: "trunk".into(),
        warnings: warnings.iter().map(|warning| (*warning).into()).collect(),
    }
}

fn linked_branch(code: &Path, work_branch: &str, warnings: &[&str]) -> LinkedBranch {
    let BranchReport {
        work_branch,
        default_branch,
        warnings,
    } = branch(work_branch, warnings);
    LinkedBranch {
        work_branch,
        default_branch,
        code_repo: code.canonicalize().unwrap(),
        warnings,
    }
}

fn remote(repo: &Repo, root: &Path, config: Option<&str>) {
    let git = |args: &[&str]| repo.git_at(root, args);
    git(&["init", "--bare", "-b", "trunk", "remote.git"]);
    if let Some(config) = config {
        write(root.join("docket.toml"), config);
        git(&["add", "docket.toml"]);
    }
    git(&["commit", "--allow-empty", "-m", "seed"]);
    git(&["remote", "add", "origin", "remote.git"]);
    git(&[
        "push",
        "origin",
        "HEAD:refs/heads/trunk",
        "HEAD:refs/heads/team/next",
    ]);
    git(&["remote", "set-head", "origin", "trunk"]);
}

fn refusal(repo: &Repo, details: &[&str]) {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Refusal {
        code: String,
        message: String,
    }
    let out = repo.run(&["branch", "--json"]);
    assert_eq!(out.code, Some(2), "{out}");
    let body: Refusal = serde_json::from_str(&out.stdout).unwrap();
    assert_eq!(body.code, "docket_failed");
    assert_eq!(out.stderr, format!("error: {}\n", body.message));
    for detail in details {
        assert!(out.stderr.contains(detail), "missing {detail}: {out}");
    }
}

fn linked_project(repo: &Repo, code_config: Option<&str>, work_branch: &str) -> PathBuf {
    let code = repo.root.join("darkroom");
    repo.git(&["init", "-q", "darkroom"]);
    remote(repo, &code, code_config);
    write(repo.root.join(".gitignore"), "/darkroom/\n");
    repo.config(&format!(
        "{PREFIX}code_repo = \"./darkroom\"\nwork_branch = \"{work_branch}\"\n"
    ));
    repo.git(&["add", ".gitignore", "docket.toml"]);
    repo.git(&["commit", "-m", "link"]);
    code
}

#[test]
fn branch_link_uses_committed_ticket_settings_without_writing_code() {
    let repo = Repo::new();
    let code = linked_project(&repo, Some("work_branch = \"trunk\"\n"), "team/next");
    repo.git_at(&code, &["worktree", "add", "-b", "camera", "studio"]);
    let linked = repo.worktree("reader");
    repo.config(&format!("{PREFIX}code_repo = \"./wrong\"\n"));
    let snapshot = || {
        descendants(&code)
            .into_iter()
            .map(|path| {
                let metadata = fs::metadata(&path).unwrap();
                let contents = metadata.is_file().then(|| fs::read(&path).unwrap());
                (path, (metadata.modified().unwrap(), contents))
            })
            .collect::<BTreeMap<_, _>>()
    };
    let before = snapshot();
    for cwd in [&repo.root, &linked] {
        let result: LinkedBranch = repo.read_at(cwd, &["branch", "--json"]);
        assert_eq!(result, linked_branch(&code, "team/next", &[UNRECORDED]));
        let trees = repo.git_at(&result.code_repo, &["worktree", "list", "--porcelain"]);
        assert!(trees.contains("branch refs/heads/camera\n"), "{trees}");
        assert!(!trees.contains("branch refs/heads/reader\n"), "{trees}");
    }
    repo.config(&format!("{PREFIX}code_repo = \"./darkroom\"\n"));
    repo.git(&["commit", "-am", "remove required work branch"]);
    refusal(&repo, &["work_branch"]);
    assert_eq!(snapshot(), before);
}

#[test]
fn branch_defaults_to_cached_origin_head() {
    let repo = Repo::new();
    remote(&repo, &repo.root, None);
    repo.config(STAGING);
    let out = repo.run_at(&repo.root.join("tickets"), &["branch", "--json"]);
    assert_eq!(out.code, Some(0), "{out}");
    assert_eq!(
        out.stdout,
        "{\"work_branch\":\"trunk\",\"default_branch\":\"trunk\",\"warnings\":[]}\n"
    );
}

#[test]
fn branch_reads_work_branch_without_contacting_origin() {
    let repo = Repo::new();
    remote(&repo, &repo.root, Some(STAGING));
    fs::rename(repo.root.join("remote.git"), repo.root.join("offline.git")).unwrap();
    fs::remove_file(repo.root.join("docket.toml")).unwrap();
    assert_eq!(
        repo.read::<BranchReport>(&["branch", "--json"]),
        branch("team/next", &[UNRECORDED])
    );
}

#[test]
fn branch_ignores_feature_only_setting() {
    let repo = Repo::new();
    remote(&repo, &repo.root, Some(PREFIX));
    repo.git(&["switch", "-c", "feature"]);
    repo.config(STAGING);
    repo.git(&["commit", "-am", "feature only"]);
    assert_eq!(
        repo.read::<BranchReport>(&["branch", "--json"]),
        branch("trunk", &[])
    );
}

#[test]
fn branch_agrees_in_linked_and_detached_checkouts() {
    let repo = Repo::new();
    remote(&repo, &repo.root, Some(STAGING));
    let linked = repo.worktree("feature");
    repo.git(&["switch", "--detach"]);
    for cwd in [&repo.root, &linked] {
        write(
            cwd.join("docket.toml"),
            format!("{PREFIX}work_branch = \"trunk\"\n"),
        );
        assert_eq!(
            repo.read_at::<BranchReport>(cwd, &["branch", "--json"]),
            branch("team/next", &[UNRECORDED])
        );
    }
}

#[test]
fn branch_refuses_malformed_cached_config() {
    let repo = Repo::new();
    remote(&repo, &repo.root, Some("work_branch = ["));
    repo.config(PREFIX);
    refusal(&repo, &["origin/trunk:docket.toml"]);
}

#[test]
fn branch_refuses_unreadable_cached_blob() {
    let repo = Repo::new();
    remote(&repo, &repo.root, Some(PREFIX));
    let oid = repo.git(&["rev-parse", "origin/trunk:docket.toml"]);
    let (dir, name) = oid.trim().split_at(2);
    fs::remove_file(repo.root.join(".git/objects").join(dir).join(name)).unwrap();
    refusal(&repo, &["origin/trunk:docket.toml"]);
}

#[test]
fn branch_requires_exact_remote_work_branch() {
    let repo = Repo::new();
    remote(&repo, &repo.root, None);
    repo.git(&["branch", "next"]);
    for name in ["next", "HEAD", "trunk~0"] {
        repo.config(&format!("{PREFIX}work_branch = \"{name}\"\n"));
        repo.git(&["add", "docket.toml"]);
        repo.git(&["commit", "-m", name]);
        repo.git(&["push", "origin", "HEAD:refs/heads/trunk"]);
        refusal(&repo, &["origin/trunk:docket.toml", name]);
    }
}

#[test]
fn registered_work_branch_before_default_branch_names_one() {
    let repo = Repo::new();
    remote(&repo, &repo.root, None);
    repo.config(PREFIX);
    repo.git(&["add", "docket.toml"]);
    repo.git(&["commit", "-m", "staging setup"]);
    repo.git(&["push", "origin", "HEAD:refs/heads/team/next"]);
    let linked = repo.worktree("build");
    assert_eq!(
        repo.read::<BranchReport>(&["branch", "--json"]),
        branch("trunk", &[])
    );
    let refused = repo.run(&["work-branch", "team/next"]);
    assert_eq!(refused.code, Some(2), "{refused}");
    assert!(refused.stderr.contains("--owner"), "{refused}");
    assert_eq!(
        repo.read::<Registration>(&["work-branch", "team/next", "--owner", "--json"]),
        Registration {
            work_branch: Some("team/next".into())
        }
    );
    let store = repo.root.join(".git/docket/work-branch");
    assert_eq!(fs::read_to_string(&store).unwrap(), "team/next\n");
    repo.put("test-1", &[]);
    assert_eq!(repo.ids(&["ls"]), ["test-1"]);
    assert!(repo.read::<Check>(&["check"]).valid);
    for cwd in [&repo.root, &linked, &repo.root.join("tickets")] {
        assert_eq!(
            repo.read_at::<BranchReport>(cwd, &["branch", "--json"]),
            branch("team/next", &[UNRECORDED])
        );
    }
    repo.git(&["update-ref", "-d", "refs/remotes/origin/team/next"]);
    refusal(&repo, &["team/next", "missing"]);
    repo.git(&["fetch", "origin"]);
    assert_eq!(
        repo.read::<Registration>(&["work-branch", "--clear", "--owner", "--json"]),
        Registration { work_branch: None }
    );
    assert!(!store.exists());
    assert_eq!(
        repo.read::<BranchReport>(&["branch", "--json"]),
        branch("trunk", &[])
    );
}

#[test]
fn work_branch_registration_refuses_unknown_and_bad_names() {
    let repo = Repo::new();
    remote(&repo, &repo.root, None);
    let page = repo.run(&["help", "work-branch"]).stdout;
    assert_eq!(page, repo.run(&["work-branch", "--help"]).stdout);
    for text in [
        "Usage: docket work-branch",
        "docket work-branch --clear --owner",
        "Output",
        "Exit",
    ] {
        assert!(page.contains(text), "{page}");
    }
    for name in ["missing", "HEAD", "trunk~0", "team/next\n", "-x", ""] {
        let out = repo.run(&["work-branch", name, "--owner"]);
        assert_eq!(out.code, Some(2), "{out}");
        if name != "-x" {
            assert!(
                out.stderr
                    .contains("missing from the cached branches of origin"),
                "{out}"
            );
        }
        assert!(!repo.root.join(".git/docket/work-branch").exists());
    }
    for args in [
        &["work-branch", "--owner"][..],
        &["work-branch", "team/next", "--clear", "--owner"],
    ] {
        let out = repo.run(args);
        assert_ne!(out.code, Some(0), "{out}");
    }
}

#[test]
fn registered_work_branch_must_agree_with_default_branch_setting() {
    let repo = Repo::new();
    remote(&repo, &repo.root, None);
    repo.git(&["push", "origin", "HEAD:refs/heads/other"]);
    repo.ok(&["work-branch", "team/next", "--owner"]);
    for setting in ["team/next", "other", "trunk"] {
        repo.config(&format!("{PREFIX}work_branch = \"{setting}\"\n"));
        repo.git(&["add", "docket.toml"]);
        repo.git(&["commit", "-m", setting]);
        repo.git(&["push", "origin", "HEAD:refs/heads/trunk"]);
        if setting == "team/next" {
            assert_eq!(
                repo.read::<BranchReport>(&["branch", "--json"]),
                branch(setting, &[UNRECORDED])
            );
        } else {
            refusal(&repo, &["team/next", setting, "origin/trunk:docket.toml"]);
        }
    }
}

#[test]
fn registered_work_branch_refuses_unreadable_store() {
    let repo = Repo::new();
    remote(&repo, &repo.root, None);
    let store = repo.root.join(".git/docket/work-branch");
    fs::create_dir_all(store.parent().unwrap()).unwrap();
    for text in ["", "team/next\nother\n", " team/next\n"] {
        write(&store, text);
        refusal(&repo, &["work-branch"]);
    }
    fs::remove_file(&store).unwrap();
    write(repo.root.join("target"), "team/next\n");
    symlink(repo.root.join("target"), &store).unwrap();
    refusal(&repo, &["work-branch"]);
}

#[test]
fn linked_project_ignores_and_refuses_registration() {
    let repo = Repo::new();
    let code = linked_project(&repo, None, "trunk");
    let refused = repo.run(&["work-branch", "team/next", "--owner"]);
    assert_eq!(refused.code, Some(2), "{refused}");
    assert!(
        refused.stderr.contains("work_branch stays in docket.toml"),
        "{refused}"
    );
    for root in [&repo.root, &code] {
        fs::create_dir_all(root.join(".git/docket")).unwrap();
        write(root.join(".git/docket/work-branch"), "team/next\n");
    }
    assert_eq!(
        repo.read::<LinkedBranch>(&["branch", "--json"]),
        linked_branch(&code, "trunk", &[])
    );
}

#[test]
fn branch_requires_origin_even_with_cached_refs() {
    let repo = Repo::new();
    remote(&repo, &repo.root, None);
    repo.git(&["config", "--remove-section", "remote.origin"]);
    refusal(&repo, &["remote", "origin"]);
}

#[test]
fn branch_requires_resolvable_default_even_with_work_branch() {
    let repo = Repo::new();
    remote(&repo, &repo.root, Some(STAGING));
    repo.git(&["update-ref", "-d", "refs/remotes/origin/trunk"]);
    refusal(&repo, &["default branch", "origin/HEAD"]);
    repo.git(&["remote", "set-head", "origin", "--delete"]);
    refusal(&repo, &["default branch", "origin/HEAD"]);
}
