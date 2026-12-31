mod branch_warnings;
pub(crate) mod link;
pub(crate) mod type_setting;
use crate::{
    Repository, RepositoryError,
    repository::{invalid, io},
    valid_id,
};
use docket_platform::REGISTRY_FILES;
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct Docs {
    pub allow: Vec<String>,
    pub legacy: Vec<String>,
}
#[derive(Debug, Default, Deserialize)]
pub(crate) struct Config {
    pub prefix: Option<String>,
    pub work_branch: Option<String>,
    #[serde(default)]
    pub advisory_checks: std::collections::BTreeSet<String>,
    #[serde(default)]
    pub docs: Docs,
    #[serde(flatten)]
    pub branch_policy: BranchPolicy,
}
#[derive(Default, Deserialize)]
struct PythonPolicy {
    #[serde(default)]
    allow_python: bool,
}

pub(crate) fn local_python_policy(root: &Path) -> Result<Option<bool>, RepositoryError> {
    read::<PythonPolicy>(&root.join("docket.toml"))
        .map(|policy| policy.map(|config| config.allow_python))
}

pub(crate) fn python_policy(text: &str) -> Result<bool, toml::de::Error> {
    toml::from_str::<PythonPolicy>(text).map(|config| config.allow_python)
}

pub(crate) fn allows_python(root: &Path) -> Result<bool, RepositoryError> {
    if let Some(allow) = local_python_policy(root)? {
        return Ok(allow);
    }
    if root.join(".git").is_file() {
        let main = Repository::main_checkout(root)?;
        return Ok(read::<PythonPolicy>(&main.join("docket.toml"))?
            .unwrap_or_default()
            .allow_python);
    }
    Ok(false)
}

#[derive(Default, Deserialize)]
struct BranchConfig {
    work_branch: Option<String>,
    #[serde(flatten)]
    policy: BranchPolicy,
    #[serde(default)]
    records_merge: bool,
    // Read only when `records_merge` is on, so it cannot break the work branch otherwise.
    advisory_checks: Option<toml::Value>,
}

/// Settings for epic and release branches in `docket.toml`.
#[derive(Clone, Debug, Default, Deserialize, serde::Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct BranchPolicy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_branch_epic: Option<String>,
    #[serde(deserialize_with = "read_end", skip_serializing_if = "Option::is_none")]
    pub work_branch_until: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub release_branches: Vec<String>,
}

fn read_end<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    use serde::de::Error as _;
    match toml::Value::deserialize(input)? {
        toml::Value::String(end) => Ok(Some(end)),
        toml::Value::Datetime(date) if date.time.is_none() => Ok(Some(date.to_string())),
        toml::Value::Datetime(_)
        | toml::Value::Integer(_)
        | toml::Value::Float(_)
        | toml::Value::Boolean(_)
        | toml::Value::Array(_)
        | toml::Value::Table(_) => Err(D::Error::custom(branch_warnings::END_HELP)),
    }
}

/// docket-0my: a pull request changing only `tickets/` and `builds/` may merge into the work branch
/// without the owner's Approve. Read only from the cached default branch's committed
/// `docket.toml`, so a checkout edit or the pull request itself cannot turn it on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordsMerge {
    /// Check names (or status contexts) that never block, as in decision 38.
    pub advisory_checks: std::collections::BTreeSet<String>,
}
#[derive(Deserialize)]
struct Registration {
    key: String,
    path: Option<PathBuf>,
    code_path: Option<PathBuf>,
    prefix: Option<String>,
    docs: Option<Docs>,
    #[serde(rename = "type")]
    project_type: Option<toml::Value>,
    protected_paths: Option<toml::Value>,
}
#[derive(Default, Deserialize)]
struct Registry {
    #[serde(default)]
    repos: Vec<Registration>,
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, RepositoryError> {
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text)
            .map(Some)
            .map_err(|e| invalid(path, e.to_string())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io(path, e)),
    }
}

