use super::*;

fn resize(s: &mut Session, width: f32) {
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            w.resize(size(px(width), px(720.)));
            w.bounds_changed(cx);
        })
        .unwrap();
    s.draw();
}

fn press_key(s: &mut Session, key: &'static str) {
    s.list_key(key);
    s.dispatch(PlatformInput::KeyUp(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(key).unwrap(),
    }));
    s.draw();
}

#[test]
fn sidebar_narrow_toggle_dismissal_resize_and_keyboard() {
    let mut s = Session::sized(900., 720.);
    s.ask(None);
    let wide = s.bounds("Project sidebar");
    assert!(!s.visible("Open project sidebar"));
    resize(&mut s, 899.);
    assert!(!s.visible("Project sidebar"));
    let trigger = s.bounds("Open project sidebar");
    assert!(trigger.right() <= s.bounds("Board").left());
    s.click_target("Open project sidebar");
    assert_eq!(s.bounds("Project sidebar"), wide);
    assert!(s.bounds("Open Review desk").top() < s.bounds("All projects tab").top());
    s.list_key("escape");
    assert!(!s.visible("Project sidebar"));
    press_key(&mut s, "enter");
    s.bounds("Project sidebar");
    s.list_key("shift-tab"); // Needs you wraps to the bottom of the open sidebar.
    press_key(&mut s, "space");
    let menu = s.bounds("Projects filter");
    assert!(menu.bottom() < s.bounds("Project picker").top());
    for key in ["b", "e", "t", "a", "enter"] {
        s.list_key(key);
    }
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    assert!(!s.visible("Project sidebar") && !s.visible("Projects filter"));

    press_key(&mut s, "space");
    s.bounds("Project sidebar");
    s.click(650., 320.);
    assert!(!s.visible("Project sidebar"));
    s.click_target("Open project sidebar");
    s.click_target("All projects tab");
    assert!(s.state().all_projects);
    assert!(!s.visible("Project sidebar"));
    press_key(&mut s, "enter");
    s.list_key("tab");
    s.list_key("down");
    assert!(
        s.state().all_projects,
        "arrows move focus without switching project"
    );
    press_key(&mut s, "enter");
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    assert!(!s.state().all_projects && !s.visible("Project sidebar"));
    resize(&mut s, 900.);
    assert_eq!(s.bounds("Project sidebar"), wide);
    resize(&mut s, 899.);
    assert!(!s.visible("Project sidebar"));
}

#[test]
fn projects_menu_offers_chat_for_each_project_without_switching_scope() {
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 720.);
        s.shell.update(&mut s.app, |shell, _| {
            let mut observed = docket_core::herdr::Snapshot::default();
            observed.builds = vec!["test-1".into(), "other-1".into()];
            shell.set_builds(Ok(observed));
        });
        s.open_project_picker();
        s.list_key("down");
        assert!(s.bounds("Settings alpha").right() <= s.bounds("Pin alpha").left());
        assert!(s.bounds("Pin alpha").right() <= s.bounds("Chat alpha").left());
        s.bounds("Chat beta");
        assert!(s.bounds("Menu keys").bottom() < s.bounds("2 building").top());
        assert_eq!(s.state().repo.as_deref(), Some("alpha"));
        if let Some(dir) = std::env::var_os("DOCKET_PROJECT_CHAT_SHOTS") {
            s.save_offscreen_fixture(&dir, &format!("project-chat-menu-{width}"));
            s.list_key("escape");
            s.hit("List");
            s.show_project_sidebar();
            s.save_offscreen_fixture(&dir, &format!("no-bottom-bar-{width}"));
        }
    }
}

