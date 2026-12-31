use super::*;

mod chips_evidence;
mod request_evidence;
mod running_hidden;

pub(super) fn watch_selected(s: &mut Session) {
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model.as_mut().unwrap().repos[shell.repo].health = crate::model::Health::Watched;
        cx.notify();
    });
    s.draw();
}

fn tickets(dir: &std::path::Path) {
    let write = |id: &str, text: String| {
        fs::File::create_new(dir.join(format!("{id}.md")))
            .unwrap()
            .write_all(text.replace("test-1", id).as_bytes())
            .unwrap();
    };
    for (epic, title) in [
        (37, "Project navigation and machine selection"),
        (38, "Decision history"),
        (39, "Build reports"),
        (40, "Project permissions"),
        (41, "Release notes"),
        (
            42,
            "Review changes across multiple worktrees before updating the local checkout on every machine",
        ),
    ] {
        let parent = format!("docket-dnc.{epic}");
        write(
            &parent,
            COMPLETE
                .replace("type: task", "type: epic")
                .replace("Read me", title),
        );
        let titles = match epic {
            38 => [
                "Group answered questions by project",
                "Link each decision to its original ticket",
                "Search archived decisions by author",
                "Keep filters when navigating back",
                "Restore the selected question and scroll position after opening the linked ticket in a different project and returning to the decision history",
            ],
            39 => {
                let mut tasks = ["Include verification results in reports"; 5];
                tasks[0] = "Show the build summary in the ticket reader";
                tasks
            }
            _ => [
                "Keep the selected project visible when switching machines",
                "Show outstanding requests in the header",
                "Remember the last open project",
                "Check keyboard shortcuts on Linux and macOS",
                "Verify that the project picker restores the last selected item when returning from another machine with a slow connection and several pending requests for review",
            ],
        };
        for (n, task) in (17..).zip(titles) {
            write(
                &format!("{parent}.{n}"),
                COMPLETE
                    .replace("parent: null", &format!("parent: {parent}"))
                    .replace("Read me", task),
            );
        }
    }
}

pub(super) fn sample(width: f32) -> Session {
    let mut s = Session::sized(width, if width < 900. { 826. } else { 835. }).on_list();
    s.ask_named(
        None,
        "The release notes include the new project shortcuts.",
        "Publish the updated shortcut guide?",
        "test-1.1",
        "Yes",
    );
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        let sample = model.questions.remove(&s.dir.path().join("alpha")).unwrap();
        model.repos.clear();
        for (name, count) in [
            ("skills", 3),
            ("herdr", 6),
            ("docket", 1),
            ("form-engine-next", 4),
            ("jazz", 2),
        ] {
            let root = s.dir.path().join(name);
            let dir = root.join("tickets");
            fs::create_dir_all(&dir).unwrap();
            assert!(
                std::process::Command::new("git")
                    .args(["init", "-q"])
                    .current_dir(&root)
                    .status()
                    .unwrap()
                    .success()
            );
            if name == "docket" {
                tickets(&dir);
            }
            model.add_repo(docket_core::Repository::load(&root).unwrap());
            model
                .questions
                .insert(root, sample.iter().cycle().take(count).cloned().collect());
        }
        shell.repo = 2;
        shell.selected = Some("docket-dnc.37.17".into());
        cx.notify();
    });
    s.draw();
    s
}

#[test]
fn topbar_capture() {
    let scratch = tempfile::tempdir().unwrap();
    let output = std::env::var_os("TOPBAR_OUTPUT")
        .map_or_else(|| scratch.path().to_path_buf(), std::path::PathBuf::from);
    for width in [658_u16, 1198] {
        let mut s = sample(f32::from(width));
        let png = s.shell.update(&mut s.app, |shell, _| {
            shell.scale = 1.;
            shell.shot().unwrap()
        });
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        let dir = output.join(format!("topbar-{width}"));
        fs::create_dir_all(&dir).unwrap();
        docket_platform::save_capture(&dir.join("window.png"), &png).unwrap();
    }
}