fn registry(dir: Option<&Path>) -> Result<Option<Vec<Registration>>, RepositoryError> {
    let Some(dir) = dir else {
        return Ok(None);
    };
    let read = |path: &Path| match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(None),
        Err(e) => Err(io(path, e)),
    };
    let [shared_path, local_path] = REGISTRY_FILES.map(|name| dir.join(name));
    let (shared, local) = (read(&shared_path)?, read(&local_path)?);
    if shared.is_none() && local.is_none() {
        return Ok(None);
    }
    let repos_in = |path: &Path, text: Option<String>| {
        text.map_or_else(
            || Ok(Vec::new()),
            |text| {
                toml::from_str::<Registry>(&text)
                    .map(|registry| registry.repos)
                    .map_err(|e| invalid(path, e.to_string()))
            },
        )
    };
    let mut repos = repos_in(&shared_path, shared)?;
    for local in repos_in(&local_path, local)? {
        if let Some(base) = repos.iter_mut().find(|r| r.key == local.key) {
            base.path = local.path.or(base.path.take());
            base.code_path = local.code_path.or(base.code_path.take());
            base.prefix = local.prefix.or(base.prefix.take());
            base.docs = local.docs.or(base.docs.take());
            base.project_type = local.project_type.or(base.project_type.take());
            base.protected_paths = local.protected_paths.or(base.protected_paths.take());
        } else {
            repos.push(local);
        }
    }
    for repo in &mut repos {
        repo.path = repo.path.take().map(docket_platform::expand_home);
        repo.code_path = repo.code_path.take().map(docket_platform::expand_home);
    }
    Ok(Some(repos))
}

fn is_project(repo: &Registration, main: &Path) -> bool {
    repo.path.as_ref().is_some_and(|path| {
        path.is_absolute() && path.canonicalize().is_ok_and(|path| path == main)
    })
}

/// Local-only projects (defined only in `projects.local.toml`) must not be published.
pub(crate) fn shared_settings_project(main: &Path, dir: &Path, key: &str) -> bool {
    let Ok(main) = main.canonicalize() else {
        return false;
    };
    let Ok(Some(shared)) = read::<Registry>(&dir.join(REGISTRY_FILES[0])) else {
        return false;
    };
    let Ok(Some(repos)) = registry(Some(dir)) else {
        return false;
    };
    shared.repos.iter().filter(|repo| repo.key == key).count() == 1
        && repos
            .iter()
            .filter(|repo| is_project(repo, &main))
            .map(|repo| repo.key.as_str())
            .eq([key])
}

pub(crate) struct ProjectMergeSettings {
    /// The registry key, which names the project's settings on this machine.
    pub key: String,
    pub kind: Option<String>,
    pub protected: Option<Vec<String>>,
}

/// Only an unambiguous project registry entry may opt a checkout into type rules.
pub(crate) fn project_merge_settings(main: &Path) -> Option<ProjectMergeSettings> {
    read_project_merge_settings(main, docket_platform::registry_dir().as_deref())
}

pub(crate) fn registered_project_keys(
    dir: &Path,
) -> Result<std::collections::BTreeSet<String>, RepositoryError> {
    Ok(registry(Some(dir))?
        .unwrap_or_default()
        .into_iter()
        // A temporarily offline checkout still has to be moved explicitly.
        .filter(|repo| repo.path.as_ref().is_some_and(|path| path.is_absolute()))
        .map(|repo| repo.key)
        .collect())
}