#[test]
fn project_chat_launches_in_the_target_main_checkout_then_reuses_it() {
    use crate::pulls::tests::stub;
    use std::{env, process::Command};
    if !isolated_herdr_case(
        "project-chat",
        "input_tests::sidebar::project_chat_launches_in_the_target_main_checkout_then_reuses_it",
    ) {
        return;
    }
    let mut s = Session::open();
    let bin = env::temp_dir();
    let beta = s.dir.path().join("beta").canonicalize().unwrap();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&beta)
            .status()
            .unwrap()
            .success()
    );
    record_project_chat_commands(&bin, &beta);
    let store = docket_core::model_defaults::Store::open().unwrap();
    let current = store.read().unwrap();
    let mut next = current.clone();
    next.chats = docket_core::model_defaults::SONNET.into();
    store
        .save(
            &current,
            &next,
            &docket_core::model_defaults::Catalog::discover(),
        )
        .unwrap();

    // A second window cannot launch while the first holds the main-checkout lock.
    let lock = fs::File::open(&beta).unwrap();
    lock.try_lock().unwrap();
    s.open_project_picker();
    s.hit("Chat beta");
    s.bounds("This project’s chat is already opening.");
    assert!(!bin.join("launch-args").exists());
    drop(lock);

    s.hit("Chat beta");
    fs::File::create_new(bin.join("stale-other-chat")).unwrap();
    s.hit("Chat beta");
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    let args = fs::read_to_string(bin.join("launch-args")).unwrap();
    assert_eq!(args.lines().filter(|line| *line == "run").count(), 1);
    assert!(args.contains(&format!(
        "--cwd\n{}\n--label\nrole=owner-chat\n",
        beta.display()
    )));
    assert!(args.contains("\n--label\nherdr.space=beta\n"));
    assert!(args.contains("\nclaude\n--model\nclaude-sonnet-5-5\n"));
    assert!(args.contains("You are owner-chat."));
    assert_eq!(
        fs::read_to_string(bin.join("focus"))
            .unwrap()
            .lines()
            .count(),
        2
    );

    fs::remove_file(bin.join("launched")).unwrap();
    fs::remove_file(bin.join("launch-args")).unwrap();
    fs::File::create_new(bin.join("old-pi")).unwrap();
    stub(&bin, "exit 0");
    fs::rename(bin.join("gh"), bin.join("pi")).unwrap();
    store
        .save(
            &next,
            &current,
            &docket_core::model_defaults::Catalog::discover(),
        )
        .unwrap();
    s.hit("Chat beta");
    let args = fs::read_to_string(bin.join("launch-args")).unwrap();
    assert!(args.contains("\n--label\nsession-agent=pi\n"));
    assert!(args.contains(
        "\npi\n--model\nprovider/model\n--session-id\naaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa\n"
    ));
}

#[test]
fn project_chat_leaves_a_restored_shell_with_background_work_alive() {
    use crate::pulls::tests::stub;
    use std::{env, process::Command};
    if !isolated_herdr_case(
        "recover-project-chat",
        "input_tests::sidebar::project_chat_leaves_a_restored_shell_with_background_work_alive",
    ) {
        return;
    }
    let mut s = Session::open();
    let bin = env::temp_dir();
    let beta = s.dir.path().join("beta").canonicalize().unwrap();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&beta)
            .status()
            .unwrap()
            .success()
    );
    record_project_chat_commands(&bin, &beta);
    stub(&bin, "exit 0");
    fs::rename(bin.join("gh"), bin.join("pi")).unwrap();
    fs::File::create_new(bin.join("restored")).unwrap();
    // The background job is not visible in the foreground Herdr reports.
    fs::File::create_new(bin.join("background-job")).unwrap();

    s.open_project_picker();
    s.hit("Chat beta");
    assert!(
        !bin.join("closed").exists(),
        "closing the shell would hang up its background job"
    );
    assert_eq!(fs::read_to_string(bin.join("background-job")).unwrap(), "");
    assert!(!bin.join("launch-args").exists());
    s.bounds("Chat is not running in t66. When it’s safe, close that terminal in Herdr and try Chat again.");
    if let Some(dir) = env::var_os("DOCKET_PROJECT_CHAT_SHOTS") {
        s.save_offscreen_fixture(dir, "project-chat-restored-shell");
    }

    // The owner closes the terminal in Herdr; the next Chat can recover its history.
    fs::rename(bin.join("restored"), bin.join("old-pi")).unwrap();
    s.hit("Chat beta");
    let args = fs::read_to_string(bin.join("launch-args")).unwrap();
    assert!(args.contains(
        "\npi\n--model\nprovider/model\n--session-id\naaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa\n"
    ));
    assert_eq!(
        fs::read_to_string(bin.join("focus")).unwrap(),
        "do agent.focus --terminal t66\ndo agent.focus --terminal t77\n"
    );
}

