use super::*;

#[test]
fn remote_check_uses_the_conclusion_even_when_status_lags() {
    for status in ["IN_PROGRESS", "QUEUED", "COMPLETED"] {
        for (conclusion, result, failure) in [
            (None, None, None),
            (Some(""), None, None),
            (Some("SUCCESS"), Some("SUCCESS"), None),
            (Some("FAILURE"), Some("FAILURE"), Some("FAILURE")),
            (Some("NEUTRAL"), Some("NEUTRAL"), None),
            (Some("SKIPPED"), Some("SKIPPED"), None),
        ] {
            let value = serde_json::to_string(&conclusion).unwrap();
            let json = format!(r#"{{"status":"{status}","conclusion":{value}}}"#);
            let check: PullCheck = serde_json::from_str(&json).unwrap();
            assert_eq!(check.result(), result, "{check:?}");
            assert_eq!(check.failure(), failure, "{check:?}");
        }
    }
    let commit: PullCheck = serde_json::from_str(r#"{"state":"ERROR"}"#).unwrap();
    assert_eq!(commit.failure(), Some("ERROR"));
}

#[test]
fn lost_reply_and_retirement_survive_reopening() {
    let dir = tempfile::tempdir().unwrap();
    let book = Book::open(dir.path()).unwrap();
    let id = random_id().unwrap();
    let key = Key {
        v: 1,
        store: book.store.clone(),
        id: id.clone(),
    };
    assert_eq!(book.lookup(&id).unwrap().outcome, Outcome::Absent);
    assert_eq!(
        book.retire(&key).unwrap().outcome,
        Outcome::Changed {
            reason: "retired".into()
        }
    );
    drop(book);
    let book = Book::open(dir.path()).unwrap();
    assert!(matches!(
        book.lookup(&id).unwrap().outcome,
        Outcome::Changed { .. }
    ));
}
