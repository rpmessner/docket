//! docket-u0h: Results at the window seam, and the captures for review.
//! Captures run only when `U0H_SHOTS` names a directory.
use super::*;
use docket_core::question::review::{Comment, Decision, Drafts, Next, State as Stage, Verdict};
use docket_core::question::{Action, Asker, Draft, Kind, Question, Questions, State as Status};
use docket_platform::Appearance::{self, Dark, Light};
use gpui::EntityInputHandler as _;

const RESEARCH: &str = "harbour-7";
const NOTE: &str = "notes/research/live-delays.md";
const FEEDS: &str = "notes/research/delay-feeds.md";
const NOTE_TEXT: &str = include_str!("results/live-delays.txt");

fn put(path: &std::path::Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::File::create(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn feeds() -> String {
    (1..=27).fold(
        String::from("# Delay feeds\n\n## Pier feed\n\n"),
        |mut text, n| {
            std::fmt::Write::write_fmt(&mut text, format_args!("Line {n} of the feed survey.\n"))
                .unwrap();
            text
        },
    )
}

type Seed = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
    &'static str,
);

const TICKETS: [Seed; 8] = [
    (
        "harbour-1",
        "Evening timetable updates",
        "epic",
        "open",
        None,
        "",
    ),
    (
        "harbour-1.1",
        "Refresh pier departures on reconnect",
        "task",
        "in_progress",
        Some("harbour-1"),
        "",
    ),
    (
        "harbour-1.2",
        "Keep evening ferry departures on the board",
        "task",
        "open",
        Some("harbour-1"),
        "",
    ),
    (
        "harbour-2.1",
        "Show platform changes in station alerts",
        "task",
        "open",
        Some("harbour-1"),
        "",
    ),
    (
        RESEARCH,
        "Research: how other ferry apps show live delays",
        "task",
        "in_progress",
        None,
        "wayfinder:research",
    ),
    (
        "harbour-7.1",
        "Show the delay cause",
        "task",
        "deferred",
        Some(RESEARCH),
        "",
    ),
    (
        "harbour-7.2",
        "Mark stale estimates",
        "task",
        "deferred",
        Some(RESEARCH),
        "",
    ),
    (
        "harbour-7.3",
        "Keep late sailings listed",
        "task",
        "deferred",
        Some(RESEARCH),
        "",
    ),
];

fn seed_tickets(root: &std::path::Path, readable: bool, tickets: &[Seed]) {
    for args in [
        vec!["init", "-q"],
        vec!["remote", "add", "origin", "git@github.com:demo/harbour.git"],
    ] {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
    }
    put(&root.join("docket.toml"), "prefix='harbour'\n");
    for &(id, title, typ, status, parent, labels) in tickets {
        let mut text = COMPLETE
            .replace("test-1", id)
            .replace("Read me", title)
            .replace("type: task", &format!("type: {typ}"))
            .replace("status: open", &format!("status: {status}"))
            .replace("labels: []", &format!("labels: [{labels}]"));
        if let Some(p) = parent {
            text = text.replace("parent: null", &format!("parent: {p}"));
        }
        put(&root.join(format!("tickets/{id}.md")), &text);
    }
    if readable {
        put(&root.join(NOTE), NOTE_TEXT);
    }
    put(&root.join(FEEDS), &feeds());
    let go = root.join(".git/docket/go");
    fs::create_dir_all(go.join("history")).unwrap();
    for id in [
        "harbour-1.1",
        RESEARCH,
        "harbour-7.1",
        "harbour-7.2",
        "harbour-7.3",
    ] {
        put(
            &go.join(id),
            r#"{"by":"owner","at":"2026-12-15T12:00:00Z"}"#,
        );
    }
}

fn comment(section: &str, text: &str) -> Comment {
    Comment {
        note: NOTE.into(),
        section: section.into(),
        text: text.into(),
    }
}

fn two_comments() -> [Comment; 2] {
    [
        comment(
            "1. Where delay data comes from",
            "The pier feed is ours, not a third party. Re-check the latency figure against our own logs before anything is built on it.",
        ),
        comment(
            "Gaps for harbour",
            "Gap 3 is already covered by harbour-2.1. Drop it or say how it differs.",
        ),
    ]
}

/// The other open question, and the research build's report.
fn seed_questions(
    root: &std::path::Path,
    drafts: &[Comment],
    with_question: bool,
) -> (Vec<Question>, String) {
    let store = Questions::open(root).unwrap();
    let mut questions = Vec::new();
    if with_question {
        questions.push(store.create(Draft {
            ticket: Some("harbour-1.1".into()),
            pull: None,
            kind: Kind::Choice,
            title: "Retry cadence after pier feed drops".into(),
            ask: "How often should the departures board retry when the pier feed disconnects?"
                .into(),
            recommendation: Some("Every 15 seconds with backoff".into()),
            options: vec![
                "Every 15 seconds with backoff".into(),
                "Manual refresh only".into(),
            ],
            evidence: vec!["harbour-1.1".into()],
            asked_by: None,
        }).unwrap());
    }
    let review = store
        .report(
            RESEARCH,
            "How other ferry apps show live delays".into(),
            "Results from harbour-7".into(),
            vec![NOTE.into(), FEEDS.into()],
            Some(Asker {
                name: None,
                address: "t42".into(),
            }),
        )
        .unwrap();
    let id = review.header.id.clone();
    Drafts::open(root).unwrap().save(&id, drafts).unwrap();
    questions.push(review);
    (questions, id)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Review,
    Comment,
    Next,
    SentBack,
    Accepted,
    Unreadable,
}

struct Scene {
    s: Session,
    root: std::path::PathBuf,
    review: String,
}

fn scene(width: f32, appearance: Appearance, view: View) -> Scene {
    scene_with(width, appearance, view, &TICKETS, true)
}

fn scene_with(
    width: f32,
    appearance: Appearance,
    view: View,
    tickets: &[Seed],
    with_question: bool,
) -> Scene {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("harbour");
    fs::create_dir_all(&root).unwrap();
    seed_tickets(&root, view != View::Unreadable, tickets);
    let drafts = if view == View::Unreadable {
        Vec::new()
    } else {
        two_comments().to_vec()
    };
    let (questions, review) = seed_questions(&root, &drafts, with_question);
    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    model.questions.insert(root.clone(), questions);
    model.theme = crate::theme::Theme::default()
        .resolve(Some(appearance))
        .pinned();
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, width, 780.).on_list();
    s.app.run_until_parked();
    s.draw();
    s.shell.update(&mut s.app, |shell, _| {
        shell.live = Some(["harbour-1.1".to_owned(), RESEARCH.to_owned()].into());
    });
    s.draw();
    if width < 800. {
        s.hit("Decisions");
        s.draw();
    }
    s.click_target("Research results");
    s.draw();
    Scene { s, root, review }
}