fn record_project_chat_commands(bin: &std::path::Path, beta: &std::path::Path) {
    use crate::pulls::tests::stub;
    use std::io::Write as _;
    fs::File::create_new(bin.join("project"))
        .unwrap()
        .write_all(beta.as_os_str().as_encoded_bytes())
        .unwrap();
    stub(bin, "exit 0");
    fs::rename(bin.join("gh"), bin.join("claude")).unwrap();
    stub(
        bin,
        r#"
repo=$(/bin/cat "$TMPDIR/project")
case "$*" in
  'ls --all --label role=owner-chat --json')
    if test -f "$TMPDIR/old-pi"; then
      echo '{"terminals":[{"address":"t65","state":"finished"},{"address":"t66","state":"finished"}]}'
    else
      echo '{"terminals":[]}'
    fi ;;
  'ls --label role=coordinator --json') echo '{"terminals":[]}' ;;
  'ls --label role=owner-chat --json')
    if test -f "$TMPDIR/stale-other-chat" && test ! -f "$TMPDIR/stale-observed"; then
      echo '{"terminals":[{"address":"t70","state":"live"},{"address":"t77","state":"live"}]}'
    elif test -f "$TMPDIR/launched"; then
      echo '{"terminals":[{"address":"t77","state":"live"}]}'
    elif test -f "$TMPDIR/restored" && test ! -f "$TMPDIR/closed"; then
      echo '{"terminals":[{"address":"t66","state":"live"}]}'
    else
      echo '{"terminals":[]}'
    fi ;;
  'get t65 --json') exit 3 ;;
  'get t66 --json')
    labels='{"role":"owner-chat","herdr.space":"beta","session-agent":"pi","session-model":"provider/model","session":"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"}'
    if test ! -f "$TMPDIR/restored" || test -f "$TMPDIR/closed"; then
      printf '{"address":"t66","state":"finished","cwd":"%s","signal":1,"exit_code":null,"finished_ms":123,"labels":%s}\n' "$repo" "$labels"
    else
      printf '{"address":"t66","state":"live","cwd":"%s","labels":%s,"pid":1200,"argv":["zsh"],"foreground":{"pid":1200,"name":"zsh","argv":["zsh"]}}\n' "$repo" "$labels"
    fi ;;
  'kill t66 --json')
    : > "$TMPDIR/closed"
    printf 'hangup' > "$TMPDIR/background-job"
    echo '{}' ;;
  'get t70 --json')
    : > "$TMPDIR/stale-observed"
    printf '{"address":"t70","state":"finished","cwd":"%s/other","labels":{"role":"owner-chat"}}\n' "$TMPDIR" ;;
  'get t77 --json')
    printf '{"address":"t77","state":"live","cwd":"%s","labels":{"role":"owner-chat","herdr.space":"beta"}}\n' "$repo" ;;
  run\ *)
    printf '%s\n' "$@" >> "$TMPDIR/launch-args"
    : > "$TMPDIR/launched"
    echo '{"address":"t77"}' ;;
  *) exit 1 ;;
esac"#,
    );
    fs::rename(bin.join("gh"), bin.join("hc")).unwrap();
    stub(
        bin,
        r#"case "$*" in 'do agent.focus --terminal t66'|'do agent.focus --terminal t77') ;; *) exit 1 ;; esac
printf '%s\n' "$*" >> "$TMPDIR/focus""#,
    );
    fs::rename(bin.join("gh"), bin.join("herdr-app")).unwrap();
}

#[test]
fn project_chat_starts_separate_chats_for_checkouts_with_the_same_name() {
    use std::{env, process::Command};
    if !isolated_herdr_case(
        "same-project-name-chat",
        "input_tests::sidebar::project_chat_starts_separate_chats_for_checkouts_with_the_same_name",
    ) {
        return;
    }
    let bin = env::temp_dir().canonicalize().unwrap();
    let left = bin.join("left/docket");
    let right = bin.join("right/docket");
    for root in [&left, &right] {
        fs::create_dir_all(root).unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
    }
    record_same_name_chat_commands(&bin);
    for root in [&left, &right, &left, &right] {
        docket_core::herdr::owner_chat::open_project_chat(root).unwrap();
    }
    assert_eq!(fs::read_to_string(bin.join("t77-space")).unwrap(), "docket");
    assert_eq!(fs::read_to_string(bin.join("t78-space")).unwrap(), "sp3");
    fs::copy(bin.join("t78"), bin.join("t79")).unwrap();
    fs::copy(bin.join("t78-space"), bin.join("t79-space")).unwrap();
    let duplicate = docket_core::herdr::owner_chat::open_project_chat(&right).unwrap_err();
    assert_eq!(
        duplicate.to_string(),
        "More than one live project chat in Herdr"
    );
    assert_eq!(
        fs::read_to_string(bin.join("focus")).unwrap(),
        "t77\nt78\nt77\nt78\n"
    );
}

