//! One evidence source per project: `pr-assets` by default, local files in
//! the ticket checkout for linked projects and projects that opt in.
use crate::{Repository, forge, question::design::segment};
use std::{collections::BTreeSet, fs::File, io, path::Path};

/// Maximum distinct pictures in a pictured design question (not PR evidence).
pub const PICTURE_LIMIT: usize = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    #[default]
    PrAssets,
    Local,
}

impl Source {
    #[must_use]
    pub fn for_repo(root: &Path) -> Self {
        let local = Repository::committed_project_config(root).is_some_and(|(_, config)| {
            config.contains_key("code_repo")
                || config
                    .get("local_design_pictures")
                    .and_then(toml::Value::as_bool)
                    == Some(true)
        });
        if local { Self::Local } else { Self::PrAssets }
    }

    #[must_use]
    pub const fn is_local(self) -> bool {
        matches!(self, Self::Local)
    }

    #[must_use]
    pub fn valid_design_image(self, reference: &str, ticket: &str, change: &str) -> bool {
        match self {
            Self::PrAssets => crate::question::design::pr_assets_image(reference, ticket, change),
            Self::Local => valid_local_path(reference),
        }
    }

    #[must_use]
    pub fn valid_review_image(
        self,
        reference: &str,
        ticket: &str,
        change: &str,
        slug: &str,
    ) -> bool {
        match self {
            Self::PrAssets => {
                crate::question::design::pr_assets_image(reference, ticket, change)
                    && forge::design_asset(reference)
                        .is_some_and(|(repo, _)| repo.eq_ignore_ascii_case(slug))
            }
            Self::Local => valid_local_path(reference),
        }
    }

    // GitHub ignores case in the repository slug. The pinned path is case-sensitive.
    #[must_use]
    pub fn canonical_key(self, reference: &str) -> &str {
        match self {
            Self::PrAssets => reference
                .split_once("/blob/")
                .map_or(reference, |(_, rest)| rest),
            Self::Local => reference,
        }
    }
}

/// Distinct URLs the viewer can show, in body order.
#[must_use]
pub fn picture_order<'a>(urls: impl IntoIterator<Item = &'a str>, source: Source) -> Vec<String> {
    let mut seen = BTreeSet::new();
    urls.into_iter()
        .filter(|url| match source {
            Source::PrAssets => forge::endpoint(url).is_some(),
            Source::Local => valid_local_path(url),
        })
        .filter(|url| seen.insert(*url))
        .map(str::to_owned)
        .collect()
}

/// Relative PNG path confined beneath the ticket checkout root.
#[must_use]
pub fn valid_local_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 4096
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains("://")
        && !path.contains(char::is_whitespace)
        && !path.contains(char::is_control)
        && Path::new(path)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
        && path.split('/').all(segment)
}

/// Open a local evidence PNG confined beneath the ticket checkout root.
/// # Errors
/// Rejects invalid paths, escapes, symlinks, missing files and non-regular files.
pub fn open_local(root: &Path, relative: &str) -> io::Result<File> {
    if !valid_local_path(relative) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid local picture path",
        ));
    }
    docket_platform::open_beneath(root, Path::new(relative))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_path_validation_confines_to_relative_pngs() {
        for good in [
            "builds/photo-3/after.png",
            "builds/photo-3/evidence/before.png",
            ".pi/design/photo-3/album/marked.png",
            "after.png",
        ] {
            assert!(valid_local_path(good), "{good}");
        }
        for bad in [
            "",
            "/etc/passwd.png",
            "../escape.png",
            "builds/../escape.png",
            "builds/./after.png",
            "builds//after.png",
            "builds\\after.png",
            "builds/after.jpg",
            "builds/after.svg",
            "builds/my file.png",
            "https://github.com/demo/alpha/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/t/c/a.png?raw=true",
            "file:///tmp/after.png",
        ] {
            assert!(!valid_local_path(bad), "{bad}");
        }
    }
}