fn heading_index(section: &str) -> usize {
    crate::markdown::parse(NOTE_TEXT)
        .iter()
        .position(|b| {
            b.kind == crate::markdown::Kind::Heading(2)
                && b.spans.iter().map(|s| s.text.as_str()).collect::<String>() == section
        })
        .unwrap()
}

impl Session {
    fn save_results_comment(&mut self) {
        let viewport = |s: &mut Self| {
            s.shell
                .update(&mut s.app, |shell, _| shell.results_scroll().bounds())
        };
        let note = viewport(self);
        let save = self.bounds("Save comment");
        if !note.contains(&save.center()) {
            self.dispatch(PlatformInput::Scroll(ScrollEvent {
                position: note.center(),
                delta: ScrollDelta::Pixels(
                    point(px(0.), note.bottom()).relative_to(&point(px(0.), save.bottom())),
                ),
                ..Default::default()
            }));
            self.draw();
        }
        let save = self.bounds("Save comment");
        assert!(viewport(self).contains(&save.center()));
        self.click_target("Save comment");
    }

    fn write_comment(&mut self, text: &str) {
        let editor = self
            .shell
            .update(&mut self.app, |s, _| s.composer_editor().unwrap());
        self.app
            .update_window(self.handle.into(), |_, w, cx| {
                editor.update(cx, |input, cx| {
                    assert!(input.focus.is_focused(w));
                    input.replace_text_in_range(None, text, w, cx);
                });
            })
            .unwrap();
        self.draw();
    }
}

fn review_question(root: &std::path::Path, id: &str) -> Question {
    Questions::open(root).unwrap().show(id).unwrap()
}

fn stage(root: &std::path::Path) -> Stage {
    let rows = Questions::open(root).unwrap().list().unwrap();
    docket_core::question::review::stage(&rows, RESEARCH)
}

