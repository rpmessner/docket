use super::*;
#[test]
fn lifecycle() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut draft = Draft {
        author: "Atlas".into(),
        asked: None,
        ticket: None,
        title: "Title".into(),
        body: "Body".into(),
        evidence: vec![],
    };
    assert!(draft.validate(dir).is_err());
    draft.asked = Some("Why?".into());
    for bad in [
        Draft {
            title: String::new(),
            ..draft.clone()
        },
        Draft {
            body: " ".into(),
            ..draft.clone()
        },
    ] {
        assert!(bad.validate(dir).is_err());
    }
    let now = Timestamp::now();
    let row = create(dir, draft, now).unwrap();
    assert_eq!(scan(dir, now).unwrap().rows, std::slice::from_ref(&row));
    let change = |row: &Message, action| update(dir, row, action, Some(Role::Owner), now).unwrap();
    assert!(update(dir, &row, Action::Open, None, now).is_err());
    let read = change(&row, Action::Open);
    let saved = change(&read, Action::Save);
    assert!(update(dir, &read, Action::Dismiss, Some(Role::Owner), now).is_err());
    for previous in [saved, read] {
        let dismissed = change(&previous, Action::Dismiss);
        assert_eq!(change(&dismissed, Action::Restore), previous);
        if previous.state == State::Saved {
            change(&previous, Action::Move);
        }
    }
    let dismissed = change(&change(&row_from(dir, now), Action::Save), Action::Dismiss);
    assert_eq!(
        scan(
            dir,
            now.checked_add(jiff::SignedDuration::from_hours(719))
                .unwrap()
        )
        .unwrap()
        .rows,
        [dismissed]
    );
    assert_eq!(
        scan(
            dir,
            now.checked_add(jiff::SignedDuration::from_hours(720))
                .unwrap()
        )
        .unwrap()
        .rows
        .len(),
        0
    );
    assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
}
fn row_from(dir: &Path, now: Timestamp) -> Message {
    scan(dir, now).unwrap().rows.pop().unwrap()
}
#[test]
fn permissions_and_table() {
    use State::{Absent, Dismissed, Read, Saved, Unread};
    let allowed = [
        (Absent, Event::File, Unread),
        (Unread, Event::Open, Read),
        (Read, Event::MarkUnread, Unread),
        (Read, Event::Save, Saved),
        (Saved, Event::Move, Read),
        (Read, Event::Dismiss, Dismissed),
        (Saved, Event::Dismiss, Dismissed),
        (Dismissed, Event::RestoreRead, Read),
        (Dismissed, Event::RestoreSaved, Saved),
        (Dismissed, Event::Expire, Absent),
    ];
    let mut pairs = 0;
    for row in TABLE {
        for &state in row.from {
            pairs += 1;
            assert_eq!(step(state, row.event), row.result);
            let expected = allowed
                .iter()
                .find(|(from, event, _)| *from == state && *event == row.event);
            match expected {
                Some((_, _, to)) => assert_eq!(row.result.unwrap().to, *to),
                None => assert!(row.result.is_err()),
            }
        }
    }
    assert_eq!(pairs, 50);
}
