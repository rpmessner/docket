use super::{COMPLETE, Model, Request, Session, fs};
use crate::pulls::tests::{buttons, stub};
use docket_platform::herdr::issue_chat_declaration_path;
use std::io::Write;
fn save(path: std::path::PathBuf, data: impl AsRef<[u8]>) -> std::io::Result<()> {
    fs::File::create(path)?.write_all(data.as_ref())
}
const ID: &str = "docket-dnc.37.17";
fn fixture(page: &str, width: u16, height: f32) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    let tickets = root.join("tickets");
    fs::rename(&tickets, root.join("old")).unwrap();
    super::board_lanes::albums(&root);
    let epic = "Remember album selections across displays when a library reopens in a different workspace.";
    let title = "Restore the last selected album when a display disconnects and the library returns to the main window after the photographers have switched to another workspace";
    assert_eq!((epic.len(), title.len()), (90, 160));
    save(
        tickets.join("docket-dnc.37.md"),
        COMPLETE
            .replace("test-1", "docket-dnc.37")
            .replace("type: task", "type: epic")
            .replace("Read me", epic),
    )
    .unwrap();
    let ticket = COMPLETE
        .replace("test-1", ID)
        .replace("parent: null", "parent: docket-dnc.37")
        .replace("Read me", title)
        .replace("Hello.\n", "")
        .replace("Find archived notes.", "Keep the same album and photo in view when you unplug a monitor.")
        .replace("Search skips them.", "Moving the library back to the laptop resets the selection to All photos. You lose your place in a shoot.")
        .replace("Search index.", "Album selection and display changes in the library window.")
        .replace("Sorting.", "Photo files, edits and the order of albums.")
        .replace("Search for an archived note and see it.", "Unplug the monitor. Is the same photo selected?")
        .replace("Larger index.", "If the album was deleted, fall back to All photos.")
        .replace("\nNo\n", "\nYes\n");
    save(tickets.join(format!("{ID}.md")), ticket).unwrap();
    stub(dir.path(), "echo '[]'");
    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    let step = docket_core::steps::OwnerStep {
        id: "step-18".into(), repo: "alpha".into(), ticket: Some(ID.into()),
        instruction: "Open the Harbour album on the external display. Select the lighthouse photo, switch workspaces and unplug the display.".into(),
        then: "I’ll compare the restored selection with the last saved photo.".into(),
        copy: None, evidence: vec![], result: None, asked_by: "coordinator".into(),
        created: "2026-12-16T15:00:00Z".into(), state: docket_core::steps::State::Open,
        reason: None, resolved: None, remote_id: None, details: None,
    };
    model.steps.insert(root.clone(), vec![step]);
    shell.model = Some(model);
    shell.set_builds(if page == "failed-658" {
        Err(std::io::Error::other("Herdr unavailable"))
    } else {
        Ok(docket_core::herdr::Snapshot::default())
    });
    let mut s = Session::with_shell(shell, dir, width.into(), height).on_list();
    if width == 658 {
        s.hit("Decisions");
    }
    s.hit("Pull requests");
    s.draw();
    s.ask_named(
        None,
        "builds/docket-dnc.37.17/brief.md",
        "Restore the selection after reconnecting?",
        ID,
        "Keep the current photo if you picked another one while the monitor was unplugged.",
    );
    s.shell.update(&mut s.app,|shell,cx|{
        let question=&mut shell.model.as_mut().unwrap().questions.get_mut(&root).unwrap()[0];
        question.header.id="docket-q-c98388d8c306c4a1".into();
        question.ask="When the external display reconnects, should the library restore the old selection even if you’ve moved to a different album on the laptop?".into();
        buttons::album(&mut shell.pulls, &root, cx.background_executor().now());
    });
    s.draw();
    if !page.starts_with("reader") && width == 1198 {
        s.shell
            .update(&mut s.app, |shell, _| shell.set_split(Some(47)).unwrap());
        s.draw();
        if page == "step-1198" {
            s.hit("Your steps");
        }
        if page == "question-1198" {
            s.hit("Questions");
        }
        s.draw();
        return s;
    }
    s.hit("Questions");
    if width == 658 {
        s.hit("Tickets");
    }
    if width == 1198 {
        s.shell
            .update(&mut s.app, |shell, _| shell.set_split(Some(72)).unwrap());
        s.draw();
    }
    s.hit("List");
    s.hit(ID);
    s.bounds("reader panel");
    s
}
#[test]
fn unsupported_launcher_hides_chat_on_the_review_cards() {
    let home = tempfile::tempdir().unwrap();
    stub(home.path(), "echo '  --global  start a coordinator'");
    let launcher = home.path().join("coordinator-start");
    fs::rename(home.path().join("gh"), &launcher).unwrap();

    for page in ["pull-1198", "question-1198", "step-1198"] {
        let mut s = fixture(page, 1198, 900.);
        let chat = "Chat about this";
        s.bounds(chat);
        s.shell.update(&mut s.app, |shell, cx| {
            let model = shell.model.as_mut().unwrap();
            model.routing.coordinator_start = Some(launcher.clone());
            shell.chats = crate::issue_chat::Chats::startup(home.path());
            shell.chats.configure(model, cx);
        });
        s.app.run_until_parked();
        s.draw();
        assert!(!s.visible(chat), "{page}");
        s.bounds("Issue chat unavailable.");
        s.bounds("Install coordinator-start with --issue support, then reopen Docket.");
        s.shell.update(&mut s.app, |shell, _| {
            shell.chat_fixture(ID, "failed-658");
        });
        s.draw();
        assert!(!s.visible("Retry chat"), "{page}");
        s.shell.update(&mut s.app, |shell, _| {
            shell.chat_fixture(ID, "step-1198");
        });
        s.draw();
        s.bounds("Open chat");
    }
}

