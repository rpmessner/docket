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
        Detail::Search { results } => format!("searched tickets: {results} results"),
        Detail::Click { hit: None } => "click empty space".into(),
        Detail::Gesture(t) if t.refused.is_some() => {
            return navigation(t, record.epic.as_deref(), repo);
        }
        Detail::Gesture(_) | Detail::Click { hit: Some(_) } | Detail::Resize { .. } => return None,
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

pub(super) fn print(input: impl BufRead) -> Result<(), CliError> {
    let mut out = io::stdout().lock();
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
            writeln!(out, "{}", line.replace(char::is_control, " ")).map_err(CliError::Stdout)?;
        }
    }
    Ok(())
}
