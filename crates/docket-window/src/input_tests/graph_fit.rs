use super::*;
use docket_core::Repository;
use gpui::{Bounds, Pixels};

const TITLE: &str = "Restore the North Harbor Weather Network";
const WIDTHS: [f32; 2] = [658., 1198.];
const ATTENTION: [&str; 4] = ["bay-016", "bay-017", "bay-022", "bay-023"];

fn harbor(width: f32) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let repo = dir.path().join("harbor");
    let tickets = repo.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&repo)
            .status()
            .unwrap()
            .success()
    );
    let put = |id: &str, text: &str| {
        fs::File::create_new(tickets.join(format!("{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    let ticket = |id: &str, title: &str| COMPLETE.replace("test-1", id).replace("Read me", title);
    for (id, title) in [("bay-100", TITLE), ("bay-200", "Survey the tide gauge")] {
        put(id, &ticket(id, title).replace("type: task", "type: epic"));
    }
    for (n, col, status) in harbor_nodes() {
        let id = format!("bay-{n:03}");
        let mut text = ticket(&id, "Station inspection")
            .replace("parent: null", "parent: bay-100")
            .replace("status: open", &format!("status: {status}"));
        if col > 0 {
            let blocker = n.saturating_sub(1);
            text = text.replace("blocked_by: []", &format!("blocked_by: [bay-{blocker:03}]"));
        }
        if status == "closed" {
            text = text.replace(
                "created: 2026-12-10\n",
                "created: 2026-12-10\nclosed: 2026-12-12\nclose_reason: Done\n",
            );
        }
        put(&id, &text);
    }
    put(
        "bay-201",
        &ticket("bay-201", "Check the gauge").replace("parent: null", "parent: bay-200"),
    );
    for [running, waiting] in [["bay-016", "bay-017"], ["bay-022", "bay-023"]] {
        start_card(&repo, running);
        block_card(&repo, waiting, "Waiting for the previous station", running);
    }
    schedule_card(&repo, "bay-201");
    let mut model = Model::default();
    model.add_repo(Repository::load(&repo).unwrap());
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, width, 800.);
    s.graph();
    s.hit("Epic filter");
    s.hit(TITLE);
    assert_eq!(s.state().epic.as_deref(), Some("bay-100"));
    s
}

fn harbor_nodes() -> impl Iterator<Item = (i32, i32, &'static str)> {
    [1_i32, 7, 13, 19, 25, 31, 37]
        .into_iter()
        .flat_map(|first| {
            let attention = matches!(first, 13 | 19);
            let last = if attention { 4 } else { 5 };
            (0..=last).map(move |col| {
                let status = if col == last || attention && col == 3 {
                    "open"
                } else {
                    "closed"
                };
                (first.saturating_add(col), col, status)
            })
        })
}

fn contains(outer: Bounds<Pixels>, inner: Bounds<Pixels>) -> bool {
    outer.left() <= inner.left()
        && outer.right() >= inner.right()
        && outer.top() <= inner.top()
        && outer.bottom() >= inner.bottom()
}

#[test]
fn large_graph_opens_centered_on_readable_attention() {
    for width in WIDTHS {
        let mut s = harbor(width);
        assert_eq!(s.state().zoom, Some(65), "opening at {width}px");
        let surface = s.bounds("Graph surface");
        for id in ATTENTION {
            let card = s.bounds(id);
            let text = s.bounds(&format!("node {id} title"));
            assert!(text.size.height >= px(10.), "{id} at {width}px: {text:?}");
            assert!(
                contains(surface, card) && contains(card, text),
                "{id} at {width}px"
            );
            assert!(s.visible(&format!("node {id} title")));
        }
        let attention = s.bounds(ATTENTION[0]).union(&s.bounds(ATTENTION[3]));
        let center = attention.center();
        let expected = surface.center();
        assert!(center.x >= expected.x - px(1.) && center.x <= expected.x + px(1.));
        assert!(center.y >= expected.y - px(1.) && center.y <= expected.y + px(1.));
    }
}

#[test]
fn large_graph_pans_zooms_and_fits_all_linked_cards() {
    for width in WIDTHS {
        let mut s = harbor(width);
        let before = s.state();
        let p = s.bounds("Graph surface").center();
        let end = point(p.x + px(26.), p.y + px(13.));
        s.press(p.x.into(), p.y.into());
        s.dispatch(PlatformInput::MouseMove(MouseMoveEvent {
            position: end,
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }));
        s.release(end.x.into(), end.y.into());
        let [x, y] = before.pan.unwrap();
        assert_eq!(
            s.state().pan,
            Some([x.saturating_add(2600), y.saturating_add(1300)])
        );
        assert_eq!(s.state().selection, None);
        kit::key(&mut s, "=");
        assert_eq!(s.state().zoom, Some(75));
        kit::key(&mut s, "0");
        assert!(s.state().zoom.unwrap() < 65);
        let surface = s.bounds("Graph surface");
        for (n, _, _) in harbor_nodes() {
            let id = format!("bay-{n:03}");
            assert!(contains(surface, s.bounds(&id)), "{id} at {width}px");
            assert!(s.visible(&format!("node {id} title")));
        }
    }
}