#[test]
fn board_project_picker_can_select_a_hidden_project_by_keyboard() {
    let mut s = sample(658.);
    s.click_target("Board");
    s.click_target("Project picker");
    assert!(s.visible("Choose jazz"));
    for key in ["j", "a", "z", "z"] {
        s.list_key(key);
    }
    s.list_key("enter");
    assert_eq!(s.state().repo.as_deref(), Some("jazz"));
    assert!(!s.state().all_projects);
    s.bounds("Project picker");
}

#[test]
fn normal_topbar_only_shows_this_machines_decisions() {
    for (width, height) in [(972., 595.), (1642., 685.)] {
        let mut s = Session::sized(width, height).on_list();
        s.ask(None);
        s.draw();
        s.bounds("Open Review desk");
        for retired in [
            "Local machine",
            "Machine tabs",
            "workshop",
            "tablet",
            "Add machine",
            "Pairing",
            "Start pairing",
        ] {
            assert!(!s.visible(retired), "{retired} at {width}×{height}");
        }
        s.click_target("Open Review desk");
        assert!(s.state().all_projects);
    }
}

#[test]
fn six_waiting_projects_keep_the_last_selection() {
    for width in [480., 520., 658., 1198.] {
        let mut s = Session::sized(width, 826.).on_list();
        s.ask(None);
        let names: Vec<_> = (0..6).map(|i| format!("{i:0>40}")).collect();
        s.shell.update(&mut s.app, |shell, cx| {
            let model = shell.model.as_mut().unwrap();
            let q = model.questions.remove(&s.dir.path().join("alpha")).unwrap();
            model.repos.clear();
            for name in &names {
                let root = s.dir.path().join(name);
                fs::create_dir_all(root.join("tickets")).unwrap();
                model.add_repo(docket_core::Repository::load(&root).unwrap());
                model.questions.insert(root, q.clone());
            }
            shell.repo = 5;
            cx.notify();
        });
        s.draw();
        let picker = s.bounds("Project picker");
        assert!(picker.right() <= px(width));
        assert!(s.bounds("Open Review desk").right() <= px(width));
        let current = names.last().unwrap();
        assert_eq!(s.state().repo.as_ref(), Some(current));
        s.click_target("Project picker");
        for name in &names {
            s.bounds(&format!("{name} badge 1"));
        }
        s.list_key("escape");
        assert_eq!(s.state().repo.as_ref(), Some(current));
    }
}

#[test]
fn selected_project_and_global_queue_share_one_header() {
    for width in [658., 1198.] {
        let mut s = sample(width);
        for label in ["Board", "List", "Graph"] {
            s.click_target(label);
            let picker = s.bounds("Project picker");
            let needs_you = s.bounds("Open Review desk");
            assert_eq!(picker.top(), needs_you.top());
            assert!(picker.right() < needs_you.left() && needs_you.right() <= px(width));
            assert!(!s.visible("Project scroller"));
            s.click_target("Project picker");
            assert!(s.bounds("Choose All projects").bottom() < s.bounds("Choose docket").top());
            s.click_target("Choose docket");
            assert_eq!(s.state().repo.as_deref(), Some("docket"));
        }
    }
}

#[derive(serde::Serialize)]
struct SeedRequest<'a> {
    root: &'a std::path::Path,
    prefix: &'a str,
    tickets: usize,
    requester: &'a str,
    state: &'a str,
}

pub(super) fn pending_request(root: &std::path::Path) -> docket_core::onboarding::Request {
    let raw = serde_json::to_string(&SeedRequest {
        root,
        prefix: "atl",
        tickets: 4,
        requester: "atlas-web",
        state: "Requested",
    })
    .unwrap();
    serde_json::from_str(&raw).unwrap()
}

#[test]
fn repo_request_count_fits_instead_of_clipping_inline_requests() {
    for width in [658., 1198.] {
        let mut s = sample(width);
        let requests =
            ["lookout", "papertrail"].map(|name| pending_request(&s.dir.path().join(name)));
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().requests = requests.into();
            cx.notify();
        });
        s.draw();

        assert!(
            s.visible("2 repo requests"),
            "{width}: two requests must fit as one count, not a strip of clipped review labels"
        );
        let count = s.bounds("2 repo requests");
        let pairing = s.bounds("Open Review desk");
        let picker = s.bounds("Project picker");
        assert!(count.left() > pairing.right() && count.right() <= px(width));
        assert!(picker.right() <= px(width));
        assert!(!s.visible("Review lookout") && !s.visible("Review papertrail"));
    }
}

