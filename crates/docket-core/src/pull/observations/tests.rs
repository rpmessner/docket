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
fn records_a_pin_when_a_busy_lock_is_released() {
    use std::{sync::mpsc, thread, time::Duration};

    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().join("checkout");
    fs::create_dir(&root).unwrap();
    let data = scratch.path().join("data");
    let dir = data.join("pull-observations/example/project");
    fs::create_dir_all(&dir).unwrap();
    let holder = fs::File::create(dir.join("lock")).unwrap();
    holder.lock().unwrap();
    let remote = forge::Remote::parse("https://github.com/Example/Project");
    let repo = remote.repo().unwrap();
    let (started, ready) = mpsc::channel();
    let (finished, result) = mpsc::channel();

    thread::scope(|scope| {
        let caller = scope.spawn(move || {
            let recorded = record_in(
                &data,
                &root,
                repo,
                "2026-12-20T01:00:00Z".parse().unwrap(),
                std::iter::once_with(|| {
                    started.send(()).unwrap();
                    pin('a', "main", 'b')
                }),
            );
            finished.send(recorded).unwrap();
        });
        ready.recv().unwrap();
        let early = result.recv_timeout(Duration::from_millis(150));
        holder.unlock().unwrap();
        caller.join().unwrap();
        assert!(
            matches!(early, Err(mpsc::RecvTimeoutError::Timeout)),
            "recorder returned while the other handle still held the lock: {early:?}"
        );
        result.recv().unwrap().unwrap();
    });

    let rows = fs::read_to_string(dir.join("12.jsonl")).unwrap();
    let row: Observation = serde_json::from_str(&rows).unwrap();
    assert_eq!(row.head, "a".repeat(40));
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
        ("2026-12-20T05:00:00Z", first),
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
    let rows: Vec<Observation> = rows
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let expected = [
        ("2026-12-20T01:00:00Z", "a", "main", "b"),
        ("2026-12-20T03:00:00Z", "c", "release", "d"),
        ("2026-12-20T04:00:00Z", "c", "release", "e"),
        ("2026-12-20T05:00:00Z", "a", "main", "b"),
    ];
    assert_eq!(rows.len(), expected.len());
    for (row, (at, head, target, base)) in rows.iter().zip(expected) {
        assert_eq!(row.at.to_string(), at);
        assert_eq!(row.pull, "https://github.com/example/project/pull/12");
        assert_eq!(row.head, head.repeat(40));
        assert_eq!(row.target, target);
        assert_eq!(row.base, base.repeat(40));
    }
    assert!(!data.join("wait-history.jsonl").exists());
    assert!(!data.join("pulls").exists());
}