fn record_same_name_chat_commands(bin: &std::path::Path) {
    use crate::pulls::tests::stub;
    stub(bin, "exit 0");
    fs::rename(bin.join("gh"), bin.join("claude")).unwrap();
    stub(
        bin,
        r#"
case "$*" in
  'ls --label role=coordinator --json')
    echo '{"terminals":[{"address":"t90","state":"live"},{"address":"t91","state":"live"},{"address":"t92","state":"live"}]}' ;;
  'get t90 --json')
    printf '{"address":"t90","state":"live","cwd":"%s/right/docket","labels":{"role":"coordinator","herdr.space":"sp3"}}\n' "$TMPDIR" ;;
  'get t91 --json'|'get t92 --json')
    printf '{"address":"%s","state":"live","cwd":"%s/left/docket","labels":{"role":"coordinator","herdr.space":"space-%s"}}\n' "$2" "$TMPDIR" "$2" ;;
  'ls --all --label role=owner-chat --json') echo '{"terminals":[]}' ;;
  'ls --label role=owner-chat --json')
    printf '{"terminals":['
    sep=''
    for address in t77 t78 t79; do
      test -f "$TMPDIR/$address" || continue
      printf '%s{"address":"%s","state":"live"}' "$sep" "$address"
      sep=,
    done
    echo ']}' ;;
  'get t77 --json'|'get t78 --json'|'get t79 --json')
    cwd=$(/bin/cat "$TMPDIR/$2")
    space=$(/bin/cat "$TMPDIR/$2-space")
    printf '{"address":"%s","state":"live","cwd":"%s","labels":{"role":"owner-chat","herdr.space":"%s"}}\n' "$2" "$cwd" "$space" ;;
  run\ *)
    shift
    cwd='' name='' space='' role=''
    while test "$#" -gt 0; do
      case "$1" in
        --cwd) cwd=$2; shift ;;
        --name) name=$2; shift ;;
        --label)
          case "$2" in herdr.space=*) space=${2#herdr.space=} ;; role=*) role=${2#role=} ;; esac
          shift ;;
        --) break ;;
      esac
      shift
    done
    if test -n "$name"; then
      test ! -e "$TMPDIR/name-$name" || { echo '{"error":"name_taken"}'; exit 1; }
      : > "$TMPDIR/name-$name"
    fi
    case "$cwd" in
      */left/docket) address=t77 ;;
      */right/docket) address=t78 ;;
      *) exit 1 ;;
    esac
    test "$role" = owner-chat || exit 1
    printf '%s' "$cwd" > "$TMPDIR/$address"
    printf '%s' "$space" > "$TMPDIR/$address-space"
    printf '{"address":"%s"}\n' "$address" ;;
  *) exit 1 ;;
esac"#,
    );
    fs::rename(bin.join("gh"), bin.join("hc")).unwrap();
    stub(
        bin,
        r#"case "$*" in 'do agent.focus --terminal t77'|'do agent.focus --terminal t78') printf '%s\n' "$4" >> "$TMPDIR/focus" ;; *) exit 1 ;; esac"#,
    );
    fs::rename(bin.join("gh"), bin.join("herdr-app")).unwrap();
}

#[test]
fn project_chat_reports_unreachable_herdr_without_switching_projects() {
    let mut s = Session::open();
    let beta = s.dir.path().join("beta");
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&beta)
            .status()
            .unwrap()
            .success()
    );
    s.open_project_picker();
    s.hit("Chat beta");
    assert!(s.app.update(|cx| {
        cx.global::<Targets>()
            .0
            .keys()
            .any(|label| label.starts_with("Cannot reach Herdr to open Chat:"))
    }));
    assert_eq!(s.state().repo.as_deref(), Some("alpha"));
    s.hit("Choose beta");
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
}

#[test]
fn live_build_count_and_no_bottom_bar_on_any_tab() {
    for width in [658., 1198.] {
        let mut s = Session::sized(width, 720.);
        for labels in [
            vec![],
            vec!["test-1,test-2", "other-1"],
            vec!["other-1"],
            vec![],
        ] {
            let mut snapshot = docket_core::herdr::Snapshot::default();
            snapshot.builds = labels.iter().map(|label| (*label).to_owned()).collect();
            s.shell.update(&mut s.app, |shell, cx| {
                shell.set_builds(Ok(snapshot));
                cx.notify();
            });
            s.draw();
            for tab in ["Board", "List", "Graph"] {
                s.hit(tab);
                assert!(!s.visible("footer panel"));
                s.show_project_sidebar();
                if labels.is_empty() {
                    assert!(!s.visible("Building count"));
                } else {
                    let count = s.bounds(&format!("{} building", labels.len()));
                    assert!(count.bottom() <= s.bounds("Project picker").top());
                }
                if width < 900. {
                    s.list_key("escape");
                }
            }
        }
    }
}

