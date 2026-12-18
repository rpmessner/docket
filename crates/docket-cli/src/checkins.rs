//! Desktop check-in ingest and listing for enrolled machines.
use docket_core::checkins::{
    CheckinReport, InstallReceipt, Outcome, RECEIPT_FILE, REGISTRY_FILE, Registry, Stage,
};
use serde::Serialize;
use std::io::{self, Read};

const MAX_REPORT_BYTES: usize = 16_384;

#[derive(Serialize)]
struct Ack<'a> {
    version: u8,
    outcome: Outcome,
    alias: &'a str,
    generation: u64,
    stage: Stage,
}

pub(super) fn record() -> io::Result<()> {
    let mut bytes = Vec::new();
    io::stdin()
        .lock()
        .take(
            u64::try_from(MAX_REPORT_BYTES)
                .unwrap_or(16_384)
                .saturating_add(1),
        )
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_REPORT_BYTES {
        return Err(super::usage("check-in payload too large"));
    }
    let report: CheckinReport = serde_json::from_slice(&bytes)
        .map_err(|e| super::usage(&format!("invalid check-in payload: {e}")))?;
    let dir = docket_platform::data_dir()?;
    let (outcome, saved) = Registry::record_in(&dir, &report)?;
    super::output::json(&Ack {
        version: 1,
        outcome,
        alias: &saved.alias,
        generation: saved.generation,
        stage: saved.stage,
    })
}

pub(super) fn list() -> io::Result<()> {
    let dir = docket_platform::data_dir()?;
    let registry = Registry::read(&dir.join(REGISTRY_FILE))?;
    let desktop = InstallReceipt::read(&dir.join(RECEIPT_FILE))
        .into_iter()
        .flatten()
        .next();
    super::output::json(&registry.snapshot_now(desktop))
}