pub(crate) fn read_project_merge_settings(
    main: &Path,
    dir: Option<&Path>,
) -> Option<ProjectMergeSettings> {
    let Ok(Some(mut repos)) = registry(dir) else {
        return None;
    };
    let index = repos.iter().position(|repo| is_project(repo, main))?;
    let repo = repos.swap_remove(index);
    if repos
        .iter()
        .any(|other| other.key == repo.key || is_project(other, main))
    {
        return None;
    }
    let kind = match repo.project_type {
        None => Some("production".to_owned()),
        Some(toml::Value::String(kind)) => Some(kind),
        Some(_) => None,
    };
    let protected = match repo.protected_paths {
        None => Some(Vec::new()),
        Some(paths) => {
            let Ok(paths) = paths.try_into() else {
                return Some(ProjectMergeSettings {
                    key: repo.key,
                    kind,
                    protected: None,
                });
            };
            Some(paths)
        }
    };
    Some(ProjectMergeSettings {
        key: repo.key,
        kind,
        protected,
    })
}

impl Repository {
    /// Set up a new ticket repository without replacing existing data.
    /// # Errors
    /// Refuses invalid prefixes, existing paths and filesystem failures.
    pub fn init(root: &Path, prefix: &str) -> Result<(), RepositoryError> {
        let config = root.join("docket.toml");
        let tickets = root.join("tickets");
        if !valid_id(&format!("{prefix}-1")) {
            return Err(invalid(
                &config,
                "invalid prefix; try docket init --prefix app",
            ));
        }
        Self::with_write_lock(root, || {
            fs::create_dir(&tickets).map_err(|e| io(&tickets, e))?;
            let text = format!("prefix = \"{prefix}\"\n");
            if let Err(error) = Self::publish(&config, &text, false, "", || Ok(())) {
                fs::remove_dir(&tickets).map_err(|e| io(&tickets, e))?;
                return Err(error);
            }
            Ok(())
        })
    }

    pub(crate) fn checkout_git(root: &Path) -> Command {
        // A hook's inherited Git environment must not redirect another checkout's locks or marks.
        let mut git = Command::new("git");
        for (key, _) in std::env::vars_os() {
            if key.as_encoded_bytes().starts_with(b"GIT_") {
                git.env_remove(key);
            }
        }
        git.current_dir(root)
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_NO_LAZY_FETCH", "1");
        git
    }

    fn git_path(root: &Path, flag: &str) -> Result<PathBuf, RepositoryError> {
        let out = Self::checkout_git(root)
            .args(["rev-parse", "--path-format=absolute", flag])
            .output()
            .map_err(|e| io(root, e))?;
        if !out.status.success() {
            return Err(invalid(
                root,
                format!("cannot resolve git directory ({flag})"),
            ));
        }
        let common = String::from_utf8(out.stdout).map_err(|e| invalid(root, e.to_string()))?;
        Ok(PathBuf::from(common.trim_end_matches('\n')))
    }

    /// Resolve the Git directory shared by all of a checkout's worktrees.
    /// # Errors
    /// Fails if Git cannot identify the checkout.
    pub fn common_dir(root: &Path) -> Result<PathBuf, RepositoryError> {
        Self::git_path(root, "--git-common-dir")
    }

    /// Resolve the per-checkout Git directory for locks and watches.
    /// # Errors
    /// Fails if Git cannot identify the checkout.
    pub fn git_dir(root: &Path) -> Result<PathBuf, RepositoryError> {
        Self::git_path(root, "--absolute-git-dir")
    }

    pub(crate) fn is_main_checkout(root: &Path) -> Result<bool, RepositoryError> {
        Ok(Self::git_dir(root)? == Self::common_dir(root)?)
    }

    /// Main checkout for shared documents.
    /// # Errors
    /// Fails if Git cannot identify a main checkout.
    pub fn main_checkout(root: &Path) -> Result<PathBuf, RepositoryError> {
        let dir = Self::common_dir(root)?;
        let common = dir.as_path();
        if !common.ends_with(".git") {
            return Err(invalid(
                common,
                "expected a main checkout with .git directory",
            ));
        }
        common
            .parent()
            .map(Path::to_owned)
            .ok_or_else(|| invalid(common, "missing main checkout"))
    }
}
/// Short branch names for the current checkout's pull requests.
#[derive(Debug, serde::Serialize)]
pub struct Branches {
    pub work_branch: String,
    pub default_branch: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_repo: Option<PathBuf>,
    #[serde(flatten)]
    pub policy: BranchPolicy,
    /// `records_merge = true` in the cached default branch's `docket.toml`. Never set
    /// for linked projects: their pull requests live in the code repo.
    #[serde(skip)]
    pub records_merge: Option<RecordsMerge>,
}

