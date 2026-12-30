use super::*;

mod chips_evidence;
mod request_evidence;
mod running_hidden;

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
fn arrows_change_project_and_tab_reaches_picker() {
    let mut s = sample(658.);
    s.hit("docket");
    s.draw();
    s.list_key("left");
    s.draw();
    assert_eq!(s.state().repo.as_deref(), Some("herdr"));
    s.list_key("right");
    s.draw();
    assert_eq!(s.state().repo.as_deref(), Some("docket"));
    // Step past "+2 more need you" to the Projects menu trigger.
    for key in ["tab", "tab"] {
        s.list_key(key);
        s.draw();
    }
    s.list_key("enter");
    s.dispatch(PlatformInput::KeyUp(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    }));
    s.draw();
    assert!(s.visible("Choose jazz"));
    s.hit("All projects");
    s.draw();
    assert!(s.visible("All projects tab"));
}

#[test]
fn normal_topbar_only_shows_this_machines_decisions() {
    for (width, height) in [(972., 595.), (1642., 685.)] {
        let mut s = Session::sized(width, height).on_list();
        s.ask(None);
        s.draw();
        s.bounds("Local decisions");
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
        s.hit("Local decisions");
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
        assert!(s.bounds("Local decisions").right() <= px(width));
        let current = names.last().unwrap();
        let button = s.bounds(current);
        assert!(button.right() < picker.left());
        let shown = s
            .app
            .update(|cx| cx.global::<TextTargets>().0["selected project"].text());
        assert!(
            shown.ends_with('…') && current.starts_with(shown.trim_end_matches('…')),
            "{shown}"
        );
        let visible = names.iter().take(5).filter(|name| s.visible(name)).count();
        let hidden = 5_usize.saturating_sub(visible);
        assert!(hidden > 0, "{width}: at least one long title must overflow");
        for (i, name) in names.iter().take(5).enumerate() {
            assert_eq!(s.visible(name), i < visible, "{width} {i}");
        }
        let more = s.bounds(&format!("+{hidden} more need you"));
        assert!(more.left() >= button.right() && more.right() <= picker.left());
    }
}

