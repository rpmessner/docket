//! Exercise the rendered hitboxes, not the logger or navigation helper.
use crate::{Model, Shell, journal::Journal};
use docket_wire::{Detail, Record, Request};
use gpui::{
    AppContext, Entity, HeadlessAppContext, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PlatformInput, ScrollDelta, ScrollEvent, WindowHandle, point, px, size,
};
use std::{fs, io::Write, time::Duration};

use crate::pulls::tests::HEAD;
mod answered;
mod board_lanes;
mod checkins;
mod colours;
mod design;
mod divider;
mod dock;
mod dock_badge;
mod docket_web_shots;
mod finished;
mod footer_menus;
mod graph_backlog;
mod graph_factory;
mod graph_fit;
mod graph_input;
mod graph_stages;
mod graph_unblocks;
mod history;
mod home;
pub(crate) mod kit;
mod list;
mod list_header;
mod local_evidence;
mod menu;
mod mermaid;
mod messages;
mod needs_you;
mod open_build;
mod pane_pulls;
mod projects;
mod reveal_bounds;
mod revision_mark;
mod saved_board;
mod scroll_cue;
mod selection;
mod topbar;
mod update_pill;
mod visual_system;

pub(super) fn isolate_herdr() {
    use std::env;
    let recording = env::var_os("DOCKET_WAKE_TEST").is_some()
        || env::var_os("DOCKET_TEST_PULL_NOTICE").is_some();
    let client = recording.then(|| {
        let dir = env::temp_dir();
        let runtime = dir.join("runtime");
        assert_eq!(
            env::var_os("XDG_RUNTIME_DIR").as_deref(),
            Some(runtime.as_os_str())
        );
        let hc = dir.join("hc");
        assert!(hc.symlink_metadata().expect("recording hc").is_file());
        assert!(
            fs::read(&hc)
                .expect("recording script")
                .starts_with(b"#!/bin/sh\n")
        );
        hc
    });
    docket_core::herdr::isolate_client(client.as_deref()).expect("fixed Herdr fixture");
}

#[test]
fn ordinary_window_tests_cannot_contact_herdr() {
    isolate_herdr();
    assert_eq!(
        docket_core::herdr::snapshot().expect_err("no hc").kind(),
        std::io::ErrorKind::PermissionDenied
    );
}

fn isolated_homes(runner: &mut std::process::Command, dir: &std::path::Path) {
    runner
        .env("XDG_RUNTIME_DIR", dir.join("runtime"))
        .env("XDG_DATA_HOME", dir.join("data"))
        .env("XDG_STATE_HOME", dir.join("state"))
        .env("XDG_CONFIG_HOME", dir.join("config"));
}

fn scratch_homes(dir: &std::path::Path) -> [(&'static str, std::path::PathBuf); 4] {
    [
        ("XDG_RUNTIME_DIR", dir.join("runtime")),
        ("XDG_DATA_HOME", dir.to_owned()),
        ("XDG_CONFIG_HOME", dir.to_owned()),
        ("XDG_STATE_HOME", dir.to_owned()),
    ]
}

pub(super) struct Page(pub gpui::NavigationDirection);
impl gpui::Global for Page {}

#[derive(Default)]
pub(super) struct Targets(
    std::collections::BTreeMap<String, gpui::Bounds<gpui::Pixels>>,
    std::collections::BTreeMap<String, gpui::Pixels>,
);
#[derive(Default)]
pub(super) struct TextTargets(pub std::collections::BTreeMap<String, gpui::TextLayout>);
impl gpui::Global for TextTargets {}
pub(super) fn text_target(name: &'static str, layout: gpui::TextLayout) -> impl gpui::IntoElement {
    use gpui::Styled;
    gpui::canvas(
        |_, _, _| (),
        move |_, (), _, cx| {
            cx.default_global::<TextTargets>()
                .0
                .insert(name.into(), layout);
        },
    )
    .absolute()
}
/// The project a menu-row tool label belongs to ("Pin alpha" → "alpha").
fn row_tool_owner(label: &str) -> Option<&str> {
    ["Settings ", "Pin ", "Unpin ", "Park ", "Bring back "]
        .iter()
        .find_map(|verb| label.strip_prefix(verb))
}

impl gpui::Global for Targets {}
pub(super) fn target(name: impl Into<String>) -> impl gpui::IntoElement {
    use gpui::Styled;
    let name = name.into();
    gpui::canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let font = window.text_style().font_size.to_pixels(window.rem_size());
            let targets = cx.default_global::<Targets>();
            targets.1.insert(name.clone(), font);
            targets.0.insert(name, bounds);
        },
    )
    .absolute()
    .inset_0()
}
pub(super) fn bounds(cx: &gpui::App, label: &str) -> gpui::Bounds<gpui::Pixels> {
    let items = &cx.global::<Targets>().0;
    *items
        .get(label)
        .unwrap_or_else(|| panic!("missing {label}: {items:?}"))
}

#[test]
fn split_preserves_ticket_while_answering() {
    use docket_wire::{Action, Reply, Response};
    for view in [Action::Board, Action::List, Action::Graph(None)] {
        let mut s = Session::open();
        let (_, id) = s.ask(None);
        s.shell.update(&mut s.app, |shell, _| {
            shell.request(Request::Send(view));
            let ticket = shell.state().tickets;
            shell.request(Request::Send(Action::Question(id.clone())));
            let reply = shell
                .request(Request::Send(Action::Answer(id, Response::Accept)))
                .0;
            assert!(matches!(reply, Reply::State(_)), "{reply:?}");
            assert_eq!(
                serde_json::to_value(shell.state()).expect("state")["tickets"],
                ticket
            );
        });
    }
}

#[test]
fn focus_and_narrow_toggle_keep_each_selection_and_scroll() {
    use docket_wire::Action;
    for width in [859., 860.] {
        let mut s = Session::sized(width, 480.);
        let (_, id) = s.ask(None);
        s.draw();
        s.hit("List");
        if width < 860. {
            s.hit("Decisions");
        }
        s.shell.update(&mut s.app, |shell, _| {
            shell.request(Request::Send(Action::Question(id.clone())));
            shell.scroll.questions.set_offset(point(px(0.), px(-30.)));
        });
        s.draw();
        let offset = s.state().scroll.questions;
        assert!(offset[1] < 0.);
        if width < 860. {
            s.hit("Tickets");
        } else {
            s.hit("Hide decisions");
        }
        assert_eq!(s.state().screen, "List");
        s.open_fixture_ticket("test-1.1");
        assert_eq!(s.state().screen, "ListReading");
        assert_eq!(s.state().selection.as_deref(), Some("test-1.1"));
        s.hit("Close");
        if width < 860. {
            s.hit("Decisions");
        } else {
            s.hit("Show decisions");
        }
        let after = s.state();
        assert_eq!(after.question, Some(id));
        assert_eq!(after.scroll.questions, offset);
    }
}
#[test]
fn repo_change_restores_evidence_and_blocks_stale_answers() {
    use docket_wire::{Action, Reply, Response};
    let mut s = Session::open().on_list();
    let (store, id) = s.ask(None);
    s.shell.update(&mut s.app, |shell, _| {
        shell.request(Request::Send(Action::Evidence(id.clone(), 0)));
    });
    s.draw();
    s.open_fixture_ticket("test-1.1");
    assert_eq!(s.state().close_to.as_deref(), Some("Evidence"));
    s.hit("Close");
    assert_eq!(s.state().decisions, "Evidence");
    s.hit("beta");
    let state = s.state();
    assert_eq!(state.question, None);
    assert_eq!(state.decisions, "Questions");
    assert_eq!(state.repo.as_deref(), Some("beta"));
    let mut line = serde_json::to_value(state).expect("serialize state");
    assert!(line.get("decision_repo").is_none());
    line["decision_repo"] = "alpha".into();
    let old: docket_wire::WindowState = serde_json::from_value(line).expect("read old state");
    assert_eq!(old.repo.as_deref(), Some("beta"));
    s.shell.update(&mut s.app, |shell, _| {
        assert!(matches!(
            shell
                .request(Request::Send(Action::Answer(id.clone(), Response::Accept)))
                .0,
            Reply::Error(_)
        ));
    });
    assert_eq!(store.show(&id).expect("unchanged").history.len(), 0);
    s.hit("alpha");
    assert_eq!(s.state().decisions, "Evidence");
    assert_eq!(s.state().question, Some(id));
}
#[test]
fn repo_switch_restores_question_draft_and_finder() {
    use gpui::EntityInputHandler;
    let mut s = Session::open();
    let (_, id) = s.ask(None);
    s.draw();
    s.open_fixture_question();
    let editor = s
        .shell
        .update(&mut s.app, |shell, _| shell.inbox.editors[&id].clone());
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.update(cx, |input, cx| {
                input.replace_text_in_range(None, "unfinished", w, cx);
            });
        })
        .expect("type answer");
    s.hit("List");
    s.hit("beta");
    assert_eq!(s.state().question, None);
    s.hit("List");
    s.hit("Pull requests");
    s.hit("alpha");
    assert_eq!(s.state().tickets, "List");
    assert_eq!(s.state().decisions, "Questions");
    assert_eq!(s.state().question, Some(id.clone()));
    s.shell.update(&mut s.app, |shell, cx| {
        assert_eq!(shell.inbox.editors[&id].read(cx).text, "unfinished");
    });
    s.hit("beta");
    assert_eq!(s.state().tickets, "List");
    assert_eq!(s.state().decisions, "Pulls");
}
fn assert_approved(store: &docket_core::question::Questions, url: &str, head: &str) {
    use docket_core::pull::receipt::{Store, Verdict};
    let receipts = Store::local(url, store.root(), false).unwrap();
    assert_eq!(receipts.check(head), Verdict::OwnerApproved);
    assert!(
        !store
            .list()
            .unwrap()
            .iter()
            .any(|q| q.approves(url, head, false))
    );
}

const ALPHA_PULL: &str = "https://github.com/demo/alpha/pull/7";

#[test]
fn repo_switch_approves_only_destination_and_restores_scrolled_pull() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::sized(1198., 689.).on_list();
    let long = SAMPLE.replace(
        r#""body":"""#,
        &format!(r#""body":"{}""#, "Paragraph.\\n\\n".repeat(50)),
    );
    // Some shells expand JSON backslash escapes in echo's arguments.
    stub(
        s.dir.path(),
        &format!(
            "case $PWD in */beta) printf '%s' '{}' ;; *) printf '%s' '{long}' ;; esac",
            SAMPLE.replace("alpha", "beta")
        ),
    );
    s.hit("Pull requests");
    s.draw();
    // The row centre can now land on a disabled action.
    s.hit("pull title slot");
    assert_eq!(s.state().screen, "PullReading");
    fs::File::create_new(s.dir.path().join("beta/docket.toml"))
        .expect("config")
        .write_all(b"prefix='test'\n")
        .expect("write");
    s.shell.update(&mut s.app, |shell, _| {
        shell.scroll.pull_card.set_offset(point(px(0.), px(-60.)));
    });
    s.draw();
    let beta = SAMPLE.replace("alpha", "beta");
    stub(s.dir.path(), &format!("echo '{beta}'"));
    s.hit("beta");
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    s.shell
        .update(&mut s.app, |shell, _| assert!(shell.desk.pull.is_none()));
    s.hit("List");
    s.hit("Pull requests");
    s.hit("Approve");
    s.draw();
    let store = docket_core::question::Questions::open(&s.dir.path().join("beta")).expect("beta");
    assert_approved(&store, "https://github.com/demo/beta/pull/7", HEAD);
    assert_eq!(s.state().pulls_by_repo[&s.dir.path().join("alpha")], 1);
    stub(s.dir.path(), &format!("printf '%s' '{long}'"));
    s.hit("alpha");
    s.draw();
    assert_eq!(s.state().decisions, "PullReading");
    s.shell.update(&mut s.app, |shell, _| {
        assert_eq!(
            shell.desk.pull.as_deref(),
            Some("https://github.com/demo/alpha/pull/7")
        );
        assert_eq!(shell.scroll.pull_card.offset().y, px(-60.));
    });
}
#[test]
fn pull_card_survives_ticket_and_question_navigation() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let (_, id) = s.ask(None);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.draw();
    s.open_fixture_question();
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s.draw();
    s.hit("pull row");
    s.hit("List");
    assert_eq!(s.state().decisions, "PullReading");
    s.reveal("Questions", "‹");
    s.hit("Questions");
    assert_eq!(s.state().question, Some(id));
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    assert_eq!(s.state().screen, "PullReading");
    assert_eq!(s.state().tickets, "List");
    s.hit("Approve");
}
#[test]
fn repo_pull_count_reaches_approval_in_two_clicks_even_from_hidden_decisions() {
    use crate::pulls::tests::{SAMPLE, stub};
    for width in [760., 1198.] {
        let mut s = Session::sized(width, 689.).on_list();
        let (store, _) = s.ask(None);
        stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
        s.shell.update(&mut s.app, Shell::start_pulls);
        s.draw();
        s.draw();
        if width >= 860. {
            let height = s.bounds("Hide decisions").size.height;
            s.hit("Hide decisions");
            assert_eq!(s.bounds("Show decisions").size.height, height);
        }
        s.hit("needs you alpha");
        s.hit("Approve");
        assert_approved(&store, ALPHA_PULL, HEAD);
    }
}
#[test]
fn pull_list_and_card_scroll_survive_switching_decision_tabs() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::sized(1198., 490.).on_list();
    let sample = SAMPLE.replace(
        r#""body":"""#,
        &format!(r#""body":"{}""#, "Long paragraph.\\n\\n".repeat(30)),
    );
    let rows = (1..=5)
        .map(|n| {
            sample
                .trim_matches(['[', ']'])
                .replace("\"number\":7", &format!("\"number\":{n}"))
                .replace("pull/7", &format!("pull/{n}"))
        })
        .collect::<Vec<_>>()
        .join(",");
    stub(s.dir.path(), &format!("printf '%s' '[{rows}]'"));
    s.hit("Pull requests");
    s.draw();
    s.shell.update(&mut s.app, |shell, _| {
        shell.scroll.pulls.set_offset(point(px(0.), px(-50.)));
    });
    s.draw();
    s.hit("Questions");
    s.hit("Pull requests");
    s.shell.update(&mut s.app, |shell, _| {
        assert_eq!(shell.scroll.pulls.offset().y, px(-50.));
        shell.request(Request::Send(docket_wire::Action::Select(
            "https://github.com/demo/alpha/pull/1".into(),
        )));
    });
    s.draw();
    s.shell.update(&mut s.app, |shell, _| {
        shell.scroll.pull_card.set_offset(point(px(0.), px(-60.)));
    });
    s.draw();
    s.hit("Questions");
    s.hit("Pull requests");
    s.open_fixture_ticket("test-1.1");
    assert_eq!(s.state().close_to.as_deref(), Some("PullReading"));
    s.hit("Close");
    s.shell.update(&mut s.app, |shell, _| {
        assert_eq!(shell.scroll.pull_card.offset().y, px(-60.));
    });
    s.hit("Close");
    s.shell.update(&mut s.app, |shell, _| {
        assert_eq!(shell.scroll.pulls.offset().y, px(-50.));
    });
}
#[test]
fn narrow_toggle_remembers_pulls() {
    let mut s = Session::sized(750., 610.).on_list();
    s.hit("Decisions");
    s.hit("Pull requests");
    s.hit("Tickets");
    assert_eq!(s.state().screen, "List");
    s.hit("Decisions");
    assert_eq!(s.state().screen, "Pulls");
}
#[test]
fn narrow_remembers_ticket() {
    use docket_wire::Action;
    let mut s = Session::sized(859., 600.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.request(Request::Send(Action::List));
        shell.request(Request::Send(Action::Questions));
        let state = serde_json::to_value(shell.state()).expect("state");
        assert_eq!(state["layout"], "NarrowDecisions");
        assert_eq!(state["tickets"], "List");
    });
}
mod step_results;
mod wake;
pub(crate) use wake::isolated_case as isolated_herdr_case;