impl Repository {
    /// Resolve the pull request base without contacting origin.
    /// # Errors
    /// Fails on invalid settings, missing origin or unresolved cached branches.
    pub fn branches(root: &Path) -> Result<Branches, RepositoryError> {
        let link = Self::code_link(root);
        let root = match &link {
            Some(link) => link.root()?,
            None => root,
        };
        let origin = Self::checkout_git(root)
            .args(["remote", "get-url", "origin"])
            .output()
            .map_err(|e| io(root, e))?;
        if !origin.status.success() {
            return Err(invalid(root, "No remote named origin is configured."));
        }
        let head = Self::checkout_git(root)
            .args(["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"])
            .output()
            .map_err(|e| io(root, e))?;
        let unresolved = || {
            invalid(
                root,
                "Cannot resolve the default branch from cached origin/HEAD. Run git remote set-head origin -a.",
            )
        };
        if !head.status.success() {
            return Err(unresolved());
        }
        let default_branch = std::str::from_utf8(&head.stdout)
            .map_err(|_encoding| unresolved())?
            .trim_end_matches('\n')
            .strip_prefix("refs/remotes/origin/")
            .ok_or_else(unresolved)?
            .to_owned();
        if !cached_branch(root, &default_branch)? {
            return Err(unresolved());
        }
        let mut records_merge = None;
        let policy;
        let (path, work_branch) = if let Some(link) = &link {
            let path = PathBuf::from("HEAD:docket.toml");
            policy = link.branch_policy.clone().map_err(|e| invalid(&path, e))?;
            (path, link.branch.clone())
        } else {
            let path = PathBuf::from(format!("origin/{default_branch}:docket.toml"));
            let config = cached_config(root, &default_branch, &path)?.unwrap_or_default();
            let committed = config.work_branch;
            policy = config.policy;
            if config.records_merge {
                let advisory_checks = match config.advisory_checks {
                    None => std::collections::BTreeSet::new(),
                    Some(value) => value
                        .try_into()
                        .map_err(|e: toml::de::Error| invalid(&path, e.to_string()))?,
                };
                records_merge = Some(RecordsMerge { advisory_checks });
            }
            match (committed, crate::repository::work_branch::registered(root)?) {
                (committed, None) => (path, committed.unwrap_or_else(|| default_branch.clone())),
                (None, Some(registered)) => registered,
                (Some(committed), Some((_, registered))) if committed == registered => {
                    (path, committed)
                }
                // Neither answer wins: either could be the default branch the owner ruled out.
                (Some(committed), Some((registered_path, registered))) => {
                    return Err(invalid(
                        &registered_path,
                        format!(
                            "The registered work branch {registered:?} differs from work_branch {committed:?} in {}.",
                            path.display()
                        ),
                    ));
                }
            }
        };
        if work_branch != default_branch && !cached_branch(root, &work_branch)? {
            return Err(invalid(
                &path,
                format!(
                    "The work branch {work_branch:?} is missing from the cached branches of origin."
                ),
            ));
        }
        Ok(Branches {
            work_branch,
            default_branch,
            code_repo: link.as_ref().map(|_| root.to_owned()),
            policy,
            records_merge,
        })
    }
}

impl Repository {
    pub(crate) fn committed_project_config(root: &Path) -> Option<(PathBuf, toml::Table)> {
        let main = if root.join(".git").is_file() {
            let Ok(main) = Self::main_checkout(root) else {
                return None;
            };
            main
        } else {
            root.to_path_buf()
        };
        let Ok(output) = Self::checkout_git(&main)
            .args(["cat-file", "blob", "HEAD:docket.toml"])
            .output()
        else {
            return None;
        };
        if !output.status.success() {
            return None;
        }
        let Ok(config) = toml::from_slice(&output.stdout) else {
            return None;
        };
        Some((main, config))
    }
}