#[test]
fn selected_in_place() {
    for width in [658_u16, 1198] {
        let mut s = sample(f32::from(width));
        let local = s.bounds("Local decisions");
        // Hit targets measure inside the two-pixel underline.
        assert_eq!(local.size.height, px(30.));
        let mut edge = s.bounds("All projects tab").right();
        let picker = s.bounds("Project picker");
        assert_eq!(picker.top() > local.bottom(), width == 658);
        let board = s.bounds(if width == 658 { "Tickets" } else { "Home" });
        assert_eq!(board.top(), if width == 658 { px(107.) } else { px(63.) });
        let visible_repos: &[&str] = &["skills", "herdr", "docket"];
        for &name in visible_repos {
            let tab = s.bounds(&format!("repo frame {name}"));
            assert!(tab.left() >= edge && tab.right() <= picker.left());
            assert_eq!(
                tab.top(),
                if name == "docket" {
                    picker.top() - px(1.)
                } else {
                    picker.top()
                }
            );
            edge = tab.right();
        }
        if width == 658 {
            assert!(s.visible("+2 more need you"));
        }
        assert!(picker.right() <= px(f32::from(width)));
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

fn pending_request(root: &std::path::Path) -> docket_core::onboarding::Request {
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
        let pairing = s.bounds("Local decisions");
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

            let add_machine = s.bounds("Local decisions");
            let review = s.bounds("1 repo request");
            let picker = s.bounds("Project picker");
            let projects = s.bounds("Project scroller");

            assert_eq!(review.top(), add_machine.top(), "{width} {appearance:?}");
            assert!(
                review.left() > add_machine.right() + px(20.),
                "expected request trigger away from machine group at {width}: add={add_machine:?} review={review:?}"
            );
            assert!(
                picker.right() <= px(f32::from(width)),
                "picker overflowed at {width}: {picker:?}"
            );

            if width == 1198 {
                let divider = s.bounds("request divider");
                assert!(
                    review.right() < divider.left() && divider.right() < projects.left(),
                    "expected request -> divider -> projects at 1198: review={review:?} divider={divider:?} projects={projects:?}"
                );
            } else {
                assert!(
                    !s.visible("request divider"),
                    "wrapped narrow bar should not render a divider"
                );
                assert!(
                    review.bottom() <= projects.top(),
                    "wrapped narrow bar should place request on row 1 above projects: review={review:?} projects={projects:?}"
                );
                assert!(
                    review.right() >= px(f32::from(width)) - px(24.),
                    "wrapped narrow bar should pin request flush right: review={review:?}"
                );
            }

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

        let add_machine = s.bounds("Local decisions");
        let review = s.bounds("1 repo request");
        assert_eq!(review.top(), add_machine.top(), "{width}");
        assert!(
            review.left() > add_machine.right() + px(20.),
            "expected request trigger opposite machines when repos are empty at {width}"
        );
        assert!(
            review.right() >= px(f32::from(width)) - px(24.),
            "expected Review atlas-web flush right when repos are empty at {width}: {review:?}"
        );
        assert!(
            !s.visible("request divider"),
            "empty repos should not show a dead divider at {width}"
        );

        s.hit("1 repo request");
        s.hit("menu Review atlas-web");
        s.draw();
        assert!(s.visible("Add") && s.visible("Decline") && s.visible("Not now"));
    }
}

#[test]
fn request_divider_hides_without_local_requests() {
    let mut s = sample(1198.);
    assert!(!s.visible("request divider"));

    let request = pending_request(&s.dir.path().join("atlas-web"));
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model.as_mut().unwrap().requests = vec![request];
        cx.notify();
    });
    s.draw();
    assert!(s.visible("1 repo request") && s.visible("request divider"));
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
    let divider = s.bounds("request divider");
    let picker = s.bounds("Project picker");
    let current = s.bounds(names.last().unwrap());
    assert!(review.right() < divider.left());
    assert!(divider.right() < current.left());
    assert!(current.right() < picker.left());
    assert!(
        picker.right() <= px(1198.),
        "project_room must account for request cluster: {picker:?}"
    );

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
fn all_projects_chip_is_pinned_first_with_divider_and_stable_coordinates() {
    use crate::theme::Theme;
    use docket_platform::Appearance::{Dark, Light};

    let mut wide_all_width = px(0.);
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

            let all_before = s.bounds("All projects tab");
            let divider = s.bounds("all projects divider");
            let dockyard_before = s.bounds("repo frame dockyard");
            let picker = s.bounds("Project picker");

            assert!(
                all_before.right() < divider.left() && divider.right() < dockyard_before.left(),
                "{appearance:?} at {width}: expected All -> divider -> dockyard: all={all_before:?} divider={divider:?} dockyard={dockyard_before:?}"
            );
            assert!(
                picker.right() <= px(f32::from(width)),
                "{appearance:?} at {width}: picker overflowed: {picker:?}"
            );
            if width == 1198 {
                wide_all_width = all_before.size.width;
            } else {
                assert!(
                    all_before.size.width < wide_all_width,
                    "{appearance:?}: compact All chip ({:?}) should be narrower than wide All projects ({wide_all_width:?})",
                    all_before.size.width
                );
                assert!(s.visible("repo frame dockyard"));
                assert!(s.visible("repo frame dotcraft"));
                assert!(s.visible("repo frame skyline"));
                assert!(s.visible("+2 more need you"));
            }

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

            s.hit("All projects tab");
            s.draw();
            assert!(
                s.state().all_projects,
                "{appearance:?} at {width}: clicking All projects tab should switch scope"
            );
            let all_after = s.bounds("All projects tab");
            let dockyard_after = s.bounds("repo frame dockyard");
            assert!(
                (all_before.left() - all_after.left()).abs() <= px(2.),
                "{appearance:?} at {width}: All projects shifted: {all_before:?} -> {all_after:?}"
            );
            assert!(
                (all_before.size.width - all_after.size.width).abs() <= px(2.),
                "{appearance:?} at {width}: All projects changed width: {all_before:?} -> {all_after:?}"
            );
            assert!(
                (dockyard_before.left() - dockyard_after.left()).abs() <= px(2.),
                "{appearance:?} at {width}: dockyard shifted: {dockyard_before:?} -> {dockyard_after:?}"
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
fn arrows_traverse_pinned_all_projects_tab() {
    let mut s = one_overflow_fixture();

    s.hit("dockyard");
    s.draw();
    assert!(!s.state().all_projects);
    assert_eq!(s.state().repo.as_deref(), Some("dockyard"));

    // Click the selected tab so it has the project strip's focus handle.
    s.hit("dockyard");
    s.draw();
    s.list_key("left");
    s.draw();
    assert!(
        s.state().all_projects,
        "Left from first repo should activate pinned All projects"
    );

    s.list_key("right");
    s.draw();
    assert!(!s.state().all_projects);
    assert_eq!(s.state().repo.as_deref(), Some("dockyard"));

    s.list_key("left");
    s.draw();
    assert!(s.state().all_projects);
    s.list_key("left");
    s.draw();
    assert!(!s.state().all_projects);
    // Left from All wraps to the last visible tab. One project is in "+1 more", so herald is last.
    assert_eq!(s.state().repo.as_deref(), Some("herald"));
}
