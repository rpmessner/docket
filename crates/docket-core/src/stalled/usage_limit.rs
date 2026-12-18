//! Detect known provider/model usage-limit errors on a build terminal's final screen.
//! Unknown text returns `None` so existing stalled behavior stays unchanged.
use regex::Regex;
use serde::Serialize;
use std::sync::OnceLock;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct UsageLimit {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub harness: Option<String>,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_at: Option<String>,
}

struct Patterns {
    ansi: Regex,
    limit: Regex,
    agy_quota: Regex,
    agy_option: Regex,
    pi_hint: Regex,
    pi_footer: Regex,
    agy_footer: Regex,
    empty_prompt: Regex,
    quoted_context: Regex,
    provider_error: Regex,
    resets_word: Regex,
    iso_utc: Regex,
}

fn patterns() -> &'static Patterns {
    static PATTERNS: OnceLock<Patterns> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let compile = |pattern| match Regex::new(pattern) {
            Ok(re) => re,
            Err(_) => unreachable_regex(),
        };
        Patterns {
            ansi: compile(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)"),
            limit: compile(
                r"(?i)(?:http(?:/\d[.\d]*)?\s+)?429\b|(?:rate[ _-]?limit(?:ed|_error)?|too many requests)\b|(?:you(?:'ve| have)?\s+(?:hit|reached|exceeded)\s+(?:your\s+|the\s+|a\s+)?)?(?:extra[ -])?usage[ _-]limit\b|extra[ -]usage\s+(?:is\s+)?(?:disabled|exhausted|not enabled)\b|(?:individual\s+)?quota\s+(?:reached|exceeded)\b|monthly allowance\b",
            ),
            agy_quota: compile(r"(?i)\bindividual quota reached\b"),
            agy_option: compile(
                r"(?i)^(?:[>❯›▸●•*-]\s*|\d+[.)]\s*)?(?:upgrade|buy top-?up credits|top-?up credits|switch model|not now)(?:\b.*)?$",
            ),
            pi_hint: compile(r"(?i)^if this looks like a pi bug, use /bug\b.*$"),
            pi_footer: compile(
                r"^(?:Current model:\s+\S+|(?:.*\s{2,})?(?:\([^() ]+\)\s+)?\S+\s+•\s+(?:off|minimal|low|medium|high|xhigh|max)|.*Bifrost\s+·\s+(?:on|off|pinned|auto).*)$",
            ),
            agy_footer: compile(
                r"(?i)^(?:Current model:\s+agy:\S+|(?:.*\s{2,})?(?:auto|plan|accept-edits|manual)\s+·\s+.+?\s+·\s+(?:none|low|medium|high|xhigh|max))$",
            ),
            empty_prompt: compile(
                r"(?i)^[>❯›]\s*(?:(?:auto|plan|accept-edits|manual)\s+mode(?:\s*:.*)?|(?:ask|type|send|enter)\b.*)?$",
            ),
            quoted_context: compile(r"(?i)\b(?:example|quote|sample|fixture)\b|```"),
            provider_error: compile(r"(?i)^(?:provider\s+)?error:\s*(.+)$"),
            resets_word: compile(r"(?i)\bresets?\b"),
            iso_utc: compile(r"\b(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z)\b"),
        }
    })
}

// All regex patterns above are compile-time string literals tested by unit tests.
fn unreachable_regex() -> Regex {
    match Regex::new("") {
        Ok(re) => re,
        Err(_) => loop {},
    }
}

fn normalize_harness(app: Option<&str>, lines: &[String]) -> Option<String> {
    if let Some(raw) = app.map(str::trim).filter(|s| !s.is_empty()) {
        let lower = raw.to_ascii_lowercase();
        let mapped = match lower.as_str() {
            "antigravity" | "agy" => "agy",
            "pi" => "pi",
            "codex" | "openai-codex" => "codex",
            _ => return Some(lower),
        };
        return Some(mapped.into());
    }
    let re = patterns();
    if lines
        .iter()
        .any(|line| re.agy_footer.is_match(line) || re.agy_quota.is_match(line))
    {
        return Some("agy".into());
    }
    if lines
        .iter()
        .any(|line| re.pi_footer.is_match(line) || re.pi_hint.is_match(line))
    {
        return Some("pi".into());
    }
    None
}

fn body_lines(lines: &[String]) -> Vec<&str> {
    let re = patterns();
    let rules: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter_map(|(idx, line)| line.starts_with("────").then_some(idx))
        .collect();
    let mut body: Vec<&str> = if let [.., prev, last] = rules.as_slice() {
        let mut out: Vec<&str> = lines
            .get(..*prev)
            .unwrap_or_default()
            .iter()
            .map(String::as_str)
            .collect();
        let editor = lines
            .get(prev.saturating_add(1)..*last)
            .unwrap_or_default();
        if editor.iter().any(|line| {
            re.agy_quota.is_match(line)
                || re.agy_option.is_match(line)
                || (!re.empty_prompt.is_match(line) && re.limit.is_match(line))
        }) {
            out.extend(editor.iter().map(String::as_str));
        }
        out
    } else {
        lines.iter().map(String::as_str).collect()
    };
    while let Some(&last) = body.last() {
        if re.pi_footer.is_match(last)
            || re.agy_footer.is_match(last)
            || re.pi_hint.is_match(last)
            || re.agy_option.is_match(last)
            || re.empty_prompt.is_match(last)
        {
            body.pop();
        } else {
            break;
        }
    }
    body
}

