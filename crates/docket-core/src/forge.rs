//! Pure checkout identity, links and request descriptions. Callers run the commands.
use std::{
    io,
    process::{Command, Output},
};

/// Unknown or unreadable policy never exempts a check.
#[must_use]
pub fn advisory_checks(root: &std::path::Path) -> std::collections::BTreeSet<String> {
    match crate::config::Config::load(root) {
        Ok(config) => config.advisory_checks,
        Err(_error) => std::collections::BTreeSet::new(),
    }
}

pub const MAX_ROWS: usize = 1000;
pub const LIST_LIMIT: u64 = 16 * 1024 * 1024;

#[must_use]
pub fn command(args: &[&str]) -> Command {
    let mut cmd = docket_platform::checkout::forge_command("gh");
    cmd.env_remove("GH_REPO")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .args(args);
    cmd
}

#[must_use]
pub fn pull_image(pull: &str, body: &str, image: &str) -> Option<Command> {
    image_endpoint(pull, body, image).map(|endpoint| image_command(&endpoint))
}

/// Only canonical, commit-pinned proposal and step PNGs from a reviewed record.
#[must_use]
pub fn approval_image(root: &std::path::Path, image: &str) -> Option<Command> {
    let repo = image_repo(image)?;
    let Ok(origin) = crate::question::Questions::origin(root) else {
        return None;
    };
    if !origin.slug().eq_ignore_ascii_case(repo) {
        return None;
    }
    let (sha, file) = image
        .strip_prefix(WEB)?
        .strip_prefix(repo)?
        .strip_prefix("/blob/")?
        .strip_suffix("?raw=true")?
        .split_once('/')?;
    Some(image_command(&format!(
        "repos/{repo}/contents/{file}?ref={sha}"
    )))
}

fn image_command(endpoint: &str) -> Command {
    command(&[
        "api",
        "-H",
        "Accept: application/vnd.github.raw",
        endpoint,
        "--hostname",
        "github.com",
    ])
}

// Only attachments or files in the pull's repository. Never arbitrary API routes.
#[must_use]
pub fn image_endpoint(pull: &str, body: &str, image: &str) -> Option<String> {
    if image.len() > 4096
        || !body.split("![").skip(1).any(|span| {
            span.split_once("](")
                .and_then(|(_, dest)| dest.split_once(')'))
                .is_some_and(|(url, _)| url == image)
        })
    {
        return None;
    }
    let safe = |s: &str| {
        !matches!(s, "" | "." | "..")
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    };
    if let Some(id) = image.strip_prefix("https://github.com/user-attachments/assets/") {
        return safe(id).then(|| image.into());
    }
    let (slug, _) = pull_identity(pull)?;
    let path = if let Some(raw) = image.strip_prefix("https://raw.githubusercontent.com/") {
        raw.strip_prefix(slug)?.strip_prefix('/')?
    } else {
        let rest = image.strip_prefix(WEB)?.strip_prefix(slug)?;
        rest.strip_prefix("/blob/")
            .or_else(|| rest.strip_prefix("/raw/"))?
    };
    let (branch, file) = path
        .strip_suffix("?raw=true")
        .unwrap_or(path)
        .split_once('/')?;
    (safe(branch) && file.split('/').all(safe))
        .then(|| format!("repos/{slug}/contents/{file}?ref={branch}"))
}

const OUTCOME_FIELDS: &str =
    "number,title,url,headRefName,headRefOid,baseRefName,isDraft,body,files,state,closedAt";

pub(crate) fn recent_outcomes(repo: &Repo) -> Command {
    command(&[
        "pr",
        "list",
        "--repo",
        &format!("github.com/{}", repo.slug()),
        "--state",
        "closed",
        "--search",
        "sort:updated-desc",
        "--limit",
        "50",
        "--json",
        OUTCOME_FIELDS,
    ])
}

/// Recent closed and merged pull pins for collision reconciliation.
#[must_use]
pub fn collision_outcomes(slug: &str) -> Option<Command> {
    valid_slug(slug).then(|| command(&[
        "pr", "list", "--repo", &format!("github.com/{slug}"), "--state", "all",
        "--search", "is:closed sort:updated-desc", "--limit", "50", "--json",
        "number,url,state,headRefName,headRefOid,baseRefName,baseRefOid,isCrossRepository,mergeCommit",
    ]))
}

pub(crate) fn pull_outcome(repo: &Repo, number: u64) -> Command {
    command(&[
        "pr",
        "view",
        &number.to_string(),
        "--repo",
        &format!("github.com/{}", repo.slug()),
        "--json",
        OUTCOME_FIELDS,
    ])
}

