use super::{Session, sample_with};
use crate::pulls::tests::stub;
use std::{env, fs, io::Write, path::PathBuf, time::SystemTime};

const DATA: [super::Epic<'static>; 6] = {
    let mut data = super::DATA;
    data[0].0 = "q4a";
    data[1].0 = "dnc.37";
    data[1].1 = "Search archived projects";
    data[1].2 = "rrbdw";
    data[1].3[0] = "Include archived notes in offline search results";
    data[1].3[4] = "Index archived projects in the background";
    data[3].1 = "Review notifications";
    data[5].1 =
        "Keep keyboard focus on the last active project when switching between remote workspaces";
    data[5].2 = "ddwdd";
    data
};

fn proposal(id: &str, text: String) -> String {
    if id != "docket-dnc.37.17" {
        return text;
    }
    text.replace("Find archived notes.","Find notes from archived projects without reopening them or connecting to the server.")
        .replace("Search skips them.","Archiving a project removes its notes from search. That hides past decisions when you need them during a review.")
        .replace("Search index.","Keep archived notes in the local index. Mark each result with the project it came from.")
        .replace("Sorting.","The project picker still hides archived projects. Search results keep their current order.")
        .replace("Search for an archived note and see it.","Archive a project, go offline and search for a phrase from one of its notes.")
        .replace("Larger index.","The local index takes more disk space.")
}

fn fakes() {
    let dir = env::temp_dir();
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    writeln!(
        fs::File::create_new(dir.join("when")).unwrap(),
        "{}",
        now.saturating_sub(300_000)
    )
    .unwrap();
    stub(
        &dir,
        r#"
read -r root < "$TMPDIR/root"
read -r when < "$TMPDIR/when"
case "$1 $2" in
 'ls --all') echo '{"terminals":[{"address":"t38","state":"finished"}]}' ;;
 'ls --json')
   printf '{"terminals":[{"address":"t44","state":"live"}'
   for n in 41 42 43 45 46; do
     test "$n" != 41 || test ! -f "$TMPDIR/lost" || continue
     test "$n" != 42 || test ! -f "$TMPDIR/absent" || continue
     test "$n" != 46 || test -f "$TMPDIR/started" || continue
     printf ',{"address":"t%s","state":"live"}' "$n"
   done
   echo ']}' ;;
 'get t38') echo '{"address":"t38","state":"finished","cwd":"'"$root"'","labels":{"role":"coordinator","scope":"docket-k6f"},"exit_code":129,"finished_ms":'"$when"'}' ;;
 'get '*)
   labels='"role":"coordinator"'
   case "$2" in
     t41) labels="$labels,"'"scope":"docket-dnc.37"' ;;
     t43|t45) labels="$labels,"'"scope":"docket-m8p"' ;;
     t44) labels='"role":"owner-chat"' ;;
     t46) read -r scope < "$TMPDIR/started"; labels="$labels,\"scope\":\"$scope\"" ;;
   esac
   echo '{"address":"'"$2"'","state":"live","cwd":"'"$root"'","labels":{'"$labels"'},"foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"}}' ;;
 *) exit 1 ;;
esac"#,
    );
    fs::rename(dir.join("gh"), dir.join("hc")).unwrap();
    stub(
        &dir,
        r#"
echo "$*" > "$TMPDIR/action"
read -r root < "$TMPDIR/root"
test "$1" = "$root" && test "$2" = --scope && test "$4" = --focus || exit 1
name="${root##*/}-$3"
case "$3:$#" in
 docket-dnc.37:6) test "$5 $6" = '--expect t41' || exit 1; echo "$name: focused t41"; exit 0 ;;
 docket-k6f:4) echo "$name: last coordinator t38 ended by hang-up at 2026-12-16T21:22:00-05:00"; echo "$name: resumed t38 at t46" ;;
 docket-v2z:4) echo "$name: started at t46" ;;
 *) exit 1 ;;
esac
echo "$3" > "$TMPDIR/started""#,
    );
    fs::rename(dir.join("gh"), dir.join("launcher")).unwrap();
}

// The epic button names its epic, or says "epic" where the name does not fit.
fn action_button(s: &mut Session, verb: &str, title: &str) {
    let whole = format!("{verb} {title} coordinator");
    if !s.visible(&whole) {
        s.bounds(&format!("{verb} epic coordinator"));
    }
}

fn fixture(view: &str, width: f32, selection: usize, before: bool) -> Session {
    fixture_with(DATA, view, width, selection, before)
}