#[test]
fn sidebar_opens_needs_you_when_the_count_is_zero() {
    let mut s = needs_you::local_count_fixture();
    assert_eq!(s.bounds("Needs you"), s.bounds("Open Review desk"));
    assert!(!s.visible("0 needs you"));
    s.click_target("Open Review desk");
    assert!(s.state().all_projects);
    s.assert_desk_count(0);
}

#[test]
fn sidebar_keeps_pinned_waiting_and_current_projects() {
    let mut s = Session::open();
    assert!(s.visible("Sidebar project alpha") && !s.visible("Sidebar project beta"));
    let beta = s.dir.path().join("beta");
    s.shell.update(&mut s.app, |shell, cx| shell.pin(&beta, cx));
    s.draw();
    s.bounds("Sidebar project beta");
    s.shell.update(&mut s.app, |shell, cx| shell.pin(&beta, cx));
    s.draw();
    assert!(!s.visible("Sidebar project beta"));

    s.ask(None);
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        let question = model.questions.remove(&s.dir.path().join("alpha")).unwrap();
        model.questions.insert(beta, question);
        cx.notify();
    });
    s.draw();
    s.bounds("Sidebar beta badge 1");
    s.click_target("Sidebar project beta");
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    assert!(!s.visible("Sidebar project alpha"));
}

#[test]
fn sidebar_shows_a_parked_project_only_while_it_is_current() {
    let mut s = Session::open();
    let beta = s.dir.path().join("beta");
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model.as_mut().unwrap().parked.insert(beta);
        cx.notify();
    });
    s.draw();
    assert!(!s.visible("Sidebar project beta"));
    s.open_project_picker();
    s.click_target("Choose beta");
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    assert!(!s.state().all_projects);
    s.bounds("Sidebar project beta");
    if let Some(dir) = std::env::var_os("DOCKET_SIDEBAR_SHOTS") {
        s.save_offscreen_fixture(dir, "parked-current");
    }
    s.click_target("All projects tab");
    assert!(s.state().all_projects);
    assert!(!s.visible("Sidebar project beta"));
}

#[test]
fn sidebar_lists_a_project_with_only_a_failed_delivery() {
    let mut s = needs_you::local_count_fixture();
    let (store, id) = s.ask(None);
    let answer = store
        .respond(
            &store.show(&id).unwrap(),
            docket_core::question::Action::Accept,
        )
        .unwrap()
        .question;
    let alpha = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        shell.replace_question(&alpha, answer.clone());
        shell.queue_notice(&answer, &alpha, "The saved answer".into());
        shell.settle_notice(&id, Err("Coordinator offline".into()));
        cx.notify();
    });
    s.draw();
    s.open_project_picker();
    s.click_target("Choose beta");
    assert_eq!(s.state().repo.as_deref(), Some("beta"));
    s.bounds("1 needs you");
    assert!(
        s.visible("Sidebar project alpha"),
        "alpha still needs an answer delivered"
    );
    s.bounds("Sidebar alpha badge 1");
}

#[test]
fn sidebar_scrolls_only_the_project_rows() {
    let (mut shell, dir) = Session::fixture_shell();
    let model = shell.model.as_mut().unwrap();
    let mut roots = Vec::new();
    for i in 0..20 {
        let root = dir.path().join(format!(
            "project-{i:02}-with-a-name-too-long-to-fit-the-sidebar"
        ));
        fs::create_dir_all(root.join("tickets")).unwrap();
        model.add_repo(docket_core::Repository::load(&root).unwrap());
        roots.push(root);
    }
    let mut s = Session::with_shell(shell, dir, 1198., 490.);
    s.shell.update(&mut s.app, |shell, cx| {
        for root in roots {
            shell.pin(&root, cx);
        }
    });
    s.draw();
    let top = s.bounds("Open Review desk");
    let bottom = s.bounds("Project picker");
    let viewport = s.bounds("Sidebar project list");
    let last = "Sidebar project project-19-with-a-name-too-long-to-fit-the-sidebar";
    let last_before = s.bounds(last);
    assert!(last_before.top() > viewport.bottom());
    s.scroll_at(viewport.center().x.into(), -1200.);
    s.draw();
    let row = s.bounds(last);
    assert!(row.bottom() <= viewport.bottom() && row.right() <= viewport.right());
    assert_eq!(s.bounds("Open Review desk"), top);
    assert_eq!(s.bounds("Project picker"), bottom);
    if let Some(dir) = std::env::var_os("DOCKET_SIDEBAR_SHOTS") {
        s.save_offscreen_fixture(dir, "scrolled-projects");
    }
    s.click_target(last);
    assert_eq!(
        s.state().repo.as_deref(),
        Some("project-19-with-a-name-too-long-to-fit-the-sidebar")
    );
}

