use super::*;
use std::io::Write;

const URL: &str = "https://github.com/demo/harbour/pull/52";
const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

fn record() -> Record {
    Record {
        pull: URL.into(),
        head: HEAD.into(),
        at: "2026-12-21T12:42:00Z".into(),
        conflicts_with: Some("main".into()),
        checks: vec![],
        design_gaps: vec![],
        delivery: Delivery::Unknown,
    }
}

#[test]
fn owner_reason_survives_publication() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(format!("{HEAD}.json"));
    let record = record();
    let receipt = Receipt::owner("Alex", "  Recheck at narrow widths.  ");
    drop(Attempt::publish_at(path.clone(), &record, None, Some(&receipt)).unwrap());
    let read = read_receipt_at(&path, &record);
    assert_eq!(
        read.as_ref().map(Receipt::heading).as_deref(),
        Some("Sent back by Alex")
    );
    assert_eq!(
        read.as_ref().and_then(Receipt::detail),
        Some("Recheck at narrow widths.")
    );
}

#[test]
fn canonical_bytes_still_match_the_strict_old_reader() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(format!("{HEAD}.json"));
    let mut record = record();
    let receipt = Receipt::owner("Alex", "Recheck at narrow widths.");
    let attempt = Attempt::publish_at(path.clone(), &record, None, Some(&receipt)).unwrap();
    record.delivery = Delivery::Sent("demo-coordinator".into());
    attempt.save(&record).unwrap();
    let canonical = fs::read_to_string(&path).unwrap();
    assert_eq!(
        canonical,
        r#"{
  "pull": "https://github.com/demo/harbour/pull/52",
  "head": "0123456789abcdef0123456789abcdef01234567",
  "at": "2026-12-21T12:42:00Z",
  "conflicts_with": "main",
  "checks": [],
  "delivery": {
    "sent": "demo-coordinator"
  }
}"#
    );
    assert_eq!(serde_json::from_str::<Record>(&canonical).unwrap(), record);
    assert_eq!(read_receipt_at(&path, &record), Some(receipt));
}

#[test]
fn stale_companion_cannot_supply_metadata_to_a_different_attempt() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(format!("{HEAD}.json"));
    let mut record = record();
    assert_eq!(read_receipt_at(&path, &record), None);
    let receipt = Receipt::owner("Alex", "  ");
    drop(Attempt::publish_at(path.clone(), &record, None, Some(&receipt)).unwrap());
    assert_eq!(read_receipt_at(&path, &record), Some(receipt));
    record.at = "2026-12-21T12:43:00Z".into();
    assert_eq!(read_receipt_at(&path, &record), None);
    fs::File::create(receipt_path(&path))
        .unwrap()
        .write_all(b"not valid JSON")
        .unwrap();
    assert_eq!(read_receipt_at(&path, &record), None);
}