fn count_scene(width: f32, appearance: Appearance, with_question: bool) -> Scene {
    scene_with(
        width,
        appearance,
        View::Review,
        &[TICKETS[0], TICKETS[1], TICKETS[4]],
        with_question,
    )
}

#[test]
fn results_chat_and_the_long_decision_fit_the_review_pane() {
    let Scene { mut s, review, .. } = scene(1198., Light, View::Review);
    for (share, name) in [(50, "results-wide"), (99, "results-narrow")] {
        s.shell
            .update(&mut s.app, |shell, _| shell.set_split(Some(share)).unwrap());
        s.draw();
        if let Some(dir) = std::env::var_os("U0H_SHOTS") {
            s.save_offscreen_fixture(dir, name);
        }
        let chat = s.bounds("Chat about this");
        let menu = s.bounds(&format!("More actions for {review}"));
        let send = s.bounds("Send back with your comments");
        let pane = s.bounds("Results header");
        assert!(chat.right() < menu.left() && send.right() <= pane.right());
        if share == 99 {
            assert!(menu.bottom() <= send.top());
        } else {
            assert!(menu.right() < send.left());
            assert!(chat.top() < send.center().y && send.center().y < chat.bottom());
        }
    }
}

#[test]
fn waiting_review_counts_in_the_project_and_decisions_badges() {
    let mut c = count_scene(658., Dark, true);
    c.s.click_target("Back to list");
    c.s.draw();
    c.s.open_project_picker();
    assert_eq!(
        (
            c.s.visible("harbour badge 2"),
            c.s.visible("decision total 2"),
            c.s.visible("Questions 1"),
        ),
        (true, true, true),
        "rendered badges: {:?}",
        c.s.app.read_global::<Targets, _>(|targets, _| targets
            .0
            .keys()
            .filter(|label| {
                label.contains("needs you")
                    || label.starts_with("decision total")
                    || label.starts_with("Questions")
            })
            .cloned()
            .collect::<Vec<_>>()),
    );
}

#[test]
fn project_badge_opens_results_when_only_a_review_waits() {
    for width in [658., 1198.] {
        let mut c = count_scene(width, Dark, false);
        c.s.click_target("Back to list");
        c.s.draw();
        assert!(!c.s.visible("Results header"));
        c.s.hit("harbour badge 1");
        c.s.draw();
        assert!(c.s.visible("Results header"), "width {width}");
    }
}

#[test]
fn project_badge_opens_the_question_when_both_a_question_and_a_review_wait() {
    for width in [658., 1198.] {
        let mut c = count_scene(width, Dark, true);
        c.s.hit("harbour badge 2");
        c.s.draw();
        assert!(!c.s.visible("Results header"));
        assert_eq!(c.s.state().decisions, "Questions");
    }
}

#[test]
fn accepting_a_review_leaves_only_the_question_in_the_badges() {
    for (width, appearance) in [(658_u16, Dark), (658, Light), (1198, Dark), (1198, Light)] {
        let mut c = count_scene(f32::from(width), appearance, true);
        let s = &mut c.s;
        assert!(s.visible("Results header"));
        s.open_project_picker();
        s.bounds("harbour badge 2");
        s.list_key("escape");
        if width == 1198 {
            assert!(!s.visible("decision total 2"));
            s.hit("Hide decisions");
            s.draw();
            assert!(
                s.bounds("Show decisions")
                    .contains(&s.bounds("decision total 2").center())
            );
            s.hit("Show decisions");
            s.draw();
        }
        s.row_action(&c.review, "Accept");
        s.draw();
        assert!(s.visible("Review receipt"));
        s.click_target("Back to list");
        s.draw();
        assert!(!s.visible("Research results"));
        assert!(s.visible("Questions 1"));
        s.open_project_picker();
        s.bounds("harbour badge 1");
        s.list_key("escape");
        if width == 658 {
            assert!(s.visible("decision total 1"));
        }
        assert_eq!(stage(&c.root), Stage::Accepted);
    }
}

