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

pub(in crate::pulls) fn fetch_image(
    dir: &std::path::Path,
    path: Option<&std::ffi::OsStr>,
    url: &str,
    limit: u64,
) -> Result<Vec<u8>, &'static str> {
    let request = endpoint(url).ok_or("Not a GitHub image")?;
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