fn cached_config(
    root: &Path,
    default_branch: &str,
    path: &Path,
) -> Result<Option<BranchConfig>, RepositoryError> {
    let git = |args: &[&str]| {
        let out = Repository::checkout_git(root)
            .env("GIT_NO_LAZY_FETCH", "1")
            .args(args)
            .output()
            .map_err(|e| io(path, e))?;
        if !out.status.success() {
            return Err(invalid(path, "Cannot read the cached configuration."));
        }
        String::from_utf8(out.stdout).map_err(|e| invalid(path, e.to_string()))
    };
    // Only an empty listing means absent. Read the listed object even if a fetch moves the ref.
    let reference = format!("refs/remotes/origin/{default_branch}");
    let entry = git(&["ls-tree", "--full-tree", &reference, "--", "docket.toml"])?;
    if entry.is_empty() {
        return Ok(None);
    }
    let mut fields = entry.split_whitespace();
    let (Some("100644" | "100755"), Some("blob"), Some(id)) =
        (fields.next(), fields.next(), fields.next())
    else {
        return Err(invalid(path, "Expected a regular file."));
    };
    let text = git(&["cat-file", "blob", id])?;
    toml::from_str::<BranchConfig>(&text)
        .map(Some)
        .map_err(|e| invalid(path, e.to_string()))
}

pub(crate) fn cached_branch(root: &Path, name: &str) -> Result<bool, RepositoryError> {
    if name == "HEAD" || name.contains('\0') {
        return Ok(false);
    }
    Repository::checkout_git(root)
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(["show-ref", "--verify", "--quiet"])
        .arg(format!("refs/remotes/origin/{name}"))
        .output()
        .map(|out| out.status.success())
        .map_err(|e| io(root, e))
}

impl Config {
    fn local(root: &Path) -> Result<Option<Self>, RepositoryError> {
        let path = root.join("docket.toml");
        let config = read::<Self>(&path)?;
        if let Some(c) = &config
            && !c
                .prefix
                .as_ref()
                .is_some_and(|p| valid_id(&format!("{p}-1")))
        {
            return Err(invalid(
                &path,
                "expected a valid ticket prefix, e.g. prefix = \"app\"",
            ));
        }
        Ok(config)
    }
    fn checkout(root: &Path, main: &Path) -> Result<Option<Self>, RepositoryError> {
        // A linked branch may predate the main checkout's cutover.
        match Self::local(root)? {
            None if root != main => Self::local(main),
            local => Ok(local),
        }
    }
    pub(crate) fn load(root: &Path) -> Result<Self, RepositoryError> {
        let main = if root.join(".git").is_file() {
            Repository::main_checkout(root)?
        } else {
            root.to_owned()
        };
        if let Some(local) = Self::checkout(root, &main)? {
            return Ok(local);
        }
        let registered = registry(docket_platform::registry_dir().as_deref())?
            .and_then(|repos| repos.into_iter().find(|r| r.path.as_ref() == Some(&main)));
        Ok(registered.map_or_else(Self::default, |r| Self {
            prefix: r.prefix,
            docs: r.docs.unwrap_or_default(),
            ..Self::default()
        }))
    }
}