/// Decode optional collision evidence without rejecting a row used for review.
///
/// # Errors
/// Propagates JSON syntax errors.
pub fn optional_evidence<'de, D, T>(value: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Evidence<T> {
        Known(T),
        Other(serde::de::IgnoredAny),
    }
    Ok(match serde::Deserialize::deserialize(value)? {
        Evidence::Known(data) => Some(data),
        Evidence::Other(_) => None,
    })
}

#[must_use]
pub fn open_pulls(repo: &Repo) -> Command {
    command(&[
        "pr",
        "list",
        "--repo",
        &format!("github.com/{}", repo.slug()),
        "--state",
        "open",
        "--limit",
        &MAX_ROWS.to_string(),
        "--json",
        "number,title,url,headRefName,headRefOid,baseRefName,baseRefOid,createdAt,isDraft,isCrossRepository,mergeable,statusCheckRollup,body,files,changedFiles",
    ])
}

/// # Errors
/// Return only sanitized messages, never host stderr.
pub fn response(result: io::Result<Output>) -> Result<Vec<u8>, &'static str> {
    const FAILED: &str = "GitHub unavailable or offline";
    let output = result.map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            "gh not installed"
        } else if e.kind() == io::ErrorKind::TimedOut {
            "GitHub timed out"
        } else if e.kind() == io::ErrorKind::FileTooLarge {
            "gh response too large"
        } else {
            "Could not start gh"
        }
    })?;
    let reason = std::str::from_utf8(&output.stderr).map_err(|_error| FAILED)?;
    match output.status.code() {
        Some(0) => Ok(output.stdout),
        Some(4) => Err("Sign in with gh auth login"),
        _ if reason.contains("no git remotes")
            || reason.contains("none of the git remotes")
            || reason.contains("not a git repository") =>
        {
            Err("No GitHub remote")
        }
        _ if reason.contains("401") || reason.contains("gh auth login") => {
            Err("Sign in with gh auth login")
        }
        _ => Err(FAILED),
    }
}
const WEB: &str = "https://github.com/";
const PULL: &str = "/pull/";

/// Extract ticket mentions independently of displayed Markdown.
#[must_use]
pub fn mentions(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_' | '.'))
        .filter_map(|word| {
            let (prefix, tail) = word.split_once('-')?;
            let code = tail.split('-').next()?.trim_end_matches('.');
            let id = format!("{prefix}-{}", code.strip_suffix(".md").unwrap_or(code));
            crate::valid_id(&id).then_some(id)
        })
        .collect()
}

/// Tickets a pull request works on. Its branch and its `Tickets:` line decide; a
/// prose mention never does. Pulls that name neither fall back to mentions in
/// the title and body, as before.
#[must_use]
pub fn pull_tickets(branch: &str, title: &str, body: &str) -> Vec<String> {
    let named: Vec<&str> = body
        .lines()
        .filter_map(|line| {
            line.trim()
                .trim_start_matches(['-', '*', '>', ' '])
                .strip_prefix("Tickets:")
        })
        .collect();
    let mut ids = mentions(branch);
    for value in &named {
        ids.extend(mentions(value));
    }
    if ids.is_empty() && named.is_empty() {
        ids.extend(mentions(title));
        ids.extend(mentions(body));
    }
    let mut unique = Vec::new();
    for id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    unique
}

/// Tickets a pull request is for. Its branch or title names the ID as a whole
/// token, or it changes `tickets/<id>.md`. The body never decides, so a prose
/// mention or a `Tickets:` line does not put a ticket in review.
#[must_use]
pub fn review_tickets<'a>(
    branch: &str,
    title: &str,
    paths: impl IntoIterator<Item = &'a str>,
) -> Vec<String> {
    let mut ids = mentions(branch);
    ids.extend(mentions(title));
    ids.extend(paths.into_iter().filter_map(ticket_file));
    let mut unique = Vec::new();
    for id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    unique
}

/// The ticket a changed path names, when it is `tickets/<id>.md` itself.
fn ticket_file(path: &str) -> Option<String> {
    let id = path.strip_prefix("tickets/")?.strip_suffix(".md")?;
    crate::valid_id(id).then(|| id.to_owned())
}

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

