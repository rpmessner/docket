// Only construct read-only contents requests, never arbitrary API endpoints.
pub(in crate::pulls) fn endpoint(url: &str) -> Option<String> {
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

// Parse only already validated contents requests (or the equivalent raw host).
fn pinned(request: &str) -> Option<(&str, &str, &str)> {
    let (slug, sha, file) = if let Some(rest) = request.strip_prefix("repos/") {
        let tail = rest.splitn(3, '/').nth(2)?;
        let slug = rest.strip_suffix(tail)?.strip_suffix('/')?;
        let (file, sha) = tail.strip_prefix("contents/")?.split_once("?ref=")?;
        (slug, sha, file)
    } else {
        let raw = request
            .strip_prefix("https://raw.githubusercontent.com/")?
            .split(['?', '#'])
            .next()?;
        let tail = raw.splitn(3, '/').nth(2)?;
        let slug = raw.strip_suffix(tail)?.strip_suffix('/')?;
        let (sha, file) = tail.split_once('/')?;
        (slug, sha, file)
    };
    (!file.is_empty()
        && slug.split('/').all(|s| !s.is_empty())
        && sha.len() == 40
        && sha.bytes().all(|b| b.is_ascii_hexdigit()))
    .then_some((slug, sha, file))
}

pub(in crate::pulls) fn immutable(url: &str) -> bool {
    endpoint(url).is_some_and(|request| pinned(&request).is_some())
}

fn local(root: &std::path::Path, sha: &str, file: &str, limit: u64) -> Option<Vec<u8>> {
    use std::{process::Command, time::Duration};
    let git = |args: &[&str]| {
        let mut cmd = Command::new("git");
        cmd.args([
            "--no-replace-objects",
            "--no-lazy-fetch",
            "--literal-pathspecs",
        ])
        .args(args);
        let Ok(out) = super::checkout::run(root, None, Duration::from_secs(2), limit, cmd) else {
            return None;
        };
        out.status.success().then_some(out.stdout)
    };
    // Linked worktrees share the object database. Do not follow refs, tags,
    // symlinks or filters, or read a file from the checkout itself.
    if git(&["cat-file", "-t", sha])? != b"commit\n" {
        return None;
    }
    let file = file.replace("%20", " ");
    let Ok(entry) = String::from_utf8(git(&["ls-tree", "--full-tree", "-z", sha, "--", &file])?)
    else {
        return None;
    };
    let (meta, name) = entry.strip_suffix('\0')?.split_once('\t')?;
    let blob = meta
        .strip_prefix("100644 blob ")
        .or_else(|| meta.strip_prefix("100755 blob "))?;
    if name != file {
        return None;
    }
    git(&["cat-file", "blob", blob])
}

pub(in crate::pulls) fn fetch_image(
    dir: &std::path::Path,
    path: Option<&std::ffi::OsStr>,
    url: &str,
    limit: u64,
    roots: &[(String, std::path::PathBuf)],
) -> Result<Vec<u8>, &'static str> {
    let request = endpoint(url).ok_or("Not a GitHub image")?;
    if let Some((slug, sha, file)) = pinned(&request)
        && file.split('/').all(|s| {
            !matches!(s, "" | "." | "..")
                && s.replace("%20", "_")
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        })
        && let Some(bytes) = roots
            .iter()
            .filter(|(repo, _)| repo.eq_ignore_ascii_case(slug))
            .find_map(|(_, root)| local(root, sha, file, limit))
    {
        return Ok(bytes);
    }
    super::run(
        dir,
        path,
        std::time::Duration::from_secs(12),
        limit,
        &[
            "api",
            "-H",
            "Accept: application/vnd.github.raw",
            &request,
            "--hostname",
            "github.com",
        ],
    )
}
