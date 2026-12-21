use crate::{Repository, RepositoryError, forge::Remote, repository::invalid};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// The ticket project's committed choice, including failures so a broken link
/// never turns into a request against the ticket repository's own remote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeLink {
    pub configured: String,
    pub branch: String,
    pub prefix: Option<String>,
    pub branch_policy: Result<super::BranchPolicy, String>,
    pub checkout: Result<PathBuf, LinkError>,
    pub remote: Option<Remote>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkError {
    Missing,
    Unreadable,
    Invalid,
}

impl CodeLink {
    /// # Errors
    /// Refuses an unavailable checkout or incomplete link.
    pub fn root(&self) -> Result<&Path, RepositoryError> {
        self.checkout.as_deref().map_err(|error| {
            invalid(
                Path::new(&self.configured),
                match error {
                    LinkError::Missing => "Code repo not found",
                    LinkError::Unreadable => "Cannot read code repo",
                    LinkError::Invalid => {
                        "Expected code_repo and work_branch in committed docket.toml"
                    }
                },
            )
        })
    }
}

fn verify(path: &Path) -> Result<PathBuf, LinkError> {
    let access = |error: std::io::Error| {
        if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
            LinkError::Missing
        } else {
            LinkError::Unreadable
        }
    };
    let root = path.canonicalize().map_err(access)?;
    fs::read_dir(&root).map_err(access)?;
    fs::metadata(root.join(".git")).map_err(access)?;
    let output = Repository::checkout_git(&root)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(access)?;
    if !output.status.success() {
        return Err(LinkError::Unreadable);
    }
    if output.stdout.strip_suffix(b"\n") != Some(root.as_os_str().as_encoded_bytes()) {
        return Err(LinkError::Missing);
    }
    Ok(root)
}

impl Repository {
    /// Remote discovery only. Records and explicit `gh --repo` calls stay in the ticket checkout.
    #[must_use]
    pub fn code_remote(root: &Path) -> Option<Remote> {
        match Self::code_link(root) {
            Some(link) => link.remote,
            None => docket_platform::checkout::remote_url(root).map(|url| Remote::parse(&url)),
        }
    }

    #[must_use]
    pub fn code_link(root: &Path) -> Option<CodeLink> {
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
        let Ok(config) = toml::from_slice::<toml::Table>(&output.stdout) else {
            return None;
        };
        let configured = config.get("code_repo")?.as_str().unwrap_or_default();
        let branch = config
            .get("work_branch")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        let checkout = if configured.trim().is_empty() || branch.trim().is_empty() {
            Err(LinkError::Invalid)
        } else {
            verify(&main.join(configured))
        };
        let remote = match &checkout {
            Ok(code) => {
                docket_platform::checkout::remote_url_using(code, || Self::checkout_git(code))
                    .map(|url| Remote::parse(&url))
            }
            Err(_) => None,
        };
        let prefix = config
            .get("prefix")
            .and_then(toml::Value::as_str)
            .filter(|p| crate::valid_id(&format!("{p}-1")))
            .map(str::to_owned);
        Some(CodeLink {
            remote,
            configured: configured.into(),
            branch: branch.into(),
            prefix,
            branch_policy: config
                .try_into()
                .map_err(|e| format!("HEAD:docket.toml: {e}")),
            checkout,
        })
    }
}
