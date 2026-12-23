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

#[test]
fn paired_details_add_metadata_beside_the_unchanged_record() {
    use crate::remote::PullDetails;

    // Old receivers accept unknown outer fields, but Record is strict.
    #[derive(Deserialize)]
    struct OldDetails {
        sent_back: Record,
    }
    let record = record();
    let mut details = PullDetails {
        sent_back: Some(record.clone()),
        ..PullDetails::default()
    };
    let old_message = serde_json::to_value(&details).unwrap();
    assert!(old_message.get("sent_back_receipt").is_none());
    let receipt = Receipt::owner("Alex", "Recheck at narrow widths.");
    details.sent_back_receipt = Some(receipt.clone());
    let new_message = serde_json::to_value(&details).unwrap();
    assert_eq!(old_message["sent_back"], new_message["sent_back"]);
    assert_eq!(
        serde_json::from_value::<OldDetails>(new_message.clone())
            .unwrap()
            .sent_back,
        record
    );
    assert_eq!(
        serde_json::from_value::<PullDetails>(old_message)
            .unwrap()
            .sent_back_receipt,
        None
    );
    assert_eq!(
        serde_json::from_value::<PullDetails>(new_message)
            .unwrap()
            .sent_back_receipt,
        Some(receipt)
    );
}
