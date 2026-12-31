use super::{Model, SAMPLE, Session, Write, fs, install, isolated, messages, stub, watch_shot};
use crate::pulls::tests::HEAD;
use docket_core::{
    pull::{
        receipt::{Store, Verdict},
        sent_back,
    },
    question::{Action, Draft, Kind, Questions},
};
const URL: &str = "https://github.com/demo/alpha/pull/158";
const BASE: &str = "1111111111111111111111111111111111111111";
const FIX: &str = "Send back for a fix";
mod many_pictures;
mod new_screen;
mod summary;
const READY: &str = "Design evidence ready · 2 changes · 4 pictures";
const MISSING: &str = "test-1.1/warning-colours: missing Before";

fn asset(change: &str, name: &str) -> String {
    format!("https://github.com/demo/alpha/blob/{BASE}/test-1.1/{change}/{name}.png?raw=true")
}
fn proposal(store: &Questions) -> (String, String) {
    let warning = asset("warning-colours", "proposal");
    let badge = asset("badge", "proposal");
    let question=store.create_design(Draft{ticket:Some("test-1.1".into()),pull:None,kind:Kind::Design,title:"Which project counter?".into(),ask:"Compare warning-colours and badge.".into(),recommendation:None,options:vec!["One count".into(),"Neither".into()],evidence:vec![warning.clone(),badge.clone()],asked_by:None},serde_json::from_str(&format!(r#"{{"One count":{{"warning-colours":["{warning}"],"badge":["{badge}"]}},"Neither":{{}}}}"#)).unwrap(),None).unwrap();
    store
        .respond(&question, Action::Pick(vec!["One count".into()]))
        .unwrap();
    let id = question.header.id;
    let hash = store.show_with_design(&id).unwrap().1.unwrap().proposal;
    (id, hash)
}
fn body(id: &str, hash: &str) -> String {
    let pair = |name: &str| {
        format!(
            "test-1.1/{name} | ![Before]({}) | ![After]({})",
            asset(name, "before"),
            asset(name, "after")
        )
    };
    format!(
        "## Summary\nTickets: test-1.1\nDesign: test-1.1 {id} {hash} One count\nVisual change: test-1.1/warning-colours: Remove colour from failing checks, merge conflicts and requests for fixes. Keep the status in words.\nVisual change: test-1.1/badge: Replace four coloured dots with one count of decisions waiting for you.\n\n## Evidence\nCaptured: {BASE} {HEAD}\n\nChange | Before | After\n---|---|---\n{}\n{}",
        pair("warning-colours"),
        pair("badge")
    )
}
fn listing(s: &Session, text: &str, head: &str) {
    list_number(s, text, head, 158);
}
fn list_number(s: &Session, text: &str, head: &str, number: u64) {
    list_status(s, text, head, number, "MERGEABLE");
}
fn list_status(s: &Session, text: &str, head: &str, number: u64, mergeable: &str) {
    let json = SAMPLE
        .replace("MERGEABLE", mergeable)
        .replace("\"number\":7", &format!("\"number\":{number}"))
        .replace("pull/7", &format!("pull/{number}"))
        .replace(
            "Rebuild index",
            if text.contains("reader-658") {
                "Show approval status in the ticket reader"
            } else {
                "Count project decisions and change warning colours"
            },
        )
        .replace(HEAD, head)
        .replace(
            "\"body\":\"\"",
            &format!(
                "\"baseRefOid\":\"{BASE}\",\"body\":{}",
                serde_json::to_string(text).unwrap()
            ),
        );
    let dir = s.dir.path();
    stub(
        dir,
        &format!(
            "if [ \"$1\" = api ]; then case \"$4\" in
              *badge/after.png*) test ! -f '{0}/fail' || exit 1;;
              *warning-colours/before.png*|*menu-1198/before.png*) test ! -f '{0}/large.png' || exec /bin/cat '{0}/large.png';;
            esac; exec /bin/cat '{0}/fixture.png'; fi\nprintf '%s' '{json}'",
            dir.display()
        ),
    );
}
fn refresh(s: &mut Session, text: &str) {
    listing(s, text, HEAD);
    s.hit("Refresh");
    s.draw();
}
fn refresh_conflicting(s: &mut Session, text: &str) {
    list_status(s, text, HEAD, 158, "CONFLICTING");
    s.hit("Refresh");
    s.draw();
}
fn setup(width: u16, coordinator: bool) -> (Session, Questions, String, String) {
    fixture(width, coordinator, 900., proposal, body)
}
fn fixture(
    width: u16,
    coordinator: bool,
    height: f32,
    proposal: fn(&Questions) -> (String, String),
    body: fn(&str, &str) -> String,
) -> (Session, Questions, String, String) {
    let mut s = Session::sized(f32::from(width), height);
    let dir = s.dir.path();
    let root = dir.join("alpha");
    fs::File::create_new(root.join("docket.toml"))
        .unwrap()
        .write_all(b"prefix='test'\n")
        .unwrap();
    let ticket = root.join("tickets/test-1.1.md");
    let source = fs::read_to_string(&ticket).unwrap();
    fs::File::create(&ticket)
        .unwrap()
        .write_all(source.replace("labels: []", "labels: [design]").as_bytes())
        .unwrap();
    image::RgbImage::new(160, 80)
        .save(dir.join("fixture.png"))
        .unwrap();
    let store = Questions::open(&root).unwrap();
    let (id, hash) = proposal(&store);
    let mut config = tempfile::NamedTempFile::new().unwrap();
    writeln!(config, "repos = ['{0}/alpha']", dir.display()).unwrap();
    if coordinator {
        writeln!(config, "[coordinators]\n'{0}/alpha' = 't99'", dir.display()).unwrap();
    }
    listing(
        &s,
        "## Summary\nOne number per project.\n\n## Evidence\nBefore | After\n---|---\n![badge](https://github.com/demo/alpha/blob/d6c3582/test-1.1/before.png?raw=true) | ![badge](https://github.com/demo/alpha/blob/d6c3582/test-1.1/after.png?raw=true)\n\n**Not verified:** warnings lose colour.",
        HEAD,
    );
    install(&mut s, Model::read(config.path()));
    if width == 658 {
        s.hit("Decisions");
        s.draw();
    }
    s.hit("Pull requests");
    s.draw();
    let text = body(&id, &hash);
    (s, store, id, text)
}
fn missing(text: &str) -> String {
    text.replace(
        &format!("![Before]({})", asset("warning-colours", "before")),
        "",
    )
}
#[test]
fn cards() {
    if !isolated("marked_pull::cards") {
        return;
    }
    for width in [658, 1198] {
        let (mut s, store, _, text) = setup(width, false);
        assert!(s.visible("Not ready · 2 of 2 changes need fixes"));
        assert!(s.visible("Approve"));
        assert!(!s.visible(FIX));
        watch_shot(&mut s, &format!("missing-{width}"));
        refresh(&mut s, &missing(&text));
        assert!(s.visible(MISSING));
        assert!(s.visible("Approve"));
        assert!(!s.visible(FIX));
        watch_shot(&mut s, &format!("one-{width}"));
        s.hit("pull row");
        s.draw();
        assert!(s.visible(MISSING) && s.visible("Approve"));
        watch_shot(&mut s, &format!("advisory-desk-{width}"));
        s.hit("Close");
        s.draw();
        refresh(&mut s, &text);
        assert!(s.visible(READY));
        assert!(s.visible("Approve"));
        watch_shot(&mut s, &format!("ready-{width}"));
        s.hit("View 2 changes");
        s.draw();
        assert!(s.visible("Pull request changes"));
        s.hit("Open comparison 1");
        s.draw();
        assert!(s.state().viewer.is_some());
        s.list_key("escape");
        s.draw();
        assert!(s.visible("Pull request changes"));
        s.list_key("escape");
        s.draw();
        assert!(!s.visible("Pull request changes"));
        let receipts = Store::local(URL, store.root(), false).unwrap();
        assert_eq!(receipts.check(HEAD), Verdict::Missing);
        listing(&s, &missing(&text), HEAD);
        s.hit("Approve");
        s.draw();
        assert_eq!(receipts.check(HEAD), Verdict::Missing);
        assert!(s.visible(MISSING));
        assert_eq!(sent_back::list(Some(URL)).unwrap(), []);
        refresh(&mut s, &missing(&text));
        s.hit("pull row");
        s.draw();
        assert!(s.visible(MISSING));
        s.hit("Approve");
        s.draw();
        assert_eq!(receipts.check(HEAD), Verdict::OwnerApproved);
        assert!(s.visible(MISSING));
        watch_shot(&mut s, &format!("advisory-approved-{width}"));
    }
}
#[test]
fn ready_pull_card_controls_share_a_sixteen_pixel_right_inset() {
    use gpui::px;

    if !isolated("marked_pull::ready_pull_card_controls_share_a_sixteen_pixel_right_inset") {
        return;
    }
    for (width, narrow_pane) in [(658, false), (1198, false), (1198, true)] {
        let (mut s, store, _, text) = setup(width, false);
        if narrow_pane {
            s.hit("Close");
            s.hit("List");
            s.shell
                .update(&mut s.app, |shell, _| shell.set_split(Some(90)).unwrap());
            s.draw();
            s.hit("Pull requests");
        }
        refresh(&mut s, &text);
        s.hit("Approve");
        s.draw();
        assert_eq!(
            Store::local(URL, store.root(), false).unwrap().check(HEAD),
            Verdict::OwnerApproved
        );
        assert!(!s.visible("Approve"));
        for label in ["Show changes", "Hide changes"] {
            let card = s.bounds("measured pull").right();
            // The Pictures and approval probes sit inside their 1 px borders.
            let pictures = s.bounds("View 2 changes").right() + px(1.);
            let approval = s.bounds("approval slot").right() + px(1.);
            let changes = s.bounds(label);
            if narrow_pane {
                assert!(changes.top() >= s.bounds(READY).bottom(), "wrapped {label}");
            }
            assert_eq!(
                [card - pictures, card - changes.right(), card - approval],
                [px(16.); 3],
                "{width}px: Pictures / {label} / Approved"
            );
            s.hit(label);
            s.draw();
        }
    }
}

#[test]
fn send_back() {
    if !isolated("marked_pull::send_back") {
        return;
    }
    let (mut s, store, _, text) = setup(658, true);
    refresh_conflicting(&mut s, &missing(&text));
    assert!(!s.visible("Approve"));
    s.hit(FIX);
    s.draw();
    let record = sent_back::read(URL, HEAD).unwrap().unwrap();
    assert_eq!(record.design_gaps, [MISSING]);
    assert_eq!(record.checks, []);
    assert!(messages().contains("missing Before"), "{}", messages());
    assert_eq!(
        Store::local(URL, store.root(), false).unwrap().check(HEAD),
        Verdict::Missing
    );
    // Replacing a picture does not change the commit that was sent back.
    refresh(&mut s, &text);
    assert!(s.visible("Already sent back") && !s.visible("Approve"));
    assert!(s.visible(MISSING));
}
fn wording(store: &Questions) -> (String, String) {
    let question = store
        .create(Draft {
            ticket: Some("test-1.1".into()),
            pull: None,
            kind: Kind::Text,
            title: "Button wording".into(),
            ask: "What should the button say?".into(),
            recommendation: None,
            options: vec![],
            evidence: vec![],
            asked_by: None,
        })
        .unwrap();
    let answer = store
        .respond(&question, Action::Write("Show one count.".into()))
        .unwrap();
    (answer.question.header.id, String::new())
}

#[test]
fn wording_answers_change_the_advisory_without_approving_the_pull() {
    if !isolated("marked_pull::wording_answers_change_the_advisory_without_approving_the_pull") {
        return;
    }
    let (mut s, store, id, text) = fixture(658, false, 900., wording, |_, _| {
        "## Summary\nTickets: test-1.1\nShow one count.".into()
    });
    let receipts = Store::local(URL, store.root(), false).unwrap();
    refresh(&mut s, &text);
    assert!(s.visible("Approve"));
    assert!(!s.visible(FIX));
    assert_eq!(receipts.check(HEAD), Verdict::Missing);
    let question = store.show(&id).unwrap();
    store.respond(&question, Action::Reopen).unwrap();
    refresh(&mut s, &text);
    assert!(s.visible("test-1.1: missing current approval for Design"));
    assert!(s.visible("Approve"));
    let question = store.show(&id).unwrap();
    store
        .respond(&question, Action::Write("Show one count.".into()))
        .unwrap();
    refresh(&mut s, &text);
    let _picture_proposal = proposal(&store);
    refresh(&mut s, &text);
    assert!(s.visible("Approve"));
    assert!(!s.visible(FIX));
    assert_eq!(receipts.check(HEAD), Verdict::Missing);
}

#[test]
fn two_marked_tickets_and_a_late_label() {
    if !isolated("marked_pull::two_marked_tickets_and_a_late_label") {
        return;
    }
    let (mut s, store, _, text) = setup(658, false);
    let text = text.replace("Tickets: test-1.1", "Tickets: test-1.1, test-1");
    refresh(&mut s, &text);
    assert!(s.visible(READY));
    let file = store.root().join("tickets/test-1.md");
    let source = fs::read_to_string(&file).unwrap();
    fs::File::create(file)
        .unwrap()
        .write_all(source.replace("labels: []", "labels: [design]").as_bytes())
        .unwrap();
    s.hit("Approve");
    s.draw();
    assert_eq!(
        Store::local(URL, store.root(), false).unwrap().check(HEAD),
        Verdict::Missing
    );
    assert!(s.visible("Approve"));
    assert!(s.visible("test-1: missing current approval for Design"));
    assert!(!s.visible(FIX));
}

#[test]
fn picture_reasons() {
    if !isolated("marked_pull::picture_reasons") {
        return;
    }
    let large = "Too large: 9,392,320 pixels. Limit: 9,000,000. The coordinator must replace it.";
    for width in [658, 1198] {
        for case in ["size", "retry"] {
            let (mut s, _, _, text) = setup(width, false);
            if case == "size" {
                image::GrayImage::new(2396, 3920)
                    .save(s.dir.path().join("large.png"))
                    .unwrap();
            } else {
                fs::File::create_new(s.dir.path().join("fail")).unwrap();
            }
            refresh(&mut s, &text);
            watch_shot(&mut s, &format!("{case}{width}"));
            assert!(s.visible("Approve"));
            assert!(!s.visible(FIX));
            for expanded in [false, true] {
                if expanded {
                    s.hit("pull row");
                    s.draw();
                }
                assert_eq!(s.visible("Retry design"), case == "retry");
                assert_eq!(s.visible(large), case == "size");
                assert_eq!(s.visible("Download failed."), case == "retry");
            }
        }
    }
}

#[test]
fn send_back_receipt_formats_saved_picture_dimensions() {
    if !isolated("marked_pull::send_back_receipt_formats_saved_picture_dimensions") {
        return;
    }
    let (mut s, _, _, text) = setup(658, true);
    let path = s.dir.path().join("large.png");
    image::GrayImage::new(8, 9509).save(&path).unwrap();
    refresh_conflicting(&mut s, &text);
    s.hit(FIX);
    s.draw();
    let record = sent_back::read(URL, HEAD).unwrap().unwrap();
    assert!(
        record
            .design_gaps
            .iter()
            .any(|gap| gap.contains("Too tall: 9509 pixels. Limit: 8192."))
    );
    let label = "warning-colours: Before picture is 9,509 px tall. Limit: 8,192 px.";
    assert!(s.visible(label));
    fs::remove_file(path).unwrap();
    refresh(&mut s, &text);
    assert!(s.visible(label));
}

#[test]
fn mixed_pictures() {
    if !isolated("marked_pull::mixed_pictures") {
        return;
    }
    let (mut s, _, _, text) = fixture(658, true, 1100., proposal, body);
    image::GrayImage::new(2396, 3920)
        .save(s.dir.path().join("large.png"))
        .unwrap();
    let fail = s.dir.path().join("fail");
    fs::File::create_new(&fail).unwrap();
    let gap = text.replace(&format!("![Before]({})", asset("badge", "before")), "");
    refresh_conflicting(&mut s, &gap);
    assert!(s.visible("warning-colours Before"));
    assert!(s.visible("badge After"));
    assert!(s.visible("Retry design"));
    s.hit("Retry design");
    s.draw();
    assert!(s.visible("Download failed."));
    assert!(s.visible("Retry design"));
    s.hit(FIX);
    s.draw();
    let record = sent_back::read(URL, HEAD).unwrap().unwrap();
    assert!(record.design_gaps.contains(&"test-1.1/warning-colours Before: Too large: 9392320 pixels. Limit: 9000000. The coordinator must replace it.".into()));
    assert!(
        record
            .design_gaps
            .contains(&"test-1.1/badge After: Download failed.".into())
    );
    fs::remove_file(fail).unwrap();
    s.hit("Retry design");
    s.draw();
    assert!(s.visible("warning-colours Before"));
    assert!(!s.visible("badge After"));
    assert!(!s.visible("Retry design"));
    assert!(!s.visible("Approve"));
}

#[test]
fn recheck() {
    if !isolated("marked_pull::recheck") {
        return;
    }
    let (mut s, store, id, text) = setup(1198, false);
    let fail = s.dir.path().join("fail");
    fs::File::create_new(&fail).unwrap();
    refresh(&mut s, &text);
    assert!(s.visible("Retry design"));
    assert!(s.visible("Approve"));
    watch_shot(&mut s, "failed-1198");
    fs::remove_file(fail).unwrap();
    // Draw the click synchronously before the headless executor can finish the fetch.
    let position = s.bounds("Retry design").center();
    s.press(position.x.into(), position.y.into());
    s.app
        .update(|cx| cx.set_global(crate::input_tests::Targets::default()));
    s.app
        .update_window(s.handle.into(), |_, window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                    position,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            window.draw(cx).clear(cx);
        })
        .unwrap();
    assert!(s.visible("Retrying download…"));
    assert!(s.visible("Approve"));
    assert!(!s.visible("Retry design"));
    s.app.run_until_parked();
    s.draw();
    assert!(s.visible(READY));
    let receipts = Store::local(URL, store.root(), false).unwrap();
    stub(s.dir.path(), "exit 1");
    s.hit("Refresh");
    s.draw();
    assert!(!s.visible("Approve"));
    assert!(!s.visible("Retry design"));
    assert!(s.visible("Refresh"));
    refresh(&mut s, &text);
    listing(&s, &text, BASE);
    s.hit("Approve");
    s.draw();
    assert!(s.visible("Approve"));
    assert_eq!(receipts.check(HEAD), Verdict::Missing);
    refresh(&mut s, &text);
    store
        .change(&id, Action::Reopen, Some(docket_core::Role::Owner))
        .unwrap();
    s.hit("Approve");
    s.draw();
    assert!(s.visible("Approve"));
    assert_eq!(receipts.check(HEAD), Verdict::Missing);
}
