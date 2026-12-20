use super::*;

fn pin(head: char, target: &str, base: char) -> PullPin {
    PullPin {
        url: "https://github.com/Example/Project/pull/12".into(),
        number: 12,
        head_ref_name: "feat/demo-3-test".into(),
        head_ref_oid: head.to_string().repeat(40),
        base_ref_name: target.into(),
        base_ref_oid: base.to_string().repeat(40),
        cross_repo: false,
    }
}

#[test]
fn records_pin_changes_without_capacity_and_keeps_a_return_to_an_earlier_pin() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().join("checkout");
    fs::create_dir(&root).unwrap();
    let data = scratch.path().join("data");
    let remote = forge::Remote::parse("https://github.com/Example/Project");
    let repo = remote.repo().unwrap();
    let first = pin('a', "main", 'b');
    let different = pin('c', "release", 'd');
    let base_move = pin('c', "release", 'e');
    for (at, observed) in [
        ("2026-12-20T01:00:00Z", first.clone()),
        ("2026-12-20T02:00:00Z", first.clone()),
        ("2026-12-20T03:00:00Z", different.clone()),
        ("2026-12-20T02:59:00Z", first.clone()),
        ("2026-12-20T04:00:00Z", base_move.clone()),
        ("2026-12-20T05:00:00Z", first.clone()),
        (
            "2026-12-20T06:00:00Z",
            PullPin {
                cross_repo: true,
                ..different.clone()
            },
        ),
        (
            "2026-12-20T07:00:00Z",
            PullPin {
                url: "https://github.com/example/other/pull/12".into(),
                ..different
            },
        ),
        (
            "2026-12-20T08:00:00Z",
            PullPin {
                base_ref_oid: String::new(),
                ..base_move
            },
        ),
    ] {
        record_in(
            &data,
            &root,
            repo,
            at.parse().unwrap(),
            std::iter::once(observed),
        )
        .unwrap();
    }
    let rows = fs::read_to_string(data.join("pull-observations/example/project/12.jsonl")).unwrap();
    let rows: Vec<serde_json::Value> = rows
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        rows,
        [
            serde_json::json!({"at": "2026-12-20T01:00:00Z", "pull": "https://github.com/example/project/pull/12",
                          "head": "a".repeat(40), "target": "main", "base": "b".repeat(40)}),
            serde_json::json!({"at": "2026-12-20T03:00:00Z", "pull": "https://github.com/example/project/pull/12",
                          "head": "c".repeat(40), "target": "release", "base": "d".repeat(40)}),
            serde_json::json!({"at": "2026-12-20T04:00:00Z", "pull": "https://github.com/example/project/pull/12",
                          "head": "c".repeat(40), "target": "release", "base": "e".repeat(40)}),
            serde_json::json!({"at": "2026-12-20T05:00:00Z", "pull": "https://github.com/example/project/pull/12",
                          "head": "a".repeat(40), "target": "main", "base": "b".repeat(40)}),
        ]
    );
    assert!(!data.join("wait-history.jsonl").exists());
    assert!(!data.join("pulls").exists());
}
