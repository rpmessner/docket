//! Read the custom step receipts written by dispatch close-out.
use crate::{settings::format::StepPoint, valid_id};
use serde::Deserialize;
use std::{
    cmp::Reverse,
    io::{self, ErrorKind},
    path::Path,
};

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Failed(i32),
    TimedOut(u32),
}

#[derive(Debug, PartialEq, Eq)]
pub struct StepResult {
    pub name: String,
    pub point: StepPoint,
    pub outcome: Outcome,
    pub earlier_attempt: bool,
}

#[derive(Deserialize)]
struct Receipt {
    point: StepPoint,
    steps: Vec<Entry>,
    #[serde(default)]
    earlier_attempts: Vec<Vec<Entry>>,
}

#[derive(Deserialize)]
struct Entry {
    name: String,
    point: StepPoint,
    status: String,
    time: jiff::Timestamp,
}

fn outcome(status: &str) -> Option<Outcome> {
    if status == "ok" {
        Some(Outcome::Passed)
    } else if let Some(code) = status.strip_prefix("exit ") {
        code.parse()
            .map_or(None, |code| Some(Outcome::Failed(code)))
    } else {
        let seconds = status.strip_prefix("timeout after ")?.strip_suffix('s')?;
        seconds
            .parse()
            .map_or(None, |seconds| Some(Outcome::TimedOut(seconds)))
    }
}

/// Results newest first, across both points. Missing receipts mean no recorded results.
/// # Errors
/// An existing receipt is unreadable or invalid.
pub fn read_step_results(root: &Path, id: &str) -> io::Result<Vec<StepResult>> {
    if !valid_id(id) {
        return Err(io::Error::new(ErrorKind::InvalidInput, "invalid ticket ID"));
    }
    let mut results = Vec::new();
    for (point, file) in [
        (
            StepPoint::BeforePullRequest,
            "steps-before_pull_request.json",
        ),
        (StepPoint::AfterMerge, "steps-after_merge.json"),
    ] {
        let path = format!("builds/{id}/{file}");
        let receipt = match docket_platform::open_beneath(root, Path::new(&path)) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let receipt: Receipt = serde_json::from_reader(receipt)
            .map_err(|error| io::Error::new(ErrorKind::InvalidData, format!("{path}: {error}")))?;
        if receipt.point != point {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("wrong step point in {path}"),
            ));
        }
        for (earlier_attempt, entries) in std::iter::once((false, receipt.steps)).chain(
            receipt
                .earlier_attempts
                .into_iter()
                .rev()
                .map(|steps| (true, steps)),
        ) {
            for entry in entries.into_iter().rev() {
                if entry.point != point {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        format!("wrong result point in {path}"),
                    ));
                }
                let outcome = outcome(&entry.status).ok_or_else(|| {
                    io::Error::new(
                        ErrorKind::InvalidData,
                        format!("unknown result status in {path}"),
                    )
                })?;
                results.push((
                    entry.time,
                    StepResult {
                        name: entry.name,
                        point,
                        outcome,
                        earlier_attempt,
                    },
                ));
            }
        }
    }
    results.sort_by_key(|(time, _)| Reverse(*time));
    Ok(results.into_iter().map(|(_, step)| step).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write as _};

    #[test]
    fn receipts_show_the_latest_results_and_label_an_earlier_attempt() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("builds/test-1");
        fs::create_dir_all(&dir).unwrap();
        let put = |name: &str, json: &str| {
            fs::File::create(dir.join(name))
                .unwrap()
                .write_all(json.as_bytes())
                .unwrap();
        };
        put(
            "steps-before_pull_request.json",
            r#"{
            "point":"before_pull_request",
            "steps":[{"name":"Build samples","point":"before_pull_request","status":"ok","time":"2026-12-26T15:03:00.131222+00:00"}],
            "earlier_attempts":[[{"name":"Build samples","point":"before_pull_request","status":"exit 1","time":"2026-12-26T15:02:00.572292+00:00","log":"gate-fail-1.log"}]]
        }"#,
        );
        put(
            "steps-after_merge.json",
            r#"{
            "point":"after_merge",
            "steps":[{"name":"Install","point":"after_merge","status":"timeout after 300s","time":"2026-12-26T15:05:00.512343+00:00","log":"gate-fail-2.log"}]
        }"#,
        );
        assert_eq!(
            read_step_results(root.path(), "test-1").unwrap(),
            [
                StepResult {
                    name: "Install".into(),
                    point: StepPoint::AfterMerge,
                    outcome: Outcome::TimedOut(300),
                    earlier_attempt: false
                },
                StepResult {
                    name: "Build samples".into(),
                    point: StepPoint::BeforePullRequest,
                    outcome: Outcome::Passed,
                    earlier_attempt: false
                },
                StepResult {
                    name: "Build samples".into(),
                    point: StepPoint::BeforePullRequest,
                    outcome: Outcome::Failed(1),
                    earlier_attempt: true
                },
            ]
        );
    }
}
