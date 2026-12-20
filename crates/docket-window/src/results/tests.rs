use super::{Effect, Event, State, TABLE, comments_label, step, verdict_label, view};
use docket_core::question::review::{Comment, Decision, Next, Verdict};

#[test]
fn every_state_event_pair_is_declared_once() {
    let mut seen = std::collections::BTreeSet::new();
    for row in TABLE {
        for from in row.from {
            assert!(seen.insert(format!("{from:?} {:?}", row.event)), "{row:?}");
        }
    }
    assert_eq!(seen.len(), 4 * 7);
}

#[test]
fn a_comment_must_be_saved_or_cancelled_before_finishing() {
    let open = step(State::Reading, Event::Comment).expect("comment");
    assert_eq!(
        (open.to, open.effects),
        (State::Composing, &[Effect::OpenComposer][..])
    );
    for event in [Event::Finish, Event::Menu, Event::Remove] {
        assert!(step(State::Composing, event).is_err(), "{event:?}");
    }
    let saved = step(State::Composing, Event::Save).expect("save");
    assert_eq!(saved.to, State::Reading);
    assert_eq!(saved.effects, [Effect::SaveDraft, Effect::CloseComposer]);
}

#[test]
fn a_finished_review_is_read_only_until_the_owner_leaves() {
    let done = step(State::Choosing, Event::Finish).expect("finish");
    assert_eq!(
        (done.to, done.effects),
        (State::Finished, &[Effect::Publish][..])
    );
    for event in [
        Event::Comment,
        Event::Save,
        Event::Cancel,
        Event::Remove,
        Event::Menu,
        Event::Finish,
    ] {
        assert!(step(State::Finished, event).is_err(), "{event:?}");
    }
    let left = step(State::Finished, Event::Leave).expect("leave");
    assert_eq!(
        (left.to, left.effects),
        (State::Reading, &[Effect::ClearReceipt][..])
    );
}

#[test]
fn copy_matches_the_approved_pictures() {
    let comment = Comment {
        note: "notes/research/live-delays.md".into(),
        section: "Summary".into(),
        text: "Split it".into(),
    };
    let back = Verdict {
        decision: Decision::SendBack,
        next: None,
        comments: vec![comment.clone(), comment],
    };
    assert_eq!(verdict_label(&back), "Sent back with 2 comments");
    let accepted = Verdict {
        decision: Decision::Accept,
        next: Some(Next::File),
        comments: vec![],
    };
    assert_eq!(verdict_label(&accepted), "Accepted \u{b7} file tickets");
    assert_eq!(comments_label("Send back with", 0), "Send back");
    assert_eq!(
        comments_label("Send back with", 1),
        "Send back with 1 comment"
    );
    let lead = "Nothing is filed from these results until you finish.";
    let kids = ["harbour-7.1", "harbour-7.2", "harbour-7.3"].map(String::from);
    assert_eq!(
        view::waiting_text(lead, &kids),
        format!("{lead} 3 tickets wait: harbour-7.1, 7.2, 7.3.")
    );
    assert_eq!(
        view::waiting_text(lead, &kids[..1]),
        format!("{lead} 1 ticket waits: harbour-7.1.")
    );
    assert_eq!(view::waiting_text(lead, &[]), lead);
}
