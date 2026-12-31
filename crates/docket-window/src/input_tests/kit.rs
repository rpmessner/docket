use super::{COMPLETE, Model, Session, Targets};
use crate::{
    pulls::tests::{SAMPLE, stub},
    theme::Theme,
};
use docket_core::{
    Repository,
    steps::{Details, Extras, Steps},
};
use gpui::{Div, div, prelude::*, px, rgb};
use std::{fs, io::Write, path::Path, sync::OnceLock};

#[test]
fn disclosures_report_open_and_folded_states_and_destinations_are_links() {
    use crate::kit::{self, LinkArrow, State};
    use gpui::{TestAppContext, TestDispatcher, VisualTestContext, Window, size};

    #[derive(serde::Deserialize)]
    struct Tree {
        nodes: std::collections::BTreeMap<String, Node>,
    }
    #[derive(serde::Deserialize)]
    struct Node {
        aria: Aria,
    }
    #[derive(serde::Deserialize)]
    struct Aria {
        role: String,
        label: Option<String>,
        expanded: Option<bool>,
    }

    struct Controls;
    impl Render for Controls {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let t = Theme::default();
            div()
                .child(kit::heading_disclosure(
                    t,
                    "harbour-fold",
                    div().child("Harbour"),
                    "Tickets in Harbour".into(),
                    true,
                ))
                .child(kit::list_disclosure(
                    t,
                    "finished",
                    "Show all 4".into(),
                    false,
                ))
                .child(kit::navigation_link(
                    t,
                    "history",
                    "History".into(),
                    LinkArrow::Forward,
                    State::Rest,
                ))
        }
    }

    let mut app = TestAppContext::build_with_text_system(
        TestDispatcher::new(0),
        None,
        docket_platform::headless_text_system(),
    );
    app.update(crate::theme::pin_input_font);
    let window = app.open_window(size(px(658.), px(684.)), |_, _| Controls);
    let mut visual = VisualTestContext::from_window(window.into(), &app);
    visual.simulate_accessibility_activation();
    let tree = visual.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        window.debug_a11y_tree_json().unwrap()
    });
    let tree: Tree = serde_json::from_str(&tree).unwrap();
    for (label, role, expanded) in [
        ("Tickets in Harbour", "Button", Some(true)),
        ("Show all 4", "Button", Some(false)),
        ("History", "Link", None),
    ] {
        let aria = tree
            .nodes
            .values()
            .map(|node| &node.aria)
            .find(|aria| aria.label.as_deref() == Some(label))
            .unwrap_or_else(|| panic!("missing accessible control: {label}"));
        assert_eq!(aria.role, role, "{label}");
        assert_eq!(aria.expanded, expanded, "{label}");
    }
}