fn extract_reset_at(text: &str) -> Option<String> {
    let captures = patterns().iso_utc.captures(text)?;
    let raw = captures.get(1)?.as_str();
    raw.parse::<jiff::Timestamp>().ok()?;
    Some(raw.to_owned())
}

fn truncate_detail(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(240)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Inspect the visible final screen of a stopped or finished build terminal for
/// known usage-limit messages from agy, pi, or codex.
#[must_use]
pub fn detect(screen: &str, app: Option<&str>) -> Option<UsageLimit> {
    let re = patterns();
    let cleaned = re.ansi.replace_all(screen, "");
    let lines: Vec<String> = cleaned
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    if lines.is_empty() {
        return None;
    }
    let body = body_lines(&lines);
    let last = *body.last()?;
    let prev = body
        .len()
        .checked_sub(2)
        .and_then(|idx| body.get(idx).copied());
    let prev2 = body
        .len()
        .checked_sub(3)
        .and_then(|idx| body.get(idx).copied());

    // Two-line agy quota banner: "Individual quota reached" + "Resets ...".
    if let Some(above) = prev
        && re.agy_quota.is_match(above)
        && re.resets_word.is_match(last)
    {
        if prev2.is_some_and(|line| re.quoted_context.is_match(line)) {
            return None;
        }
        let detail = truncate_detail(&format!("{above} {last}"));
        let reset_at = extract_reset_at(&detail);
        return Some(UsageLimit {
            harness: normalize_harness(app, &lines),
            detail,
            reset_at,
        });
    }

    if prev.is_some_and(|line| re.quoted_context.is_match(line)) {
        return None;
    }

    let matched = if let Some(caps) = re.provider_error.captures(last) {
        caps.get(1)
            .is_some_and(|inner| re.limit.is_match(inner.as_str()))
    } else {
        re.limit.is_match(last)
    };
    if !matched {
        return None;
    }
    let detail = truncate_detail(last);
    let reset_at = extract_reset_at(&detail);
    Some(UsageLimit {
        harness: normalize_harness(app, &lines),
        detail,
        reset_at,
    })
}

#[cfg(test)]
mod tests {
    use super::detect;

    #[test]
    fn detects_pi_agy_and_codex_usage_limit_screens() {
        let pi = "Working...\n\x1b[31mError: HTTP 429 Too Many Requests: monthly allowance exceeded. Resets at 2026-12-19T00:00:00Z\x1b[0m\nIf this looks like a pi bug, use /bug\n────────\n────────\n(google-ai-ultra) gemini-4-neon • high\n";
        let pi_hit = detect(pi, Some("pi")).expect("pi limit");
        assert_eq!(pi_hit.harness.as_deref(), Some("pi"));
        assert!(pi_hit.detail.contains("429"));
        assert_eq!(pi_hit.reset_at.as_deref(), Some("2026-12-19T00:00:00Z"));

        let agy = "Individual quota reached\nResets at 2026-12-18T22:00:00Z\n> Upgrade\n  Buy top-up credits\n  Not now\n────────\n────────\nauto · Gemini 4 Neon · high\n";
        let agy_hit = detect(agy, None).expect("agy limit");
        assert_eq!(agy_hit.harness.as_deref(), Some("agy"));
        assert!(agy_hit.detail.contains("Individual quota reached"));
        assert_eq!(agy_hit.reset_at.as_deref(), Some("2026-12-18T22:00:00Z"));

        let codex = "You've hit your usage limit. Try again at 2026-12-18T23:00:00Z.\n";
        let codex_hit = detect(codex, Some("codex")).expect("codex limit");
        assert_eq!(codex_hit.harness.as_deref(), Some("codex"));
        assert!(codex_hit.detail.contains("usage limit"));
        assert_eq!(codex_hit.reset_at.as_deref(), Some("2026-12-18T23:00:00Z"));
    }

    #[test]
    fn ignores_unknown_errors_and_quoted_examples() {
        for screen in [
            "",
            "Tests failed: 2 assertions did not match.\n",
            "Done.\n",
            "```txt\nError: HTTP 429 rate limit exceeded\n",
            "Example fixture output:\nIndividual quota reached\nResets at 2026-12-18T22:00:00Z\n",
        ] {
            assert_eq!(detect(screen, Some("pi")), None, "{screen:?}");
        }
    }
}
