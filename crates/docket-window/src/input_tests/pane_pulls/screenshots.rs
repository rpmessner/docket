use super::*;

const FIRST: &str = "https://github.com/user-attachments/assets/123";
const SECOND: &str = "https://raw.githubusercontent.com/demo/app/main/after.png";

fn list(width: u16, body: &str) -> Session {
    let mut s = Session::sized(f32::from(width), 540.);
    let rows = (5..=7)
        .map(|n| {
            let item = SAMPLE
                .trim_matches(['[', ']'])
                .replace("\"number\":7", &format!("\"number\":{n}"))
                .replace("pull/7", &format!("pull/{n}"));
            if n == 7 {
                item.replace(
                    r#""body":"""#,
                    &format!(r#""body":{}"#, serde_json::to_string(body).unwrap()),
                )
            } else {
                item
            }
        })
        .collect::<Vec<_>>()
        .join(",");
    let dir = s.dir.path();
    image::RgbImage::new(100, 50)
        .save(dir.join("fixture.png"))
        .unwrap();
    stub(
        dir,
        &format!(
            "if [ \"$1\" = api ]; then\n  echo hit >> '{0}/requests'\n  case \"$*\" in *404*) exit 1;; esac\n  exec /usr/bin/dd if='{0}/fixture.png' status=none\nfi\nprintf '%s' '[{rows}]'",
            dir.display()
        ),
    );
    if width == 658 {
        s.hit("Decisions");
    }
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s.draw();
    s.shell.update(&mut s.app, |shell, _| {
        shell.scroll.pulls.set_offset(point(px(0.), px(-180.)));
    });
    s.draw();
    s
}

#[test]
fn resting_screenshots() {
    let body = format!(
        "Before | After\n---|---\n![before]({FIRST}) | ![after]({SECOND})\n\n![same]({FIRST})"
    );
    for width in [658, 1198] {
        let s = &mut list(width, &body);
        capture(s, width.into(), "resting");
        let mut plain = list(width, "![skip](https://example.org/picture.png)");
        assert!(!plain.visible("View 1 screenshot"));
        assert_eq!(
            s.bounds("pull row").size.height,
            plain.bounds("pull row").size.height
        );
        let offset = |s: &mut Session| {
            s.shell
                .update(&mut s.app, |shell, _| shell.scroll.pulls.offset())
        };
        let scroll = offset(s);
        assert!(scroll.y < px(0.));
        let (store, _) = s.ask(None);
        let requests = s.dir.path().join("requests");
        assert!(!requests.exists());
        let label = "View 2 screenshots";
        let button = s.bounds(label);
        assert!(button.size.height >= px(24.));
        s.hit(label);
        s.draw();
        assert_eq!(fs::read_to_string(&requests).unwrap(), "hit\nhit\n");
        assert_eq!(s.state().viewer.as_deref(), Some(FIRST));
        assert_eq!(s.state().decisions, "Pulls");
        assert_eq!(offset(s), scroll);
        s.list_key("escape");
        assert!(s.state().viewer.is_none());
        assert_eq!(s.state().decisions, "Pulls");
        assert_eq!(offset(s), scroll);
        assert_eq!(s.bounds(label), button);
        s.hit(label);
        assert_eq!(s.state().viewer.as_deref(), Some(FIRST));
        s.list_key("right");
        assert_eq!(s.state().viewer.as_deref(), Some(SECOND));
        s.list_key("escape");
        assert_eq!(fs::read_to_string(requests).unwrap(), "hit\nhit\n");
        assert!(s.visible("Approve"));
        assert_eq!(store.list().expect("no approval").len(), 1);
    }
}

#[test]
fn resting_screenshots_skip_unavailable_image() {
    let missing = FIRST.replace("123", "404");
    let mut s = list(658, &format!("![missing]({missing})\n\n![after]({SECOND})"));
    s.hit("View 2 screenshots");
    s.draw();
    assert_eq!(s.state().viewer.as_deref(), Some(SECOND));
    s.list_key("escape");
    assert!(s.visible("View 1 screenshot"));
}

#[test]
fn menu_screenshot_retry_uses_the_same_slideshow() {
    let mut s = list(1198, &format!("![one]({FIRST})"));
    let fixture = s.dir.path().join("fixture.png");
    fs::File::create(&fixture).expect("truncate fixture");
    s.right("View 1 screenshot");
    s.hit("menu View screenshots");
    s.draw();
    assert!(s.state().viewer.is_none());
    s.right("Retry screenshot");
    image::RgbImage::new(100, 50)
        .save(fixture)
        .expect("restore");
    s.hit("menu Retry screenshot");
    s.draw();
    assert_eq!(s.state().viewer.as_deref(), Some(FIRST));
    assert_eq!(s.state().decisions, "Pulls");
}

#[test]
fn resting_screenshots_retry_without_opening_reader() {
    let mut s = list(1198, &format!("![one]({FIRST})"));
    let fixture = s.dir.path().join("fixture.png");
    fs::File::create(&fixture).expect("truncate fixture");
    let row = s.bounds("pull row");
    s.hit("View 1 screenshot");
    s.draw();
    assert_eq!(s.state().decisions, "Pulls");
    assert!(s.state().viewer.is_none());
    assert_eq!(s.bounds("pull row"), row);
    image::RgbImage::new(100, 50)
        .save(fixture)
        .expect("restore");
    s.hit("Retry screenshot");
    s.draw();
    assert_eq!(s.state().viewer.as_deref(), Some(FIRST));
    assert_eq!(s.state().decisions, "Pulls");
}