#[test]
fn hanging_launcher_does_not_hold_up_the_frame_or_show_a_pending_notice() {
    let home = tempfile::tempdir().unwrap();
    stub(
        home.path(),
        "test \"$*\" = --help || exit 2\necho '  --issue TICKET'\nexec /bin/sleep 8",
    );
    let mut s = fixture("step-1198", 1198, 900.);
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        model.routing.coordinator_start = Some(home.path().join("gh"));
        shell.chats = crate::issue_chat::Chats::startup(home.path());
        shell.chats.configure(model, cx);
    });
    // Draw before draining tasks: GPUI's headless test dispatcher runs its
    // background executor on the calling thread, unlike the desktop window.
    s.app.update(|cx| cx.set_global(super::Targets::default()));
    s.app
        .update_window(s.handle.into(), |_, window, cx| window.draw(cx).clear(cx))
        .unwrap();
    assert!(!s.visible("Issue chat unavailable."));
    assert!(!s.visible("Chat about this"));

    s.app.run_until_parked();
    s.draw();
    s.bounds("Issue chat unavailable.");
    assert!(!s.visible("Chat about this"));
}

fn install_chat_declaration(s: &mut Session, bin: &std::path::Path) -> tempfile::TempDir {
    #[derive(serde::Serialize)]
    struct Declaration {
        version: u64,
        executable: std::path::PathBuf,
        issue_chat: bool,
    }
    let home = tempfile::tempdir().unwrap();
    let declaration = issue_chat_declaration_path(home.path());
    fs::create_dir_all(declaration.parent().unwrap()).unwrap();
    let launcher = bin.join("coordinator-start");
    save(
        declaration.clone(),
        serde_json::to_vec(&Declaration {
            version: 1,
            executable: launcher.clone(),
            issue_chat: true,
        })
        .unwrap(),
    )
    .unwrap();
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        model.routing.coordinator_start = Some(launcher);
        model
            .routing
            .coordinator_starts
            .insert(root.clone(), bin.join("herdr-app"));
        shell.chats = crate::issue_chat::Chats::startup(home.path());
        shell.chats.configure(model, cx);
    });
    s.draw();
    assert!(!s.visible("Chat about this"));
    s.bounds("Issue chat unavailable.");
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        model.routing.coordinator_start = None;
        model.routing.coordinator_starts.remove(&root);
        shell.chats.configure(model, cx);
    });
    save(declaration, r#"{"version":1}"#).unwrap();
    home
}

#[test]
fn review_question_labels_chat_before_and_after_opening_it() {
    if !super::wake::isolated_case(
        "review_question_labels_chat_before_and_after_opening_it",
        "input_tests::chat::review_question_labels_chat_before_and_after_opening_it",
    ) {
        return;
    }
    let mut s = fixture("question-1198", 1198, 960.);
    s.shell
        .update(&mut s.app, |shell, _| shell.set_split(Some(99)).unwrap());
    s.draw();
    let bin = std::env::temp_dir();
    let root = s.dir.path().join("alpha");
    save(bin.join("root"), root.to_str().unwrap()).unwrap();
    install_chat_stubs(&bin);
    let _home = install_chat_declaration(&mut s, &bin);
    s.draw();

    let captures = std::env::var_os("CHAT_SHOTS");
    if let Some(dir) = &captures {
        s.save_offscreen_fixture(dir, "question-narrow");
    }
    let menu = "More actions for docket-q-c98388d8c306c4a1";
    let trigger = s.bounds(menu);
    let accept = s.bounds("Accept");
    let start = s.bounds("Chat about this");
    assert!(start.size.width > gpui::px(32.));
    assert!(start.right() < trigger.left() && trigger.right() < accept.left());
    assert!(start.top() < accept.center().y && accept.center().y < start.bottom());
    s.click_target("Chat about this");
    s.draw();
    assert!(!s.visible("Chat about this"));
    let open = s.bounds("Open chat");
    assert!(open.size.width > gpui::px(32.));
    assert!(open.right() < s.bounds(menu).left());
    let accept = s.bounds("Accept");
    assert!(open.top() < accept.center().y && accept.center().y < open.bottom());
    if let Some(dir) = &captures {
        s.save_offscreen_fixture(dir, "question-narrow-running");
    }
    s.click_target("Open chat");
    s.draw();
    assert_eq!(
        fs::read_to_string(bin.join("calls")).unwrap(),
        "start\ndo agent.focus --terminal t7\ndo agent.focus --terminal t7\n"
    );
}

