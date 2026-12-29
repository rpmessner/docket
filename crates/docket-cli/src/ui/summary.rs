//! A hit and a transition describe the same action. Use the transition for
//! successful hits and the pointer record only for misses, regardless of order.
use crate::CliError;
use docket_wire::{BatchScope, Detail, Record, Transition};
use std::io::{self, BufRead, Write};

fn navigation(t: &Transition, epic: Option<&str>, repo: &str) -> Option<String> {
    if let Some(reason) = &t.refused {
        return Some(format!("refused {}: {reason}", t.event));
    }
    let target = t.target.as_deref();
    Some(match t.event.as_str() {
        "Home" => "show Board".into(),
        "ShowGraph" => format!("show Graph {}", epic.unwrap_or("")),
        "ShowQuestions" => "show Questions".into(),
        "ShowTimeline" => "show Timeline".into(),
        "ShowTriage" => "show Triage".into(),
        "ShowPulls" => "show Pull requests".into(),
        "Switch" => format!("switch to {repo}"),
        "Pick" => format!("open {}", target.unwrap_or("ticket")),
        "Toggle" => format!("toggle {}", target?),
        "Close" => "close drawer".into(),
        "Next" | "Previous" => format!("{} epic {}", t.event, epic.unwrap_or("")),
        "Reset" => "reset graph view".into(),
        // Successful zoom commands have a separate record with the actual camera.
        "ZoomIn" | "ZoomOut" => return None,
        other => format!("{other} {}", target.unwrap_or(&t.next)),
    })
}

fn batch_result(mut action: String, reason: Option<&str>) -> String {
    if let Some(reason) = reason {
        action.push_str("; ");
        action.push_str(reason);
    }
    action
}

fn action(record: &Record, repo: &str) -> Option<String> {
    Some(match &record.detail {
        Detail::Navigation(t) => return navigation(t, record.epic.as_deref(), repo),
        Detail::BatchGo {
            scope,
            count,
            reason,
            ..
        } => {
            let target = match scope {
                BatchScope::Epic => record.epic.as_deref().unwrap_or("this epic"),
                BatchScope::All => "all epics",
            };
            batch_result(format!("Go ({target}): marked {count}"), reason.as_deref())
        }
        Detail::BatchUndo { count, reason, .. } => {
            batch_result(format!("Undo Go: cleared {count}"), reason.as_deref())
        }
        Detail::SentBack { number } => format!("sent back #{number}"),
        Detail::Approved { number } => format!("approved #{number}"),
        Detail::WakeFailed { ids, reason } => {
            format!("could not wake coordinator for {ids}: {reason}")
        }
        Detail::NoticeFailed { question, reason } => {
            format!("{question}: notice not delivered: {reason}")
        }
        Detail::GithubRefused {
            message,
            retry_after,
            rate_limit,
            refused,
        } => {
            let after = retry_after.map_or_else(String::new, |s| format!(" (retry-after {s}s)"));
            let quota = rate_limit
                .as_ref()
                .map_or_else(String::new, |q| format!(" [{q}]"));
            let refused = refused
                .as_ref()
                .map_or_else(String::new, |r| format!(" refused: {r}"));
            format!("GitHub refused a read: {message}{after}{refused}{quota}")
        }
        Detail::RelaunchFailed { reason } => format!("could not relaunch: {reason}"),
        Detail::NoticeSent { subject } => format!("notice delivered: {subject}"),
        Detail::Search { results } => format!("searched tickets: {results} results"),
        Detail::Click { hit: None } => "click empty space".into(),
        Detail::Gesture(t) if t.refused.is_some() => {
            return navigation(t, record.epic.as_deref(), repo);
        }
        Detail::Gesture(_)
        | Detail::Click { hit: Some(_) }
        | Detail::Resize { .. }
        | Detail::Unknown => return None,
        Detail::DragEnd { delta, pan } => match delta {
            Some([x, y]) => format!("drag ({x}, {y}) px; pan {pan:?}"),
            None => format!("pan {pan:?}"),
        },
        Detail::Zoom { percent, pan, .. } => format!("zoom {percent}%; pan {pan:?}"),
        Detail::Scroll {
            delta: [x, y],
            position: [a, b],
        } => format!("scroll ({x}, {y}) px at ({a}, {b})"),
        Detail::Frame { ms } => format!("slow frame {ms} ms"),
        Detail::Reload { ms } => format!("slow reload {ms} ms"),
    })
}

fn rows(input: impl BufRead) -> Result<Vec<String>, CliError> {
    let mut rows = Vec::new();
    for line in input.lines() {
        let r: Record = serde_json::from_str(&line?).map_err(io::Error::other)?;
        let repo = r.repo.as_deref().unwrap_or("-");
        if let Some(action) = action(&r, repo) {
            let line = format!(
                "{} [{} {repo} {}] {}",
                r.time,
                r.pid,
                r.source,
                action.trim_end()
            );
            rows.push(line.replace(char::is_control, " "));
        }
    }
    Ok(rows)
}

pub(super) fn print(input: impl BufRead) -> Result<(), CliError> {
    let mut out = io::stdout().lock();
    for row in rows(input)? {
        writeln!(out, "{row}").map_err(CliError::Stdout)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::rows;

    #[test]
    fn unknown_kinds_are_skipped_and_known_ones_still_render() {
        let journal = concat!(
            r#"{"time":1,"pid":5,"source":"window","repo":"alpha","kind":"approved","number":7}"#,
            "\n",
            r#"{"time":2,"pid":5,"source":"window","repo":"alpha","kind":"from_a_newer_docket","anything":[1,2]}"#,
            "\n",
            r#"{"time":3,"pid":5,"source":"window","repo":"alpha","kind":"notice_sent","subject":"q-1"}"#,
            "\n",
        );
        let rows = rows(journal.as_bytes()).expect("rows");
        assert_eq!(
            rows,
            [
                "1 [5 alpha window] approved #7",
                "3 [5 alpha window] notice delivered: q-1",
            ]
        );
    }
}
