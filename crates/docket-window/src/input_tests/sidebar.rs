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
