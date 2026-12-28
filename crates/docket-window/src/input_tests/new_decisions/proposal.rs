use super::{Model, Repository, Session};
use crate::input_tests::COMPLETE;
use std::{fs, io::Write};

const TITLES: [&str; 13] = [
    "Check timetable updates",
    "Mark missed transfers",
    "Restore overnight stops",
    "Compare weekend schedules",
    "Keep the selected depot",
    "Export platform changes",
    "Remove duplicate delays",
    "Show the last train home",
    "Flag short turnarounds",
    "Restore saved detours",
    "Group replacement buses by the train they cover so the dispatcher can see which passengers still need a connection when several stations close for track repairs",
    "Print the morning roster",
    "Check service alerts",
];
const TRANSFER: &str = "## For you
See which connections you’ll miss before you publish a delay. Check the last bus on each route while there’s still time to hold it. The timetable marks each affected departure and shows how long passengers would have to wait for the next train.
## Why now
Dispatchers check two timetables by hand. A late train can strand passengers after the last bus leaves.
## Touches
The transfer check in the draft timetable and the departure rows for trains that share a stop.
## Leaves alone
Published schedules, station displays and the minimum walking time between platforms.
## How to check
Delay the 18:10 by ten minutes. Check that the 18:18 connection shows the next train, then undo the delay.
## Risk or cost
A missing walking time can make a transfer look safe. Mark it unknown instead of assuming zero.
## Visual change
Specified
> Put the warning next to the departure.
> Show the next train underneath.
> Leave the route colour alone.";

