use super::*;
use docket_core::{
    Role,
    question::{Draft, Kind, Questions},
};

struct TicketSeed<'a> {
    id: &'a str,
    kind: &'a str,
    status: &'a str,
    priority: u8,
    parent: Option<&'a str>,
    blocked: &'a [&'a str],
    title: &'a str,
}

const HARBOUR_TICKETS: &[TicketSeed<'_>] = &[
    TicketSeed {
        id: "harbour-1",
        kind: "epic",
        status: "open",
        priority: 1,
        parent: None,
        blocked: &[],
        title: "Sync harbour schedules across pier terminals",
    },
    TicketSeed {
        id: "harbour-1.1",
        kind: "task",
        status: "open",
        priority: 1,
        parent: Some("harbour-1"),
        blocked: &[],
        title: "Restore previous filter selection when reopening a dock",
    },
    TicketSeed {
        id: "harbour-1.2",
        kind: "task",
        status: "in_progress",
        priority: 1,
        parent: Some("harbour-1"),
        blocked: &[],
        title: "Keep scroll position steady while live updates arrive",
    },
    TicketSeed {
        id: "harbour-1.3",
        kind: "task",
        status: "open",
        priority: 2,
        parent: Some("harbour-1"),
        blocked: &["harbour-1.2"],
        title: "Cache buoy status snapshots across offline restarts",
    },
    TicketSeed {
        id: "harbour-2",
        kind: "task",
        status: "open",
        priority: 1,
        parent: None,
        blocked: &[],
        title: "Export weekly tide logs as comma-separated tables",
    },
    TicketSeed {
        id: "harbour-3",
        kind: "task",
        status: "open",
        priority: 2,
        parent: None,
        blocked: &[],
        title: "Warn before replacing a pinned chart bookmark",
    },
    TicketSeed {
        id: "harbour-4",
        kind: "task",
        status: "open",
        priority: 3,
        parent: None,
        blocked: &["harbour-3"],
        title: "Trim trailing spaces in dock search queries",
    },
    TicketSeed {
        id: "harbour-5",
        kind: "task",
        status: "open",
        priority: 2,
        parent: None,
        blocked: &[],
        title: "Show last sync timestamp in harbour footer",
    },
];

fn seed_harbour_list(repo_root: &std::path::Path) -> docket_core::Repository {
    let tickets = repo_root.join("tickets");
    fs::create_dir_all(&tickets).expect("tickets dir");
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo_root)
            .status()
            .expect("git init")
            .success()
    );
    let put = |path: std::path::PathBuf, body: &str| {
        fs::File::create(path)
            .expect("create fixture file")
            .write_all(body.as_bytes())
            .expect("write fixture file");
    };
    put(repo_root.join("docket.toml"), "prefix = \"harbour\"\n");

    for item in HARBOUR_TICKETS {
        let parent_line = item.parent.map_or_else(|| "null".to_owned(), str::to_owned);
        let blocked_yaml = if item.blocked.is_empty() {
            "[]".to_owned()
        } else {
            format!("[{}]", item.blocked.join(", "))
        };
        let body = format!(
            "---\nid: {}\ntitle: \"{}\"\nstatus: {}\ntype: {}\npriority: {}\nparent: {parent_line}\nblocked_by: {blocked_yaml}\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-10\nclosed: null\nclose_reason: null\n---\n\n## For you\n{}.\n\n## Why now\nPart of the upcoming release.\n\n## Touches\nHarbour desk list view.\n\n## Leaves alone\nExisting storage format.\n\n## How to check\nRun the focused test.\n\n## Risk or cost\nLow.\n\n## Visual change\nNo\n",
            item.id, item.title, item.status, item.kind, item.priority, item.title
        );
        put(tickets.join(format!("{}.md", item.id)), &body);
    }

    let mut repo = docket_core::Repository::load(repo_root).expect("load harbour");
    repo.edit_go("harbour-1", true, Some(Role::Owner))
        .expect("go harbour-1");
    repo.edit_go("harbour-2", true, Some(Role::Owner))
        .expect("go harbour-2");
    docket_core::Repository::load(repo_root).expect("reload harbour")
}

fn seed_harbour_question(repo_root: &std::path::Path) -> Vec<docket_core::question::Question> {
    let store = Questions::open(repo_root).expect("open questions");
    let waiting = store
        .create(Draft {
            ticket: Some("harbour-1.1".into()),
            pull: None,
            kind: Kind::Choice,
            title: "Retry cadence after pier feed drops".into(),
            ask: "How often should the departures board retry when the pier feed disconnects?"
                .into(),
            recommendation: Some("Every 15 seconds with backoff".into()),
            options: vec![
                "Every 15 seconds with backoff".into(),
                "Manual refresh only".into(),
            ],
            evidence: vec!["harbour-1.1".into()],
            asked_by: None,
        })
        .expect("create question");
    vec![waiting]
}