#[test]
fn ticket_reader_preserves_each_finder_and_needs_you_opens_questions() {
    let mut s = Session::sized(1198., 689.);
    drop(s.ask(None));
    for finder in ["Graph", "List", "Board"] {
        s.hit(finder);
        let before = s.state().tickets;
        s.open_fixture_ticket("test-1.1");
        assert_eq!(s.state().ticket_selection.as_deref(), Some("test-1.1"));
        s.hit("Close");
        assert_eq!(s.state().tickets, before);
        if finder == "Board" {
            s.click_target("Open Review desk");
            s.hit("Questions");
        } else {
            s.hit("needs you alpha");
        }
        assert_eq!(s.state().screen, "Questions");
    }
}

#[test]
fn foreign_blocker_opens_from_the_ticket_reader() {
    for width in [658., 1198.] {
        let dir = tempfile::tempdir().expect("fixture");
        let mut model = Model::default();
        for (name, id, blockers) in [("alpha", "aa-1", "[\"bb-1\"]"), ("beta", "bb-1", "[]")] {
            let root = dir.path().join(name);
            fs::create_dir_all(root.join("tickets")).expect("tickets");
            assert!(
                std::process::Command::new("git")
                    .args(["init", "-q"])
                    .current_dir(&root)
                    .status()
                    .expect("git")
                    .success()
            );
            let text = include_str!("../../docket-core/tests/fixtures/canonical.ticket")
                .replace("test-1", id)
                .replace("Read me", &format!("Work in {name}"))
                .replace("blocked_by: []", &format!("blocked_by: {blockers}"));
            fs::File::create_new(root.join(format!("tickets/{id}.md")))
                .expect("fixture")
                .write_all(text.as_bytes())
                .expect("write");
            model.routing.repos.push(root);
        }
        for root in model.routing.repos.clone() {
            let repo = docket_core::Repository::load_with(&root, Some(&model.routing.repos))
                .expect("load");
            if let Some(ticket) = repo.get("aa-1") {
                assert_eq!(
                    ticket.foreign_blockers["bb-1"].title.as_deref(),
                    Some("Work in beta")
                );
            }
            model.add_repo(repo);
        }
        let mut shell = Shell::empty(Some(Journal(dir.path().to_owned())));
        shell.model = Some(model);
        let mut s = Session::with_shell(shell, dir, width, 689.);
        s.click_target("List");
        s.hit("aa-1");
        assert_eq!(s.state().ticket_selection.as_deref(), Some("aa-1"));
        s.hit("Waiting on bb-1");
        assert_eq!(s.state().repo.as_deref(), Some("beta"));
        assert_eq!(s.state().ticket_selection.as_deref(), Some("bb-1"));
        s.bounds("Reader status Backlog");
    }
}

#[test]
fn journal_failures_do_not_stop_ticket_selection() {
    use docket_wire::{Action, Reply};
    use std::os::unix::fs::PermissionsExt;

    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("log");
    shell.request(Request::Send(Action::List));
    shell.journal = Some(Journal(root.clone()));
    let select = |shell: &mut Shell, id: &str| {
        let (reply, _) = shell.request(Request::Send(Action::Select(id.into())));
        let Reply::State(state) = reply else {
            panic!("selection failed: {reply:?}");
        };
        assert_eq!(state.ticket_selection.as_deref(), Some(id));
    };
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o500)).unwrap();
    select(&mut shell, "test-1.1");
    assert!(!root.join("events.lock").exists());
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    fs::remove_dir(&root).unwrap();
    select(&mut shell, "test-1");
    assert!(!root.exists());
    fs::create_dir(&root).unwrap();
    let full = root.join("simulate-full-disk");
    fs::File::create_new(&full).unwrap();
    select(&mut shell, "test-1.1");
    assert_eq!(root.join("events.jsonl").metadata().unwrap().len(), 0);
    fs::remove_file(full).unwrap();
    select(&mut shell, "test-1");
    let (reply, body) = shell.request(Request::Events {
        since: 0,
        cursor: None,
    });
    assert!(matches!(reply, Reply::Events(_)));
    assert_ne!(body, b"");
}

struct Session {
    app: HeadlessAppContext,
    handle: WindowHandle<Shell>,
    shell: Entity<Shell>,
    dir: tempfile::TempDir,
}
mod approved_work;
mod card_titles;
mod chat;
mod choose_project;
mod footer_scope;
mod idle_reads;
mod ledger;
mod list_sign;
mod new_decisions;
mod pull_buttons;
mod reader_empty;
mod reader_park;
mod requests;
mod results;
mod scroll_padding;
mod sidebar;
mod stale_focus;
mod stalled_asks;
mod stalled_display;
mod unreadable_records;
mod work_branch;
mod zero_waiting;

const COMPLETE: &str = include_str!("../../docket-core/tests/fixtures/complete.ticket");

fn decision_route(label: &str) -> Option<(&'static str, &'static str, Option<&'static str>)> {
    match label {
        "Questions" => Some(("Open", "Questions", Some("Review questions"))),
        "Your steps" => Some(("Open", "Your steps", Some("Review steps"))),
        "Pull requests" => Some(("Open", "Pull requests", Some("Review pull requests"))),
        "Answered" => Some(("Done", "Questions", Some("Browse question history"))),
        "Inbox" => Some(("Open", "To read", None)),
        _ => None,
    }
}