#[test]
fn issue_chat() {
    if super::wake::isolated_case("issue_chat", "input_tests::chat::issue_chat") {
        start_and_focus_chat(true);
    }
}

#[test]
fn issue_chat_without_declaration() {
    if super::wake::isolated_case(
        "issue_chat_without_declaration",
        "input_tests::chat::issue_chat_without_declaration",
    ) {
        start_and_focus_chat(false);
    }
}

fn install_chat_stubs(bin: &std::path::Path) {
    for (name, body) in [
        // The isolated PATH includes /usr/bin but not macOS's /bin/cat or /bin/rm.
        ("cat", "exit 127"),
        ("rm", "exit 127"),
        (
            "hc",
            r#"cd "$TMPDIR"
[ ! -f offline ] || exit 1
case "$1 $2" in
'ls --json') if test -f chat; then echo '{"terminals":[{"address":"t7","state":"live"}]}'; else echo '{"terminals":[]}'; fi;;
'get t7') printf '{"address":"t7","state":"live","cwd":"%s","labels":{"ticket":"docket-dnc.37.17","role":"issue-chat","herdr.space":"alpha"},"status":{"state":"working"}}' "$(/bin/cat root)";;
*) exit 2;; esac"#,
        ),
        (
            "coordinator-start",
            r#"if test "$*" = '--help'; then
    echo help >> "$TMPDIR/help-calls"
    echo '  --issue TICKET'
    exit 0
fi
cd "$TMPDIR"
test "$1" = "$(/bin/cat root)" && test "$*" = "$1 --issue docket-dnc.37.17 --headless --json" || exit 2
echo start >> calls
touch chat
echo '{"chat":{"address":"t7","role":"issue-chat","ticket":"docket-dnc.37.17"}}'"#,
        ),
        // A fresh terminal isn't adopted yet on the first focus: exit 1, as Herdr does.
        (
            "herdr-app",
            r#"echo "$*" >> "$TMPDIR/calls"
if test -f "$TMPDIR/pending"; then /bin/rm -f "$TMPDIR/pending"; exit 1; fi"#,
        ),
    ] {
        stub(bin, body);
        fs::rename(bin.join("gh"), bin.join(name)).unwrap();
    }
}