#[cfg(test)]
pub(crate) fn test_pull_url(slug: &str, number: u64) -> String {
    assert!(valid_slug(slug));
    Repo(slug.into()).pull(number)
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

pub(crate) const IMAGE_FORMAT: &str =
    "https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true";

/// Return the repository slug only for an immutable asset URL.
#[must_use]
pub fn image_repo(url: &str) -> Option<&str> {
    let path = url.strip_prefix(WEB)?.strip_suffix("?raw=true")?;
    let asset = path.splitn(3, '/').nth(2)?;
    let slug = path.strip_suffix(asset)?.strip_suffix('/')?;
    let (sha, file) = asset.strip_prefix("blob/")?.split_once('/')?;
    (url.len() <= 4096
        && valid_slug(slug)
        && sha.len() == 40
        && sha
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        && file.split('/').count() >= 3
        && file.split('/').all(|s| {
            !matches!(s, "" | "." | "..")
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        })
        && std::path::Path::new(file)
            .extension()
            .is_some_and(|ext| ext == "png"))
    .then_some(slug)
}

/// Build the GitHub REST compare endpoint `repos/<slug>/compare/<branch>...<head>`
/// with non-unreserved bytes in `<branch>` percent-encoded (notably `/` -> `%2F`).
#[must_use]
pub fn compare_endpoint(slug: &str, branch: &str, head: &str) -> Option<String> {
    if !valid_slug(slug) || !crate::pull::valid_head(head) {
        return None;
    }
    let encoded = encode_branch(branch)?;
    Some(format!("repos/{slug}/compare/{encoded}...{head}"))
}

fn encode_branch(branch: &str) -> Option<String> {
    use std::fmt::Write as _;

    if branch.is_empty()
        || branch.starts_with('/')
        || branch.ends_with('/')
        || branch.contains("//")
        || branch.contains("..")
        || branch.contains("@{")
        || branch.bytes().any(|b| {
            b <= 0x20 || b == 0x7f || matches!(b, b'~' | b'^' | b':' | b'?' | b'*' | b'[' | b'\\')
        })
    {
        return None;
    }
    let mut encoded = String::with_capacity(branch.len());
    for byte in branch.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else if write!(encoded, "%{byte:02X}").is_err() {
            return None;
        }
    }
    Some(encoded)
}

/// Read the exact `refs/heads/<branch>` in the pull request's base repository.
#[must_use]
pub fn base_ref_command(slug: &str, branch: &str) -> Option<Command> {
    if !valid_slug(slug) {
        return None;
    }
    let endpoint = format!("repos/{slug}/git/ref/heads/{}", encode_branch(branch)?);
    Some(command(&["api", &endpoint, "--hostname", "github.com"]))
}

/// Decode GitHub's exact, commit-valued reference; a missing or mismatched ref proves nothing.
#[must_use]
pub fn base_ref_tip(bytes: &[u8], branch: &str) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct GitRef {
        r#ref: String,
        object: GitObject,
    }
    #[derive(serde::Deserialize)]
    struct GitObject {
        r#type: String,
        sha: String,
    }

    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return None;
    }
    let Ok(tip) = serde_json::from_slice::<GitRef>(bytes) else {
        return None;
    };
    (tip.r#ref.strip_prefix("refs/heads/") == Some(branch)
        && tip.object.r#type == "commit"
        && crate::pull::valid_head(&tip.object.sha))
    .then_some(tip.object.sha)
}

const COMPARE_JQ: &str =
    "{status,behind_by,base_sha:.base_commit.sha,merge_base_sha:.merge_base_commit.sha}";

/// Build the `gh api` command that compares the live `<branch>` tip with `<head>`.
#[must_use]
pub fn compare_command(slug: &str, branch: &str, head: &str) -> Option<Command> {
    let endpoint = compare_endpoint(slug, branch, head)?;
    Some(command(&[
        "api",
        &endpoint,
        "--hostname",
        "github.com",
        "--jq",
        COMPARE_JQ,
    ]))
}

const FILES_JQ: &str = "[.[] | {filename, previous_filename}]";

