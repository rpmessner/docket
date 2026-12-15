use super::super::Question;

const IMAGE: &str = "https://github.com/demo/alpha/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/test-1/badge/a.png?raw=true";
const HASH: &str = "28ccfbb35352839e09f6aa291e1f743353066940e546a1aac3bb2bac158e842d";

fn picked() -> String {
    r#"---
{"id":"test-q-0123456789abcdef","ticket":"test-1","title":"Design","kind":"design","options":["Blue","Neither"],"recommendation":null,"design_options":{"Blue":{"badge":["IMAGE"]},"Neither":{}},"asked_by":null,"status":"answered","created":"2026-01-01T00:00:00Z","answered":"2026-01-02T00:00:00Z","answer":{"pick":["Blue"]}}
---

Which badge?

## Evidence
- "IMAGE"

## History
- {"at":"2026-01-02T00:00:00Z","action":{"pick":["Blue"]},"by":"owner","proposal":"HASH"}
"#.replace("IMAGE", IMAGE).replace("HASH", HASH)
}

#[test]
fn legacy_questions_still_reject_design_metadata_even_null() {
    let text = include_str!("../../../../../questions/docket-q-a803719ba89b740d.md");
    for field in ["design_options", "supersedes"] {
        let bad = text.replacen('{', &format!("{{\"{field}\":null,"), 1);
        assert!(Question::decode(&bad).is_err());
    }
}

#[test]
fn replay_owner_pick_bound_to_canonical_proposal() {
    let q = Question::decode(&picked()).expect("valid design pick");
    assert!(!q.approves(IMAGE, HASH, true));
    let verdict = q.verdict(true).expect("current");
    assert!(verdict.design_approved);
    assert_eq!(verdict.approved_option.as_deref(), Some("Blue"));
    assert_eq!(verdict.proposal, HASH);
    assert!(!q.verdict(false).expect("superseded").design_approved);
    for bad in [
        picked().replace("owner", "agent"),
        picked().replace("\"by\":\"owner\",", ""),
        picked().replace("Which", "What"),
        picked().replace(HASH, "old"),
        picked().replace("a.png", "b.png"),
    ] {
        assert!(Question::decode(&bad).is_err());
    }
}