fn fixture_with(
    mut data: [super::Epic<'static>; 6],
    view: &str,
    width: f32,
    selection: usize,
    before: bool,
) -> Session {
    let height = match (view, width, before) {
        ("line", 658., false) => 1040.,
        ("line", 658., true) => 914.,
        ("line", _, false) => 1025.,
        ("line", _, true) => 955.,
        ("compact" | "lanes", _, _) => 800.,
        _ => 900.,
    };
    data.swap(1, 4);
    let rows = view == "lanes";
    let mut s = sample_with(
        width,
        rows,
        if rows { &data[..2] } else { &data },
        height,
        proposal,
    );
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    let root = s.dir.path().join("docket");
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    writeln!(
        fs::File::create(env::temp_dir().join("root")).unwrap(),
        "{}",
        root.display()
    )
    .unwrap();
    if view == "absent" {
        fs::File::create(env::temp_dir().join("absent")).unwrap();
    }
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().unwrap();
        model.routing.repos = vec![root.clone()];
        model.routing.coordinator_start = Some("launcher".into());
        model.refresh_routes().unwrap();
        assert_eq!(model.routes[&root].chat.as_deref(), Some("t44"));
        model.routes.get_mut(&root).unwrap().name = Some("docket".into());
        if before {
            model.initiatives.clear();
        }
        model.limits.global = Some(8);
        shell.builds = Some(vec![
            "docket-dnc.37.21".into(),
            "docket-q4a.19".into(),
            "docket-h3j.19".into(),
            "docket-m8p.17".into(),
        ]);
        if !rows {
            let repo = model.repos[0].readable().unwrap();
            shell.live = Some(
                repo.list(Some("in_progress"), None)
                    .into_iter()
                    .map(|t| t.id.clone())
                    .collect(),
            );
            for id in [
                "docket-q4a.18",
                "docket-k6f.18",
                "docket-m8p.18",
                "docket-v2z.17",
            ] {
                shell.terminals.insert(
                    id.into(),
                    docket_core::herdr::Build {
                        terminal: "t42".into(),
                        turn: docket_core::herdr::Turn::Blocked,
                        gate: None,
                        usage_limit: None,
                    },
                );
            }
            shell.graph.map.highlight = Some(format!("docket-{}", DATA[selection].0));
        }
        if view == "line" {
            shell.transition(crate::Event::ShowGo, None).unwrap();
        }
    });
    s.draw();
    s
}