fn start_and_focus_chat(declared: bool) {
    let bin = std::env::temp_dir();
    let mut s = fixture("reader-658", 658, 1200.);
    let root = s.dir.path().join("alpha");
    save(bin.join("root"), root.to_str().unwrap()).unwrap();
    install_chat_stubs(&bin);
    let home = if declared {
        install_chat_declaration(&mut s, &bin)
    } else {
        let home = tempfile::tempdir().unwrap();
        s.shell.update(&mut s.app, |shell, cx| {
            let model = shell.model.as_mut().unwrap();
            shell.chats = crate::issue_chat::Chats::startup(home.path());
            shell.chats.configure(model, cx);
            model.routing.coordinator_start = Some(bin.join("coordinator-start"));
            shell.chats.configure(model, cx);
        });
        s.app.run_until_parked();
        s.shell.update(&mut s.app, |shell, cx| {
            let model = shell.model.as_mut().unwrap();
            model.routing.coordinator_start = None;
            shell.chats.configure(model, cx);
        });
        home
    };
    s.draw();
    if declared {
        assert!(!bin.join("help-calls").exists());
    } else {
        assert_eq!(
            fs::read_to_string(bin.join("help-calls")).unwrap(),
            "help\n"
        );
    }
    assert!(!s.visible("Issue chat unavailable."));
    save(bin.join("offline"), "").unwrap();
    s.bounds("Chat about this");
    // Chat remains reachable after Close in the ticket reader.
    for _ in 0..2 {
        super::kit::key(&mut s, "tab");
    }
    super::kit::key(&mut s, "enter");
    s.draw();
    s.bounds("Retry chat");
    s.bounds(docket_core::issue_chat::OFFLINE);
    assert!(!bin.join("calls").exists());
    fs::remove_file(bin.join("offline")).unwrap();
    // An older launcher or a reply for the owner chat must never focus anything.
    for reply in [
        "exit 2",
        r#"echo '{"chat":{"address":"t1","role":"owner-chat","ticket":"docket-dnc.37.17"}}'"#,
    ] {
        stub(&bin, reply);
        let path = bin.join("gh");
        assert!(docket_core::issue_chat::open(&root, ID, Some(&path)).is_err());
        assert!(!bin.join("calls").exists());
    }
    save(bin.join("pending"), "").unwrap();
    s.hit("Retry chat");
    s.draw();
    s.bounds("Open chat");
    s.hit("Open chat");
    s.draw();
    if !declared {
        let path = issue_chat_declaration_path(home.path());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        save(path, r#"{"version":1}"#).unwrap();
    }
    s.shell.update(&mut s.app, |shell, _| {
        shell.chats = crate::issue_chat::Chats::startup(home.path());
        shell.chat_fixture(ID, "step-1198");
    });
    s.draw();
    s.bounds("Issue chat unavailable.");
    s.hit("Open chat");
    s.draw();
    fs::remove_file(bin.join("chat")).unwrap();
    s.hit("Open chat");
    s.draw();
    assert!(!s.visible("Retry chat"));
    assert_eq!(
        fs::read_to_string(bin.join("calls")).unwrap(),
        concat!(
            "start\ndo agent.focus --terminal t7\ndo agent.focus --terminal t7\n",
            "do agent.focus --terminal t7\ndo agent.focus --terminal t7\n"
        )
    );
}
#[test]
fn chat_round() {
    let Some(folder) = std::env::var_os("CHAT_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(folder);
    for (page, width, height) in [
        ("reader-658", 658, 1200.),
        ("reader-1198", 1198, 1158.),
        ("question-1198", 1198, 900.),
        ("step-1198", 1198, 900.),
        ("pull-1198", 1198, 900.),
        ("starting-658", 658, 910.),
        ("failed-658", 658, 910.),
    ] {
        let mut s = fixture(page, width, height);
        s.shell
            .update(&mut s.app, |shell, _| shell.chat_fixture(ID, page));
        fs::create_dir_all(dir.join(page)).unwrap();
        {
            s.draw();
            let bytes = s.shell.update(&mut s.app, |shell, cx| {
                shell.scale = 1.;
                shell.graph.capture_motion = Some(cx.reduce_motion());
                let (reply, bytes) = shell.request(Request::Shot);
                shell.graph.capture_motion = None;
                assert!(!bytes.is_empty(), "{reply:?}");
                bytes
            });
            save(dir.join(page).join("after.png"), bytes).unwrap();
        }
    }
}

#[test]
fn focus_failure_shows_a_short_line_and_the_reason_in_the_info_icon_tooltip() {
    let line = "Could not bring the chat forward.";
    let why = "Herdr said: herdr-app exited with code 3: socket closed. Open Herdr, then press Retry chat.";
    for (page, width, height) in [("reader-658", 658, 1200.), ("reader-1198", 1198, 1158.)] {
        focus_failure_card(page, width, height, line, why);
    }
}

fn focus_failure_card(page: &str, width: u16, height: f32, line: &str, why: &str) {
    use crate::issue_chat::{Event, Reason};
    let mut s = fixture(page, width, height);
    let fail = |s: &mut Session, reason: Reason| {
        s.shell.update(&mut s.app, |shell, cx| {
            let key = (shell.repo().unwrap().root.clone(), ID.to_owned());
            shell.chats.advance(&key, Event::Press, None);
            shell.chats.advance(&key, Event::Error, Some(reason));
            cx.notify();
        });
        s.draw();
    };
    // A reason with no tooltip text has no icon.
    fail(
        &mut s,
        Reason {
            line: line.into(),
            why: None,
        },
    );
    s.bounds(line);
    assert!(!s.visible("Why this happened"));
    fail(
        &mut s,
        Reason {
            line: line.into(),
            why: Some(why.into()),
        },
    );
    s.bounds(line);
    assert!(!s.visible(&format!("Tooltip {why}")));
    let icon = s.bounds("Why this happened");
    assert!(icon.left() >= s.bounds(line).right());
    s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
        position: icon.center(),
        ..Default::default()
    }));
    s.app.advance_clock(std::time::Duration::from_secs(1));
    s.draw();
    assert!(s.visible(&format!("Tooltip {why}")));
    // The open tooltip sits above the line and icon, clear of both.
    let tip = s.bounds(&format!("Tooltip {why}"));
    assert!(tip.bottom() <= s.bounds(line).top(), "{tip:?}");
    assert!(
        tip.bottom() <= s.bounds("Why this happened").top(),
        "{tip:?}"
    );
    s.bounds("Retry chat");
}
