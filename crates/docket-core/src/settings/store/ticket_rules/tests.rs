use super::{Actor, Choice, Field, RuleChange, Store};
use crate::rules::When;
use jiff::Timestamp;

fn project() -> (tempfile::TempDir, Store) {
    let data = tempfile::tempdir().expect("data");
    let store = Store::at(data.path(), "pilot").expect("project");
    std::fs::create_dir_all(store.follows_path().parent().expect("settings folder"))
        .expect("folder");
    drop(std::fs::File::create(store.follows_path()).expect("follow settings"));
    (data, store)
}

#[test]
fn only_the_owner_can_make_approve_looser() {
    let (_data, store) = project();
    let choice = RuleChange::Set(Choice::Approve(When::Never));
    let result = store.preview_ticket_rule("pilot-1", choice, Actor::Agent, Timestamp::UNIX_EPOCH);
    assert_eq!(
        result.expect_err("agent refusal").to_string(),
        "Only the owner can make this rule looser."
    );
    assert!(
        store
            .preview_ticket_rule("pilot-1", choice, Actor::Owner, Timestamp::UNIX_EPOCH)
            .is_ok()
    );
}

#[test]
fn stale_preview_cannot_overwrite_a_saved_exception() {
    let (_data, store) = project();
    let now = Timestamp::UNIX_EPOCH;
    let preview = |when| {
        store
            .preview_ticket_rule(
                "pilot-1",
                RuleChange::Set(Choice::Approve(when)),
                Actor::Owner,
                now,
            )
            .expect("preview")
    };
    let first = preview(When::Never);
    let second = preview(When::Risky);
    store.save_ticket_rule(&first, now).expect("first save");
    let error = store
        .save_ticket_rule(&second, now)
        .expect_err("stale preview");
    assert!(error.to_string().contains("Review the change again"));
    let saved = store.ticket_rules("pilot-1").expect("stored exceptions");
    assert!(matches!(saved.entries(), [entry] if entry.choice == Choice::Approve(When::Never)));
}

#[test]
fn agents_cannot_clear_a_ticket_exception() {
    let (_data, store) = project();
    let now = Timestamp::UNIX_EPOCH;
    let strict = RuleChange::Set(Choice::Go(crate::rules::GoScope::EveryTicket));
    let marked = store
        .preview_ticket_rule("pilot-1", strict, Actor::Agent, now)
        .expect("stricter rule");
    store
        .save_ticket_rule(&marked, now)
        .expect("saved stricter rule");
    let clear =
        store.preview_ticket_rule("pilot-1", RuleChange::Clear(Field::Go), Actor::Agent, now);
    assert!(clear.is_err());
    assert_eq!(
        store
            .ticket_rules("pilot-1")
            .expect("rules")
            .entries()
            .len(),
        1
    );
}
