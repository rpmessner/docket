use super::*;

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
