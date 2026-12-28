//! Read the custom step receipts written by dispatch close-out.
use crate::valid_id;
use serde::Deserialize;
use std::{
    cmp::Reverse,
    io::{self, ErrorKind},
    path::Path,
    time::Duration,
};

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Failed(i32),
    TimedOut(u32),
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ResultPoint {
    BeforePullRequest,
    AfterMerge,
    Install,
}

#[derive(Debug, PartialEq, Eq)]
pub struct StepResult {
    pub name: String,
    pub point: ResultPoint,
    pub outcome: Outcome,
    pub elapsed: Option<Duration>,
    pub earlier_attempt: bool,
}

#[derive(Deserialize)]
struct Receipt {
    point: ResultPoint,
    steps: Vec<Entry>,
    #[serde(default)]
    earlier_attempts: Vec<Vec<Entry>>,
}

#[derive(Deserialize)]
struct Entry {
    name: String,
    point: ResultPoint,
    status: String,
    time: jiff::Timestamp,
    ended: Option<jiff::Timestamp>,
    seconds: Option<f64>,
    timed_out: Option<bool>,
    limit_seconds: Option<u32>,
}

impl Entry {
    fn elapsed(&self) -> Option<Duration> {
        let Ok(elapsed) = Duration::try_from_secs_f64(self.seconds?) else {
            return None;
        };
        Some(elapsed)
    }

    fn outcome(&self) -> Option<Outcome> {
        if let (Some(true), Some(limit @ 1..)) = (self.timed_out, self.limit_seconds) {
            Some(Outcome::TimedOut(limit))
        } else if self.status == "ok" {
            Some(Outcome::Passed)
        } else if let Some(code) = self.status.strip_prefix("exit ") {
            code.parse()
                .map_or(None, |code| Some(Outcome::Failed(code)))
        } else {
            let seconds = self
                .status
                .strip_prefix("timeout after ")?
                .strip_suffix('s')?;
            seconds
                .parse()
                .map_or(None, |seconds| Some(Outcome::TimedOut(seconds)))
        }
    }
}

/// Results newest first, including the separate Install stage receipt. Missing receipts mean no recorded results.
/// # Errors
/// An existing receipt is unreadable or invalid.
pub fn read_step_results(root: &Path, id: &str) -> io::Result<Vec<StepResult>> {
    if !valid_id(id) {
        return Err(io::Error::new(ErrorKind::InvalidInput, "invalid ticket ID"));
    }
    let mut results = Vec::new();
    for (point, file) in [
        (
            ResultPoint::BeforePullRequest,
            "steps-before_pull_request.json",
        ),
        (ResultPoint::AfterMerge, "steps-after_merge.json"),
        (ResultPoint::Install, "steps-install.json"),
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
                let outcome = entry.outcome().ok_or_else(|| {
                    io::Error::new(
                        ErrorKind::InvalidData,
                        format!("unknown result status in {path}"),
                    )
                })?;
                results.push((
                    entry.ended.unwrap_or(entry.time),
                    StepResult {
                        elapsed: entry.elapsed(),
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
    fn a_replacement_install_receipt_is_read_even_without_generic_after_merge_steps() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("builds/test-1");
        fs::create_dir_all(&dir).unwrap();
        fs::File::create(dir.join("steps-install.json"))
            .unwrap()
            .write_all(br#"{
                "point":"install",
                "steps":[{"name":"Install reports","point":"install","status":"exit 4","time":"2026-12-26T15:03:00Z"}]
            }"#)
            .unwrap();
        let results = read_step_results(root.path(), "test-1").unwrap();
        assert_eq!(
            results
                .iter()
                .map(|result| (result.name.as_str(), &result.outcome))
                .collect::<Vec<_>>(),
            [("Install reports", &Outcome::Failed(4)),]
        );
    }

    #[test]
    fn timed_receipts_keep_elapsed_time_for_current_and_earlier_attempts() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("builds/test-1");
        fs::create_dir_all(&dir).unwrap();
        fs::File::create(dir.join("steps-before_pull_request.json"))
            .unwrap()
            .write_all(br#"{
                "point":"before_pull_request",
                "steps":[{"name":"Build samples","point":"before_pull_request","status":"ok","time":"2026-12-26T15:03:00Z","ended":"2026-12-26T15:03:42.25Z","seconds":42.25,"timed_out":false,"limit_seconds":300}],
                "earlier_attempts":[[{"name":"Build samples","point":"before_pull_request","status":"timeout after 1s","time":"2026-12-26T15:02:00Z","ended":"2026-12-26T15:02:01Z","seconds":1,"timed_out":true,"limit_seconds":1}]]
            }"#)
            .unwrap();
        let results = read_step_results(root.path(), "test-1").unwrap();
        assert_eq!(
            results
                .iter()
                .map(|result| (result.elapsed, result.earlier_attempt))
                .collect::<Vec<_>>(),
            [
                (Some(Duration::from_millis(42_250)), false),
                (Some(Duration::from_secs(1)), true),
            ]
        );
    }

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
                    point: ResultPoint::AfterMerge,
                    outcome: Outcome::TimedOut(300),
                    elapsed: None,
                    earlier_attempt: false
                },
                StepResult {
                    name: "Build samples".into(),
                    point: ResultPoint::BeforePullRequest,
                    outcome: Outcome::Passed,
                    elapsed: None,
                    earlier_attempt: false
                },
                StepResult {
                    name: "Build samples".into(),
                    point: ResultPoint::BeforePullRequest,
                    outcome: Outcome::Failed(1),
                    elapsed: None,
                    earlier_attempt: true
                },
            ]
        );
    }
}
