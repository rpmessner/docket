use super::Shell;
use gpui::{AppContext, HeadlessAppContext, point, px, size};
use std::io::{self, Write};

#[test]
fn offscreen_fixture() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = HeadlessAppContext::new(docket_platform::headless_text_system());
    let mut shell = Shell::empty(None);
    shell.size = size(px(658.), px(800.));
    shell.model = Some(crate::Model::default());
    shell.selected = Some("test-1".into());
    let editor = app.new(|cx| {
        crate::editor::Editor::draft(crate::theme::Theme::default(), "unfinished".into(), cx)
    });
    shell.inbox.editors.insert("q1".into(), editor);
    let offset = point(px(0.), px(-37.));
    shell.scroll.drawer.set_offset(offset);
    let mut restored = |shell: &Shell| {
        assert!(shell.model.is_some());
        assert_eq!(shell.selected.as_deref(), Some("test-1"));
        assert_eq!(shell.scroll.drawer.offset(), offset);
        app.update(|cx| assert_eq!(shell.inbox.editors["q1"].read(cx).text, "unfinished"));
    };

    let error = shell
        .shot_with(|| Err(io::Error::other("no test device").into()))
        .unwrap_err();
    restored(&shell);
    assert!(
        error.contains("offscreen renderer unavailable") && error.contains("no test device"),
        "{error}"
    );
    let missing = shell.shot_with(|| Ok(None)).unwrap_err();
    restored(&shell);
    assert!(missing.contains("no headless renderer"), "{missing}");

    for (scale, dimensions) in [(1., (658, 800)), (2., (1316, 1600))] {
        shell.scale = scale;
        let result = shell.shot();
        restored(&shell);
        let png = result.expect("offscreen fixture");
        let path = dir.path().join(format!("offscreen-fixture-{scale}x.png"));
        docket_platform::save_capture(&path, &png).unwrap();
        assert_eq!(
            docket_platform::save_capture(&path, b"replacement")
                .unwrap_err()
                .kind(),
            io::ErrorKind::AlreadyExists
        );
        let image = image::open(&path).unwrap().into_rgba8();
        assert_eq!(image.dimensions(), dimensions);
        assert!(
            image.pixels().any(|pixel| pixel != image.get_pixel(0, 0)),
            "blank offscreen fixture"
        );
        writeln!(
            io::stdout().lock(),
            "offscreen fixture {scale}x: {dimensions:?}"
        )
        .unwrap();
    }

    // Offscreen capture must preserve a dark window appearance instead of falling
    // back to HeadlessAppContext's default light appearance, and restore unpinned state.
    shell.scale = 1.;
    shell.appearance = Some(docket_platform::Appearance::Dark);
    let dark_png = shell.shot().expect("dark offscreen fixture");
    restored(&shell);
    assert!(!shell.model.as_ref().unwrap().theme.is_pinned());
    let dark = image::load_from_memory(&dark_png).unwrap().into_rgba8();
    let [_, r, g, b] = crate::theme::Theme::default().well.to_be_bytes();
    assert!(
        dark.pixels().any(|p| p.0[..3] == [r, g, b]),
        "dark offscreen fixture missing well {r:02x}{g:02x}{b:02x}"
    );
}

/// `docket ui shot` renders a copy of the shell; the revision mark must be in it.
#[test]
fn shot_carries_the_revision_mark() {
    let render = |relation| {
        let mut shell = Shell::empty(None);
        shell.size = size(px(1194.), px(672.));
        shell.model = Some(crate::Model::default());
        shell.screen = crate::navigation::State::List;
        shell.revision.relation = relation;
        shell.shot().expect("offscreen shot")
    };
    assert_ne!(
        render(None),
        render(Some(docket_wire::Relation::CliNewer)),
        "the revision mark is missing from the shot"
    );
}
