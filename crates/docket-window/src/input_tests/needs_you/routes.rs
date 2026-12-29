use super::{Appearance, Session, desk, question, sidebar_pictures};
use gpui::{EntityInputHandler, px, size};

impl Session {
    fn resize_desk_test(&mut self, width: f32) {
        self.app
            .update_window(self.handle.into(), |_, w, cx| {
                w.resize(size(px(width), px(854.)));
                w.bounds_changed(cx);
            })
            .unwrap();
        self.draw();
    }

    fn type_answer_draft(&mut self, id: &str, draft: &str) {
        let editor = self
            .shell
            .update(&mut self.app, |s, _| s.inbox.editors[id].clone());
        self.app
            .update_window(self.handle.into(), |_, w, cx| {
                editor.update(cx, |input, cx| {
                    input.focus.focus(w, cx);
                    input.replace_text_in_range(None, draft, w, cx);
                });
            })
            .unwrap();
        self.draw();
    }
}

#[test]
fn narrow_back_returns_focus_to_the_row_and_resume_reopens_it() {
    let mut s = Session::sized(658., 854.);
    let (_, id) = s.ask(None);
    s.hit("Decisions");
    s.click_target("decision Ready?");
    assert!(s.visible("Tickets") && s.visible("Decisions"));
    assert!(!s.visible("desk queue tab") && !s.visible("desk item tab"));
    s.bounds("Back to list");
    s.list_key("space");
    s.bounds("Resume item");
    assert!(!s.visible("Accept"));
    s.list_key("enter"); // Back returned focus to the original row.
    s.bounds("Accept");
    assert_eq!(s.state().question.as_deref(), Some(id.as_str()));
    s.click_target("Back to list");
    s.click_target("Resume item");
    s.bounds("Accept");
}

#[test]
fn question_footer_restores_accept_when_the_draft_is_cleared() {
    let mut s = Session::sized(1198., 854.);
    let (_, id) = s.ask(None);
    s.hit("decision Ready?");
    let menu = format!("More actions for {id}");
    let trigger = s.bounds(&menu);
    assert!(trigger.right() < s.bounds("Accept").left());
    assert!(!s.visible("Send answer"));

    let draft = "Keep this on the departures board.";
    s.type_answer_draft(&id, draft);
    assert!(trigger.right() < s.bounds("Send answer").left());
    assert!(!s.visible("Accept"));
    s.hit(&menu);
    assert!(s.bounds("menu Accept the recommendation").bottom() < trigger.top());
    s.bounds("menu Ask for more evidence");
    s.bounds("menu Not now");
    s.list_key("escape");

    let editor = s
        .shell
        .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.update(cx, |input, cx| {
                input.replace_text_in_range(Some(0..draft.len()), "", w, cx);
            });
        })
        .unwrap();
    s.draw();
    assert!(s.visible("Accept"));
    assert!(!s.visible("Send answer"));
}

#[test]
fn a_typed_question_can_still_accept_the_recommendation_by_keyboard() {
    let mut s = Session::sized(1198., 854.);
    let (store, id) = s.ask(None);
    s.hit("decision Ready?");
    s.type_answer_draft(&id, "An alternative answer");
    s.hit(&format!("More actions for {id}"));
    s.list_key("escape");
    s.list_key("down");
    s.list_key("enter");
    assert_eq!(
        store.show(&id).unwrap().header.answer,
        Some(question::Action::Accept)
    );
}

#[test]
fn draft_survives_queue_switching_and_resize_then_saves() {
    let mut s = Session::sized(1198., 854.);
    let (store, id) = s.ask(None);
    s.hit("decision Ready?");
    let draft = "Keep offline drafts for 30 days.";
    s.type_answer_draft(&id, draft);
    s.click_target("desk queue tab");
    assert!(!s.visible("Send answer"));
    s.resize_desk_test(658.);
    assert!(!s.visible("desk item tab"));
    s.hit("Resume item");
    s.bounds("Send answer");
    s.resize_desk_test(1198.);
    s.bounds("desk item tab");
    assert!(store.show(&id).unwrap().header.answer.is_none());
    s.hit("Send answer");
    assert_eq!(
        store.show(&id).unwrap().header.answer,
        Some(question::Action::Write(draft.into()))
    );
}

#[test]
fn a_stale_save_refusal_leaves_the_reopened_reader_and_draft_intact() {
    let mut s = Session::sized(658., 854.);
    let (store, id) = s.ask(None);
    s.hit("Decisions");
    s.hit("decision Ready?");
    let draft = "Send to review when ready.";
    s.type_answer_draft(&id, draft);
    s.hit("Back to list");
    let current = store.show(&id).unwrap();
    store.respond(&current, question::Action::Accept).unwrap();
    s.hit("Resume item");
    s.hit("Send answer");
    assert_eq!(
        store.show(&id).unwrap().header.answer,
        Some(question::Action::Accept)
    );
    s.bounds("Back to list");
    s.shell.update(&mut s.app, |shell, cx| {
        assert!(
            shell
                .inbox
                .error
                .as_ref()
                .is_some_and(|(question, _)| question == &id)
        );
        assert_eq!(shell.inbox.editors[&id].read(cx).text, draft);
    });
}

#[test]
fn split_item_title_is_bounded_and_revealed_on_keyboard_focus() {
    let mut s = Session::sized(1198., 854.);
    let title = "Review the offline draft retention, conflict recovery, and mobile handover before choosing a rollout plan";
    drop(s.ask_named(None, "test-1.1", title, "test-1.1", "Yes"));
    s.hit(&format!("decision {title}"));
    let strip = s.bounds("Decision strip");
    let tab = s.bounds("desk item tab");
    assert!(tab.right() <= strip.right());
    assert!(!s.visible("desk full item title"));
    s.list_key("shift-tab");
    s.list_key("tab");
    let tip = s.bounds("desk full item title");
    assert!(tip.left() >= strip.left() && tip.right() <= strip.right());
    s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
        position: tab.center(),
        ..Default::default()
    }));
    s.draw();
    s.wait(800);
    s.draw();
    s.bounds(&format!("Tooltip {title}"));
}

#[test]
fn research_results_link_caption_aligns_with_the_queue_heading() {
    for (width, compact) in [(658., true), (1600., false)] {
        let mut s = desk(width, 854., Appearance::Light);
        sidebar_pictures::seed(&mut s);
        if compact {
            s.hit("Decisions");
        }
        assert_eq!(
            s.bounds("link caption Results · 1").left(),
            s.bounds("Desk queue heading").left(),
            "Results should start at the queue's content edge at {width}px"
        );
    }
}

#[test]
fn research_results_have_a_keyboard_return_to_the_queue() {
    let mut s = desk(658., 854., Appearance::Light);
    sidebar_pictures::seed(&mut s);
    s.hit("Decisions");
    assert!(!s.visible("tab Results 1"));
    assert!(s.bounds("Research results").bottom() <= s.bounds("Queue order").top());
    s.click_target("Research results");
    s.bounds("Results header");
    assert!(!s.visible("desk queue tab") && !s.visible("desk item tab"));
    s.list_key("enter");
    assert!(!s.visible("Results header"));
    s.list_key("space");
    s.bounds("Results header");
}
