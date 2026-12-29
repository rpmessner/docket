//! What GitHub said when it refused a read, and the quota it held at that moment.
//! Pure parsing plus one `gh api rate_limit` read; callers decide where to write it.
use super::command;
use std::{ffi::OsStr, path::Path, time::Duration};

const PREFIXES: [&str; 5] = [
    "you have exceeded a secondary rate limit",
    "exceeded a secondary rate limit",
    "secondary rate limit exceeded",
    "api rate limit exceeded",
    "api rate limit already exceeded",
];
const LONGEST: usize = 300;

#[derive(Debug, PartialEq, Eq)]
pub struct Refusal {
    /// GitHub's own line, as written, without `gh:`/`HTTP 403:` framing.
    pub message: String,
    pub secondary: bool,
    pub retry_after: Option<i64>,
}

/// `None` unless `stderr` is GitHub refusing the read for rate limiting.
#[must_use]
pub fn parse(stderr: &[u8]) -> Option<Refusal> {
    let Ok(text) = std::str::from_utf8(stderr) else {
        return None;
    };
    let message = text.lines().find_map(|line| {
        let mut line = line.trim();
        for lead in ["gh: ", "graphql: ", "http 403: ", "http 429: "] {
            if let Some((head, rest)) = line.get(..lead.len()).zip(line.get(lead.len()..))
                && head.eq_ignore_ascii_case(lead)
            {
                line = rest;
            }
        }
        let lower = line.to_ascii_lowercase();
        PREFIXES
            .iter()
            .any(|prefix| lower.starts_with(prefix))
            .then(|| line.chars().take(LONGEST).collect::<String>())
    })?;
    let retry_after = text.lines().find_map(|line| {
        let lower = line.to_ascii_lowercase();
        let (_, value) = lower.split_once("retry-after:")?;
        let Ok(seconds) = value.trim().parse::<i64>() else {
            return None;
        };
        (seconds > 0).then_some(seconds)
    });
    Some(Refusal {
        secondary: message.to_ascii_lowercase().contains("secondary"),
        message,
        retry_after,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub struct Bucket {
    #[serde(default)]
    pub used: u64,
    pub remaining: u64,
    pub reset: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Snapshot {
    pub graphql: Bucket,
    pub core: Option<Bucket>,
}

impl Snapshot {
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        #[derive(serde::Deserialize)]
        struct Quota {
            resources: Resources,
        }
        #[derive(serde::Deserialize)]
        struct Resources {
            graphql: Bucket,
            core: Option<Bucket>,
        }
        let Ok(Quota {
            resources: Resources { graphql, core },
        }) = serde_json::from_slice(bytes)
        else {
            return None;
        };
        Some(Self { graphql, core })
    }

    /// When the GraphQL points come back, if they are spent.
    #[must_use]
    pub fn graphql_reset(&self) -> Option<i64> {
        (self.graphql.remaining == 0).then_some(self.graphql.reset)
    }

    /// One line of the log: `graphql used=… remaining=… reset=…; core …`.
    #[must_use]
    pub fn summary(&self) -> String {
        let one = |name, b: &Bucket| {
            format!(
                "{name} used={} remaining={} reset={}",
                b.used, b.remaining, b.reset
            )
        };
        let core = self
            .core
            .map_or_else(|| "core unreadable".into(), |b| one("core", &b));
        format!("{}; {core}", one("graphql", &self.graphql))
    }
}

/// One REST call; it does not draw on the GraphQL points.
#[must_use]
pub fn snapshot(root: &Path, path: Option<&OsStr>) -> Option<Snapshot> {
    let Ok(output) = docket_platform::checkout::run(
        root,
        path,
        Duration::from_secs(5),
        65_536,
        command(&["api", "rate_limit"]),
    ) else {
        return None;
    };

    output
        .status
        .success()
        .then(|| Snapshot::parse(&output.stdout))?
}

/// The bucket that refused, as its own response says. `gh api rate_limit` can describe
/// another bucket, so a tiny GraphQL query is sent with `-i` and only the
/// `X-Ratelimit-*` headers and the error's `type`/`code` are kept. Costs one point,
/// or none when the points are spent (the refusal carries the same headers).
#[must_use]
pub fn refused_bucket(root: &Path, path: Option<&OsStr>) -> Option<String> {
    let Ok(output) = docket_platform::checkout::run(
        root,
        path,
        Duration::from_secs(5),
        65_536,
        command(&["api", "graphql", "-i", "-f", "query={viewer{login}}"]),
    ) else {
        return None;
    };
    bucket_of(&output.stdout)
}

#[derive(serde::Deserialize)]
struct Body {
    #[serde(default)]
    errors: Vec<Error>,
}
#[derive(serde::Deserialize)]
struct Error {
    #[serde(rename = "type")]
    kind: Option<String>,
    code: Option<String>,
}

fn bucket_of(reply: &[u8]) -> Option<String> {
    let Ok(text) = std::str::from_utf8(reply) else {
        return None;
    };
    let (head, body) = text
        .split_once("\n\n")
        .or_else(|| text.split_once("\r\n\r\n"))?;
    let mut parts = Vec::new();
    for key in ["resource", "limit", "used", "remaining", "reset"] {
        let want = format!("x-ratelimit-{key}:");
        let found = head.lines().find_map(|line| {
            let lower = line.to_ascii_lowercase();
            lower.starts_with(&want).then(|| {
                let (_, value) = line.split_once(':').unwrap_or_default();
                value.trim().chars().take(40).collect::<String>()
            })
        });
        if let Some(value) = found {
            parts.push(format!("{key}={value}"));
        }
    }
    if let Ok(Body { errors }) = serde_json::from_str::<Body>(body.trim())
        && let Some(error) = errors.first()
    {
        for (key, value) in [("type", &error.kind), ("code", &error.code)] {
            if let Some(value) = value {
                parts.push(format!(
                    "{key}={}",
                    value.chars().take(60).collect::<String>()
                ));
            }
        }
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_githubs_words_and_retry_after() {
        let r =
            parse(b"gh: You have exceeded a secondary rate limit. Please wait.\nRetry-After: 30\n")
                .unwrap();
        assert_eq!(
            r.message,
            "You have exceeded a secondary rate limit. Please wait."
        );
        assert!(r.secondary);
        assert_eq!(r.retry_after, Some(30));
        let r = parse(b"GraphQL: API rate limit already exceeded for user ID 1.").unwrap();
        assert_eq!(r.message, "API rate limit already exceeded for user ID 1.");
        assert!(!r.secondary);
        assert_eq!(r.retry_after, None);
        assert_eq!(parse(b"dial tcp: no such host"), None);
    }

    #[test]
    fn refused_bucket_keeps_only_quota_headers_and_the_error_kind() {
        let reply = b"HTTP/2.0 200 OK\nAuthorization: token SECRET\nX-Ratelimit-Resource: graphql\nX-Ratelimit-Used: 5000\nX-Ratelimit-Remaining: 0\nX-Ratelimit-Reset: 1766680000\n\n{\"errors\":[{\"type\":\"RATE_LIMIT\",\"code\":\"graphql_rate_limit\",\"message\":\"x\"}]}";
        let line = bucket_of(reply).unwrap();
        assert_eq!(
            line,
            "resource=graphql used=5000 remaining=0 reset=1766680000 type=RATE_LIMIT code=graphql_rate_limit"
        );
        assert!(!line.contains("SECRET"));
        assert_eq!(bucket_of(b"nothing"), None);
    }

    #[test]
    fn snapshot_reads_both_buckets() {
        let s = Snapshot::parse(
            br#"{"resources":{"core":{"limit":5000,"used":12,"remaining":4988,"reset":7},
            "graphql":{"limit":5000,"used":5000,"remaining":0,"reset":9}}}"#,
        )
        .unwrap();
        assert_eq!(s.graphql_reset(), Some(9));
        assert_eq!(
            s.summary(),
            "graphql used=5000 remaining=0 reset=9; core used=12 remaining=4988 reset=7"
        );
    }
}