fn shot(s: &mut Session, name: &str, width: f32) {
    let bytes = s.shell.update(&mut s.app, |shell, cx| {
        shell.scale = 1.;
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(docket_wire::Request::Shot);
        shell.graph.capture_motion = None;
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    assert_eq!(
        f32::from(u16::try_from(image::load_from_memory(&bytes).unwrap().width()).unwrap()),
        width
    );
    if let Some(dir) = env::var_os("INITLINE_OUT") {
        let file = PathBuf::from(dir).join(format!("{name}.png"));
        docket_platform::save_capture(&file, &bytes).unwrap();
    }
}

#[test]
fn selection_and_progress() {
    if !crate::input_tests::wake::isolated_case(
        "initline-selection",
        "input_tests::board_lanes::initline::selection_and_progress",
    ) {
        return;
    }
    fakes();
    let mut s = fixture("coverage", 658., 1, false);
    s.hit("tile-docket-v2z");
    s.draw();
    assert_eq!(s.state().epic.as_deref(), Some("docket-v2z"));
    action_button(&mut s, "Start", DATA[3].1);
    s.shell
        .update(&mut s.app, |shell, _| shell.start_in_flight());
    s.draw();
    s.bounds(&format!("Starting {} coordinator…", DATA[3].1));
    s.bounds("Focus repo coordinator + chat");
    assert!(!s.visible("scope action"));
    shot(&mut s, "starting-658", 658.);
    s.hit("Epic map");
    s.draw();
    assert!(!s.visible("scope action"));
    s.hit("tile-docket-dnc.37");
    s.draw();
    action_button(&mut s, "Focus", "Search archived projects");
    fs::File::create_new(env::temp_dir().join("lost")).unwrap();
    s.hit("scope action");
    s.draw();
    s.bounds("Coordinator changed. Check Herdr.");
    assert!(!env::temp_dir().join("action").exists());
}

#[test]
fn captures() {
    if !crate::input_tests::wake::isolated_case(
        "initline",
        "input_tests::board_lanes::initline::captures",
    ) {
        return;
    }
    fakes();
    for (view, width, i) in [
        ("line", 658., 1),
        ("line", 1198., 2),
        ("coverage", 658., 3),
        ("coverage", 1198., 4),
        ("line", 658., 2),
        ("line", 1198., 1),
        ("coverage", 658., 4),
        ("coverage", 1198., 3),
        ("compact", 480., 4),
        ("lanes", 658., 0),
        ("absent", 658., 3),
    ] {
        let name = match (view, width, i) {
            ("line", 658., 2) => "ended",
            ("line", 1198., 1) => "live",
            ("coverage", 658., 4) => "conflict",
            ("coverage", 1198., 3) => "start",
            _ => view,
        };
        if env::var_os("INITLINE_OUT").is_some() {
            let mut before = fixture(view, width, i, true);
            shot(&mut before, &format!("{name}-{width}-before"), width);
        }
        let mut s = fixture(view, width, i, false);
        shot(&mut s, &format!("{name}-{width}-after"), width);
        if view == "compact" {
            for label in ["Own coordinator", "Ended", "Two coordinators", "Covered"] {
                s.bounds(&format!("shown {label}"));
            }
        }
        let footer = s.bounds("footer panel");
        if view == "lanes" {
            s.bounds("cover docket-m8p");
        } else {
            let repo = s.bounds(if view == "absent" {
                "Start repo coordinator + chat"
            } else {
                "Focus repo coordinator + chat"
            });
            let chip = s.bounds("4 stalled");
            let indicator = s.bounds("build indicator");
            assert!(chip.right() <= indicator.left() || chip.bottom() <= indicator.top());
            assert!(indicator.right() <= footer.right());
            let scope = if i == 4 {
                assert!(!s.visible("scope action"));
                s.bounds("scope summary")
            } else {
                s.bounds("scope action")
            };
            assert!(repo.right() <= scope.left() || repo.bottom() <= scope.top());
            assert!(scope.right() <= chip.left() || scope.bottom() <= chip.top());
            if view == "line" {
                let row = s.bounds("approval row docket-dnc.37.17");
                let badge = s.bounds("cover docket-dnc.37");
                assert!(
                    row.bottom() <= footer.top()
                        && row.left() <= badge.left()
                        && badge.right() <= row.right()
                        && row.top() <= badge.top()
                        && badge.bottom() <= row.bottom()
                );
            } else {
                for (key, ..) in DATA {
                    let tile = s.bounds(&format!("tile-docket-{key}"));
                    let badge = s.bounds(&format!("cover docket-{key}"));
                    assert!(
                        tile.left() <= badge.left()
                            && badge.right() <= tile.right()
                            && tile.top() <= badge.top()
                            && badge.bottom() <= tile.bottom()
                            && (view == "compact" || tile.bottom() <= footer.top()),
                        "{view} {width} {key}: tile {tile:?}, badge {badge:?}, footer {footer:?}"
                    );
                }
            }
        }
        if view == "absent" {
            action_button(&mut s, "Start", DATA[i].1);
        }
        if matches!(view, "line" | "coverage") && i != 4 {
            verify_action(&mut s, i);
        }
    }
}

fn verify_action(s: &mut Session, i: usize) {
    s.hit("scope action");
    s.draw();
    let root = s.dir.path().join("docket");
    let expect = if i == 1 { " --expect t41" } else { "" };
    assert_eq!(
        fs::read_to_string(env::temp_dir().join("action")).unwrap(),
        format!(
            "{} --scope docket-{} --focus{expect}\n",
            root.display(),
            DATA[i].0
        )
    );
    action_button(s, "Focus", DATA[i].1);
    if i != 1 {
        fs::remove_file(env::temp_dir().join("started")).unwrap();
    }
}

const LONG: [super::Epic<'static>; 6] = {
    let mut data = DATA;
    data[1].1 = "Search archived projects across every remote workspace";
    data[3].1 = "Review notifications and quiet hours for shared workspaces";
    data
};

// Where the epic title does not fit the footer row the button says "epic"; where
// not even that fits the footer stacks and shows the title. Never a clipped title.
// The label is only ever the whole title or the word, so no ellipsis or doubled space.
#[test]
fn epic_button_says_epic_when_the_title_does_not_fit() {
    if !crate::input_tests::wake::isolated_case(
        "initline-epic-word",
        "input_tests::board_lanes::initline::epic_button_says_epic_when_the_title_does_not_fit",
    ) {
        return;
    }
    fakes();
    let mut seen = std::collections::BTreeSet::new();
    for (verb, i) in [("Focus", 1usize), ("Start", 3)] {
        let title = LONG[i].1;
        for width in [600., 620., 640., 658., 660., 1198.] {
            let mut s = fixture_with(LONG, "coverage", width, i, false);
            let footer = s.bounds("footer panel");
            let word = s.visible(&format!("{verb} epic coordinator"));
            let how = if word {
                assert!(!s.visible(&format!("{verb} {title} coordinator")));
                "epic"
            } else if footer.size.height > gpui::px(60.) {
                // Stacked: the plain button carries the whole title on its own.
                "stacked"
            } else {
                // Roomy: the plain button already holds the whole title.
                assert!(width > 1000., "{verb} {width}: {footer:?}");
                "plain"
            };
            let button = s.bounds(
                if word {
                    format!("{verb} epic coordinator")
                } else {
                    format!("{verb} {title} coordinator")
                }
                .as_str(),
            );
            assert!(button.right() <= footer.right() && button.left() >= footer.left());
            eprintln!("{verb} {width}: {how}");
            seen.insert((verb, how));
        }
    }
    // The rule is exercised on every branch for both verbs.
    for (verb, how) in [("Focus", "epic"), ("Focus", "stacked"), ("Start", "epic")] {
        assert!(seen.contains(&(verb, how)), "{verb} never {how}");
    }
}