// shot() creates another GPUI app on the test thread. Render the sheet last.
thread_local! { static SHEET: OnceLock<()> = const { OnceLock::new() }; }
pub(crate) fn show_sheet() -> bool {
    SHEET.with(|s| s.get().is_some())
}
fn enable_sheet() {
    SHEET.with(|s| s.set(()).unwrap());
}
const LONG: &str = "Restore the previously selected ticket when reopening a project from a search result on a second display after the original project window has been closed again";
const ID: &str = "docket-dnc.37.17";
const MAX_INSTRUCTION: &str = "Check that the shared album opens on your work laptop while the studio network is offline. Compare the two photo counts.";
fn tickets(root: &Path) {
    let dir = root.join("tickets");
    fs::create_dir_all(&dir).unwrap();
    for (i, (verb, subject, end)) in [
        (
            "Keep",
            "project settings",
            "in sync across laptops and shared workstations in different offices.",
        ),
        ("Back up", "camera originals", "on import"),
        ("Generate", "offline previews", "for the studio"),
        ("Move", "shared libraries", "to shared storage"),
        ("Verify", "archived exports", "before cleanup"),
        ("Regenerate", "album thumbnails", "after cropping"),
    ]
    .into_iter()
    .enumerate()
    {
        let parent = if i == 0 {
            "docket-dnc.37".to_owned()
        } else {
            format!("docket-lib.{i}")
        };
        let epic = format!("{verb} {subject} {end}");
        for (n, (title, alternate)) in [
            (epic.as_str(), ""),
            (LONG, "Resume interrupted transfers"),
            (
                "Preview the pending changes before replacing local files",
                "Show disk usage",
            ),
            (
                "Compare checksums when reconnecting to the studio network",
                "Add a checksum report",
            ),
            (
                "Keep the export queue available while offline",
                "Use local storage",
            ),
            (
                "Show the last successful sync in the project picker",
                "Retry failed uploads",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let id = if n == 0 {
                parent.clone()
            } else {
                format!("{parent}.{}", n.saturating_add(16))
            };
            let title = if i == 0 || n == 0 {
                title.to_owned()
            } else {
                format!("{alternate} for {subject}")
            };
            let mut text = COMPLETE
                .replace("test-1", &id)
                .replace("Read me", &title)
                .replace(
                    "priority: 2",
                    &format!("priority: {}", n.saturating_add(i) % 5),
                );
            if n == 0 {
                text = text.replace("type: task", "type: epic");
            } else {
                text = text.replace("parent: null", &format!("parent: {parent}"));
            }
            if n == 1 {
                text = text.replace("status: open", "status: in_progress");
            }
            fs::File::create_new(dir.join(format!("{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
    }
}
mod footer;

pub(super) fn sample_shell(subject: &str) -> (crate::Shell, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("alpha");
    tickets(&root);
    for args in [
        vec!["init", "-q"],
        vec!["remote", "add", "origin", "git@github.com:demo/alpha.git"],
    ] {
        assert!(
            std::process::Command::new("git")
                .current_dir(&root)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    fs::File::create_new(root.join("docket.toml"))
        .unwrap()
        .write_all(b"prefix='docket'")
        .unwrap();
    let store = Steps::open(&root).unwrap();
    for (instruction, then, details) in [
        (
            "Check that the shared album opens on your second laptop while the studio network is offline.",
            "I’ll verify the offline cache and compare the two photo counts.",
            None,
        ),
        (
            "Choose a cover for the spring album before exporting the previews.",
            "I’ll check the crop at both thumbnail sizes.",
            Some(Details::default()),
        ),
    ] {
        store
            .create_with_details(
                Some(ID),
                if subject == LONG && details.is_some() {
                    MAX_INSTRUCTION
                } else {
                    instruction
                },
                then,
                None,
                "t99",
                Extras {
                    details,
                    evidence: vec![],
                },
            )
            .unwrap();
    }
    let step = store.list().unwrap().remove(0);
    super::block_card(&root, ID, &step.instruction, &step.id);
    let body = concat!(
        r###""body":"## Summary\n\nRemember the last album and scroll position for each library. "###,
        r"When a display is disconnected, open the album on the remaining screen.\n\n## Checks\n\n",
        r#"Reopened a library with 240 photos on one and two displays. The selected photo stayed visible in both cases.""#
    );
    let data = SAMPLE
        .replace("feat/test-1.1-index", "feat/docket-dnc.37.17-album")
        .replace("Rebuild index", subject)
        .replace(r#""body":"""#, body);
    // Some shells expand the JSON body's backslash escapes in echo.
    stub(dir.path(), &format!("printf '%s' '{data}'"));
    let mut model = Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    let mut shell = crate::Shell::empty(None);
    shell.pulls.path = Some(dir.path().into());
    shell.model = Some(model);
    (shell, dir)
}
pub(super) fn sample(width: u16, height: f32, subject: &str) -> Session {
    let (shell, dir) = sample_shell(subject);
    Session::with_shell(shell, dir, f32::from(width), height).on_list()
}
fn open(s: &mut Session, screen: &str) {
    if screen == "list" {
        if s.visible("Hide decisions") {
            s.hit("Hide decisions");
        } else if s.visible("Tickets") {
            s.hit("Tickets");
        }
        s.hit("List");
    } else if screen != "kit" {
        if s.visible("Decisions") {
            s.hit("Decisions");
        }
        if screen == "step" {
            s.hit("Your steps");
        } else {
            s.hit("Pull requests");
            s.draw();
            s.hit("pull row");
        }
    }
    s.draw();
}
#[test]
fn rail_captures() {
    let temp = tempfile::tempdir().unwrap();
    let output =
        std::env::var_os("DOCKET_RAIL_SHOTS").map_or_else(|| temp.path().to_owned(), Into::into);
    for (screen, width, height) in [
        ("list", 658, 717.),
        ("list", 1198, 674.),
        ("pull", 658, 570.),
        ("pull", 1198, 680.),
        ("step", 658, 570.),
        ("step", 1198, 680.),
        ("kit", 1198, 860.),
    ] {
        if screen == "kit" {
            enable_sheet();
        }
        let mut s = sample(width, height, "Restore album selection across displays");
        open(&mut s, screen);
        let png = s
            .shell
            .update(&mut s.app, |shell, _| {
                shell.scale = 1.;
                shell.shot()
            })
            .unwrap();
        assert_eq!(
            image::load_from_memory(&png).unwrap().width(),
            u32::from(width)
        );
        let name = if screen == "kit" {
            screen.to_owned()
        } else {
            format!("{screen}-{width}")
        };
        docket_platform::save_capture(&output.join(format!("{name}.png")), &png).unwrap();
    }
}
pub(super) fn key(s: &mut Session, k: &'static str) {
    s.list_key(k);
    s.dispatch(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(k).unwrap(),
    }));
    s.draw();
}
#[test]
fn rail_keyboard() {
    let mut s = sample(658, 760., LONG);
    open(&mut s, "list");
    s.type_search("docket-dnc.37");
    s.click_target("List status menu");
    s.click_target("List status Backlog");
    assert!(!s.visible("docket-dnc.37"));
    assert!(s.visible(ID));
    key(&mut s, "enter");
    assert!(s.visible("docket-dnc.37"));
    key(&mut s, "space");
    assert!(!s.visible("docket-dnc.37"));
    s.click_target("List status Backlog");
    key(&mut s, "escape");
    let before = s.bounds(ID).top();
    s.hit("Priority");
    key(&mut s, "right");
    key(&mut s, "space");
    assert!(s.bounds(ID).top() < before);
}
#[test]
fn rail_close() {
    for width in [658, 1198] {
        let mut s = sample(width, 570., LONG);
        for activation in ["enter", "space"] {
            open(&mut s, "pull");
            assert_eq!(s.bounds("Close").size, gpui::size(px(66.), px(32.)));
            for _ in 0..24 {
                key(&mut s, "tab");
                if s.visible("Tooltip Close") {
                    break;
                }
            }
            assert!(s.visible("Tooltip Close"));
            key(&mut s, activation);
            assert!(s.visible("pull row"));
            if s.visible("Tickets") {
                s.hit("Tickets");
            }
        }
    }
}
#[test]
fn decisions_pointer_tip_sits_below_the_toggle() {
    let mut s = Session::sized(1198., 720.).on_list();
    for name in ["Hide decisions", "Show decisions"] {
        let button = s.bounds(name);
        s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position: gpui::point(button.right() - px(16.), button.center().y),
            ..Default::default()
        }));
        s.app.advance_clock(std::time::Duration::from_secs(1));
        s.draw();
        let tip = format!("Tooltip {name}");
        assert!(s.visible(&tip), "{tip}");
        let bounds = s.bounds(&tip);
        assert!(bounds.top() >= button.bottom());
        // The tooltip target sits inside its one-pixel border.
        assert_eq!(bounds.right() + px(1.), button.right());
        s.hit(name);
    }
}

#[test]
fn rail_decisions_toggle() {
    use docket_wire::{Action, Reply, Request};
    let mut s = Session::sized(1198., 720.).on_list();
    let transitions = [
        ("Hide decisions", "Focused"),
        ("Show decisions", "SplitTickets"),
    ];
    for (name, layout) in transitions {
        let bounds = s.bounds(name);
        assert_eq!(bounds.size.height, px(32.));
        assert!(bounds.size.width <= px(60.));
        s.hit(name);
        assert_eq!(s.state().layout, layout);
    }
    for activation in ["enter", "space"] {
        for (name, layout) in transitions {
            let tip = format!("Tooltip {name}");
            for _ in 0..24 {
                if s.visible(&tip) {
                    break;
                }
                key(&mut s, "tab");
            }
            assert!(s.visible(&tip), "{tip}");
            key(&mut s, activation);
            assert_eq!(s.state().layout, layout);
        }
    }
    for layout in ["Focused", "SplitTickets"] {
        let reply = s.shell.update(&mut s.app, |shell, _| {
            shell.request(Request::Send(Action::Focus)).0
        });
        assert!(matches!(reply, Reply::State(state) if state.layout == layout));
    }
    let mut narrow = Session::sized(658., 720.).on_list();
    for tab in ["Decisions", "Tickets"] {
        narrow.hit(tab);
        assert!(!narrow.visible("Hide decisions") && !narrow.visible("Show decisions"));
    }
}

#[test]
fn rail_measure_list() {
    assert_eq!(LONG.chars().count(), 160);
    for (width, split) in [
        (520, None),
        (548, None),
        (658, None),
        (1198, None),
        (1198, Some(1)),
        (1198, Some(65)),
    ] {
        let mut s = sample(width, 960., LONG);
        let end = if split.is_some() {
            s.shell
                .update(&mut s.app, |shell, _| shell.set_split(split).unwrap());
            s.hit("List");
            s.draw();
            s.bounds("Divider").left() - px(1.)
        } else {
            open(&mut s, "list");
            px(f32::from(width)) - px(7.)
        } - px(16.);
        if width == 1198 {
            let name = if split.is_some() {
                "Hide decisions"
            } else {
                "Show decisions"
            };
            let tool = s.bounds(name);
            let graph = s.bounds("Graph");
            let header = s.bounds("Ticket header");
            assert!(tool.left() >= graph.right() && tool.right() <= header.right());
            assert!(tool.top() >= header.top() && tool.bottom() <= header.bottom());
        }
        s.click_target("List status menu");
        for label in [
            "List status Blocked",
            "List status Backlog",
            "List status Ready",
            "List status In progress",
            "List status Review",
            "List status Done",
        ] {
            let b = s.bounds(label);
            assert!(
                b.left() >= px(16.)
                    && b.right() <= px(f32::from(width))
                    && b.size.height >= px(24.)
            );
        }
        key(&mut s, "escape");
        for label in ["Priority", "Age", "Last change"] {
            let b = s.bounds(label);
            assert!(
                b.left() >= px(16.) && b.right() <= end && b.size.height >= px(24.),
                "{width} {label} {b:?}"
            );
        }
        s.type_search(ID);
        let row = s.bounds(ID);
        let layouts = s
            .shell
            .update(&mut s.app, |shell, _| shell.selection.list_layouts());
        let title = layouts
            .iter()
            .find(|cell| {
                cell.text().ends_with('…') && LONG.starts_with(cell.text().trim_end_matches('…'))
            })
            .unwrap();
        let meta = layouts
            .iter()
            .find(|cell| cell.text().starts_with(ID))
            .unwrap();
        let status = s.bounds(&format!("List {ID} Blocked"));
        assert!(
            title.text().ends_with('…') && LONG.starts_with(title.text().trim_end_matches('…'))
        );
        assert!(title.bounds().bottom() <= status.top());
        assert!(title.bounds().bottom() <= meta.bounds().top());
        assert!(row.contains(&status.center()));
        for cell in [title, meta] {
            let b = cell.bounds();
            let lines = cell.line_layouts();
            let [line] = lines.as_slice() else {
                panic!("{}", cell.text())
            };
            assert!(
                line.wrap_boundaries().is_empty()
                    && b.left() >= row.left()
                    && b.left() + line.width() <= end.min(row.right())
                    && b.top() >= row.top()
                    && b.bottom() <= row.bottom(),
                "{width}px split={split:?}: {} {b:?}, row {row:?}, end {end:?}, shape width {:?}, wraps {:?}",
                cell.text(),
                line.width(),
                line.wrap_boundaries()
            );
        }
    }
}
#[test]
fn rail_collapsed_subject() {
    let mut s = sample(1198, 1000., LONG);
    s.hit("Pull requests");
    s.draw();
    let layouts = s.shell.update(&mut s.app, |shell, _| {
        shell.selection.pane_layouts(crate::selection::Pane::Pulls)
    });
    let title = layouts.iter().find(|l| l.text().starts_with("#7")).unwrap();
    assert!(title.text().ends_with('…'), "{}", title.text());
    assert_eq!(title.line_layouts()[0].wrap_boundaries().len(), 1);
}
#[test]
fn rail_measure_cards() {
    use crate::selection::Pane;
    for (screen, pane) in [("step", Pane::Steps), ("pull", Pane::PullCard)] {
        for (width, split) in [(658, None), (1198, None), (1198, Some(99))] {
            let mut s = sample(width, 1000., LONG);
            open(&mut s, screen);
            if split.is_some() {
                s.shell
                    .update(&mut s.app, |shell, _| shell.set_split(split).unwrap());
                s.draw();
            }
            let end = px(f32::from(width)) - px(12.);
            let layouts = s
                .shell
                .update(&mut s.app, |shell, _| shell.selection.pane_layouts(pane));
            if screen == "step" {
                assert_eq!(MAX_INSTRUCTION.chars().count(), 120);
                assert!(layouts.iter().any(|l| l.text() == MAX_INSTRUCTION));
                assert_eq!(
                    layouts
                        .iter()
                        .filter(|l| l.text().starts_with("Agent's next step: "))
                        .count(),
                    2
                );
            } else {
                let title = layouts.iter().find(|l| l.text().contains(LONG)).unwrap();
                let slot = s.bounds("pull title slot");
                let meta = s.bounds("pull metadata");
                assert!(title.bounds().right() <= slot.right() + px(1.));
                assert!(title.bounds().bottom() <= meta.top());
                assert!(meta.bottom() <= s.bounds("Approve").top());
                assert!(s.bounds("Open on GitHub ↗").right() < s.bounds("Close").left());
                assert!(s.bounds("Close").size.width >= px(64.));
            }
            for cell in layouts {
                let b = cell.bounds();
                assert!(
                    b.right() <= end + px(1.),
                    "{width} {split:?} {} {b:?}",
                    cell.text()
                );
                for (i, _) in cell.text().char_indices() {
                    let p = cell.position_for_index(i).expect("visible character");
                    assert!(
                        p.x <= b.right() + px(1.) && p.y < b.bottom(),
                        "{} {p:?} {b:?}",
                        cell.text()
                    );
                }
            }
        }
    }
}
#[test]
fn rail_step_order() {
    let mut s = sample(658, 570., LONG);
    open(&mut s, "step");
    s.app.update(|cx| {
        let targets = &cx.global::<Targets>().0;
        let mut checked = 0;
        for (key, b) in targets {
            if let Some(id) = key.strip_prefix("Done ") {
                let add = super::bounds(cx, &format!("Add result {id}"));
                let reason = super::bounds(cx, &format!("Cannot do {id}"));
                assert!(
                    b.right() < add.left() && add.right() < reason.left(),
                    "{key}"
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 2);
    });
}
#[derive(Default)]
struct Click(Option<(&'static str, crate::kit::State)>);
impl gpui::Global for Click {}
const ROWS: [&str; 9] = [
    "Icon button",
    "Primary action",
    "Secondary action",
    "Status toggle",
    "Sort",
    "Menu",
    "Tab",
    "Checkbox",
    "Link",
];
pub(crate) fn sheet(t: Theme) -> Div {
    use crate::kit::{self, State::*};
    let mut body = div()
        .flex()
        .flex_col()
        .flex_1()
        .p(px(28.))
        .gap(px(6.))
        .text_color(rgb(t.foreground))
        .bg(rgb(t.background));
    let row = || {
        div()
            .flex()
            .items_center()
            .h(px(62.))
            .rounded(px(9.))
            .bg(rgb(t.well))
    };
    let slot = || div().flex().flex_1().items_center().justify_center();
    let name = |label: &'static str| div().w(px(180.)).pl_4().text_size(px(13.)).child(label);
    let mut head = row()
        .bg(rgb(t.chrome))
        .text_size(px(13.))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(name("Control"));
    for label in ["Rest", "Hover", "Active / on", "Disabled", "Keyboard focus"] {
        head = head.child(slot().child(label));
    }
    body = body.child(head);
    for label in ROWS {
        let mut line = row().child(name(label));
        for (i, state) in [Rest, Hover, On, Disabled, Focus].into_iter().enumerate() {
            let click = move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut gpui::App| {
                cx.set_global(Click(Some((label, state))));
            };
            let cell = slot()
                .id((label, i))
                .map(crate::hit!(format!("Control cell {label} {i}")));
            if label == "Icon button" {
                line = line.child(cell.child(kit::icon_button(
                    t,
                    "refresh",
                    "Refresh",
                    crate::theme::Icon::Refresh,
                    82.,
                    state,
                    click,
                )));
                continue;
            }
            let named = |name: &'static str, kind| {
                kit::control(t, name, name.into(), kind, t.accent, state)
            };
            let control = match label {
                "Primary action" => kit::primary(t, "done", "Done".into(), state),
                "Secondary action" => kit::secondary(t, "result", "Add result".into(), state),
                "Status toggle" => kit::status(
                    t,
                    "Ready",
                    t.color(docket_core::graph::State::Ready),
                    state,
                    true,
                    true,
                ),
                "Sort" => kit::choice(t, "sort", "Priority", state, true, true),
                "Menu" => kit::dropdown(t, "projects", None, "Projects".into(), state),
                "Tab" => named("List", kit::Kind::Tab),
                "Checkbox" => kit::checkbox(t, "check", "Mark done: Sample".into(), state, false),
                _ => named("View step", kit::Kind::Link),
            };
            line = line.child(cell.child(control.when(state != Disabled, |d| d.on_click(click))));
        }
        body = body.child(line);
    }
    body.on_key_down(kit::tab_key)
}
#[test]
fn rail_sheet_activation() {
    use crate::kit::State::*;
    let mut s = sample(658, 860., LONG);
    open(&mut s, "step");
    enable_sheet();
    s.app.update(|cx| cx.set_global(Click::default()));
    s.draw();
    for _ in 0..20 {
        key(&mut s, "tab");
        if s.visible("Tooltip Refresh") {
            break;
        }
    }
    let refresh = s.bounds("Refresh");
    assert_eq!(refresh.size, gpui::size(px(82.), px(32.)));
    for label in ROWS {
        for state in [Rest, Hover, On, Focus] {
            for k in ["enter", "space"] {
                key(&mut s, k);
                assert_eq!(
                    s.app.update(|cx| cx.global_mut::<Click>().0.take()),
                    Some((label, state))
                );
            }
            key(&mut s, "tab");
            assert_eq!(s.bounds("Refresh"), refresh);
        }
    }
}

#[test]
fn hover_press_and_keyboard_focus_leave_the_rest_of_the_sheet_in_place() {
    let mut s = sample(980, 860., LONG);
    open(&mut s, "step");
    enable_sheet();
    s.app.update(|cx| cx.set_global(Click::default()));
    s.draw();
    let rest = s.app.update(|cx| cx.global::<Targets>().0.clone());
    let check = |s: &mut Session, label: &str, state: &str| {
        s.app.update(|cx| {
            let current = &cx.global::<Targets>().0;
            for (name, before) in &rest {
                assert_eq!(
                    current.get(name),
                    Some(before),
                    "{label} {state} moved {name}"
                );
            }
        });
    };
    for label in ROWS {
        let position = s.bounds(&format!("Control cell {label} 0")).center();
        s.dispatch(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position,
            ..Default::default()
        }));
        s.draw();
        check(&mut s, label, "hover");
        s.press(position.x.into(), position.y.into());
        s.draw();
        check(&mut s, label, "press");
        s.release(1., 1.);
    }
    for _ in 0..ROWS.len() {
        key(&mut s, "tab");
        check(&mut s, "sheet", "keyboard focus");
    }
}

/// Cache `origin/main` as the default branch, as a clone does, leaving HEAD and
/// the index alone. Without it the work branch is unresolved and approval fails closed.
pub(crate) fn cache_origin(root: &Path) {
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .current_dir(root)
            .args(args)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    let tree = git(&["mktree"]);
    let commit = git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.org",
        "commit-tree",
        &tree,
        "-m",
        "origin",
    ]);
    git(&["update-ref", "refs/remotes/origin/main", &commit]);
    git(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/main",
    ]);
}
