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
            "if [ \"$1\" = api ]; then\n  echo hit >> '{0}/requests'\n  case \"$*\" in *404*) exit 1;; esac\n  exec /bin/cat '{0}/fixture.png'\nfi\nprintf '%s' '[{rows}]'",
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
        // The action row wraps in a narrow pane. Reveal the last card at either width.
        shell.scroll.pulls.scroll_to_bottom();
    });
    s.draw();
    s
}

fn chart_list(width: u16, body: &str) -> Session {
    let s = list(width, body);
    let dir = s.dir.path();
    design::charts(dir);
    stub(
        dir,
        &format!(
            "case \"$*\" in *after.png*) pic=peak;; *456*) pic=notice;; *) pic=base;; esac\nexec /bin/cat '{}/'\"$pic\".png",
            dir.display()
        ),
    );
    s
}

#[test]
fn paired_pull_changes() {
    let third = FIRST.replace("123", "456");
    let body = format!(
        "Before | After\n---|---\n![]({FIRST}) | ![]({SECOND})\nTrend | Mark the peak\nnew | ![]({third}) Warning"
    );
    for width in [658_u16, 1198] {
        let mut s = chart_list(width, &body);
        s.hit("View 3 screenshots");
        s.draw();
        assert_eq!(
            s.state().viewer.as_deref(),
            Some(FIRST),
            "{width}: open chart"
        );
        assert!(!s.visible("Before"));
        if width == 1198 {
            assert!(s.bounds("Single").left() > px(500.));
        }
        capture(&mut s, width.into(), "pull-single");
        s.list_key("right");
        assert_eq!(s.state().viewer.as_deref(), Some(SECOND));
        s.hit("Paired");
        s.draw();
        capture(&mut s, width.into(), "pull-paired");
        let reopened = Shell::empty(Some(Journal(s.dir.path().to_owned())));
        assert_eq!(reopened.screenshot_mode, crate::paired::mode::State::Paired);
        let before = s.bounds("Pane Before");
        let after = s.bounds("Pane After");
        s.hit("Select Before");
        assert_eq!(s.state().viewer.as_deref(), Some(FIRST));
        s.hit("Select After");
        assert_eq!(s.state().viewer.as_deref(), Some(SECOND));
        if width == 658 {
            assert!(before.bottom() < after.top());
        } else {
            assert!(before.right() < after.left());
            assert!(before.left() < px(100.));
        }
        s.hit("Single");
        assert_eq!(s.state().viewer.as_deref(), Some(SECOND));
        s.hit("Paired");
        s.list_key("right");
        assert_eq!(s.state().viewer.as_deref(), Some(third.as_str()));
        assert!(!s.visible("Before"));
        capture(&mut s, width.into(), "pull-new");
        s.hit("Open in browser");
        assert_eq!(s.state().recorded_open.as_deref(), Some(third.as_str()));
        assert!(s.state().viewer.is_some());
        s.list_key("escape");
        s.hit("View 3 screenshots");
        s.draw();
        assert!(s.visible("Before"));
        s.list_key("left");
        assert_eq!(s.state().viewer.as_deref(), Some(third.as_str()));
        s.hit("Single");
        s.list_key("left");
        assert_eq!(s.state().viewer.as_deref(), Some(SECOND));
    }
}

#[test]
fn paired_preference_survives_single_fallback() {
    use crate::paired::mode;
    for width in [658_u16, 1198] {
        let mut s = chart_list(width, &format!("![]({FIRST}) ![]({SECOND})"));
        s.shell.update(&mut s.app, |shell, _| {
            shell.screenshot_mode = mode::State::Paired;
        });
        s.hit("View 2 screenshots");
        s.draw();
        assert_eq!(
            s.state().viewer.as_deref(),
            Some(FIRST),
            "{width}: open chart"
        );
        capture(&mut s, width.into(), "pull-fallback");
        assert!(s.visible("No complete Before / After rows. Showing single screenshots."));
        s.hit("Paired");
        s.list_key("right");
        assert_eq!(s.state().viewer.as_deref(), Some(SECOND));
        s.shell.update(&mut s.app, |shell, _| {
            assert_eq!(shell.screenshot_mode, mode::State::Paired);
        });
    }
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