fn harbour_session(width: f32, appearance: docket_platform::Appearance) -> Session {
    let mut s = Session::sized(width, 780.);
    let repo_root = s.dir.path().join("harbour");
    let repo = seed_harbour_list(&repo_root);
    let questions = seed_harbour_question(&repo_root);

    let mut model = Model::default();
    model.add_repo(repo);
    model.questions.insert(repo_root.clone(), questions);
    let dates = &mut model.timelines.get_mut(&repo_root).expect("timeline").dates;
    for (id, pair) in [
        ("harbour-1", (9, 1)),
        ("harbour-1.1", (6, 0)),
        ("harbour-1.2", (5, 0)),
        ("harbour-1.3", (4, 2)),
        ("harbour-2", (7, 1)),
        ("harbour-3", (3, 3)),
        ("harbour-4", (2, 2)),
        ("harbour-5", (1, 0)),
    ] {
        dates.insert(id.into(), pair);
    }
    model.theme = crate::theme::Theme::default()
        .resolve(Some(appearance))
        .pinned();

    s.shell.update(&mut s.app, |shell, cx| {
        shell.model = Some(model);
        shell.builds = Some(vec!["harbour-1.2".into()]);
        cx.notify();
    });
    s.app.run_until_parked();
    s.draw();

    if width < 800. && s.visible("Tickets") {
        s.hit("Tickets");
        s.draw();
    }
    s.hit("List");
    s.draw();
    s
}

#[test]
fn list_header_shows_quiet_legend_and_inline_search_hints() {
    let mut s = harbour_session(1198., docket_platform::Appearance::Dark);
    let count = s.bounds("List count");
    let sep = s.bounds("List Approved separator");
    let legend = s.bounds("List Approved");
    assert!(sep.left() > count.right() && legend.left() > sep.right());
    assert!((legend.center().y - count.center().y).abs() <= px(2.));

    let before_click = s.records().len();
    s.hit("List Approved");
    s.draw();
    let clicks: Vec<_> = s
        .records()
        .into_iter()
        .skip(before_click)
        .filter_map(|record| {
            let Detail::Click { hit } = record.detail else {
                return None;
            };
            Some(hit)
        })
        .collect();
    assert_eq!(
        clicks,
        [None],
        "clicking the legend should not hit a control"
    );
    assert!(s.visible("harbour-3"));
    assert!(s.visible("harbour-1"));

    let editor = s.shell.update(&mut s.app, |shell, _| {
        shell.search.as_ref().expect("search").editor.clone()
    });
    let editor_bounds = s
        .app
        .update_window(s.handle.into(), |_, w, cx| {
            crate::editor::spot_bounds(w, &editor, cx)
        })
        .expect("window")
        .expect("editor bounds");
    let placeholder = s.bounds("Search placeholder Search ID or title");
    let keycap = s.bounds("Search shortcut /");
    let hint = s.bounds("List search hint");
    assert!(placeholder.left() >= editor_bounds.left());
    assert!(placeholder.right() < keycap.left());
    assert!(keycap.right() <= editor_bounds.right());
    // 20 px bordered keycap minus 1 px top/bottom/left/right borders measured by inset_0().
    assert_eq!(keycap.size.height, px(18.));
    assert!(keycap.size.width >= px(18.));
    assert!(hint.left() > editor_bounds.right());
}

#[test]
fn list_search_keycap_and_placeholder_follow_focus_typing_and_clear() {
    let mut s = harbour_session(658., docket_platform::Appearance::Light);
    let placeholder = "Search placeholder Search ID or title";
    let keycap = "Search shortcut /";
    assert!(s.visible(placeholder));
    assert!(s.visible(keycap));

    s.hit(keycap);
    s.draw();
    assert!(s.visible(placeholder));
    assert!(!s.visible(keycap));

    let editor = s.shell.update(&mut s.app, |shell, _| {
        shell.search.as_ref().expect("search").editor.clone()
    });
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            use gpui::EntityInputHandler;
            editor.update(cx, |input, cx| {
                assert!(input.focus.is_focused(w));
                input.replace_text_in_range(None, "tide", w, cx);
            });
        })
        .expect("type");
    s.draw();
    assert!(!s.visible(placeholder));
    assert!(!s.visible(keycap));
    assert!(s.visible("harbour-2"));
    assert!(!s.visible("harbour-1"));

    s.list_key("ctrl-a");
    s.list_key("backspace");
    assert!(s.visible(placeholder));
    assert!(!s.visible(keycap));

    s.list_key("escape");
    assert!(s.visible(placeholder));
    assert!(s.visible(keycap));

    s.type_search("buoy");
    assert!(!s.visible(placeholder));
    assert!(!s.visible(keycap));
    s.hit("Clear filters");
    assert!(s.visible(placeholder));
    assert!(s.visible(keycap));
}

#[test]
fn list_header_evidence_shots() {
    use docket_platform::Appearance::{Dark, Light};

    let Some(dir) = std::env::var_os("DOCKET_LIST_HEADER_EVIDENCE_DIR") else {
        return;
    };
    let stage = std::env::var("DOCKET_LIST_HEADER_STAGE").unwrap_or_else(|_| "after".into());
    let root = std::path::PathBuf::from(dir);
    fs::create_dir_all(&root).expect("evidence dir");

    for (view, width, appearance) in [
        ("1198-dark", 1198., Dark),
        ("1198-light", 1198., Light),
        ("658-dark", 658., Dark),
        ("658-light", 658., Light),
    ] {
        let mut s = harbour_session(width, appearance);
        let bytes = s.shell.update(&mut s.app, |shell, cx| {
            shell.scale = 1.;
            shell.graph.capture_motion = Some(cx.reduce_motion());
            let (reply, bytes) = shell.request(Request::Shot);
            shell.graph.capture_motion = None;
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        let path = root.join(format!("{stage}-{view}.png"));
        if path.exists() {
            fs::remove_file(&path).expect("remove stale shot");
        }
        docket_platform::save_capture(&path, &bytes).expect("save shot");
    }
}