fn schedule_card(root: &std::path::Path, id: &str) -> docket_core::column::Move {
    use docket_core::column::{Actor, Change, Event, Run};
    // First load performs the one-time migration; owner moves follow it.
    let repo = docket_core::Repository::load(root).expect("load fixture before moving cards");
    let expected = repo.get(id).expect("fixture card").column_move();
    docket_core::Repository::move_column(
        root,
        id,
        expected,
        Change {
            actor: Actor::Owner,
            cause: Event::Schedule,
            run: Run::Idle,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    )
    .unwrap_or_else(|error| panic!("schedule {id}: {error}"))
}

fn start_card(root: &std::path::Path, id: &str) {
    use docket_core::column::{Actor, Change, Event, Run};
    let ready = schedule_card(root, id);
    docket_core::Repository::move_column(
        root,
        id,
        Some(&ready),
        Change {
            actor: Actor::Coordinator,
            cause: Event::PickUp,
            run: Run::Running,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    )
    .unwrap_or_else(|error| panic!("start {id}: {error}"));
}

fn block_card(root: &std::path::Path, id: &str, reason: &str, target: &str) {
    use docket_core::column::{Actor, Change, Event, Run};
    let scheduled = schedule_card(root, id);
    docket_core::Repository::move_wait_column(
        root,
        id,
        &scheduled,
        Change {
            actor: Actor::Coordinator,
            cause: Event::Wait,
            run: Run::Idle,
            public_reason: Some(reason),
            at: jiff::Timestamp::now(),
        },
        target,
    )
    .unwrap_or_else(|error| panic!("wait for {target} on {id}: {error}"));
}

fn proposed_task(
    repo: &docket_core::Repository,
    title: String,
    parent: Option<String>,
) -> std::io::Result<docket_core::Ticket> {
    let mut task = repo.new_task(title, parent)?;
    task.body = docket_core::parse(COMPLETE)
        .map_err(std::io::Error::other)?
        .body;
    Ok(task)
}

impl Session {
    fn open() -> Self {
        Self::sized(1210., 720.)
    }
    fn on_list(mut self) -> Self {
        self.hit("List");
        self
    }
    fn assert_primary(&mut self, text: &str) {
        let primary = self.app.update(|cx| docket_platform::primary_text(cx));
        assert_eq!(
            primary.as_deref(),
            cfg!(target_os = "linux").then_some(text)
        );
    }

    fn sized(width: f32, height: f32) -> Self {
        let (shell, dir) = Self::fixture_shell();
        Self::with_shell(shell, dir, width, height)
    }
    fn fixture_shell() -> (Shell, tempfile::TempDir) {
        // Match the physical roots returned by Git and evidence routing.
        let dir = tempfile::tempdir_in(std::env::temp_dir().canonicalize().expect("temp root"))
            .expect("state");
        let mut shell = Shell::empty(Some(Journal(dir.path().to_owned())));
        shell.pulls.path = Some(dir.path().into());
        let mut model = Model::default();
        for name in ["alpha", "beta"] {
            let repo = dir.path().join(name);
            let tickets = repo.join("tickets");
            fs::create_dir_all(&tickets).expect("tickets");
            let template = COMPLETE;
            for (id, text) in [
                ("test-1", template.replace("type: task", "type: epic")),
                (
                    "test-1.1",
                    template
                        .replace("test-1", "test-1.1")
                        .replace("parent: null", "parent: test-1"),
                ),
            ] {
                fs::File::create_new(tickets.join(format!("{id}.md")))
                    .expect("fixture")
                    .write_all(text.as_bytes())
                    .expect("write");
            }
            let docs = repo.join("builds/test-1.1");
            fs::create_dir_all(&docs).expect("docs");
            fs::File::create_new(docs.join("brief.md"))
                .expect("brief")
                .write_all(b"# Brief")
                .expect("write");
            let url = format!("git@github.com:demo/{name}.git");
            for args in [vec!["init", "-q"], vec!["remote", "add", "origin", &url]] {
                assert!(
                    std::process::Command::new("git")
                        .args(args)
                        .current_dir(&repo)
                        .status()
                        .expect("git")
                        .success()
                );
            }
            kit::cache_origin(&repo);
            model.add_repo(docket_core::Repository::load(&repo).expect("load"));
        }
        shell.model = Some(model);
        (shell, dir)
    }
    fn save_offscreen_fixture(&mut self, dir: impl AsRef<std::path::Path>, name: &str) {
        let path = dir.as_ref().join(format!("offscreen-fixture-{name}.png"));
        let png = self.shell.update(&mut self.app, |shell, _| {
            let (reply, bytes) = shell.request(Request::Shot);
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        docket_platform::save_capture(&path, &png).expect("write new offscreen fixture");
    }
    fn with_shell(shell: Shell, dir: tempfile::TempDir, width: f32, height: f32) -> Self {
        let app = HeadlessAppContext::new(docket_platform::headless_text_system());
        Self::with_app(app, shell, dir, width, height)
    }
    fn with_app(
        mut app: HeadlessAppContext,
        shell: Shell,
        dir: tempfile::TempDir,
        width: f32,
        height: f32,
    ) -> Self {
        // Replay Linux input and measure the same tabs and project badges on every host.
        app.update(|cx| {
            cx.set_global(docket_platform::KeyMap::Control);
            crate::theme::pin_input_font(cx);
        });
        let shell = app.new(|_| shell);
        app.update(Shell::bind_shortcuts);
        let handle = app
            .open_window(size(px(width), px(height)), |_, _| shell.clone())
            .expect("window");
        let mut test = Self {
            app,
            handle,
            shell,
            dir,
        };
        test.draw();
        test
    }
    fn bounds(&mut self, label: &str) -> gpui::Bounds<gpui::Pixels> {
        self.app.update(|cx| bounds(cx, label))
    }
    fn visible(&mut self, label: &str) -> bool {
        self.app
            .update(|cx| cx.global::<Targets>().0.contains_key(label))
    }
    /// A project left off the top bar opens from the `more` chip: its picker lists the
    /// project, ahead of All projects when it waits on the owner, and choosing it opens it.
    fn opens_from_more(&mut self, more: &str, name: &str, waits: bool) {
        assert!(
            !self.visible(&format!("repo frame {name}")),
            "{name} is on the bar"
        );
        self.hit(more);
        self.draw();
        let row = self.bounds(&format!("Choose {name}"));
        let mark = self.bounds(&format!(
            "project mark {name} {}",
            crate::theme::Theme::monogram(name)
        ));
        assert!(row.contains(&mark.center()), "{name}: mark outside its row");
        let all = self.bounds("Choose All projects");
        assert_eq!(row.top() < all.top(), waits, "{name}: order under {more}");
        self.hit(&format!("Choose {name}"));
        self.draw();
        assert_eq!(self.state().repo.as_deref(), Some(name));
        assert!(!self.state().all_projects);
    }
    fn reveal(&mut self, label: &str, edge: &str) {
        if !self.visible(label)
            && decision_route(label).is_some()
            && (self.visible("Review desk") || self.visible("Open Review desk"))
        {
            // `hit` opens the local Review desk and selects the queue.
            return;
        }
        for _ in 0..4 {
            if self.visible(label) {
                return;
            }
            self.hit(edge);
        }
        assert!(self.visible(label));
    }
    fn copy_number(&mut self, id: &str) {
        let epic = format!("Epic name {id}");
        if self.visible(&epic) {
            let position = self.bounds(&epic).center();
            self.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
                position,
                ..Default::default()
            }));
            self.draw();
        }
        let label = format!("Copy number {id}");
        let position = self.bounds(&label).center();
        self.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        self.draw();
        self.hit(&label);
        self.draw();
        assert_eq!(self.clipboard().as_deref(), Some(id), "{position:?}");
        assert!(self.visible(&format!("Copied {id}")));
    }
    fn open_fixture_ticket(&mut self, id: &str) {
        let reply = self.shell.update(&mut self.app, |shell, _| {
            shell
                .request(Request::Send(docket_wire::Action::Select(id.into())))
                .0
        });
        assert!(
            matches!(reply, docket_wire::Reply::State(_)),
            "{id}: {reply:?}"
        );
        self.draw();
    }
    fn open_fixture_question(&mut self) {
        let reply = self.shell.update(&mut self.app, |shell, _| {
            let id = shell
                .questions()
                .iter()
                .find(|q| {
                    q.header.ticket.as_deref() == Some("test-1.1") && crate::questions::waiting(q)
                })
                .expect("fixture question")
                .header
                .id
                .clone();
            shell
                .request(Request::Send(docket_wire::Action::Question(id)))
                .0
        });
        assert!(matches!(reply, docket_wire::Reply::State(_)), "{reply:?}");
        self.draw();
    }
    fn filter_fixture_graph(&mut self, label: &str) {
        let reply = self.shell.update(&mut self.app, |shell, _| {
            shell
                .request(Request::Send(docket_wire::Action::EpicMap(Some(
                    label.into(),
                ))))
                .0
        });
        assert!(matches!(reply, docket_wire::Reply::State(_)), "{reply:?}");
        self.draw();
    }
    fn row_action(&mut self, id: &str, label: &str) {
        self.hit(&format!("More actions for {id}"));
        self.hit(&format!("{label} {id}"));
    }
    fn show_project_sidebar(&mut self) {
        if self.visible("Open project sidebar") && !self.visible("Project sidebar") {
            self.click_target("Open project sidebar");
        }
    }
    fn open_project_picker(&mut self) {
        self.show_project_sidebar();
        self.click_target("Project picker");
    }
    fn open_global_review_desk(&mut self) {
        self.show_project_sidebar();
        self.click_target("Open Review desk");
    }
    fn hit_project_target(&mut self, label: &str) -> bool {
        if label == "Project picker" {
            self.open_project_picker();
            return true;
        }
        if label == "All projects" && self.visible("Choose All projects") {
            self.click_target("Choose All projects");
            return true;
        }
        let sidebar = self.visible("Project sidebar") || self.visible("Open project sidebar");
        let sidebar_all = sidebar && matches!(label, "All projects" | "All projects tab");
        if !sidebar_all && self.visible(label) || !sidebar && !self.visible("Project picker") {
            return false;
        }
        if let Some(name) = label.strip_prefix("needs you ") {
            self.open_project_picker();
            self.click_project_badge(name);
            return true;
        }
        let badge = label.rsplit_once(" badge ");
        let name = badge.map_or(label, |(name, _)| name);
        let target = match label {
            "Projects" => None,
            "All projects" | "All projects tab" => Some("Choose All projects".into()),
            _ if self.shell.read_with(&self.app, |shell, _| {
                shell.model.as_ref().is_some_and(|model| {
                    model
                        .repos
                        .iter()
                        .any(|row| crate::model::name(&row.root) == name)
                })
            }) =>
            {
                Some(if badge.is_some() {
                    label.into()
                } else {
                    format!("Choose {name}")
                })
            }
            _ => return false,
        };
        self.open_project_picker();
        if let Some(target) = target {
            self.click_target(&target);
        }
        true
    }

    fn hit(&mut self, label: &str) {
        if label == "Home" && !self.visible(label) && self.visible("Board") {
            self.click_target("Board");
            return;
        }
        if self.hit_project_target(label) {
            return;
        }
        if label == "Decisions" && self.visible(label) {
            self.click_target(label);
            return;
        }
        // These routes refer to the current project's pane, not the shared
        // Needs you button (which switches to All projects).
        if (matches!(label, "Needs you" | "Decisions") || decision_route(label).is_some())
            && !self.visible("Review desk")
            && (self.visible("Open Review desk") || self.visible("Open project sidebar"))
        {
            let reply = self.shell.update(&mut self.app, |shell, _| {
                shell
                    .request(Request::Send(docket_wire::Action::Decisions))
                    .0
            });
            assert!(matches!(reply, docket_wire::Reply::State(_)), "{reply:?}");
            self.draw();
            if matches!(label, "Needs you" | "Decisions") {
                return;
            }
        }
        if self.visible("Review desk") {
            match label {
                "Needs you" => {
                    self.choose_desk_queue("All decisions");
                    return;
                }
                "Back to list" if self.visible("desk queue tab") => {
                    self.click_target("desk queue tab");
                    return;
                }
                "Done" if !self.visible("Done") => {
                    self.click_target("History");
                    self.click_target("Other decisions");
                    return;
                }
                "Needs you filter Done" => {
                    self.click_target("History");
                    self.click_target("Other decisions");
                    return;
                }
                "Open" if self.visible("Open decisions") => {
                    self.click_target("Open decisions");
                    return;
                }
                "Saved" | "Dismissed" if !self.visible(label) => {
                    self.click_target("History");
                    self.click_target(label);
                    return;
                }
                "All kinds" => {
                    self.click_target("Switch queue");
                    self.click_target("desk queue All decisions");
                    return;
                }
                "By age" if !self.visible(label) && self.visible("Queue order") => {
                    self.click_target("Queue order");
                    self.click_target(label);
                    return;
                }
                _ => {}
            }
            if let Some((_, kind, action)) = decision_route(label) {
                if label == "Answered" {
                    self.click_target("History");
                } else {
                    self.choose_desk_queue(kind);
                    if let Some(action) = action {
                        self.click_target(action);
                    }
                }
                return;
            }
        }
        // A remote or watched queue can still have a whole-tab edge.
        if label == "Pull requests" && !self.visible(label) && self.visible("›") {
            self.reveal(label, "›");
        }
        // A project row's tools show on the hovered row, so reach for them the way a hand does.
        if !self.visible(label)
            && let Some(name) = row_tool_owner(label)
        {
            self.hover_row(name);
        }
        self.click_target(label);
    }
    /// Park the mouse over a menu row and draw, so the row shows its tools.
    fn hover_row(&mut self, name: &str) {
        let p = self.bounds(&format!("Choose {name}")).center();
        self.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: p,
            ..Default::default()
        }));
        self.draw();
    }
    fn click_project_badge(&mut self, name: &str) {
        let prefix = format!("{name} badge ");
        let label = self.app.update(|cx| {
            cx.global::<Targets>()
                .0
                .keys()
                .find(|label| label.starts_with(&prefix))
                .cloned()
        });
        self.click_target(
            &label.unwrap_or_else(|| panic!("No Needs you badge for {name} in the project picker")),
        );
    }
    fn choose_desk_queue(&mut self, label: &str) {
        if !self.visible("Switch queue") {
            self.click_target("Open");
        }
        self.click_target("Switch queue");
        self.click_target(&format!("desk queue {label}"));
    }
    fn assert_desk_count(&mut self, count: usize) {
        self.click_target("Switch queue");
        let label = format!("All decisions · {count}");
        assert!(
            self.visible(&label) || self.visible(&format!("{label} known")),
            "expected {label}"
        );
        self.list_key("escape");
    }
    fn click_target(&mut self, label: &str) {
        let p = self.bounds(label).center();
        self.click(p.x.into(), p.y.into());
    }
    fn draw(&mut self) {
        self.app.update(|cx| cx.set_global(Targets::default()));
        self.app
            .update_window(self.handle.into(), |_, window, cx| {
                window.draw(cx).clear(cx);
            })
            .expect("draw");
        self.app.run_until_parked();
    }
    // Complete a page only if the scroll reaches the root tracker.
    fn swipe(&mut self, direction: gpui::NavigationDirection) {
        self.app.update(|cx| cx.set_global(Page(direction)));
        let left = if self.visible("Ticket header") {
            u32::from(self.bounds("Ticket header").left())
        } else {
            0
        };
        let position = point(gpui::Pixels::from(left.saturating_add(210)), px(350.));
        self.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        self.dispatch(PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(-400.), px(0.))),
            touch_phase: gpui::TouchPhase::Started,
            ..Default::default()
        }));
        self.draw();
    }
    fn dispatch(&mut self, event: PlatformInput) {
        self.app
            .update_window(self.handle.into(), |_, window, cx| {
                window.dispatch_event(event, cx);
            })
            .expect("event");
        self.app.run_until_parked();
    }
    fn press(&mut self, x: f32, y: f32) {
        let position = point(px(x), px(y));
        self.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        self.dispatch(PlatformInput::MouseDown(MouseDownEvent {
            position,
            click_count: 1,
            ..Default::default()
        }));
    }
    fn release(&mut self, x: f32, y: f32) {
        self.dispatch(PlatformInput::MouseUp(MouseUpEvent {
            position: point(px(x), px(y)),
            click_count: 1,
            ..Default::default()
        }));
        self.draw();
    }
    fn click(&mut self, x: f32, y: f32) {
        self.press(x, y);
        self.release(x, y);
    }
    fn graph(&mut self) {
        self.hit("Graph");
        self.draw();
        assert_eq!(self.state().screen, "Graph");
    }
    fn state(&mut self) -> docket_wire::WindowState {
        self.shell.update(&mut self.app, |s, _| s.state())
    }
    fn wheel_graph_at(&mut self, inset: u32) {
        let x = u32::from(self.bounds("Graph surface").left()).saturating_add(inset);
        self.scroll_delta_at(
            f32::from(gpui::Pixels::from(x)),
            ScrollDelta::Lines(point(0., 1.)),
        );
    }
    fn reveal_work_target(&mut self, label: &str) {
        let top = self.bounds("Decision strip").bottom();
        let bottom = self.bounds("footer panel").top();
        for _ in 0..20 {
            let target = self.bounds(label);
            let scroll = if target.top() < top {
                120.
            } else if target.bottom() > bottom {
                -120.
            } else {
                return;
            };
            self.scroll_at(target.center().x.into(), scroll);
            self.draw();
        }
        panic!("not scrolled into view: {label}");
    }
    fn scroll_at(&mut self, x: f32, delta: f32) {
        self.scroll_delta_at(x, ScrollDelta::Pixels(point(px(0.), px(delta))));
    }
    fn scroll_delta_at(&mut self, x: f32, delta: ScrollDelta) {
        let position = point(px(x), px(350.));
        self.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }));
        self.dispatch(PlatformInput::Scroll(ScrollEvent {
            position,
            delta,
            ..Default::default()
        }));
    }
    fn wait(&mut self, ms: u64) {
        self.app.advance_clock(Duration::from_millis(ms));
        self.app.run_until_parked();
    }
    fn ask(
        &mut self,
        asker: Option<docket_core::question::Asker>,
    ) -> (docket_core::question::Questions, String) {
        self.ask_with_evidence(asker, "test-1.1")
    }
    fn ask_with_evidence(
        &mut self,
        asker: Option<docket_core::question::Asker>,
        evidence: &str,
    ) -> (docket_core::question::Questions, String) {
        self.ask_named(asker, evidence, "Ready?", "test-1.1", "Yes")
    }
    fn ask_named(
        &mut self,
        asker: Option<docket_core::question::Asker>,
        evidence: &str,
        title: &str,
        ticket: &str,
        recommendation: &str,
    ) -> (docket_core::question::Questions, String) {
        use docket_core::question::{Draft, Kind, Questions};
        let repo = self.dir.path().join("alpha");
        assert!(
            std::process::Command::new("git")
                .args(["init", "-q"])
                .current_dir(&repo)
                .status()
                .expect("git")
                .success()
        );
        let (prefix, _) = ticket.split_once('-').unwrap();
        fs::File::create(repo.join("docket.toml"))
            .expect("config")
            .write_all(format!("prefix='{prefix}'\n").as_bytes())
            .expect("write");
        let store = Questions::open(&repo).expect("open");
        let question = store
            .create(Draft {
                ticket: Some(ticket.into()),
                pull: None,
                kind: Kind::Confirm,
                title: title.into(),
                ask: "Publish?".into(),
                recommendation: Some(recommendation.into()),
                options: Vec::new(),
                evidence: vec![evidence.into()],
                asked_by: asker,
            })
            .expect("create");
        let id = question.header.id.clone();
        self.shell.update(&mut self.app, |shell, cx| {
            let model = shell.model.as_mut().expect("model");
            model.roots.insert(repo.clone(), repo.clone());
            model.questions.entry(repo).or_default().push(question);
            cx.notify();
        });
        self.draw();
        (store, id)
    }
    fn records(&mut self) -> Vec<Record> {
        let (_, body) = self.shell.update(&mut self.app, |s, _| {
            s.request(Request::Events {
                since: 0,
                cursor: None,
            })
        });
        std::str::from_utf8(&body)
            .expect("text")
            .lines()
            .map(|l| serde_json::from_str(l).expect("event"))
            .collect()
    }
}