/// One page of a pull request's REST file listing, keeping only both sides of each path.
#[must_use]
pub fn pull_files_command(slug: &str, number: u64, page: u64) -> Option<Command> {
    if !valid_slug(slug) || number == 0 || page == 0 {
        return None;
    }
    let per_page = crate::pull::records::PAGE_SIZE;
    let endpoint = format!("repos/{slug}/pulls/{number}/files?per_page={per_page}&page={page}");
    Some(command(&[
        "api",
        &endpoint,
        "--hostname",
        "github.com",
        "--jq",
        FILES_JQ,
    ]))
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

/// Only unambiguous checkout spellings, not every displayable remote.
pub(crate) fn design_origin(url: &str) -> Option<Repo> {
    let origin = url.trim_end_matches('/');
    let Remote::Hosted(repo) = Remote::parse(origin) else {
        return None;
    };
    let base = origin.strip_suffix(".git").unwrap_or(origin);
    (base == repo.home()
        || base == format!("git@github.com:{}", repo.slug())
        || base == format!("ssh://git@github.com/{}", repo.slug()))
    .then_some(repo)
}

/// Only construct read-only contents requests, never arbitrary API endpoints.
pub fn endpoint(url: &str) -> Option<String> {
    if url.len() > 4096
        || url.contains(['\\', '{', '}'])
        || url.contains(char::is_whitespace)
        || url.contains(char::is_control)
    {
        return None;
    }
    let (host, path) = url.strip_prefix("https://")?.split_once('/')?;
    if path.split('/').any(|s| matches!(s, "." | "..")) {
        return None;
    }
    if (host == "githubusercontent.com" || host.ends_with(".githubusercontent.com"))
        && host
            .split('.')
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    {
        return Some(url.into());
    }
    if host != "github.com" {
        return None;
    }
    let safe = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    };
    if let Some(id) = path.strip_prefix("user-attachments/assets/") {
        return safe(id).then(|| url.into());
    }
    let mut parts = path.strip_suffix("?raw=true").unwrap_or(path).split('/');
    let owner = parts.next()?;
    let repo = parts.next()?;
    if !matches!(parts.next()?, "blob" | "raw") {
        return None;
    }
    let branch = parts.next()?;
    let file = parts.collect::<Vec<_>>().join("/");
    if ![owner, repo, branch].into_iter().all(safe)
        || !file.split('/').all(|s| safe(&s.replace("%20", "_")))
    {
        return None;
    }
    Some(format!("repos/{owner}/{repo}/contents/{file}?ref={branch}"))
}

/// Return the repository and relative path stem of a commit-pinned PNG.
pub(crate) fn design_asset(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix(WEB)?;
    let (end, _) = rest.match_indices('/').nth(1)?;
    let (slug, path) = rest.split_at(end);
    let (sha, file) = path.strip_prefix("/blob/")?.split_once('/')?;
    let stem = file.strip_suffix(".png?raw=true")?;
    (valid_slug(slug)
        && sha.len() == 40
        && sha
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()))
    .then_some((slug, stem))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn design_assets_are_pinned_to_a_hosted_repository() {
        let url = "https://github.com/demo/blob/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/test-1/blob/a.png?raw=true";
        assert_eq!(design_asset(url), Some(("demo/blob", "test-1/blob/a")));
        assert_eq!(design_asset(&url.replace("aaaa", "AAAA")), None);
        assert_eq!(design_asset(&url.replace("?raw=true", "")), None);
        for origin in [
            "https://github.com/demo/blob.git",
            "git@github.com:demo/blob",
            "ssh://git@github.com/demo/blob.git",
        ] {
            assert_eq!(design_origin(origin).expect("origin").slug(), "demo/blob");
        }
        for bad in [
            "https://github.com@other.test/demo/blob",
            "https://github.com:other/demo/blob",
            "git@github.com:demo/..",
        ] {
            assert_eq!(design_origin(bad), None);
        }
    }
    #[test]
    fn pull_tickets_follow_branch_and_tickets_line_only() {
        let prose = "Fixes demo-b2 in prose.\n\n## Summary\nTickets: demo-a1\n";
        assert_eq!(pull_tickets("feat/demo-a1", "Title", prose), ["demo-a1"]);
        assert_eq!(pull_tickets("feat/misc", "", prose), ["demo-a1"]);
        assert_eq!(
            pull_tickets("feat/misc", "", "- Tickets: demo-a1 demo-b2\n"),
            ["demo-a1", "demo-b2"]
        );
        assert_eq!(
            pull_tickets("feat/demo-a1", "", "Tickets: demo-a1, demo-a1"),
            ["demo-a1"]
        );
        assert_eq!(
            pull_tickets("feat/misc", "demo-c3", "Tickets: none\n"),
            Vec::<String>::new()
        );
        assert_eq!(
            pull_tickets("feat/misc", "Ship demo-c3", "See demo-d4."),
            ["demo-c3", "demo-d4"]
        );
    }
    #[test]
    fn review_tickets_ignore_the_body_and_match_whole_ids() {
        assert_eq!(
            review_tickets("feat/docket-5tz-pr-mention", "Title", []),
            ["docket-5tz"]
        );
        assert_eq!(
            review_tickets("feat/misc", "Fix docket-nwi.11 and docket-nwi.1", []),
            ["docket-nwi.11", "docket-nwi.1"]
        );
        assert_eq!(
            review_tickets("feat/docket-nwi.1-index", "", []),
            ["docket-nwi.1"]
        );
        assert_eq!(
            review_tickets("feat/docket-nwi.11-index", "", []),
            ["docket-nwi.11"]
        );
        assert_eq!(
            review_tickets("feat/misc", "Title", ["tickets/docket-a1.md", "src/x.rs"]),
            ["docket-a1"]
        );
        assert_eq!(
            review_tickets("feat/misc", "", ["tickets/docket-a1.md/nested.md"]),
            Vec::<String>::new()
        );
    }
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