#[test]
fn request_menu_aligns_to_its_trigger_and_opens_the_existing_review() {
    use crate::theme::Theme;
    use docket_platform::Appearance::{Dark, Light};

    for appearance in [Dark, Light] {
        for width in [658_u16, 1198] {
            let mut s = sample(f32::from(width));
            let request = pending_request(&s.dir.path().join("atlas-web"));
            s.shell.update(&mut s.app, |shell, cx| {
                let model = shell.model.as_mut().unwrap();
                model.theme = Theme::default().resolve(Some(appearance)).pinned();
                model.requests = vec![request];
                cx.notify();
            });
            s.draw();

            let review = s.bounds("1 repo request");
            let header = s.bounds("Ticket header");
            assert!(header.contains(&review.center()));
            assert!(s.bounds("Open Review desk").right() < review.left());
            assert!(review.right() <= header.right());

            s.hit("1 repo request");
            let panel = s.bounds("Repo requests menu");
            assert!(panel.top() >= review.bottom());
            assert!((panel.right() - review.right()).abs() <= px(1.));
            assert!(panel.left() >= px(0.) && panel.right() <= px(f32::from(width)));
            s.hit("1 repo request");
            assert!(!s.visible("Repo requests menu"));
            s.hit("1 repo request");
            s.hit("menu Review atlas-web");
            s.draw();
            assert!(s.visible("Add") && s.visible("Decline") && s.visible("Not now"));
            assert_eq!(s.state().repo.as_deref(), Some("docket"));
        }
    }
}

#[test]
fn request_menu_renders_without_repos_or_divider() {
    for width in [658_u16, 1198] {
        let mut s = sample(f32::from(width));
        let request = pending_request(&s.dir.path().join("atlas-web"));
        s.shell.update(&mut s.app, |shell, cx| {
            let model = shell.model.as_mut().unwrap();
            model.repos.clear();
            model.requests = vec![request];
            cx.notify();
        });
        s.draw();

        let review = s.bounds("1 repo request");
        assert!(s.bounds("Ticket header").contains(&review.center()));
        assert!(!s.visible("request divider"));

        s.hit("1 repo request");
        s.hit("menu Review atlas-web");
        s.draw();
        assert!(s.visible("Add") && s.visible("Decline") && s.visible("Not now"));
    }
}

#[test]
fn request_button_hides_without_local_requests() {
    let mut s = sample(1198.);
    assert!(!s.visible("1 repo request"));

    let request = pending_request(&s.dir.path().join("atlas-web"));
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model.as_mut().unwrap().requests = vec![request];
        cx.notify();
    });
    s.draw();
    assert!(s.visible("1 repo request") && !s.visible("request divider"));
    s.hit("1 repo request");
    assert!(s.visible("Repo requests menu"));
}

