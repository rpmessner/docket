use super::{COMPLETE, Model, Session, wake};
use docket_core::steps::{DeliveryState, Steps};
use std::{env, fs, io::Write, path::PathBuf};

fn shot(s: &mut Session, width: u16, frame: &str) {
    let Some(dir) = env::var_os("DOCKET_STEP_SHOTS") else {
        return;
    };
    s.draw();
    let bytes = s.shell.update(&mut s.app, |shell, cx| {
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(docket_wire::Request::Shot);
        shell.graph.capture_motion = None;
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    fs::File::create(PathBuf::from(dir).join(format!("{frame}-{width}.png")))
        .unwrap()
        .write_all(&bytes)
        .unwrap();
}

#[test]
fn grouped() {
    if !wake::isolated_case("steps::grouped", "input_tests::step_results::grouped") {
        return;
    }
    for width in [658_u16, 1198] {
        for frame in ["cleared", "resent", "replacement"] {
            exercise(width, frame);
        }
    }
}

fn harbor(width: u16) -> (Session, Steps, Vec<String>) {
    let mut s = Session::sized(width.into(), 820.);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    let root = s.dir.path().join("harbor");
    fs::rename(s.dir.path().join("alpha"), &root).unwrap();
    writeln!(
        fs::File::create(root.join("docket.toml")).unwrap(),
        "prefix='test'"
    )
    .unwrap();
    let store = Steps::open(&root).unwrap();
    let mut ids = Vec::new();
    for (number, title) in (2..).zip([
        "Check the first backup",
        "Restore a sample file",
        "Verify the checksum",
        "Eject the backup drive",
        "Reconnect the drive",
        "Check the nightly schedule",
        "Confirm the next backup date",
    ]) {
        let id = format!("test-{number}");
        fs::File::create(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(
                COMPLETE
                    .replace("test-1", &id)
                    .replace("Read me", title)
                    .as_bytes(),
            )
            .unwrap();
        ids.push(
            store
                .create(Some(&id), title, "I'll verify the backup log.", None, "t99")
                .unwrap()
                .id,
        );
    }
    let config = docket_platform::window_config().unwrap();
    assert!(config.starts_with(env::temp_dir()));
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    writeln!(fs::File::create(&config).unwrap(), "repos = [{root:?}]").unwrap();
    wake::install(&mut s, Model::read(&config));
    s.hit("Backlog tab");
    s.hit("needs you harbor");
    s.hit("Your steps");
    (s, store, ids)
}

#[test]
fn stale_resend_yields_to_another_windows_clear() {
    if !wake::isolated_case(
        "steps::stale_resend",
        "input_tests::step_results::stale_resend_yields_to_another_windows_clear",
    ) {
        return;
    }
    fs::File::create(env::temp_dir().join("offline")).unwrap();
    let (mut s, store, ids) = harbor(658);
    let id = ids.first().unwrap();
    s.hit(&format!("Done {id}"));
    s.draw();
    s.hit(&format!("Expand result {id}"));
    let row = store
        .list()
        .unwrap()
        .into_iter()
        .find(|r| &r.id == id)
        .unwrap();
    store
        .clear_delivery(&store.delivery(&row).unwrap().unwrap())
        .unwrap();
    s.hit("Resend");
    s.draw();
    wake::install(
        &mut s,
        Model::read(&docket_platform::window_config().unwrap()),
    );
    s.draw();
    assert!(!s.visible("Delivery uncertain"));
    assert!(!s.visible("1 result not delivered"));
    assert_eq!(
        store.delivery(&row).unwrap().unwrap().state,
        DeliveryState::Cleared
    );
}

fn exercise(width: u16, frame: &str) {
    let offline = env::temp_dir().join("offline");
    let live = env::temp_dir().join("root");
    fs::File::create(&offline).unwrap();
    let (mut s, store, ids) = harbor(width);
    let config = docket_platform::window_config().unwrap();
    let root = s.dir.path().join("harbor");
    let [first, second, _, _, _, last, _pending]: &[String; 7] = ids.as_slice().try_into().unwrap();
    for id in ids.iter().take(5) {
        s.hit(&format!("Done {id}"));
        s.draw();
    }
    s.bounds("Show done (5)");
    s.bounds("5 results not delivered");
    assert!(!s.visible("Resend"));
    s.hit(&format!("Expand result {first}"));
    s.bounds("Resend");
    s.bounds("Clear");
    if frame == "cleared" {
        shot(&mut s, width, "failed");
        s.hit("Clear");
        s.draw();
        s.bounds("4 results not delivered");
        s.bounds("Show done (5)");
        assert!(!s.visible(&format!("Expand result {first}")));
        s.hit(&format!("Expand result {second}"));
        shot(&mut s, width, frame);
        fs::remove_file(offline).unwrap();
        return;
    }
    fs::remove_file(offline).unwrap();
    writeln!(fs::File::create(&live).unwrap(), "{}", root.display()).unwrap();
    wake::install(&mut s, Model::read(&config));
    let sent = if frame == "resent" {
        // Draw once before the executor gets to finish the paste.
        let position = s.bounds("Resend").center();
        s.press(position.x.into(), position.y.into());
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
            })
            .unwrap();
        s.draw();
        s.bounds("Sending");
        assert!(!s.visible("Resend"));
        assert!(!s.visible("Clear"));
        s.draw();
        s.bounds("4 results not delivered");
        s.bounds("receipt test-2 · Done · Resent · Delivered to coordinator t42");
        s.hit(&format!("Expand result {second}"));
        first
    } else {
        s.hit(&format!("Done {last}"));
        s.draw();
        s.bounds("5 results not delivered");
        s.bounds("receipt test-7 · Done · Delivered to current coordinator t42");
        last
    };
    let log = fs::read_to_string(env::temp_dir().join("messages")).unwrap();
    let sends: Vec<_> = log.lines().filter(|l| l.contains(sent)).collect();
    assert_eq!(sends.len(), 1, "{log}");
    assert!(sends.first().unwrap().contains("t42"), "{log}");
    let row = store
        .list()
        .unwrap()
        .into_iter()
        .find(|r| r.id == *sent)
        .unwrap();
    let receipt = store.delivery(&row).unwrap().unwrap();
    assert_eq!(receipt.state, DeliveryState::Delivered);
    assert_eq!(receipt.address.as_deref(), Some("t42"));
    shot(&mut s, width, frame);
    fs::remove_file(live).unwrap();
}