pub(in crate::input_tests) fn morning(width: f32) -> Session {
    let mut s = Session::sized(width, if width < 800. { 860. } else { 876. });
    let root = s.dir.path().join("docket");
    fs::create_dir_all(root.join("tickets")).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    let put = |path, text: &str| {
        fs::File::create_new(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    put(root.join("docket.toml"), "prefix='docket'\n");
    for (i, title) in TITLES.iter().enumerate() {
        let id = format!("docket-dnc.37.{}", 16_usize.saturating_add(i));
        let text = COMPLETE
            .replace("test-1", &id)
            .replace("Read me", title)
            .replace("status: open", "status: deferred");
        let (front, _) = text.split_once("Hello.").unwrap();
        let text = match i {
            1 => format!("{front}{TRANSFER}\n"),
            2 => format!("{front}## For you\nRestore stops.\n## How to check\nCheck the last bus.\n## Visual change\nNo\n").replace("type: task", "type: bug"),
            _ => text,
        };
        put(root.join(format!("tickets/{id}.md")), &text);
    }
    let go = root.join(".git/docket/go");
    fs::create_dir_all(go.join("history")).unwrap();
    for (i, title) in ["Passenger connections across regional trains and night buses during major station closures", "Weekend service", "Dispatch handover", "Station displays", "Replacement buses", "Driver schedules"].iter().enumerate() {
        let epic = format!("docket-r{i}a");
        let text = COMPLETE.replace("test-1", &epic).replace("Read me", title).replace("type: task", "type: epic");
        put(root.join(format!("tickets/{epic}.md")), &text);
        for n in 1..=if i == 5 {3} else {4} {
            let id = format!("{epic}.{n}");
            let text = COMPLETE.replace("test-1", &id).replace("parent: null", &format!("parent: {epic}")).replace("Read me", &format!("{title} {n}"));
            put(root.join(format!("tickets/{id}.md")), &text);
            put(go.join(id), r#"{"by":"owner","at":"2026-12-15T12:00:00Z"}"#);
        }
    }
    let mut model = Model::default();
    model.add_repo(Repository::load(&root).unwrap());
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model = Some(model);
        cx.notify();
    });
    s.draw();
    if width < 800. {
        s.hit("Decisions");
    }
    s.reveal("Work approvals", "›");
    s.hit("Work approvals");
    s.hit("Approve docket-dnc.37.16");
    s.bounds("Needs your decision 12");
    s
}

fn capture(s: &mut Session, name: &str) {
    let Some(dir) = std::env::var_os("DOCKET_PROPOSAL_SHOTS") else {
        return;
    };
    let bytes = s.shell.update(&mut s.app, |shell, cx| {
        shell.scale = 1.;
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(docket_wire::Request::Shot);
        shell.graph.capture_motion = None;
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    docket_platform::save_capture(
        &std::path::Path::new(&dir).join(format!("{name}.png")),
        &bytes,
    )
    .unwrap();
}

#[test]
fn proposal_refresh_and_scroll() {
    for (width, x) in [(658., 310.), (1198., 880.)] {
        let mut s = morning(width);
        let root = s.dir.path().join("docket");
        let reload = |s: &mut Session| {
            let mut model = Model::default();
            model.add_repo(Repository::load(&root).unwrap());
            s.shell.update(&mut s.app, |shell, cx| {
                assert!(shell.install(model, std::time::Instant::now(), cx));
            });
            s.draw();
        };
        let above = "ledger row docket-dnc.37.19";
        let start = s.bounds(above);
        s.scroll_at(x, -90.);
        s.draw();
        let scrolled = s.bounds(above);
        assert!(scrolled.top() < start.top());
        s.hit("Show proposal docket-dnc.37.20");
        assert_eq!(scrolled, s.bounds(above));
        reload(&mut s);
        s.bounds("Hide proposal docket-dnc.37.20");
        let path = root.join("tickets/docket-dnc.37.20.md");
        let hidden = root.join("removed.md");
        fs::rename(&path, &hidden).unwrap();
        reload(&mut s);
        assert!(!s.visible("ledger row docket-dnc.37.20"));
        fs::rename(hidden, path).unwrap();
        reload(&mut s);
        s.bounds("Show proposal docket-dnc.37.20");
    }
}

#[test]
fn proposal_layout() {
    for width in [658., 1198.] {
        let mut s = morning(width);
        assert!(!s.visible("proposal For you"));
        capture(&mut s, &format!("new-rows-{width}-after"));
        let fixed = |s: &mut Session| {
            [
                "Needs your decision",
                "read go docket-dnc.37.17",
                "ledger number docket-dnc.37.17",
                "Approve docket-dnc.37.17",
                "More actions for docket-dnc.37.17",
            ]
            .map(|key| s.bounds(key))
        };
        let button = s.bounds("Show proposal docket-dnc.37.17");
        let title = s.bounds("read go docket-dnc.37.17");
        assert!(title.left() >= button.right() + crate::theme::Theme::gap());
        let initial = fixed(&mut s);
        let next = "ledger row docket-dnc.37.18";
        let below = s.bounds(next);
        s.hit("Show proposal docket-dnc.37.17");
        assert_eq!(initial, fixed(&mut s));
        assert_eq!(button, s.bounds("Hide proposal docket-dnc.37.17"));
        assert_eq!(button.left(), s.bounds("proposal For you").left());
        assert!(s.bounds(next).top() > below.top());
        capture(&mut s, &format!("new-open-{width}-after"));
        let mut bottom = initial.last().unwrap().bottom();
        for heading in [
            "For you",
            "Why now",
            "Touches",
            "Leaves alone",
            "How to check",
            "Risk or cost",
            "Visual change",
        ] {
            let answer = s.bounds(&format!("proposal {heading}"));
            assert!(answer.top() >= bottom);
            bottom = answer.bottom();
        }
        assert!(bottom <= s.bounds(next).top());
        s.bounds("Put the warning next to the departure.\nShow the next train underneath.\nLeave the route colour alone.");
        s.hit("Hide proposal docket-dnc.37.17");
        assert_eq!(below, s.bounds(next));
        s.hit("Show proposal docket-dnc.37.18");
        for label in ["For you", "How to check", "Visual change"] {
            s.bounds(&format!("proposal {label}"));
        }
        for label in ["Why now", "Touches", "Leaves alone", "Risk or cost"] {
            assert!(!s.visible(&format!("proposal {label}")));
        }
        s.hit("Show proposal docket-dnc.37.17");
        s.bounds("Show proposal docket-dnc.37.18");
    }
}