#[test]
fn evidence_opens_in_place_without_replacing_the_question() {
    use docket_wire::Action;
    let mut session = Session::open();
    let (_, id) = session.ask(None);
    let root = session.dir.path().join("alpha");
    fs::File::create_new(root.join("index.html")).expect("html");
    session.shell.update(&mut session.app, |s, _| {
        let q = s
            .model
            .as_mut()
            .expect("model")
            .questions
            .get_mut(&root)
            .expect("questions")
            .first_mut()
            .expect("question");
        q.evidence = vec!["index.html".into(), "a.png".into(), "b.png".into()];
        s.request(Request::Send(Action::Questions));
        s.request(Request::Send(Action::Evidence(id.clone(), 0)));
    });
    assert_eq!(session.state().screen, "Questions");
    assert_eq!(
        session.state().recorded_open.as_deref(),
        root.join("index.html").to_str()
    );
    for file in ["a.png", "b.png"] {
        image::RgbaImage::new(16, 12)
            .save(root.join(file))
            .expect("image");
    }
    let send = |session: &mut Session, action| {
        session.shell.update(&mut session.app, |s, cx| {
            let reply = s.request(Request::Send(action)).0;
            cx.notify();
            reply
        })
    };
    send(&mut session, Action::Evidence(id.clone(), 1));
    session.draw();
    assert_eq!(session.state().viewer.as_deref(), Some("a.png"));
    session.hit("Next");
    assert_eq!(session.state().viewer.as_deref(), Some("b.png"));
    send(&mut session, Action::ViewerPrevious);
    assert_eq!(session.state().viewer.as_deref(), Some("a.png"));
    send(&mut session, Action::ViewerNext);
    assert_eq!(session.state().viewer.as_deref(), Some("b.png"));
    session.draw();
    session.hit("Open in image viewer");
    assert_eq!(
        session.state().recorded_open.as_deref(),
        root.join("b.png").to_str()
    );
    session.scroll_at(825., 12.);
    session.draw();
    session.click(680., 350.);
    assert!(session.state().viewer.is_some(), "zoom fills the letterbox");
    session.dispatch(PlatformInput::KeyDown(gpui::KeyDownEvent {
        keystroke: gpui::Keystroke {
            key: "escape".into(),
            key_char: None,
            modifiers: gpui::Modifiers::default(),
        },
        is_held: false,
        prefer_character_input: false,
    }));
    assert!(session.state().viewer.is_none());
    send(&mut session, Action::Evidence(id.clone(), 2));
    session.draw();
    let image = session.bounds("viewer zoom 1");
    session.click(image.center().x.into(), (image.top() + px(10.)).into());
    assert!(session.state().viewer.is_none(), "outside the fitted image");
    send(&mut session, Action::Evidence(id, 2));
    send(&mut session, Action::ViewerClose);
    assert!(session.state().viewer.is_none());
}

#[test]
fn ask_path_and_relative_markdown_link_open_html() {
    use docket_wire::Action;
    let mut session = Session::open();
    let (_, id) = session.ask(None);
    let root = session.dir.path().join("alpha");
    let docs = root.join("builds/test-1.1");
    let html = docs.join("index.html");
    fs::File::create_new(&html).expect("html");
    fs::File::create_new(docs.join("links.md"))
        .expect("doc")
        .write_all(b"[Browser](index.html)")
        .expect("write");
    session.shell.update(&mut session.app, |s, cx| {
        let q = s
            .model
            .as_mut()
            .expect("model")
            .questions
            .get_mut(&root)
            .expect("questions")
            .first_mut()
            .expect("question");
        q.ask = "See builds/test-1.1/index.html (open it).".into();
        q.evidence = vec!["builds/test-1.1/links.md".into()];
        s.request(Request::Send(Action::Questions));
        cx.notify();
    });
    session.draw();
    let ask = session.bounds("ask text");
    session.click(
        (ask.origin.x + px(65.)).into(),
        (ask.origin.y + px(10.)).into(),
    );
    assert_eq!(
        session.state().recorded_open.as_deref(),
        html.to_str(),
        "ask"
    );
    session.shell.update(&mut session.app, |s, cx| {
        s.evidence.recorded = None;
        s.request(Request::Send(Action::Evidence(id, 0)));
        cx.notify();
    });
    session.draw();
    let preview = session.bounds("preview text");
    session.click(
        (preview.origin.x + px(20.)).into(),
        (preview.origin.y + px(10.)).into(),
    );
    assert_eq!(
        session.state().recorded_open.as_deref(),
        html.to_str(),
        "drawer"
    );
}

#[test]
fn desktop_alerts_summarize_once_and_ignore_local_reopen() {
    use crate::pulls::tests::{SAMPLE, stub};
    use docket_wire::{Action, Reply, Response};
    let mut s = Session::open();
    let (_, id) = s.ask(None);
    let (tx, rx) = std::sync::mpsc::channel();
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.shell.update(&mut s.app, |shell, cx| {
        shell.alerts = crate::alerts::Alerts::new(move |notice| {
            tx.send(notice.body.clone()).expect("record");
            Ok(())
        });
        shell.pulls.path = Some(s.dir.path().into());
        shell.start_pulls(cx);
        shell.check_alerts(cx);
    });
    s.draw();
    assert_eq!(
        rx.try_recv().expect("summary"),
        "1 question, 1 pull request waiting"
    );
    s.shell.update(&mut s.app, |shell, cx| {
        shell.request(Request::Send(Action::Questions));
        for response in [Response::Accept, Response::Reopen] {
            let reply = shell
                .request(Request::Send(Action::Answer(id.clone(), response)))
                .0;
            assert!(matches!(reply, Reply::State(_)));
            shell.check_alerts(cx);
        }
    });
    s.draw();
    assert!(rx.try_recv().is_err());
}

#[test]
fn old_open_pull_asks_again_and_reopening_legacy_question_does_not_repeat_alert() {
    use crate::pulls::tests::{SAMPLE, stub};
    use docket_wire::{Action, Reply, Response};
    let mut s = Session::open();
    let url = "https://github.com/demo/alpha/pull/7";
    let (store, id) = s.ask_with_evidence(None, url);
    let approved = store
        .accept_pull(&store.show(&id).expect("open"), url, HEAD)
        .expect("approve displayed head");
    let (tx, rx) = std::sync::mpsc::channel();
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.shell.update(&mut s.app, |shell, cx| {
        shell
            .model
            .as_mut()
            .expect("model")
            .questions
            .insert(s.dir.path().join("alpha"), vec![approved]);
        shell.request(Request::Send(Action::Questions));
        shell.alerts = crate::alerts::Alerts::new(move |notice| {
            tx.send(notice.body.clone()).expect("record");
            Ok(())
        });
        shell.model.as_mut().expect("model").repos.truncate(1);
        shell.pulls.path = Some(s.dir.path().into());
        shell.start_pulls(cx);
        shell.check_alerts(cx);
    });
    s.draw();
    assert!(rx.try_recv().is_ok());
    assert_eq!(s.state().pulls_by_repo[store.root()], 1);
    s.shell.update(&mut s.app, |shell, cx| {
        let reply = shell
            .request(Request::Send(Action::Answer(id, Response::Reopen)))
            .0;
        assert!(matches!(reply, Reply::State(_)));
        shell.check_alerts(cx);
    });
    s.draw();
    assert_eq!(rx.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty));
}

#[test]
fn unreadable_pulls_only_link_a_resolved_remote() {
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    let config = s.dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&config).expect("config"),
        "repos = [{root:?}]"
    )
    .expect("write");
    fs::rename(root.join("tickets"), root.join("away")).expect("missing tickets");
    for known in [true, false] {
        if !known {
            fs::rename(root.join(".git/config"), root.join(".git/away")).expect("remove remote");
        }
        s.shell.update(&mut s.app, |shell, cx| {
            let model = Model::read(&config);
            let checkout = model.repos.first().expect("checkout");
            assert!(
                checkout
                    .message()
                    .expect("unreadable")
                    .contains("tickets folder is missing")
            );
            let theme = model.theme;
            shell.model = Some(model);
            shell.desk.decision = crate::State::Pulls;
            assert_eq!(shell.outage_heading(theme, cx).is_some(), known);
            shell.desk.decision = crate::State::Questions;
            assert!(shell.outage_heading(theme, cx).is_none());
        });
    }
}

#[test]
fn unreadable_repo_alerts_once_and_recovers_on_reload() {
    let mut s = Session::open();
    s.ask(None);
    let root = s.dir.path().join("alpha");
    let config = s.dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&config).expect("config"),
        "repos = [{root:?}]"
    )
    .expect("write");
    let (tx, rx) = std::sync::mpsc::channel();
    crate::pulls::tests::stub(s.dir.path(), "echo '[]'");
    s.shell.update(&mut s.app, |shell, _| {
        shell.alerts = crate::alerts::Alerts::new(move |notice| {
            tx.send(notice.clone()).expect("record");
            Ok(())
        });
        shell.pulls.path = Some(s.dir.path().into());
    });
    let reload = |s: &mut Session, healthy| {
        s.shell.update(&mut s.app, |shell, cx| {
            assert!(shell.install(Model::read(&config), std::time::Instant::now(), cx));
            assert_eq!(shell.state().repo.as_deref(), Some("alpha"));
            assert_eq!(shell.repo().is_some(), healthy);
        });
        s.draw();
    };
    reload(&mut s, true);
    assert_eq!(rx.try_recv().expect("startup summary").key, "startup");
    let moved = s.dir.path().join("away");
    fs::rename(&root, &moved).expect("move");
    reload(&mut s, false);
    s.shell.update(&mut s.app, |shell, _| {
        let checkout = shell
            .model
            .as_mut()
            .expect("loaded")
            .repos
            .first_mut()
            .expect("alpha");
        if let crate::model::Health::Unreadable { since, .. } = &mut checkout.health {
            *since = "yesterday".into();
        }
    });
    reload(&mut s, false);
    s.shell.update(&mut s.app, |shell, _| {
        let checkout = shell
            .model
            .as_ref()
            .expect("loaded")
            .repos
            .first()
            .expect("alpha");
        assert!(
            checkout
                .message()
                .expect("outage")
                .contains("since yesterday")
        );
    });
    let notice = rx.try_recv().expect("outage");
    assert!(notice.body.contains("configured folder is missing"));
    fs::rename(&moved, &root).expect("restore");
    reload(&mut s, true);
    assert_eq!(rx.try_iter().count(), 0);
}

#[test]
fn desktop_alerts_suppress_only_while_viewing_that_repo_or_disabled() {
    use crate::pulls::tests::stub;
    let mut s = Session::open().on_list();
    s.hit("Questions");
    let (tx, rx) = std::sync::mpsc::channel();
    stub(s.dir.path(), "echo '[]'");
    s.shell.update(&mut s.app, |shell, cx| {
        shell.alerts = crate::alerts::Alerts::new(move |notice| {
            tx.send(notice.body.clone()).expect("record");
            Ok(())
        });
        shell.pulls.path = Some(s.dir.path().into());
        shell.start_pulls(cx);
        shell.check_alerts(cx);
        shell.active = true;
        assert!(shell.questions_visible());
    });
    s.draw();
    for (repo, enabled, count) in [(0, true, 0), (1, false, 0), (1, true, 1)] {
        s.ask(None);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().expect("model").notifications = Some(enabled);
            shell.repo = repo;
            shell.check_alerts(cx);
            shell.check_alerts(cx);
        });
        s.draw();
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec!["Ready?"; count]);
    }
}

#[test]
fn desktop_alerts_report_denial_once_and_stop_sending() {
    let mut s = Session::open();
    let (tx, rx) = std::sync::mpsc::channel();
    s.shell.update(&mut s.app, |shell, cx| {
        shell.alerts = crate::alerts::Alerts::new(move |_| {
            tx.send(()).expect("attempt");
            Err(std::io::ErrorKind::PermissionDenied.into())
        });
        shell.active = false;
        shell.check_alerts(cx);
    });
    s.draw();
    for _ in 0..2 {
        s.ask(None);
        s.shell
            .update(&mut s.app, |shell, cx| shell.check_alerts(cx));
        s.draw();
    }
    assert_eq!(rx.try_iter().count(), 1);
    s.shell.update(&mut s.app, |shell, _| {
        let notices = &shell.model.as_ref().expect("model").notices;
        assert_eq!(
            notices
                .iter()
                .filter(|n| n.contains("notification permission"))
                .count(),
            1
        );
    });
}

#[test]
fn desktop_alerts_follow_badges_once_even_when_delivery_fails() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open().on_list();
    let (tx, rx) = std::sync::mpsc::channel();
    stub(s.dir.path(), "echo '[]'");
    s.shell.update(&mut s.app, |shell, cx| {
        shell.alerts = crate::alerts::Alerts::new(move |notice| {
            tx.send(notice.clone()).expect("record");
            Err(std::io::Error::other("offline"))
        });
        shell.pulls.path = Some(s.dir.path().into());
        Shell::poll_pulls(cx);
        shell.start_pulls(cx);
        shell.check_alerts(cx);
    });
    s.draw();
    assert!(rx.try_recv().is_err());
    s.ask(None);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.check_alerts(cx);
        shell.check_alerts(cx);
    });
    s.draw();
    let question = rx.try_recv().expect("question");
    assert_eq!(question.title, "docket · alpha");
    assert_eq!(question.body, "Ready?");
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.wait(60_000);
    s.wait(60_000);
    let pull = rx.try_recv().expect("pull");
    assert_eq!(pull.body, "#7 Rebuild index");
    assert_ne!(question.key, pull.key);
    assert!(rx.try_recv().is_err());
    s.hit("needs you alpha");
    s.hit("Approve");
    s.draw();
    s.hit("beta");
    let moved = SAMPLE.replace(HEAD, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    stub(s.dir.path(), &format!("echo '{moved}'"));
    s.wait(60_000);
    s.wait(60_000);
    let again = rx.try_recv().expect("changed after approval");
    assert_ne!(again.key, pull.key);
    assert_eq!(again.body, pull.body);
    assert!(rx.try_recv().is_err());
}

