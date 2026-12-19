// Building glyphs turn wherever docket names a building ticket. Each test compares
// two frames of the same view: the glyph must change between them, and must not
// change under reduced motion.
use super::{Model, Session, Write, fs};
use crate::pulls::tests::stub;
use crate::theme::Theme;
use docket_core::Repository;
use docket_platform::Appearance::Dark;

const COMPLETE_TICKET: &str = include_str!("../../../docket-core/tests/fixtures/complete.ticket");

fn seed(root: &std::path::Path) {
    let write = |id: &str, text: &str, parent: Option<&str>, typ: &str| {
        let mut t = COMPLETE_TICKET
            .replace("test-1", id)
            .replace("Read me", text)
            .replace("type: task", &format!("type: {typ}"));
        if let Some(parent) = parent {
            t = t.replace("parent: null", &format!("parent: {parent}"));
        }
        t = t.replace("status: open", "status: in_progress");
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(t.as_bytes())
            .unwrap();
    };
    write("vfg-a", "Building glyph audit", None, "epic");
    for i in 1..=3 {
        write(
            &format!("vfg-a.{i}"),
            &format!("Building glyph case {i}"),
            Some("vfg-a"),
            "task",
        );
    }
}

fn building_session() -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    fs::remove_dir_all(root.join("tickets")).unwrap();
    fs::create_dir(root.join("tickets")).unwrap();
    seed(&root);
    let repo = Repository::load(&root).unwrap();
    let mut model = Model::default();
    model.add_repo(repo);
    model.theme = Theme::default().resolve(Some(Dark)).pinned();
    shell.model = Some(model);
    stub(dir.path(), "echo '[]'");
    let app = gpui::HeadlessAppContext::with_platform(
        docket_platform::headless_text_system(),
        std::sync::Arc::new(()),
        docket_platform::current_headless_renderer,
    );
    Session::with_app(app, shell, dir, 1198., 760.)
}

fn frame(s: &mut Session) -> image::RgbaImage {
    s.draw();
    s.app
        .capture_screenshot(s.handle.into())
        .expect("screenshot")
}

// Each view names a Building ticket; its frame must change 400 ms later.
fn turns_in(view: &str, open: impl FnOnce(&mut Session)) {
    let mut s = building_session();
    open(&mut s);
    let first = frame(&mut s);
    s.wait(400);
    let later = s
        .app
        .capture_screenshot(s.handle.into())
        .expect("screenshot");
    assert_ne!(
        first.as_raw(),
        later.as_raw(),
        "no {view} glyph changed between frames 400 ms apart"
    );
}

#[test]
fn board_building_glyph_turns_between_frames() {
    turns_in("Board", |s| {
        s.hit("Board");
        s.hit("tile-vfg-a");
    });
}

#[test]
fn list_building_glyph_turns_between_frames() {
    turns_in("List", |s| s.hit("List"));
}

#[test]
fn graph_building_glyph_turns_between_frames() {
    turns_in("Graph", |s| {
        s.hit("Graph");
        s.hit("Epic map");
        s.hit("tile-vfg-a");
    });
}

#[test]
fn all_projects_building_glyph_turns_between_frames() {
    turns_in("All projects", |s| s.hit("All projects tab"));
}

#[test]
fn board_building_glyph_is_still_under_reduced_motion() {
    let mut s = building_session();
    s.hit("Board");
    s.hit("tile-vfg-a");
    s.app.update(|cx| cx.set_reduce_motion(true));
    let first = frame(&mut s);
    s.wait(400);
    let later = frame(&mut s);
    assert_eq!(first.as_raw(), later.as_raw());
}