#[test]
fn results_button_shows_in_the_queue_while_a_review_waits() {
    let mut c = scene(1198., Dark, View::Review);
    assert!(!c.s.visible("Research results"));
    assert!(c.s.visible("Results header"));
    // The review is not a second question.
    c.s.click_target("Back to list");
    c.s.draw();
    c.s.bounds("Questions 1");
    assert!(!c.s.visible("Questions 2"));
    assert!(c.s.visible("Research results"));
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("harbour");
    fs::create_dir_all(&root).unwrap();
    seed_tickets(&root, true, &TICKETS);
    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    shell.model = Some(model);
    let mut plain = Session::with_shell(shell, dir, 1198., 780.);
    plain.click_target("Open Review desk");
    assert!(!plain.visible("Research results"));
    drop(c.root);
}

#[test]
fn comment_then_send_back_records_the_verdict_for_the_build() {
    let mut c = scene(1198., Light, View::Unreadable);
    // Unreadable scene has no drafts; make the note readable to comment on it.
    put(&c.root.join(NOTE), NOTE_TEXT);
    c.s.draw();
    c.s.draw();
    assert!(c.s.visible("Accept"));
    assert!(!c.s.visible("Send back"));
    c.s.hit(&format!("More actions for {}", c.review));
    c.s.bounds("Add a comment first.");
    c.s.list_key("escape");
    c.s.hit(&format!("Comment {}", heading_index("Summary")));
    c.s.draw();
    assert!(c.s.visible("Comment composer"));
    c.s.write_comment("Split ferries out of this table");
    c.s.save_results_comment();
    c.s.draw();
    assert!(!c.s.visible("Comment composer"));
    assert!(!c.s.visible("Accept"));
    let saved = Drafts::open(&c.root).unwrap().load(&c.review).unwrap();
    assert_eq!(
        saved,
        [comment("Summary", "Split ferries out of this table")]
    );
    c.s.hit("Send back with your comments");
    c.s.draw();
    let q = review_question(&c.root, &c.review);
    assert_eq!(q.header.status, Status::Answered);
    assert_eq!(
        q.header.answer,
        Some(Action::Review(Verdict {
            decision: Decision::SendBack,
            next: None,
            comments: saved,
        }))
    );
    assert_eq!(stage(&c.root), Stage::Revising);
    assert!(c.s.visible("Review receipt"));
    assert_eq!(Drafts::open(&c.root).unwrap().load(&c.review).unwrap(), []);
}

#[test]
fn accept_and_file_tickets_closes_the_research_ticket() {
    let mut c = scene(1198., Dark, View::Review);
    c.s.row_action(&c.review, "Accept and file follow-ups");
    c.s.draw();
    let q = review_question(&c.root, &c.review);
    let Some(Action::Review(verdict)) = q.header.answer else {
        panic!("expected a verdict");
    };
    assert_eq!(
        (verdict.decision, verdict.next),
        (Decision::Accept, Some(Next::File))
    );
    assert_eq!(verdict.comments, two_comments());
    assert_eq!(stage(&c.root), Stage::Accepted);
    let repo = docket_core::Repository::load(&c.root).unwrap();
    assert_eq!(
        repo.get(RESEARCH).unwrap().status(),
        docket_core::Status::Closed
    );
    assert!(c.s.visible("Review receipt"));
}

#[test]
fn an_unreadable_note_stops_accept_and_send_back_names_it() {
    let mut c = scene(1198., Light, View::Unreadable);
    assert!(c.s.visible("Unreadable note"));
    assert!(!c.s.visible("Accept"));
    assert_eq!(stage(&c.root), Stage::Waiting);
    c.s.hit("Send back");
    c.s.draw();
    let q = review_question(&c.root, &c.review);
    let Some(Action::Review(verdict)) = q.header.answer else {
        panic!("expected a verdict");
    };
    assert_eq!(verdict.decision, Decision::SendBack);
    assert_eq!(verdict.comments.len(), 1);
    assert_eq!(verdict.comments[0].note, NOTE);
    assert_eq!(verdict.comments[0].section, "");
}

#[test]
fn review_comment_escape_cancels_unsaved() {
    let mut c = scene(1198., Dark, View::Review);
    let before = Drafts::open(&c.root).unwrap().load(&c.review).unwrap();
    c.s.hit(&format!("Comment {}", heading_index("Summary")));
    c.s.draw();
    c.s.write_comment("Not kept");
    c.s.list_key("escape");
    assert!(!c.s.visible("Comment composer"));
    // Esc closes the composer only; the review stays open.
    assert!(c.s.visible("Results header"));
    assert_eq!(
        Drafts::open(&c.root).unwrap().load(&c.review).unwrap(),
        before
    );
}

