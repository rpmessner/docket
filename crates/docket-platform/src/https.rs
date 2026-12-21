//! One JSON POST over HTTPS through the system `curl`, the way docket already
//! reaches `git`, `gh` and `hc`. The bearer key travels on curl's standard
//! input, never on its command line, and nothing here logs it.
use crate::bounded::wait_within;
use std::{
    ffi::OsStr,
    fmt,
    io::{self, Read, Write},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// Post `body` as JSON to `url` with a bearer `key`, within `deadline` in total.
/// # Errors
/// Refuses a key or URL that cannot travel in one header line; returns curl's
/// failure, an HTTP error status, or `TimedOut` once the deadline passes.
pub fn post_json(url: &str, key: &str, body: &[u8], deadline: Duration) -> io::Result<Vec<u8>> {
    post_with(OsStr::new("curl"), url, key, body, deadline)
}

/// True only for an HTTP 401 or 403, not a failure to launch or reach `curl`.
#[must_use]
pub fn rejected_key(error: &io::Error) -> bool {
    matches!(error.get_ref(), Some(cause) if cause.is::<RejectedKey>())
}

#[derive(Debug)]
struct RejectedKey;

impl fmt::Display for RejectedKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("request credentials rejected")
    }
}

impl std::error::Error for RejectedKey {}

fn post_with(
    program: &OsStr,
    url: &str,
    key: &str,
    body: &[u8],
    deadline: Duration,
) -> io::Result<Vec<u8>> {
    let started = Instant::now();
    if !url.starts_with("https://") || !single_line(url) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected one https URL",
        ));
    }
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "unusable key"));
    }
    let body = std::str::from_utf8(body)
        .map_err(|_utf8| io::Error::new(io::ErrorKind::InvalidInput, "body is not UTF-8"))?;
    if deadline.is_zero() {
        return Err(io::ErrorKind::TimedOut.into());
    }
    // curl accepts a fractional timeout; don't lose a whole second to a fast key lookup.
    let time = deadline.max(Duration::from_millis(1));
    let seconds = format!("{}.{:03}", time.as_secs(), time.subsec_millis());
    let config = format!(
        "url = {}\nheader = {}\nheader = \"Content-Type: application/json\"\nheader = \"Accept: application/json\"\ndata-binary = {}\nmax-time = {seconds}\nproto = \"=https\"\nmax-redirs = 0\nfail\nsilent\nwrite-out = \"%{{stderr}}%{{http_code}}\"\n",
        quoted(url),
        quoted(&format!("Authorization: Bearer {key}")),
        quoted(body),
    );
    // -q first: an owner's ~/.curlrc must not add proxies, output files or logging.
    let mut child = Command::new(program)
        .args(["-q", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("no stdin"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("no stdout"))?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| io::Error::other("no stderr"))?;
    let http_status = thread::spawn(move || {
        let mut status = Vec::new();
        stderr.read_to_end(&mut status).map(|_| status)
    });
    let writer = thread::spawn(move || stdin.write_all(config.as_bytes()));
    let reader = thread::spawn(move || {
        let mut out = Vec::new();
        stdout.read_to_end(&mut out).map(|_| out)
    });
    let status = wait_within(&mut child, deadline, started)?;
    // Both pipes close once the child exits, so neither join can block.
    writer
        .join()
        .map_err(|_panic| io::Error::other("stdin writer failed"))??;
    let out = reader
        .join()
        .map_err(|_panic| io::Error::other("stdout reader failed"))??;
    let http_status = http_status
        .join()
        .map_err(|_panic| io::Error::other("status reader failed"))??;
    if matches!(http_status.as_slice(), b"401" | b"403") {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, RejectedKey));
    }
    if !status.success() {
        return Err(io::Error::other(format!("request failed ({status})")));
    }
    Ok(out)
}

fn single_line(text: &str) -> bool {
    !text.chars().any(char::is_control)
}

/// A curl config string: only `\\` and `\"` need escaping; serde's JSON has no raw control characters.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len().saturating_add(2));
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt, path::Path};

    fn script(dir: &Path, body: &str) -> std::path::PathBuf {
        let path = dir.join("fake-curl");
        fs::File::create(&path)
            .unwrap()
            .write_all(format!("#!/bin/sh\n{body}\n").as_bytes())
            .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    #[test]
    fn key_and_body_travel_on_stdin_not_argv() {
        let dir = tempfile::tempdir().unwrap();
        let fake = script(
            dir.path(),
            &format!(
                "printf '%s\\n' \"$@\" > {0}/argv\ncat > {0}/config\nprintf '{{\"ok\":true}}'",
                dir.path().display()
            ),
        );
        let out = post_with(
            fake.as_os_str(),
            "https://example.invalid/v1/systemone",
            "k3y-value",
            br#"{"state":"a \"quote\" and \\n"}"#,
            Duration::from_secs(5),
        )
        .unwrap();
        assert_eq!(out, br#"{"ok":true}"#);
        let argv = fs::read_to_string(dir.path().join("argv")).unwrap();
        assert_eq!(argv, "-q\n--config\n-\n");
        let config = fs::read_to_string(dir.path().join("config")).unwrap();
        assert!(config.contains("header = \"Authorization: Bearer k3y-value\"\n"));
        assert!(config.contains(r#"data-binary = "{\"state\":\"a \\\"quote\\\" and \\\\n\"}""#));
        assert!(config.contains("max-time = 5.000\n"));
        assert!(config.contains("proto = \"=https\"\n"));
    }

    #[test]
    fn a_slow_server_times_out_at_the_deadline() {
        let dir = tempfile::tempdir().unwrap();
        let fake = script(dir.path(), "cat > /dev/null\nexec sleep 10");
        let started = Instant::now();
        let error = post_with(
            fake.as_os_str(),
            "https://example.invalid/",
            "key",
            b"{}",
            Duration::from_millis(300),
        )
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn a_failed_request_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let fake = script(dir.path(), "cat > /dev/null\nprintf 'denied'\nexit 22");
        assert!(
            post_with(
                fake.as_os_str(),
                "https://example.invalid/",
                "key",
                b"{}",
                Duration::from_secs(5),
            )
            .is_err()
        );
    }

    #[test]
    fn refuses_keys_that_could_break_the_header() {
        for key in ["", "a b", "a\nHost: x", "a\"b\u{7f}"] {
            let error = post_with(
                OsStr::new("/nonexistent"),
                "https://example.invalid/",
                key,
                b"{}",
                Duration::from_secs(1),
            )
            .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{key:?}");
        }
        assert!(
            post_with(
                OsStr::new("/nonexistent"),
                "http://example.invalid/",
                "key",
                b"{}",
                Duration::from_secs(1),
            )
            .is_err()
        );
    }
}