pub(crate) fn document_root(cwd: &Path, prefix: Option<&str>) -> Result<PathBuf, RepositoryError> {
    let root = match Repository::discover(cwd) {
        Ok(root) => Some(root),
        Err(RepositoryError::Invalid { .. }) if prefix.is_some() => None,
        Err(e) => return Err(e),
    };
    let main = root.as_deref().map(Repository::main_checkout).transpose()?;
    if let (Some(root), Some(main)) = (&root, &main)
        && let Some(config) = Config::checkout(root, main)?
    {
        if prefix.is_none() || config.prefix.as_deref() == prefix {
            return Ok(main.clone());
        }
        return Err(invalid(
            root,
            "unknown ticket prefix; use an ID from docket ls matching docket.toml (e.g. prefix = \"app\" for app-1)",
        ));
    }
    let registry_dir = docket_platform::registry_dir();
    let repos = registry(registry_dir.as_deref())?;
    if let Some(prefix) = prefix {
        let mut matches = repos
            .iter()
            .flatten()
            .filter(|r| r.prefix.as_deref() == Some(prefix));
        if let Some(repo) = matches.next() {
            if matches.next().is_some() {
                return Err(invalid(
                    cwd,
                    "ambiguous ticket prefix; set a unique prefix in docket.toml, e.g. prefix = \"app\"",
                ));
            }
            return repo
                .path
                .clone()
                .ok_or_else(|| invalid(cwd, "missing registered path"));
        }
        if let (Some(root), Some(main)) = (&root, &main)
            && root.join("tickets").is_dir()
            && Repository::load(root)?.prefix() == Some(prefix)
        {
            return Ok(main.clone());
        }
        if repos.is_none() {
            let Some(dir) = registry_dir else {
                return Err(invalid(
                    cwd,
                    "missing project registry; set DOCKET_CONFIG_DIR and create projects.toml there with a [[repos]] entry containing key, path and prefix",
                ));
            };
            return Err(invalid(
                &dir.join(REGISTRY_FILES[0]),
                "missing project registry; create this file with a [[repos]] entry containing key, path and prefix",
            ));
        }
        return Err(invalid(
            cwd,
            "unknown ticket prefix; set the matching prefix in docket.toml, e.g. prefix = \"app\" for app-1",
        ));
    }
    let main = main.ok_or_else(|| invalid(cwd, "no main checkout"))?;
    Ok(repos
        .into_iter()
        .flatten()
        .find(|r| r.code_path.as_ref() == Some(&main))
        .and_then(|r| r.path)
        .unwrap_or(main))
}

#[cfg(test)]
mod merge_settings_tests {
    use super::*;
    use std::io::Write as _;

    #[test]
    fn only_shared_registry_keys_can_send_settings() {
        let temp = tempfile::tempdir().unwrap();
        let shared = temp.path().join("shared");
        let local = temp.path().join("local");
        fs::create_dir(&shared).unwrap();
        fs::create_dir(&local).unwrap();
        let mut file = fs::File::create(temp.path().join("projects.toml")).unwrap();
        writeln!(file, "[[repos]]\nkey = 'shared'").unwrap();
        let mut file = fs::File::create(temp.path().join("projects.local.toml")).unwrap();
        writeln!(file, "[[repos]]\nkey = 'shared'\npath = {shared:?}\n[[repos]]\nkey = 'local'\npath = {local:?}").unwrap();
        assert!(shared_settings_project(&shared, temp.path(), "shared"));
        assert!(!shared_settings_project(&local, temp.path(), "local"));
        assert!(!shared_settings_project(&local, temp.path(), "shared"));
    }

    #[test]
    fn readable_type_is_independent_of_the_protected_paths_setting() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let registry = root.join("projects.toml");
        let entry = format!("[[repos]]\nkey = 'demo'\npath = {root:?}\n");
        let read = || read_project_merge_settings(&root, Some(&root));
        let write = |text: &str| {
            fs::File::create(&registry)
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        };

        assert!(read().is_none());
        write(&entry);
        assert_eq!(read().unwrap().kind.as_deref(), Some("production"));
        write(&format!("{entry}type = 'personal'\nprotected_paths = 1\n"));
        let settings = read().unwrap();
        assert_eq!(settings.kind.as_deref(), Some("personal"));
        assert!(settings.protected.is_none());
        write(&format!("{entry}type = 1\n"));
        assert!(read().unwrap().kind.is_none());
        write("not valid TOML");
        assert!(read().is_none());
    }
}
