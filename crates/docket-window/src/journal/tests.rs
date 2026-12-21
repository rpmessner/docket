use super::{CURRENT, Journal, LIMIT, OLD, line};
use crate::Shell;
use docket_wire::{Cursor, Detail, Record, Reply, Request};
use std::{
    fs,
    io::Write,
    os::unix::fs::{PermissionsExt, symlink},
    sync::Barrier,
};

fn follow(shell: &mut Shell, cursor: Option<Cursor>) -> (Cursor, Vec<String>) {
    let (reply, bytes) = shell.request(Request::Events { since: 0, cursor });
    let Reply::Events(next) = reply else {
        panic!("expected events, got {reply:?}");
    };
    let sources = std::str::from_utf8(&bytes)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str::<Record>(s).unwrap().source)
        .collect();
    (next, sources)
}

#[test]
fn two_writers_rotate_under_a_follower_without_losing_or_replaying_events() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let writer = Journal(root.into());
    let mut shell = Shell::empty(Some(Journal(root.into())));
    writer.record("seen", None, None, Detail::Click { hit: None });
    let (cursor, seen) = follow(&mut shell, None);
    assert_eq!(seen, ["seen"]);

    // Leave one unread record ending exactly at the real segment boundary.
    let mut tail = line(&Record {
        machine: "Local".into(),
        time: 1,
        pid: 1,
        source: "tail".into(),
        repo: None,
        epic: None,
        detail: Detail::Click { hit: None },
    })
    .unwrap();
    let space = usize::try_from(LIMIT.checked_sub(cursor.offset).unwrap()).unwrap();
    tail.insert_str(0, &" ".repeat(space.checked_sub(tail.len()).unwrap()));
    writer.append(&tail, LIMIT).unwrap();
    assert_eq!(fs::metadata(root.join(CURRENT)).unwrap().len(), LIMIT);

    let start = Barrier::new(2);
    std::thread::scope(|scope| {
        for id in ["a", "b"] {
            let start = &start;
            scope.spawn(move || {
                let log = Journal(root.into());
                start.wait();
                for i in 0..64 {
                    log.record(&format!("{id}{i}"), None, None, Detail::Click { hit: None });
                }
            });
        }
    });
    for name in ["events.lock", OLD, CURRENT] {
        let mode = fs::metadata(root.join(name)).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "{name}");
    }
    let (next, events) = follow(&mut shell, Some(cursor));
    assert_ne!(cursor.inode, next.inode);
    assert_eq!(events.len(), 129);
    assert_eq!(events[0], "tail");
    for id in ["a", "b"] {
        assert!(
            events
                .iter()
                .filter(|s| s.starts_with(id))
                .cloned()
                .eq((0..64).map(|i| format!("{id}{i}")))
        );
    }
    assert_eq!(follow(&mut shell, Some(next)).1, Vec::<String>::new());
}

#[test]
fn journal_refuses_linked_lock_and_segments() {
    for name in ["events.lock", CURRENT, OLD] {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("private");
        fs::File::create_new(&target)
            .unwrap()
            .write_all(b"untouched")
            .unwrap();
        symlink(&target, dir.path().join(name)).unwrap();
        let log = Journal(dir.path().into());
        if name != OLD {
            assert!(log.append("event\n", LIMIT).is_err());
        }
        let mut shell = Shell::empty(Some(log));
        let (reply, body) = shell.request(Request::Events {
            since: 0,
            cursor: None,
        });
        assert!(matches!(reply, Reply::Error(_)));
        assert_eq!(body, b"");
        assert_eq!(fs::read(target).unwrap(), b"untouched");
    }
}
