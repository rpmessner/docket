//! Pure checkout identity and links shared by questions and the desktop reader.
const WEB: &str = "https://github.com/";
const PULL: &str = "/pull/";

/// Legacy confirmations must also flag noncanonical pull references.
pub(crate) fn mentions_pull(text: &str) -> bool {
    text.contains(PULL)
}

/// Recognize links in prose, including Markdown, fragments and pull subpages.
/// Approval itself still requires an exact canonical `pull_identity`.
#[must_use]
pub fn contains_pull_url(text: &str) -> bool {
    let text = text.to_ascii_lowercase();
    [WEB, "http://github.com/"].iter().any(|prefix| {
        text.split(prefix).skip(1).any(|link| {
            let Some((end, _)) = link.match_indices('/').nth(1) else {
                return false;
            };
            let (repo, path) = link.split_at(end);
            let Some(rest) = path.strip_prefix(PULL) else {
                return false;
            };
            let number = rest
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap_or_default();
            valid_slug(repo) && number.parse::<u64>().is_ok_and(|n| n > 0)
        })
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Remote {
    #[default]
    Missing,
    Unsupported(String),
    Hosted(Repo),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repo(String);

impl Remote {
    #[must_use]
    pub fn parse(url: &str) -> Self {
        let parts = if let Some(rest) = url
            .strip_prefix("ssh://")
            .or_else(|| url.strip_prefix("https://"))
        {
            rest.split_once('/')
        } else {
            url.split_once(':')
        };
        let Some((authority, path)) = parts else {
            return Self::Missing;
        };
        let host = authority
            .rsplit('@')
            .next()
            .unwrap_or_default()
            .split(':')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if host.is_empty()
            || !host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
        {
            return Self::Missing;
        }
        if host != "github.com" {
            return Self::Unsupported(host);
        }
        let path = path.trim_end_matches('/');
        let slug = path.strip_suffix(".git").unwrap_or(path);
        if valid_slug(slug) {
            Self::Hosted(Repo(slug.into()))
        } else {
            Self::Missing
        }
    }

    #[must_use]
    pub fn repo(&self) -> Option<&Repo> {
        match self {
            Self::Hosted(repo) => Some(repo),
            Self::Missing | Self::Unsupported(_) => None,
        }
    }
}

impl Repo {
    #[must_use]
    pub fn slug(&self) -> &str {
        &self.0
    }
    #[must_use]
    pub fn home(&self) -> String {
        format!("{WEB}{}", self.0)
    }
    #[must_use]
    pub fn pulls(&self) -> String {
        format!("{}/pulls", self.home())
    }
    #[must_use]
    pub fn pull(&self, number: u64) -> String {
        format!("{}{PULL}{number}", self.home())
    }
}

fn valid_slug(repo: &str) -> bool {
    let Some((owner, name)) = repo.split_once('/') else {
        return false;
    };
    let segment = |s: &str, dots: bool| {
        !s.is_empty()
            && !matches!(s, "." | "..")
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_') || (dots && c == '.'))
    };
    segment(owner, false) && segment(name, true)
}

/// Accept only the canonical spelling stored in approval evidence.
#[must_use]
pub fn pull_identity(url: &str) -> Option<(&str, u64)> {
    let (repo, number) = url.strip_prefix(WEB)?.rsplit_once(PULL)?;
    let Ok(n) = number.parse::<u64>() else {
        return None;
    };
    (valid_slug(repo) && n > 0 && number == n.to_string()).then_some((repo, n))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checkout_links() {
        for url in [
            "git@github.com:demo/app.git",
            "ssh://git@github.com:22/demo/app.git",
            "https://github.com/demo/app/",
        ] {
            let remote = Remote::parse(url);
            let repo = remote.repo().expect("hosted");
            assert_eq!(repo.home(), "https://github.com/demo/app");
            assert_eq!(repo.pulls(), "https://github.com/demo/app/pulls");
            assert_eq!(pull_identity(&repo.pull(7)), Some(("demo/app", 7)));
        }
        assert_eq!(
            Remote::parse("https://secret@other.test/group/demo/app"),
            Remote::Unsupported("other.test".into())
        );
        assert_eq!(Remote::parse(""), Remote::Missing);
        assert_eq!(Remote::parse("git@github.com:demo/.."), Remote::Missing);
    }
}