#[test]
fn pulls_badges_refresh_on_dashboard_at_start_focus_and_one_minute() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let both = format!(
        "case $PWD in */beta) echo '{}' ;; *) echo '{SAMPLE}' ;; esac",
        SAMPLE.replace("alpha", "beta")
    );
    stub(s.dir.path(), &both);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.pulls.path = Some(s.dir.path().into());
        Shell::poll_pulls(cx);
        shell.start_pulls(cx);
    });
    s.draw();
    let badges = |s: &mut Session| s.state().pulls_by_repo.into_values().collect::<Vec<_>>();
    assert_eq!(badges(&mut s), [1, 1]);
    stub(s.dir.path(), "echo '[]'");
    s.wait(10_000);
    s.shell.update(&mut s.app, Shell::activate_pulls);
    s.app.run_until_parked();
    assert_eq!(badges(&mut s), [0, 0]);
    stub(s.dir.path(), &both);
    s.wait(59_000);
    assert_eq!(badges(&mut s), [0, 0]);
    s.wait(1_000);
    // The selected repo refreshes each minute; the unselected one waits five.
    assert_eq!(badges(&mut s), [1, 0]);
    s.wait(239_000);
    assert_eq!(badges(&mut s), [1, 0]);
    s.wait(1_000);
    assert_eq!(badges(&mut s), [1, 1]);
    assert_eq!(s.state().screen, "Home");
}

#[test]
fn host_link_opens_the_selected_checkout_even_without_rows() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    for (label, body) in [
        ("Pull requests", "exit 1".into()),
        ("Refresh", "echo '[]'".into()),
        ("Refresh", format!("echo '{SAMPLE}'")),
    ] {
        stub(s.dir.path(), &body);
        s.hit(label);
        s.draw();
        s.hit("host pulls");
        assert_eq!(
            s.state().recorded_open.as_deref(),
            Some("https://github.com/demo/alpha/pulls")
        );
        s.shell
            .update(&mut s.app, |shell, _| shell.evidence.recorded = None);
    }
    s.hit("beta");
    s.hit("Pull requests");
    s.hit("host pulls");
    assert_eq!(
        s.state().recorded_open.as_deref(),
        Some("https://github.com/demo/beta/pulls")
    );
}

#[test]
fn pulls_switch_refreshes_only_destination_and_refresh_keeps_last_good() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open().on_list();
    let alpha = s.dir.path().join("alpha");
    let beta = s.dir.path().join("beta");
    let both = format!(
        "case $PWD in */beta) echo '{}' ;; *) echo '{SAMPLE}' ;; esac",
        SAMPLE.replace("alpha", "beta")
    );
    stub(s.dir.path(), &both);
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.hit("beta");
    s.hit("List");
    s.hit("Pull requests");
    s.hit("alpha");
    assert_eq!(s.state().pulls[&beta], [7]);
    stub(s.dir.path(), "echo '[]'");
    s.hit("beta");
    assert_eq!(s.state().pulls.get(&beta), Some(&Vec::new()));
    assert_eq!(s.state().pulls[&alpha], [7]);
    stub(s.dir.path(), &both);
    s.hit("Pull requests");
    s.hit("Refresh");
    assert_eq!(s.state().pulls[&beta], [7]);
    stub(s.dir.path(), "exit 1");
    s.hit("Refresh");
    assert_eq!(s.state().pulls[&beta], [7]);
}

#[test]
fn approval_failure_names_the_checkout_problem_and_can_retry() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::sized(1158., 689.);
    let (store, _) = s.ask(None);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    let config = s.dir.path().join("alpha/.git/config");
    let original = fs::read_to_string(&config).expect("git config");
    writeln!(
        fs::File::create(&config).expect("config"),
        "{original}\n[core]\n bare = true"
    )
    .expect("bare fixture");
    s.hit("Approve");
    s.draw();
    let failure = s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.failure("https://github.com/demo/alpha/pull/7")
    });
    assert_eq!(
        failure.as_deref(),
        Some("Approval not saved. Not a usable Git checkout: Git reports it as bare. Try again.")
    );
    assert_eq!(store.list().expect("no approval").len(), 1);
    fs::File::create(&config)
        .expect("config")
        .write_all(original.as_bytes())
        .expect("restore");
    s.hit("Approve");
    assert_approved(&store, ALPHA_PULL, HEAD);
}

#[test]
fn pulls_approve_across_painted_button_logs_once_and_refetches() {
    use crate::pulls::tests::{SAMPLE, stub};
    for spot in [0, 1, 2] {
        let mut s = Session::sized(1158., 689.);
        let (store, _) = s.ask(None);
        stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
        s.shell.update(&mut s.app, |shell, _| {
            shell.pulls.path = Some(s.dir.path().into());
        });
        s.hit("Pull requests");
        s.draw();
        let rect = s.bounds("Approve").inset(px(4.));
        let p = match spot {
            0 => rect.origin,
            1 => rect.center(),
            _ => rect.bottom_right(),
        };
        let (x, y) = (p.x.into(), p.y.into());
        s.press(x, y);
        // Complete a failed background refresh between mouse down and up.
        stub(s.dir.path(), "exit 1");
        s.wait(10_000);
        s.shell.update(&mut s.app, Shell::activate_pulls);
        s.app.run_until_parked();
        s.draw();
        stub(s.dir.path(), "echo '[]'");
        s.release(x, y);
        assert_approved(&store, ALPHA_PULL, HEAD);
        let records = s.records();
        let clicks: Vec<_> = records
            .iter()
            .filter_map(|r| {
                let Detail::Click { hit } = &r.detail else {
                    return None;
                };
                hit.as_deref()
            })
            .collect();
        assert_eq!(clicks, ["Pull requests", "Approve #7"]);
        assert_eq!(
            s.state().pulls.get(&s.dir.path().join("alpha")),
            Some(&Vec::new())
        );
    }
}

