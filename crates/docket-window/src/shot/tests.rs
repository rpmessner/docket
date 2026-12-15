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
}