#[test]
fn request_menu_fits_many_projects_and_requests_and_keeps_keyboard_focus() {
    let mut s = Session::sized(1198., 826.).on_list();
    s.ask(None);
    let names: Vec<_> = (0..6).map(|i| format!("{i:0>40}")).collect();
    let long_request = pending_request(
        &s.dir
            .path()
            .join("very-long-repository-name-that-must-truncate-cleanly"),
    );
    let mut requests: Vec<_> = (0..48)
        .map(|i| pending_request(&s.dir.path().join(format!("demo-{i}"))))
        .collect();
    requests.push(long_request);
    let count_label = "49 repo requests";
    s.shell.update(&mut s.app, |shell, cx| {
        let model = shell.model.as_mut().unwrap();
        let q = model.questions.remove(&s.dir.path().join("alpha")).unwrap();
        model.repos.clear();
        for name in &names {
            let root = s.dir.path().join(name);
            fs::create_dir_all(root.join("tickets")).unwrap();
            model.add_repo(docket_core::Repository::load(&root).unwrap());
            model.questions.insert(root, q.clone());
        }
        shell.repo = 5;
        model.requests = requests;
        cx.notify();
    });
    s.draw();

    let review = s.bounds(count_label);
    let picker = s.bounds("Project picker");
    assert!(picker.right() < review.left() && review.right() <= px(1198.));
    assert_eq!(s.state().repo.as_ref(), names.last());

    s.hit(count_label);
    s.hit(count_label);
    s.draw();
    let tap = |s: &mut Session, key| {
        s.list_key(key);
        s.dispatch(PlatformInput::KeyUp(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(key).unwrap(),
        }));
        s.draw();
    };
    tap(&mut s, "enter");
    let menu = s.bounds("Repo requests menu");
    assert!(menu.bottom() < px(826.));
    assert!(!s.visible("Add"));
    s.list_key("escape");
    s.draw();
    assert!(!s.visible("Repo requests menu"));
    tap(&mut s, "space");
    assert!(
        s.visible("Repo requests menu"),
        "Escape must leave focus on the trigger"
    );
    s.list_key("up");
    s.draw();
    tap(&mut s, "enter");
    assert!(!s.visible("Repo requests menu"));
    assert!(s.visible("Add") && s.visible("Decline") && s.visible("Not now"));
    s.app.update(|cx| {
        assert!(
            s.shell
                .read(cx)
                .review
                .as_ref()
                .unwrap()
                .root
                .ends_with("very-long-repository-name-that-must-truncate-cleanly")
        );
    });
}

#[test]
fn all_projects_comes_first_in_the_picker() {
    use crate::theme::Theme;
    use docket_platform::Appearance::{Dark, Light};

    for appearance in [Dark, Light] {
        for width in [1198_u16, 658] {
            let (shell, dir) = chips_evidence::fixture_shell();
            let mut s = Session::with_shell(shell, dir, f32::from(width), 720.).on_list();
            s.shell.update(&mut s.app, |shell, cx| {
                shell.model.as_mut().unwrap().theme =
                    Theme::default().resolve(Some(appearance)).pinned();
                cx.notify();
            });
            s.draw();

            let tabs = ["Board", "List", "Graph"].map(|label| s.bounds(label));
            s.click_target("Project picker");
            let all = s.bounds("Choose All projects");
            assert!(all.bottom() <= s.bounds("Choose dockyard").top());

            let dockyard_mark = s.bounds("project mark dockyard DC");
            let dotcraft_mark = s.bounds("project mark dotcraft DT");
            // Hit targets measure inside the 1px border of the 22x18 badge.
            assert_eq!(dockyard_mark.size.width, px(20.));
            assert_eq!(dotcraft_mark.size.width, px(20.));

            let theme = s.window_theme();
            let png = s.shell.update(&mut s.app, |shell, _| shell.shot().unwrap());
            let frame = image::load_from_memory(&png).unwrap().into_rgba8();
            let (_, _, dockyard_ink) = theme.badge_tinted(theme.badge_hue("dockyard"));
            let (_, _, dotcraft_ink) = theme.badge_tinted(theme.badge_hue("dotcraft"));
            assert_ne!(dockyard_ink, dotcraft_ink);
            s.assert_frame_ink("project mark dockyard DC", &frame, dockyard_ink);
            s.assert_frame_ink("project mark dotcraft DT", &frame, dotcraft_ink);

            s.click_target("Choose All projects");
            assert!(s.state().all_projects);
            assert_eq!(
                ["Board", "List", "Graph"].map(|label| s.bounds(label)),
                tabs
            );
        }
    }
}

const OVERFLOW_PROJECT: &str = "form-bench-performance-reports";

fn one_overflow_fixture() -> Session {
    // Leave room for wider native glyphs without letting the last project fit.
    let (shell, dir) = chips_evidence::fixture_shell_with_last_project(OVERFLOW_PROJECT);
    Session::with_shell(shell, dir, 1000., 720.).on_list()
}

#[test]
fn board_picker_keyboard_traverses_all_projects_and_the_first_repo() {
    let mut s = one_overflow_fixture();
    s.click_target("Board");
    s.click_target("Project picker");
    s.list_key("enter");
    assert!(s.state().all_projects);
    assert_eq!(s.state().repo.as_deref(), Some("dockyard"));
    s.click_target("Project picker");
    s.list_key("down");
    s.list_key("enter");
    assert!(!s.state().all_projects);
}