#[test]
fn pull_branch_match_notifies_resting_coordinator_after_publication() {
    use crate::pulls::tests::{SAMPLE, stub};
    use std::{env, process::Command};
    // Isolate PATH in a subprocess, never in the shared test runner.
    if env::var_os("DOCKET_TEST_PULL_NOTICE").is_none() {
        let bin = tempfile::tempdir().expect("bin");
        stub(
            bin.path(),
            r#"case "$1" in
ls) echo '{"terminals":[{"address":"t99","state":"live"}]}' ;;
get) echo '{"labels":{},"address":"t99","name":"lead","status":{"app":"claude-code","state":"done"},"foreground":{"name":"claude"},"state":"live"}' ;;
send) grep -q '"source":"window"' "$TMPDIR"/.tmp*/alpha/.git/docket/approvals/demo/alpha/7/*.json || exit 1; echo "$*" >> "$TMPDIR/message"; echo '{}' ;;
esac"#,
        );
        fs::rename(bin.path().join("gh"), bin.path().join("hc")).expect("hc stub");
        let output = Command::new(env::current_exe().expect("runner"))
            .args([
                "--exact",
                "input_tests::pull_branch_match_notifies_resting_coordinator_after_publication",
            ])
            .env("DOCKET_TEST_PULL_NOTICE", "1")
            .envs(scratch_homes(bin.path()))
            .env("TMPDIR", bin.path())
            .env(
                "PATH",
                env::join_paths([bin.path(), std::path::Path::new("/usr/bin")]).expect("path"),
            )
            .output()
            .expect("run");
        assert!(output.status.success(), "{output:?}");
        let message = fs::read_to_string(bin.path().join("message")).expect("notice");
        assert!(message.starts_with("send --json t99 [docket pull] Approved. Verify: docket pull show https://github.com/demo/alpha/pull/7 --json"));
        assert!(message.contains("] answered. Run: docket question show test-q-"));
        assert!(!message.contains("Rebuild"));
        assert_eq!(message.lines().count(), 2, "approval and answer");
        assert!(
            message
                .lines()
                .all(|line| line.starts_with("send --json t99 "))
        );
        return;
    }
    let first = env::split_paths(&env::var_os("PATH").expect("path"))
        .next()
        .expect("bin");
    assert_eq!(first, env::temp_dir());
    assert!(first.join("hc").is_file());
    let mut s = Session::open();
    let (store, id) = s.ask(None);
    let config = s.dir.path().join("config.toml");
    writeln!(fs::File::create_new(&config).expect("config"),
        "repos = ['{0}/alpha', '{0}/beta']\ncoordinator = 't1'\nnotifications = false\n[coordinators]\n'{0}/alpha' = 't99'", s.dir.path().display()).expect("config");
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.shell.update(&mut s.app, |shell, _| {
        let mut model = Model::read(&config);
        model.refresh_routes().expect("snapshot");
        assert_eq!(model.notifications, Some(false));
        shell.model = Some(model);
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.draw();
    s.hit("Pull requests");
    s.draw();
    s.hit("Approve");
    assert_approved(&store, ALPHA_PULL, HEAD);
    s.shell.update(&mut s.app, |shell, cx| {
        use docket_wire::{Action, Reply, Response};
        shell.request(Request::Send(Action::Questions));
        let reply = shell
            .request(Request::Send(Action::Answer(id, Response::Accept)))
            .0;
        assert!(matches!(reply, Reply::State(_)));
        shell.deliver(cx);
    });
    s.draw();
}
#[test]
fn pull_description_approves_in_one_click() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let (store, _id) = s.ask(None);
    let sample = SAMPLE
        .replace("feat/test-1.1-index", "feature/index")
        .replace(r#""body":"""#, r#""body":"Fixes `test-1.1`.""#);
    stub(s.dir.path(), &format!("echo '{sample}'"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    s.hit("Approve");
    assert_approved(&store, ALPHA_PULL, HEAD);
}
#[test]
fn pull_added_child_does_not_use_ancestor() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let (store, _id) = s.ask(None);
    let sample = SAMPLE
        .replace(
            "feat/test-1.1-index",
            "chore/test-1.1.15-branch-ticket-rule",
        )
        .replace("Rebuild index", "Update test-1")
        .replace(
            r#""files":[]"#,
            r#""files":[{"path":"tickets/test-1.1.15.md","changeType":"ADDED"}]"#,
        );
    stub(s.dir.path(), &format!("echo '{sample}'"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    s.hit("Approve");
    assert_approved(&store, ALPHA_PULL, HEAD);
}
#[test]
fn pull_added_top_level_ticket_approves_once_without_creating_a_ticket() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let (store, _id) = s.ask(None);
    let sample = SAMPLE
        .replace("feat/test-1.1-index", "docs/test-xyz-notes")
        .replace("Rebuild index", "Update test-1")
        .replace(
            r#""files":[]"#,
            r#""files":[{"path":"tickets/test-xyz.md","changeType":"ADDED"}]"#,
        );
    stub(s.dir.path(), &format!("echo '{sample}'"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    let first = s.bounds("Approve").center();
    s.hit("Approve");
    let root = s.dir.path().join("alpha");
    let count = || {
        docket_core::Repository::load(&root)
            .expect("tickets")
            .list(None, None)
            .len()
    };
    assert_eq!(count(), 2);
    let url = "https://github.com/demo/alpha/pull/7";
    assert_approved(&store, url, HEAD);
    s.click(first.x.into(), first.y.into());
    assert_eq!(count(), 2);
    assert_eq!(store.list().expect("cards").len(), 1);
}
#[test]
fn ambiguous_tickets_do_not_block_approval() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::sized(658., 800.);
    s.hit("Decisions");
    let (store, _id) = s.ask(None);
    let sample = SAMPLE
        .replace("feat/test-1.1-index", "feature/index")
        .replace("Rebuild index", "test-1, test-1.1 and test-1");
    stub(s.dir.path(), &format!("echo '{sample}'"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    assert!(!s.visible("Copy number test-1"));
    assert!(!s.visible("Copy number test-1.1"));
    s.hit("Approve");
    assert_approved(&store, ALPHA_PULL, HEAD);
}
#[test]
fn pull_without_ticket_records_approval_once() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let (store, _id) = s.ask(None);
    let url = "https://github.com/demo/alpha/pull/7";
    let sample = SAMPLE.replace("feat/test-1.1-index", "feature/index");
    stub(s.dir.path(), &format!("echo '{sample}'"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    s.hit("pull row");
    assert_eq!(s.state().screen, "PullReading");
    s.hit("Open on GitHub ↗");
    assert_eq!(s.state().recorded_open.as_deref(), Some(url));
    s.hit("Close");
    let p = s.bounds("Approve").center();
    s.hit("Approve");
    s.click(p.x.into(), p.y.into());
    assert_eq!(
        s.records()
            .iter()
            .filter(|r| matches!(&r.detail, Detail::Click { hit: Some(h) } if h == "Approve #7"))
            .count(),
        1
    );
    assert_eq!(
        docket_core::Repository::load(&s.dir.path().join("alpha"))
            .expect("reload")
            .list(None, None)
            .len(),
        2
    );
    assert_approved(&store, url, HEAD);
}
#[test]
fn pull_retry_does_not_write_a_ticket() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let (store, _id) = s.ask(None);
    let root = s.dir.path().join("alpha");
    let sample = SAMPLE.replace("feat/test-1.1-index", "feature/index");
    stub(s.dir.path(), &format!("echo '{sample}'"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    let lock = root.join(".git/.docket-write-lock");
    fs::create_dir(&lock).expect("busy checkout");
    s.hit("Approve");
    let load = || docket_core::Repository::load(&root).expect("reload");
    assert_eq!(load().list(None, None).len(), 2);
    assert_eq!(store.list().expect("no approval").len(), 1);
    fs::remove_dir(lock).expect("release");
    let bad = root.join(".git/docket/approvals");
    fs::File::create_new(&bad).expect("block receipt publication");
    s.hit("Approve");
    assert_eq!(load().list(None, None).len(), 2);
    fs::rename(bad, root.join("broken.txt")).expect("repair questions");
    assert_eq!(store.list().expect("no approval").len(), 1);
    s.hit("Approve");
    assert_eq!(load().list(None, None).len(), 2);
    assert_approved(&store, ALPHA_PULL, HEAD);
}
#[test]
fn pull_preserves_confirmation_even_on_closed_ticket() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let url = "https://github.com/demo/alpha/pull/7";
    let (store, id) = s.ask_with_evidence(None, url);
    let root = s.dir.path().join("alpha");
    docket_core::Repository::write(&root, |repo| {
        let mut ticket = repo.get("test-1.1").expect("child").clone();
        ticket.transition(docket_core::status::Event::Close, "2026-12-13");
        Ok(ticket)
    })
    .expect("close");
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.shell.update(&mut s.app, |shell, _| {
        *shell
            .model
            .as_mut()
            .expect("model")
            .repos
            .first_mut()
            .expect("repo") = docket_core::Repository::load(&root).expect("reload").into();
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    s.hit("Approve");
    assert_approved(&store, url, HEAD);
    assert_eq!(store.show(&id).unwrap().history.len(), 0);
    assert_eq!(store.list().expect("cards").len(), 1);
}
#[test]
fn pull_card_renders_screenshot_pair_and_opens_viewer() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let before = "https://github.com/user-attachments/assets/123";
    let after = "https://raw.githubusercontent.com/demo/app/main/after.png";
    let body = format!(
        "## Evidence\n\nBefore | After\n---|---\n![original]({before}) | ![updated]({after})\n\n```diff\n-old\n+new\n```"
    );
    let data = SAMPLE.replace(
        r#""body":"""#,
        &format!(r#""body":{}"#, serde_json::to_string(&body).expect("body")),
    );
    let png = s.dir.path().join("sample.png");
    image::RgbImage::new(400, 100).save(&png).expect("png");
    stub(
        s.dir.path(),
        &format!(
            "if [ \"$1\" = api ]; then exec /bin/cat '{}'; fi\nprintf '%s' '{data}'",
            png.display()
        ),
    );
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    s.hit("pull row");
    s.draw();
    s.hit("original");
    assert_eq!(s.state().viewer.as_deref(), Some(before));
    s.open_fixture_ticket("test-1.1");
    assert_eq!(s.state().viewer, None);
    s.hit("Close");
    assert_eq!(s.state().viewer.as_deref(), Some(before));
    s.shell
        .update(&mut s.app, |shell, _| {
            shell.viewer_event(crate::viewer::Event::Next, None)
        })
        .expect("next screenshot");
    assert_eq!(s.state().viewer.as_deref(), Some(after));
}
#[test]
fn pull_failed_image_keeps_link_and_one_click_approval() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let (store, _) = s.ask(None);
    let url = "https://github.com/user-attachments/assets/404";
    let row = SAMPLE.replace("feat/test-1.1-index", "no-match").replace(
        r#""body":"""#,
        &format!(r#""body":"![Missing capture]({url})""#),
    );
    stub(
        s.dir.path(),
        &format!("if [ \"$1\" = api ]; then printf 'not an image'; else printf '%s' '{row}'; fi"),
    );
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    s.hit("pull row");
    s.draw();
    s.hit("failed image");
    assert_eq!(s.state().recorded_open.as_deref(), Some(url));
    assert!(s.state().viewer.is_none());
    s.hit("Approve");
    assert_approved(&store, ALPHA_PULL, HEAD);
}
#[test]
fn pull_card_opens_empty_description_approves_and_closes() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let (store, _) = s.ask(None);
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    s.hit("pull row");
    assert_eq!(s.state().screen, "PullReading");
    assert_eq!(store.list().expect("no approval").len(), 1);
    s.hit("More actions for PR #7");
    s.bounds("Send back is available when there are blockers.");
    s.list_key("enter");
    assert!(!s.visible("Reason (optional)"));
    s.list_key("escape");
    s.hit("Approve");
    assert_approved(&store, ALPHA_PULL, HEAD);
    s.hit("Close");
    assert_eq!(s.state().screen, "Pulls");
}
#[test]
fn pull_subject_opens_its_url_and_approve_preserves_files_evidence() {
    use crate::pulls::tests::{SAMPLE, stub};
    use docket_core::question::{Draft, Kind};
    let mut s = Session::sized(860., 780.);
    let (store, _) = s.ask(None);
    let url = "https://github.com/demo/alpha/pull/7";
    let card = store
        .create(Draft {
            ticket: None,
            pull: Some(url.into()),
            kind: Kind::Confirm,
            title: "Merge?".into(),
            ask: "Merge this pull request?".into(),
            recommendation: Some("yes".into()),
            options: Vec::new(),
            evidence: vec![format!("{url}/files")],
            asked_by: None,
        })
        .expect("pull");
    let id = card.header.id.clone();
    let long = SAMPLE.replace("Rebuild index", &"Rebuild the offline index. ".repeat(6));
    stub(s.dir.path(), &format!("echo '{long}'"));
    s.shell.update(&mut s.app, |shell, cx| {
        shell.pulls.path = Some(s.dir.path().into());
        shell.start_pulls(cx);
        shell
            .model
            .as_mut()
            .expect("model")
            .questions
            .entry(s.dir.path().join("alpha"))
            .or_default()
            .push(card);
        shell.request(Request::Send(docket_wire::Action::Questions));
        shell.request(Request::Send(docket_wire::Action::Question(id.clone())));
        cx.notify();
    });
    s.draw();
    s.draw();
    assert!(s.bounds("Review desk").right() <= px(860.));
    assert!(!s.visible("›"));
    let subject = s.bounds("pull subject");
    assert!(subject.right() <= px(830.));
    assert!(subject.size.height < px(25.));
    s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: subject.center(),
        ..Default::default()
    }));
    s.wait(600);
    s.draw();
    assert!(s.bounds("full pull title").size.height > subject.size.height);
    s.hit("pull subject");
    assert_eq!(s.state().recorded_open.as_deref(), Some(url));
    s.hit("Pull requests");
    s.draw();
    s.hit("Approve");
    assert_approved(&store, url, HEAD);
    assert_eq!(store.show(&id).unwrap().history.len(), 0);
    assert_eq!(store.list().expect("cards").len(), 2);
}
#[test]
fn approve_pull_preserves_open_confirm() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    let url = "https://github.com/demo/alpha/pull/7";
    let (store, id) = s.ask_with_evidence(None, url);
    // Secondary approval remains clickable before the draft is ready.
    let draft = SAMPLE.replace("false", "true");
    stub(s.dir.path(), &format!("echo '{draft}'"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    assert_eq!(s.state().screen, "Pulls");
    assert_eq!(
        s.state().pulls_by_repo.get(&s.dir.path().join("alpha")),
        Some(&1)
    );
    s.hit("Approve");
    assert_approved(&store, url, HEAD);
    assert_eq!(store.show(&id).unwrap().history.len(), 0);
    assert_eq!(store.list().expect("list").len(), 1);
    assert_eq!(
        s.state().pulls_by_repo.get(&s.dir.path().join("alpha")),
        Some(&0)
    );
    assert!(
        s.records()
            .iter()
            .any(|r| matches!(r.detail, Detail::Approved { number: 7 }))
    );
}
#[test]
fn board_move_explains_a_busy_checkout_and_can_retry() {
    use docket_core::column::Column;

    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    let lock = root.join(".git/.docket-write-lock");
    fs::create_dir(&lock).expect("busy");
    s.click_target("Column Backlog");
    saved_board::drag_card(&mut s, "test-1.1", "Ready");
    let message = "Another write has locked this repo";
    for _ in 0..100 {
        if s.visible(message) {
            break;
        }
        s.wait(10);
        std::thread::yield_now();
        s.draw();
    }
    s.bounds(message);
    assert_eq!(saved_board::saved(&root, "test-1.1"), Column::Backlog);
    fs::remove_dir(lock).expect("unlock");
    saved_board::drag_card(&mut s, "test-1.1", "Ready");
    saved_board::moved(&mut s, &root, "test-1.1", Column::Ready);
}

#[test]
fn right_reader_keeps_each_finder_in_place_and_restores_questions() {
    for tab in ["List", "Graph"] {
        let mut s = Session::sized(1198., 480.);
        let (_, id) = s.ask(None);
        s.open_fixture_question();
        s.hit(tab);
        s.shell.update(&mut s.app, |shell, _| {
            shell.scroll.questions.set_offset(point(px(0.), px(-30.)));
        });
        s.draw();
        let before = s.state();
        assert!(before.scroll.questions[1] < 0.);
        let rect = s.bounds("test-1.1");
        s.open_fixture_ticket("test-1.1");
        let open = s.state();
        assert_eq!(open.tickets, before.tickets);
        assert_eq!(open.decisions, "Ticket");
        assert_eq!(open.ticket_selection.as_deref(), Some("test-1.1"));
        assert_eq!(s.bounds("test-1.1"), rect);
        assert!(s.bounds("Close").origin.x > rect.right());
        assert_eq!(open.scroll.board, before.scroll.board);
        assert_eq!(open.scroll.list, before.scroll.list);
        assert_eq!((open.pan, open.zoom), (before.pan, before.zoom));
        s.hit("Close");
        let after = s.state();
        assert_eq!(after.decisions, "Questions");
        assert_eq!(after.question, Some(id));
        assert_eq!(after.scroll.questions, before.scroll.questions);
    }
}
#[test]
fn right_reader_returns_to_scrolled_list_in_both_layouts() {
    for width in [760., 1198.] {
        let mut s = Session::sized(width, 520.);
        let root = s.dir.path().join("alpha");
        let template = include_str!("../../docket-core/tests/fixtures/canonical.ticket");
        for i in 2..=24 {
            let id = format!("test-{i}");
            fs::File::create_new(root.join(format!("tickets/{id}.md")))
                .expect("ticket")
                .write_all(template.replace("test-1", &id).as_bytes())
                .expect("write");
        }
        s.shell.update(&mut s.app, |shell, cx| {
            let mut model = Model::default();
            model.add_repo(docket_core::Repository::load(&root).expect("repo"));
            model
                .add_repo(docket_core::Repository::load(&s.dir.path().join("beta")).expect("beta"));
            assert!(shell.install(model, std::time::Instant::now(), cx));
        });
        s.hit("List");
        s.shell.update(&mut s.app, |shell, _| {
            shell
                .list_scroll
                .0
                .borrow()
                .base_handle
                .set_offset(point(px(0.), px(-90.)));
        });
        s.draw();
        let before = s.state().scroll.list;
        assert!(before[1] < 0.);
        let id = s.shell.update(&mut s.app, |shell, cx| {
            let viewport = shell.list_scroll.0.borrow().base_handle.bounds();
            cx.global::<Targets>()
                .0
                .iter()
                .find(|(id, rect)| id.starts_with("test-") && viewport.contains(&rect.center()))
                .expect("visible list row")
                .0
                .clone()
        });
        s.hit(&id);
        assert_eq!(s.state().ticket_selection, Some(id));
        s.hit("Close");
        assert_eq!(s.state().scroll.list, before);
        s.hit("beta");
        assert_eq!(s.state().scroll.list, [0., 0.]);
        s.hit("alpha");
        assert_eq!(s.state().scroll.list, before);
    }
}
#[test]
fn right_reader_child_link_replaces_parent_without_a_back_stack() {
    let mut s = Session::sized(760., 689.);
    s.hit("List");
    s.hit("test-1");
    s.hit("Children test-1.1");
    assert_eq!(s.state().ticket_selection.as_deref(), Some("test-1.1"));
    s.hit("Close");
    assert_eq!(s.state().screen, "List");
}
#[test]
fn right_reader_replaces_then_returns_to_open_pull() {
    use crate::pulls::tests::{SAMPLE, stub};
    let mut s = Session::open();
    stub(s.dir.path(), &format!("echo '{SAMPLE}'"));
    s.hit("List");
    s.hit("Pull requests");
    s.draw();
    s.hit("pull row");
    s.hit("test-1");
    s.open_fixture_ticket("test-1.1");
    assert_eq!(s.state().ticket_selection.as_deref(), Some("test-1.1"));
    s.hit("brief.md");
    s.hit("Close");
    assert_eq!(s.state().decisions, "Ticket");
    s.list_key("escape");
    assert_eq!(s.state().decisions, "PullReading");
    s.hit("Open on GitHub ↗");
    assert_eq!(
        s.state().recorded_open.as_deref(),
        Some("https://github.com/demo/alpha/pull/7")
    );
}
#[test]
fn right_reader_focus_narrow_and_repo_change() {
    let mut s = Session::open().on_list();
    s.hit("Hide decisions");
    s.open_fixture_ticket("test-1.1");
    assert!(!s.visible("Questions"));
    s.hit("Close");
    assert_eq!(s.state().layout, "Focused");
    s.open_fixture_ticket("test-1.1");
    s.hit("beta");
    assert_eq!(s.state().ticket_selection, None);
    assert_eq!(s.state().decisions, "Questions");
    s.hit("alpha");
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    assert_eq!(s.state().layout, "Focused");
    assert_eq!(s.state().ticket_selection, None);
    s.hit("Show decisions");
    s.hit("Questions");
    assert_eq!(s.state().ticket_selection, None);
    let (_, id) = s.ask(None);
    s.open_fixture_ticket("test-1.1");
    s.hit("View open question");
    assert_eq!(s.state().question, Some(id));
    assert_eq!(s.state().decisions, "Questions");
    let mut s = Session::sized(760., 689.);
    s.hit("List");
    s.open_fixture_ticket("test-1.1");
    s.hit("Close");
    assert_eq!(s.state().screen, "List");
    s.bounds("test-1.1");
}
#[test]
fn badges_focus_the_question_instead_of_the_ticket() {
    for graph in [false, true] {
        let mut session = Session::open();
        let (_store, id) = session.ask(None);
        if graph {
            session.graph();
        }
        session.open_fixture_question();
        assert_eq!(
            session.state().screen,
            "Questions",
            "graph={graph} {:?}",
            session.records()
        );
        assert_eq!(session.state().selection, Some(id));
    }
}
#[test]
fn confirm_card_publishes_from_a_real_pointer_click() {
    let mut session = Session::open();
    let (store, id) = session.ask(None);
    session.hit("Questions");
    assert_eq!(session.state().screen, "Questions");
    session.hit("Accept");
    let card = store.show(&id).expect("saved");
    assert_eq!(
        card.header.answer,
        Some(docket_core::question::Action::Accept),
        "{:?}",
        session.records()
    );
    assert_eq!(card.history.len(), 1);
    assert_eq!(session.state().question_exits.get(&id).unwrap(), "Receipt");
    session.wait(1200);
    assert_eq!(session.state().question_exits.get(&id).unwrap(), "Leaving");
    session.draw();
    session.wait(100);
    session.draw();
    session.shell.update(&mut session.app, |s, _| {
        assert!((0.4..0.6).contains(&s.inbox.remaining(&id).expect("mid-collapse")));
    });
    session.wait(100);
    assert!(session.state().question_exits.is_empty());
    assert_eq!(
        session
            .records()
            .iter()
            .filter(|r| matches!(&r.detail, Detail::Navigation(t) if t.event == "Accept"))
            .count(),
        1
    );
}
// Linux queues the write synchronously; FSEvents delivers batches later.
const WATCH_GRACE: Duration = if cfg!(target_os = "macos") {
    Duration::from_secs(5)
} else {
    Duration::ZERO
};

#[test]
fn inactive_repo_badge_tracks_asks_and_answers_without_switching() {
    use docket_core::question::Action;
    let mut session = Session::open();
    session.hit("beta");
    session.hit("List");
    let alpha = session.dir.path().join("alpha");
    let beta = session.dir.path().join("beta");
    let counts = |session: &mut Session, expected| {
        let state = session.state();
        assert_eq!(state.repo.as_deref(), Some("beta"));
        assert_eq!(state.waiting_by_repo.get(&alpha), Some(&expected));
        assert_eq!(state.waiting_by_repo.get(&beta), Some(&0));
    };
    counts(&mut session, 0);
    let (store, id) = session.ask(None);
    counts(&mut session, 1);
    let config = session.dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&config).expect("config"),
        "repos = [{alpha:?}, {beta:?}]"
    )
    .expect("fixture");
    let mut model = Model::read(&config);
    let feed = std::mem::take(&mut model.feed);
    store
        .change(&id, Action::Accept, Some(docket_core::Role::Owner))
        .expect("answer");
    // A question-only refresh must not need the inactive ticket files.
    fs::rename(alpha.join("tickets"), alpha.join("unavailable")).expect("hide tickets");
    let _watch = session.shell.update(&mut session.app, |s, cx| {
        assert!(s.install(model, std::time::Instant::now(), cx));
        Shell::watch_questions(feed, cx)
    });
    session.draw();
    // Native events arrive on wall time; only the 40 ms debounce uses
    // GPUI's virtual clock. Pump both until the badge actually changes.
    let started = std::time::Instant::now();
    loop {
        session.wait(50);
        session.draw();
        if started.elapsed() >= WATCH_GRACE
            || session.state().waiting_by_repo.get(&alpha) != Some(&1)
        {
            break;
        }
    }
    counts(&mut session, 0);
    session.shell.update(&mut session.app, |s, _| {
        let model = s.model.as_ref().expect("snapshot");
        let record = model
            .questions
            .get(&alpha)
            .and_then(|qs| qs.first())
            .expect("refreshed question");
        assert_eq!(record.header.status, docket_core::question::State::Answered);
    });
}
#[test]
fn watcher_refresh_does_not_reorder_or_duplicate_overlapping_receipts() {
    use docket_wire::{Action, Reply, Response};
    let mut session = Session::open();
    let (_, first) = session.ask(None);
    let config = session.dir.path().join("config.toml");
    writeln!(
        fs::File::create_new(&config).expect("config"),
        "repos = ['{}/alpha']",
        session.dir.path().display()
    )
    .expect("fixture");
    let (_, second) = session.ask(None);
    let started = std::time::Instant::now();
    let stale = Model::read(&config);
    session.hit("Questions");
    let send = |session: &mut Session, id: &str, response| {
        session.shell.update(&mut session.app, |s, cx| {
            let (reply, _) = s.request(Request::Send(Action::Answer(id.to_owned(), response)));
            assert!(matches!(reply, Reply::State(_)));
            s.deliver(cx);
        });
        session.app.run_until_parked();
    };
    send(&mut session, &first, Response::RequestEvidence);
    session.wait(100);
    send(&mut session, &second, Response::SetAside);
    session.shell.update(&mut session.app, |s, cx| {
        assert!(!s.install(stale, started, cx));
    });
    let refresh = |session: &mut Session, expected_count| {
        session.shell.update(&mut session.app, |s, cx| {
            let now = std::time::Instant::now();
            assert!(s.install(Model::read(&config), now, cx));
            let (cards, count) = s.waiting_cards();
            assert_eq!(count, expected_count);
            assert_eq!(s.waiting_count(0), expected_count);
            assert_eq!(s.state().waiting_by_repo.values().next(), Some(&count));
            assert_eq!(
                cards.iter().map(|q| &q.header.id).collect::<Vec<_>>(),
                [&first, &second]
            );
        });
        session.draw();
    };
    refresh(&mut session, 2);
    session.wait(1100);
    refresh(&mut session, 1);
    let phases = session.state().question_exits;
    assert_eq!(phases.get(&first).expect("first"), "Leaving");
    assert_eq!(phases.get(&second).expect("second"), "Receipt");
    session.wait(100);
    refresh(&mut session, 1);
    session.wait(100);
    assert!(!session.state().question_exits.contains_key(&first));
    session.wait(100);
    assert!(session.state().question_exits.is_empty());
    session.shell.update(&mut session.app, |s, _| {
        let (cards, count) = s.waiting_cards();
        assert_eq!(count, 1);
        assert_eq!(cards.first().expect("deferred").header.id, second);
    });
}
#[test]
fn reduced_motion_keeps_the_receipt_but_skips_leaving() {
    let mut session = Session::open();
    let (_, id) = session.ask(None);
    session
        .shell
        .update(&mut session.app, |_, cx| cx.set_reduce_motion(true));
    session.hit("Questions");
    session.hit("Accept");
    session.wait(1199);
    assert_eq!(session.state().question_exits.get(&id).unwrap(), "Receipt");
    session.wait(1);
    assert!(session.state().question_exits.is_empty());
}
#[test]
fn a_stale_card_cannot_replace_a_newer_decision() {
    use docket_core::question::Action;
    let mut session = Session::open();
    let (store, id) = session.ask(None);
    let card = store.show(&id).expect("original");
    store
        .change(&id, Action::Accept, Some(docket_core::Role::Owner))
        .expect("accept");
    store
        .change(&id, Action::Reopen, Some(docket_core::Role::Owner))
        .expect("reopen");
    assert!(store.respond(&card, Action::Accept).is_err());
    session.hit("Questions");
    session.hit("Accept");
    assert!(session.state().question_exits.is_empty());
    session.shell.update(&mut session.app, |s, _| {
        assert!(
            s.inbox
                .card_error(&id)
                .expect("reason")
                .contains("question changed; read it again")
        );
    });
    assert_eq!(store.show(&id).expect("newer").history.len(), 2);
}
#[test]
fn answers_are_published_before_delivery_and_never_logged() {
    use docket_core::question::{Asker, State as Status};
    use docket_wire::{Action, Reply, Response};
    let mut session = Session::open();
    let (store, id) = session.ask(Some(Asker {
        address: "stub".into(),
        name: None,
    }));
    let send = |s: &mut Shell, action| s.request(Request::Send(action)).0;
    let secret = "private answer 🌿";
    let reply = || Action::Answer(id.clone(), Response::Write(secret.into()));
    let (tx, rx) = std::sync::mpsc::channel();
    session.shell.update(&mut session.app, |s, cx| {
        send(s, Action::Focus);
        assert!(matches!(send(s, reply()), Reply::Error(_)));
        assert!(matches!(
            send(s, Action::Question(id.clone())),
            Reply::State(_)
        ));
        assert!(matches!(
            send(s, Action::Evidence(id.clone(), 0)),
            Reply::State(_)
        ));
        assert!(matches!(send(s, reply()), Reply::State(_)));
        let qid = id.clone();
        s.deliver_using(cx, move |asker, _, question, status, text| {
            assert_eq!(question, qid);
            assert_eq!(status, Status::Answered);
            assert_eq!(asker.expect("asker").address, "stub");
            assert!(text.contains(secret));
            let q = store.show(&qid).expect("saved before send");
            tx.send((q.header.status, q.history.len())).expect("result");
            (
                "stub".into(),
                Err(docket_core::question::delivery::DeliveryError::Uncertain(
                    "hc timed out".into(),
                )),
            )
        });
    });
    session.app.run_until_parked();
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(2)).expect("delivery"),
        (Status::Answered, 1)
    );
    let records = session.records();
    assert!(!format!("{records:?}").contains(secret));
    assert!(records.iter().any(|r| matches!(&r.detail, Detail::NoticeFailed { question, reason } if question == &id && reason == "hc timed out")));
    assert!(records.iter().any(|r|matches!(&r.detail,Detail::Navigation(t) if t.event=="Write" && t.target.as_ref()==Some(&id))));
}
#[test]
fn delivered_answer_is_journaled_without_its_text() {
    use docket_core::question::Asker;
    use docket_wire::{Action, Reply, Response};
    let mut session = Session::open();
    let (_store, id) = session.ask(Some(Asker {
        address: "stub".into(),
        name: None,
    }));
    let send = |s: &mut Shell, action| s.request(Request::Send(action)).0;
    let secret = "private answer 🌿";
    session.shell.update(&mut session.app, |s, cx| {
        send(s, Action::Focus);
        assert!(matches!(
            send(s, Action::Question(id.clone())),
            Reply::State(_)
        ));
        assert!(matches!(
            send(s, Action::Evidence(id.clone(), 0)),
            Reply::State(_)
        ));
        assert!(matches!(
            send(
                s,
                Action::Answer(id.clone(), Response::Write(secret.into()))
            ),
            Reply::State(_)
        ));
        s.deliver_using(cx, |_, _, _, _, _| ("stub".into(), Ok(())));
    });
    session.app.run_until_parked();
    let records = session.records();
    assert!(!format!("{records:?}").contains(secret));
    assert!(records.iter().any(|r| matches!(&r.detail, Detail::NoticeSent { subject } if subject == &format!("question {id}"))));
    assert!(
        !records
            .iter()
            .any(|r| matches!(r.detail, Detail::NoticeFailed { .. }))
    );
}
#[test]
fn resent_answer_is_journaled_once_when_it_is_delivered() {
    use docket_core::question::Asker;
    use docket_wire::{Action, Reply, Response};
    let mut session = Session::open();
    let (_store, id) = session.ask(Some(Asker {
        address: "stub".into(),
        name: None,
    }));
    let send = |s: &mut Shell, action| s.request(Request::Send(action)).0;
    session.shell.update(&mut session.app, |s, cx| {
        send(s, Action::Focus);
        assert!(matches!(
            send(s, Action::Question(id.clone())),
            Reply::State(_)
        ));
        assert!(matches!(
            send(s, Action::Evidence(id.clone(), 0)),
            Reply::State(_)
        ));
        assert!(matches!(
            send(s, Action::Answer(id.clone(), Response::Write("Yes".into()))),
            Reply::State(_)
        ));
        s.deliver_using(cx, |_, _, _, _, _| {
            (
                "stub".into(),
                Err(docket_core::question::delivery::DeliveryError::Refused(
                    "unreachable".into(),
                )),
            )
        });
    });
    session.app.run_until_parked();
    session.shell.update(&mut session.app, |s, cx| {
        assert!(matches!(
            send(s, Action::Answer(id.clone(), Response::Resend)),
            Reply::State(_)
        ));
        s.deliver_using(cx, |_, _, _, _, _| ("stub".into(), Ok(())));
    });
    session.app.run_until_parked();
    let records = session.records();
    let noticed = format!("question {id}");
    assert_eq!(
        records
            .iter()
            .filter(|r| matches!(&r.detail, Detail::NoticeSent { subject } if subject == &noticed))
            .count(),
        1
    );
    assert_eq!(
        records
            .iter()
            .filter(|r| matches!(r.detail, Detail::NoticeFailed { .. }))
            .count(),
        1
    );
}
#[test]
fn hidden_document_command_cannot_open_an_external_file() {
    use docket_wire::{Action, Reply};
    let mut session = Session::open();
    fs::File::create_new(session.dir.path().join("alpha/builds/test-1.1/index.html"))
        .expect("mock");
    session.open_fixture_ticket("test-1.1");
    session.shell.update(&mut session.app, |s, _| {
        let doc = |name: &str| Request::Send(Action::Document(name.into()));
        assert!(matches!(s.request(doc("brief.md")).0, Reply::State(_)));
        assert!(matches!(s.request(doc("index.html")).0, Reply::Error(_)));
        assert!(s.state().recorded_open.is_none());
    });
}
#[test]
fn reopen_during_receipt_restarts_the_timer_and_allows_the_same_answer_again() {
    use docket_wire::{Action, Reply, Response};
    let mut session = Session::open();
    let (store, id) = session.ask(None);
    session.hit("Questions");
    let send = |session: &mut Session, response| {
        session.shell.update(&mut session.app, |s, cx| {
            let reply = s
                .request(Request::Send(Action::Answer(id.clone(), response)))
                .0;
            s.deliver(cx);
            reply
        })
    };
    for response in [Response::Accept, Response::Reopen, Response::Accept] {
        assert!(matches!(
            send(&mut session, response.clone()),
            Reply::State(_)
        ));
        assert!(matches!(send(&mut session, response), Reply::Error(_)));
        session.app.run_until_parked();
        session.wait(750);
        assert_eq!(
            session.state().question_exits.get(&id).map(String::as_str),
            Some("Receipt")
        );
    }
    session.wait(450);
    assert_eq!(
        session.state().question_exits.get(&id).map(String::as_str),
        Some("Leaving")
    );
    assert!(matches!(
        send(&mut session, Response::Accept),
        Reply::Error(_)
    ));
    assert!(matches!(
        send(&mut session, Response::Reopen),
        Reply::State(_)
    ));
    session.app.run_until_parked();
    session.wait(200);
    assert_eq!(
        session.state().question_exits.get(&id).map(String::as_str),
        Some("Receipt")
    );
    assert_eq!(store.show(&id).expect("saved").history.len(), 4);
}
#[test]
fn receipt_ignores_image_clicks_and_refuses_evidence_send() {
    use docket_wire::{Action, Reply, Response};
    let mut session = Session::open();
    let (_, id) = session.ask_with_evidence(None, "chart.png");
    image::RgbaImage::new(16, 12)
        .save(session.dir.path().join("alpha/chart.png"))
        .expect("image");
    session.hit("Questions");
    session.draw();
    let p = session.bounds("evidence").center();
    let click_image = |s: &mut Session| s.click(p.x.into(), p.y.into());
    click_image(&mut session);
    assert_eq!(session.state().viewer.as_deref(), Some("chart.png"));
    session.shell.update(&mut session.app, |s, cx| {
        s.request(Request::Send(Action::ViewerClose));
        s.request(Request::Send(Action::Answer(id.clone(), Response::Accept)));
        s.deliver(cx);
    });
    session.draw();
    assert_eq!(
        session.state().question_exits.get(&id).map(String::as_str),
        Some("Receipt")
    );
    click_image(&mut session);
    assert!(session.state().viewer.is_none());
    session.shell.update(&mut session.app, |s, _| {
        assert!(matches!(
            s.request(Request::Send(Action::Evidence(id, 0))).0,
            Reply::Error(_)
        ));
    });
}
#[test]
fn pending_reopen_notice_does_not_block_a_new_answer() {
    use docket_core::question::{Asker, State as Status};
    use docket_wire::{Action, Reply, Response};
    let mut session = Session::open();
    let (store, id) = session.ask(Some(Asker {
        address: "stub".into(),
        name: None,
    }));
    session.shell.update(&mut session.app, |s, cx| {
        s.request(Request::Send(Action::Question(id.clone())));
        for response in [
            Response::Write("first".into()),
            Response::Reopen,
            Response::Write("second".into()),
        ] {
            let request = Request::Send(Action::Answer(id.clone(), response));
            assert!(matches!(s.request(request).0, Reply::State(_)));
            s.deliver_using(cx, |_, _, _, _, _| ("stub".into(), Ok(())));
        }
    });
    session.app.run_until_parked();
    let question = store.show(&id).expect("published");
    assert_eq!(question.header.status, Status::Answered);
    assert_eq!(question.history.len(), 3);
}
#[test]
fn drawer_document_and_back_from_both_screens() {
    for graph in [false, true] {
        let mut test = Session::open();
        if graph {
            test.graph();
        }
        test.open_fixture_ticket("test-1.1");
        let reading = if graph { "GraphReading" } else { "Reading" };
        assert_eq!(test.state().screen, reading);
        assert!(test.visible("Chat about this"));
        test.hit("brief.md");
        assert!(!test.visible("Chat about this"));
        assert_eq!(
            test.state().screen,
            if graph { "GraphDocument" } else { "Document" }
        );
        test.hit("Back to ticket");
        assert_eq!(test.state().screen, reading);
        assert_eq!(test.state().selection.as_deref(), Some("test-1.1"));
    }
}
#[test]
fn build_limit_click_survives_an_in_flight_reload() {
    let mut s = Session::open();
    let root = s.dir.path().join("alpha");
    let snapshot = || {
        let mut model = Model::default();
        model.add_repo(docket_core::Repository::load(&root).expect("load"));
        model
    };
    s.hit("List");
    s.hit("build indicator");
    let started = std::time::Instant::now();
    let stale = snapshot();
    s.hit("Repo (test)-+");
    let label = "alpha: unknown of 1";
    assert!(s.visible(label));
    s.shell.update(&mut s.app, |shell, cx| {
        shell.install(stale, started, cx);
    });
    s.draw();
    assert!(s.visible(label), "pre-click reload reverted the repo limit");
    s.shell.update(&mut s.app, |shell, cx| {
        let now = std::time::Instant::now();
        assert!(shell.install(snapshot(), now, cx));
    });
    s.draw();
    assert!(s.visible(label));
}

#[test]
fn build_limit_clicks_before_redraw_accumulate() {
    let mut s = Session::open();
    s.hit("List");
    s.hit("build indicator");
    let position = s.bounds("Repo (test)-+").center();
    s.app
        .update_window(s.handle.into(), |_, window, cx| {
            for _ in 0..3 {
                window.dispatch_event(
                    PlatformInput::MouseDown(MouseDownEvent {
                        position,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
                window.dispatch_event(
                    PlatformInput::MouseUp(MouseUpEvent {
                        position,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
            }
        })
        .expect("rapid clicks");
    s.draw();
    let path = s.dir.path().join("alpha/.git/docket/build-limit");
    assert_eq!(fs::read_to_string(&path).expect("repo limit"), "3");
    assert!(s.visible("alpha: unknown of 3"));
    s.hit("−");
    assert_eq!(fs::read_to_string(path).expect("repo limit"), "2");
    assert!(s.visible("alpha: unknown of 2"));
}

#[test]
fn builds_button_opens_limit_controls() {
    let mut session = Session::open().on_list();
    let path = session.dir.path().join("config.toml");
    session.shell.update(&mut session.app, |shell, _| {
        shell.model.as_mut().expect("loaded").config_path = path.clone();
    });
    session.hit("build indicator");
    session.draw();
    assert!(session.records().iter().any(
        |record| matches!(&record.detail, Detail::Click { hit: Some(label) } if label == "Builds")
    ));
    let store = session.dir.path().join("alpha/.git/docket");
    fs::File::create_new(&store).expect("invalid store");
    session.hit("Repo (test)-+");
    assert!(session.visible("Running in all projects: unknown · Approved work waits for Herdr"));
    session.shell.update(&mut session.app, |shell, _| {
        let (prefix, reason) = shell.limit_error.as_ref().expect("failed limit");
        assert_eq!(prefix.as_deref(), Some("test"));
        assert!(reason.contains("Build limit not saved"));
    });
    fs::remove_file(&store).expect("restore");
    session.hit("Repo (test)-+");
    session.shell.update(&mut session.app, |shell, _| {
        assert!(shell.limit_error.is_none());
    });
    assert_eq!(
        fs::read_to_string(store.join("build-limit")).expect("repo cap"),
        "1"
    );
    assert!(!path.exists());
    session.hit("Repo (test)-Clear");
    assert!(!store.join("build-limit").exists());
    session.hit("Global-+");
    assert!(session.visible("Limit for all projects: 1"));
    session.hit("Global-−");
    assert!(session.visible("Limit for all projects: 0"));
    session.hit("Global-Clear");
    assert!(session.visible("Set limit for all projects"));
}

#[test]
fn clicks_name_the_list_ticket_repo_and_controls() {
    let mut test = Session::open();
    test.hit("List");
    test.hit("test-1.1");
    assert_eq!(test.state().selection.as_deref(), Some("test-1.1"));
    test.hit("Close");
    assert_eq!(test.state().screen, "List");
    test.hit("beta");
    test.graph();
    if test.state().graph_mode.as_deref() == Some("map") {
        test.hit("tile-test-1");
    }
    test.hit("test-1.1");
    test.hit("Close");
    test.hit("Questions");
    test.hit("Home");
    let records = test.records();
    let mut clicks = records
        .iter()
        .filter(|r| r.source == "click" && !matches!(r.detail, Detail::Click { hit: None }));
    let mut state = "Dashboard";
    for (event, next, hit) in [
        ("ShowList", "List", "List"),
        ("Pick", "ListReading", "test-1.1"),
        ("Close", "List", "Close"),
        ("Switch", "List", "beta"),
        ("ShowGraph", "Graph", "Graph"),
        ("Toggle", "GraphReading", "test-1.1"),
        ("Close", "Graph", "Close"),
        ("ShowQuestions", "Questions", "Questions"),
        ("Home", "Dashboard", "Home"),
    ] {
        assert!(
            matches!(&clicks.next().expect("click").detail,Detail::Click{hit:Some(h)} if h==hit),
            "{records:?}"
        );
        let Detail::Navigation(t) = &clicks.next().expect("navigation").detail else {
            panic!("missing navigation for {hit}: {records:?}")
        };
        let from = if event == "ShowQuestions" {
            "Questions"
        } else {
            state
        };
        assert_eq!(
            (
                t.state.as_str(),
                t.event.as_str(),
                t.next.as_str(),
                t.target.as_deref()
            ),
            (from, event, next, Some(hit))
        );
        state = next;
    }
    assert!(clicks.next().is_none());
}
#[test]
fn graph_frames_stop_for_idle_reduced_and_hidden_views() {
    let mut test = Session::open();
    let root = test.dir.path().join("alpha");
    test.graph();
    let pending = |test: &mut Session| {
        test.shell
            .update(&mut test.app, |s, _| s.graph.frame_pending())
    };
    assert!(!pending(&mut test));
    start_card(&root, "test-1.1");
    test.shell.update(&mut test.app, |s, _| {
        s.model.as_mut().unwrap().repos[0] = docket_core::Repository::load(&root).unwrap().into();
        s.live = Some(std::collections::BTreeSet::from([String::from("test-1.1")]));
        s.graph.invalidate();
    });
    test.draw();
    assert!(pending(&mut test));
    test.shell
        .update(&mut test.app, |_, cx| cx.set_reduce_motion(true));
    test.draw();
    assert!(!pending(&mut test));
    test.shell
        .update(&mut test.app, |_, cx| cx.set_reduce_motion(false));
    test.draw();
    assert!(pending(&mut test));
    test.shell
        .update(&mut test.app, |s, cx| s.navigate(crate::Event::Home, cx));
    test.draw();
    assert!(!pending(&mut test));
}

#[test]
fn small_pointer_motion_still_selects_a_graph_card() {
    let mut test = Session::open();
    test.graph();
    let p = test.bounds("test-1.1").center();
    test.press(p.x.into(), p.y.into());
    let end = point(p.x + px(3.), p.y);
    test.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
        position: end,
        pressed_button: Some(MouseButton::Left),
        ..Default::default()
    }));
    test.release(end.x.into(), end.y.into());
    assert_eq!(test.state().selection.as_deref(), Some("test-1.1"));
    let records = test.records();
    assert!(
        records
            .iter()
            .any(|r| matches!(&r.detail,Detail::Click{hit:Some(id)} if id=="test-1.1"))
    );
    assert!(
        !records
            .iter()
            .any(|r| matches!(r.detail, Detail::DragEnd { .. }))
    );
}
#[test]
fn pan_is_one_press_and_one_end_with_the_final_pan() {
    let mut test = Session::open();
    test.graph();
    let x = u32::from(test.bounds("Graph surface").center().x);
    test.press(gpui::Pixels::from(x).into(), 300.);
    for dx in [10, 20, 30] {
        test.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: point(gpui::Pixels::from(x.saturating_add(dx)), px(315.)),
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }));
    }
    test.release(gpui::Pixels::from(x.saturating_add(30)).into(), 315.);
    let records = test.records();
    let pan = test.state().pan;
    assert!(
        records
            .iter()
            .any(|r| matches!(r.detail,Detail::DragEnd{pan:p,delta:Some([30,15])} if Some(p)==pan)),
        "{records:?}"
    );
    assert_eq!(
        records
            .iter()
            .filter(|r| matches!(r.detail, Detail::Gesture(_)))
            .count(),
        1,
        "{records:?}"
    );
    assert!(
        records
            .iter()
            .any(|r| matches!(&r.detail,Detail::Gesture(t) if t.event=="Press"))
    );
    assert_eq!(
        records
            .iter()
            .filter(|r| matches!(r.detail, Detail::DragEnd { .. }))
            .count(),
        1
    );
}
#[test]
fn scroll_burst_sums_deltas_and_keeps_last_position() {
    let mut test = Session::open();
    test.scroll_at(210., 12.);
    test.wait(100);
    test.scroll_at(230., 12.);
    test.wait(151);
    let events = test.records();
    let scrolls: Vec<_> = events
        .iter()
        .filter_map(|r| {
            if let Detail::Scroll { delta, position } = r.detail {
                Some((delta, position))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(scrolls, vec![([0., 24.], [230., 350.])]);
}
#[test]
fn graph_wheel_logs_one_zoom_per_burst_and_no_tick_navigation() {
    let mut test = Session::open();
    test.graph();
    for inset in [200, 210, 220] {
        test.wheel_graph_at(inset);
        test.wait(75);
    }
    test.wait(151);
    let first = test.state();
    test.wheel_graph_at(240);
    test.wait(151);
    let last = test.state();
    assert_eq!((first.zoom, last.zoom), (Some(130), Some(140)));
    let records = test.records();
    let zooms: Vec<_> = records
        .iter()
        .filter_map(|r| {
            if let Detail::Zoom { percent, pan, .. } = r.detail {
                Some((Some(percent), Some(pan)))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        zooms,
        [(first.zoom, first.pan), (last.zoom, last.pan)],
        "{records:?}"
    );
    assert!(
        !records
            .iter()
            .any(|r| matches!(&r.detail,Detail::Navigation(t) if t.event.starts_with("Zoom")))
    );
    assert!(
        !records
            .iter()
            .any(|r| matches!(r.detail, Detail::Scroll { .. }))
    );
}