#[test]
fn review_comment_ctrl_enter_saves_like_save() {
    let mut c = scene(1198., Light, View::Review);
    let before = Drafts::open(&c.root).unwrap().load(&c.review).unwrap();
    c.s.hit(&format!("Comment {}", heading_index("Summary")));
    c.s.draw();
    c.s.write_comment("Saved from the keyboard");
    c.s.list_key("ctrl-enter");
    assert!(!c.s.visible("Comment composer"));
    let saved = Drafts::open(&c.root).unwrap().load(&c.review).unwrap();
    assert_eq!(saved.len(), before.len() + 1);
    assert_eq!(
        saved.last(),
        Some(&comment("Summary", "Saved from the keyboard"))
    );
}

#[test]
fn review_comment_plain_enter_still_adds_a_line() {
    let mut c = scene(1198., Light, View::Review);
    c.s.hit(&format!("Comment {}", heading_index("Summary")));
    c.s.draw();
    c.s.write_comment("First");
    c.s.list_key("enter");
    c.s.write_comment("Second");
    assert!(c.s.visible("Comment composer"));
    c.s.save_results_comment();
    c.s.draw();
    let saved = Drafts::open(&c.root).unwrap().load(&c.review).unwrap();
    assert_eq!(saved.last(), Some(&comment("Summary", "First\nSecond")));
}

#[test]
fn a_finished_review_cannot_be_commented() {
    let mut c = scene(1198., Dark, View::Review);
    c.s.row_action(&c.review, "Accept");
    c.s.draw();
    assert!(c.s.visible("Review receipt"));
    assert!(!c.s.visible(&format!("Comment {}", heading_index("Summary"))));
    c.s.shell.update(&mut c.s.app, |shell, _| {
        assert_eq!(shell.results_error(), None);
    });
}

fn shot(s: &mut Session) -> Vec<u8> {
    s.shell.update(&mut s.app, |shell, cx| {
        shell.scale = 1.;
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(Request::Shot);
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    })
}

const VIEWS: [(&str, f32, Appearance, View); 7] = [
    ("review-1198-dark", 1198., Dark, View::Review),
    ("review-658-light", 658., Light, View::Review),
    ("comment-1198-light", 1198., Light, View::Comment),
    ("next-658-dark", 658., Dark, View::Next),
    ("sent-back-1198-dark", 1198., Dark, View::SentBack),
    ("accepted-658-light", 658., Light, View::Accepted),
    ("unreadable-1198-light", 1198., Light, View::Unreadable),
];

#[test]
fn capture_results_tab() {
    let Some(out) = std::env::var_os("U0H_SHOTS") else {
        return;
    };
    let out = std::path::PathBuf::from(out);
    fs::create_dir_all(&out).unwrap();
    for (name, width, appearance, view) in VIEWS {
        let mut c = scene(width, appearance, view);
        match view {
            View::Comment => {
                c.s.shell.update(&mut c.s.app, |shell, _| {
                    shell.results_scroll().set_offset(point(px(0.), px(-718.)));
                });
                c.s.draw();
                c.s.draw();
                c.s.hit(&format!(
                    "Comment {}",
                    heading_index("2. How delays are shown")
                ));
                c.s.draw();
                c.s.write_comment(
                    "Split ferries out of this table. Rail boards show platforms; we never do",
                );
            }
            View::Next => {
                c.s.hit(&format!("More actions for {}", c.review));
                c.s.draw();
            }
            View::SentBack => {
                c.s.hit("Send back with your comments");
                c.s.draw();
                let id = c.review.clone();
                c.s.shell.update(&mut c.s.app, |shell, _| {
                    shell.settle_notice(&id, Ok(()));
                });
                c.s.draw();
            }
            View::Accepted => {
                c.s.row_action(&c.review, "Accept and file follow-ups");
                c.s.draw();
                c.s.shell.update(&mut c.s.app, |shell, _| {
                    shell.receipt_coordinator("t2j6");
                });
                c.s.draw();
            }
            View::Review | View::Unreadable => {}
        }
        let bytes = shot(&mut c.s);
        docket_platform::save_capture(&out.join(format!("after-{name}.png")), &bytes).unwrap();
    }
}