#[test]
fn sidebar_leaves_room_for_tickets_and_the_review_desk() {
    let mut s = topbar::sample(900.);
    s.click_target("Open Review desk");
    assert!(s.visible("Project sidebar") && s.visible("Review desk"));
    assert!(
        !s.visible("Divider"),
        "900px cannot fit the sidebar and both panes"
    );
    if let Some(dir) = std::env::var_os("DOCKET_SIDEBAR_SHOTS") {
        s.save_offscreen_fixture(dir, "900-review-desk");
    }
    s.click_target("Tickets");
    assert!(s.visible("docket-dnc.37"));
    if let Some(dir) = std::env::var_os("DOCKET_SIDEBAR_SHOTS") {
        s.save_offscreen_fixture(dir, "900-list");
    }
    resize(&mut s, 1200.);
    let start = s.bounds("Divider").center();
    s.press(start.x.into(), 350.);
    s.drag_to(450.);
    s.release(450., 350.);
    assert_eq!(s.bounds("Divider").center().x, px(758.)); // 210px sidebar + 548px ticket minimum.
}

#[test]
fn sidebar_stays_available_in_a_watched_project() {
    for width in [760., 1198.] {
        let mut s = Session::sized(width, 720.).on_list();
        s.shell.update(&mut s.app, |shell, cx| {
            let repos = &mut shell.model.as_mut().unwrap().repos;
            let [alpha, beta] = repos.as_mut_slice() else {
                panic!("fixture projects")
            };
            beta.health = crate::model::Health::Watched;
            let (alpha, beta) = (alpha.root.clone(), beta.root.clone());
            shell.pin(&alpha, cx);
            shell.pin(&beta, cx);
        });
        s.draw();
        s.show_project_sidebar();
        s.click_target("Sidebar project beta");
        assert_eq!(s.state().repo.as_deref(), Some("beta"));
        assert!(s.visible("Pull requests"));
        for tab in ["Board", "List", "Graph", "Your steps", "Questions"] {
            assert!(
                !s.visible(tab),
                "{tab} does not belong in a watched project"
            );
        }
        s.show_project_sidebar();
        s.bounds("Open Review desk");
        s.bounds("Project picker");
        if let Some(dir) = std::env::var_os("DOCKET_SIDEBAR_SHOTS") {
            s.save_offscreen_fixture(dir, &format!("watched-{width}"));
        }
        s.click_target("Sidebar project alpha");
        assert_eq!(s.state().repo.as_deref(), Some("alpha"));
        assert!(s.visible("List"));
    }
}

#[test]
fn sidebar_offscreen_pictures() {
    let Some(dir) = std::env::var_os("DOCKET_SIDEBAR_SHOTS") else {
        return;
    };
    let mut wide = topbar::sample(1390.);
    wide.hit("Board");
    wide.hit("Column Backlog");
    wide.save_offscreen_fixture(&dir, "wide-board");
    wide.click_target("Project picker");
    wide.save_offscreen_fixture(&dir, "wide-projects-menu");
    wide.list_key("escape");
    for view in ["List", "Graph"] {
        wide.hit(view);
        wide.save_offscreen_fixture(&dir, &format!("wide-{view}"));
    }
    let mut narrow = topbar::sample(760.);
    narrow.hit("Board");
    narrow.hit("Column Backlog");
    narrow.save_offscreen_fixture(&dir, "narrow-board");
    narrow.click_target("Open project sidebar");
    narrow.save_offscreen_fixture(&dir, "narrow-sidebar");
    for width in [901_u16, 899] {
        let mut s = topbar::sample(f32::from(width));
        for view in ["List", "Graph"] {
            s.hit(view);
            s.save_offscreen_fixture(&dir, &format!("{width}-{view}"));
        }
    }
}
