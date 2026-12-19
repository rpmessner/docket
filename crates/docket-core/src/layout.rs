use crate::{
    codec::date,
    doc::{BUILD, NOTES, ROUNDED, parse_name, slug},
    valid_id,
};
use regex::{Regex, RegexSet};

/// Document locations a `docs.allow` pattern must not cover: one example per `allowed` shape.
const DOCUMENT_PATHS: &[&str] = &[
    "README.md",
    "AGENTS.md",
    "CLAUDE.md",
    "CHANGELOG.md",
    "docs/a.md",
    "docs/specs/a/b.md",
    "docs/adr/0001-a.md",
    "tickets/a.md",
    "questions/a.md",
    "handoffs/a.md",
    "notes/2026-01-01-research-a.md",
    "builds/ex-a/report.md",
    "builds/ex-a/evidence/a/index.html",
];

fn glob_pattern(glob: &str) -> String {
    let mut pattern = String::from(r"\A");
    let mut chars = glob.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '*' if chars.next_if_eq(&'*').is_some() => {
                pattern.push_str(if chars.next_if_eq(&'/').is_some() {
                    "(?:.*/)?"
                } else {
                    ".*"
                });
            }
            '*' => pattern.push_str("[^/]*"),
            '?' => pattern.push_str("[^/]"),
            literal => pattern.push_str(&regex::escape(&literal.to_string())),
        }
    }
    pattern.push_str(r"\z");
    pattern
}

/// Compile `docs.allow`. Each pattern must start with a literal directory name and
/// must not match a document location, so a listed path cannot hide misplaced documents.
/// # Errors
/// Names the first pattern that is refused or does not compile.
pub(crate) fn allowances(patterns: &[String]) -> Result<RegexSet, String> {
    for glob in patterns {
        let first = glob.split('/').next().unwrap_or_default();
        if first.is_empty() || first.contains(['*', '?']) {
            return Err(format!(
                "docs.allow pattern {glob:?} must start with a directory name, not a wildcard"
            ));
        }
        let covered = Regex::new(&glob_pattern(glob)).map_err(|e| e.to_string())?;
        if let Some(path) = DOCUMENT_PATHS.iter().find(|path| covered.is_match(path)) {
            return Err(format!(
                "docs.allow pattern {glob:?} covers document path {path}; list fixture directories instead"
            ));
        }
    }
    RegexSet::new(patterns.iter().map(|glob| glob_pattern(glob))).map_err(|e| e.to_string())
}
fn markdown(name: &str) -> bool {
    name.strip_suffix(".md").is_some_and(|s| !s.is_empty())
}
fn note(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    let Some((day, rest)) = stem.split_at_checked(10) else {
        return false;
    };
    let Some((kind, title)) = rest.strip_prefix('-').and_then(|s| s.split_once('-')) else {
        return false;
    };
    date(day.into(), "date").is_ok() && NOTES.contains(&kind) && slug(title)
}
pub(crate) fn allowed(parts: &[&str]) -> bool {
    match parts {
        [.., "README.md" | "AGENTS.md" | "CLAUDE.md" | "CHANGELOG.md"] => true,
        ["docs" | "tickets" | "questions" | "handoffs", file] | ["docs", "machines", file] => {
            markdown(file)
        }
        ["docs", "specs", file] => file
            .strip_suffix(".design.md")
            .or_else(|| file.strip_suffix(".md"))
            .is_some_and(slug),
        ["docs", "specs", folder, _, ..] => slug(folder),
        ["docs", "adr", file] => file
            .strip_suffix(".md")
            .and_then(|s| s.split_once('-'))
            .is_some_and(|(n, s)| n.len() == 4 && n.bytes().all(|c| c.is_ascii_digit()) && slug(s)),
        ["notes", file] => note(file),
        ["builds", id, "evidence", _, ..] => valid_id(id),
        ["builds", id, file] => valid_id(id) && parse_name(file).is_some(),
        _ => false,
    }
}
pub(crate) fn suggest(parts: &[&str], prefix: Option<&str>) -> String {
    let path = parts.join("/").to_ascii_lowercase();
    let (id, file) = if let ["builds", id, file, ..] = parts {
        (valid_id(id).then_some(*id), *file)
    } else {
        let id = prefix.and_then(|p| {
            let Ok(re) = Regex::new(&format!(
                r"(?:^|[^a-z0-9])({}-[a-z0-9]+(?:\.[1-9][0-9]*)*)",
                regex::escape(p)
            )) else {
                return None;
            };
            Some(re.captures(&path)?.get(1)?.as_str())
        });
        (id, parts.last().copied().unwrap_or_default())
    };
    let stem = file
        .rsplit_once('.')
        .map_or(file, |(s, _)| s)
        .to_ascii_lowercase();
    let words = stem
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty());
    if let Some(kind) = words
        .clone()
        .map(|w| if w == "prompt" { "brief" } else { w })
        .find(|w| BUILD.contains(w))
        && (id.is_some() || !NOTES.contains(&kind) || parts.starts_with(&["builds"]))
    {
        let next = if ROUNDED.contains(&kind) {
            " --next"
        } else {
            ""
        };
        return format!(
            "docket doc path {kind} {}{next}",
            id.unwrap_or("<ticket-id>")
        );
    }
    if let Some(id) = id {
        return format!("docket doc path <kind> {id}");
    }
    let kind = words
        .clone()
        .find(|w| NOTES.contains(w))
        .unwrap_or("<kind>");
    let mut title = words
        .filter(|w| *w != kind && !w.bytes().all(|b| b.is_ascii_digit()))
        .collect::<Vec<_>>()
        .join("-");
    title.truncate(40);
    let title = title.trim_end_matches('-');
    format!(
        "docket doc path note {kind} {}",
        if title.is_empty() { "<slug>" } else { title }
    )
}
