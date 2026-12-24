mod data;
mod fixture;
mod stalled;
use super::Session;
use data::{ASKS, EPIC, NEW, STUCK, WORK};
const SIZES: [(&str, f32, f32, u32); 3] = [
    ("go-narrow", 960., 1810., 9500),
    ("go-658", 672., 1430., 6500),
    ("go-1198", 1758., 1358., 1000),
];
fn capture(s: &mut Session, name: &str) {
    let Some(stage) = std::env::var_os("LEDGER_CAPTURE") else {
        return;
    };
    let base = std::path::PathBuf::from(stage);
    let Some(file) = base.file_name() else { return };
    let path = base.with_file_name(name).join(file).with_extension("png");
    let bytes = s
        .shell
        .update(&mut s.app, |shell, _| {
            shell.scale = 1.;
            shell.shot()
        })
        .unwrap();
    docket_platform::save_capture(&path, &bytes).unwrap();
}
#[test]
fn capture_ledger() {
    if std::env::var_os("LEDGER_CAPTURE").is_none() {
        return;
    }
    for (name, width, height, share) in SIZES {
        let mut s = fixture::window(width, height, share);
        capture(&mut s, name);
    }
}
#[test]
fn ledger_groups() {
    for (name, width, height, share) in SIZES {
        let mut s = fixture::window(width, height, share);
        let inner = s
            .shell
            .update(&mut s.app, |shell, _| shell.decision_width());
        assert_eq!(
            inner,
            match name {
                "go-narrow" => 288,
                "go-658" => 658,
                _ => 1198,
            }
        );
        s.bounds("Mockups being prepared docket-dnc.37.2");
        for (id, _, _) in WORK {
            s.bounds(&format!("expand {id}"));
        }
        for (id, _, label) in ASKS {
            s.bounds(&format!("{label} {id}"));
        }
        for (id, _, _) in STUCK {
            s.bounds(&format!("reason {id}"));
        }
        for label in [
            "Needs your decision 4",
            "Approved 30",
            "Waiting on you 4",
            "In hand 24",
            "Stuck · nobody on it 2",
            "17 waiting on docket-dnc.38.4",
        ] {
            s.bounds(label);
        }
        assert!(!s.visible("Show approved 30"));
        s.reveal_work_target("17 waiting on docket-dnc.38.4");
        s.hit("17 waiting on docket-dnc.38.4");
        s.bounds("expand docket-dnc.40.10");
    }
}
#[test]
fn named_map_work_has_its_own_approval_group() {
    use docket_core::{Repository, Role};
    use std::{fs, io::Write};

    let mut s = fixture::window(1758., 1650., 1000);
    let root = s.dir.path().join("docket");
    let complete = super::COMPLETE;
    let map = "docket-map";
    let research = "docket-map.1";
    for (id, text) in [
        (
            map,
            complete
                .replace("type: task", "type: epic")
                .replace("labels: []", "labels: [wayfinder:map]")
                .replace("Read me", "Canal Access Map"),
        ),
        (
            research,
            complete
                .replace("parent: null", "parent: docket-map")
                .replace("labels: []", "labels: [wayfinder:research]")
                .replace("Read me", "Survey canal crossings"),
        ),
    ] {
        fs::File::create_new(root.join("tickets").join(format!("{id}.md")))
            .unwrap()
            .write_all(text.replace("test-1", id).as_bytes())
            .unwrap();
    }
    let mut repo = Repository::load(&root).unwrap();
    repo.edit_go(research, true, Some(Role::Owner)).unwrap();
    s.shell.update(&mut s.app, |shell, cx| {
        shell.model.as_mut().unwrap().repos[0] = repo.into();
        cx.notify();
    });
    s.draw();

    s.hit("Needs you");
    s.hit("Needs you filter Done");
    s.bounds("decision Survey canal crossings");
    assert!(
        s.visible("decision metadata docket-map.1 · Map"),
        "named map work is not labeled Map in Done"
    );
    let queue = s.bounds("review desk queue");
    if s.bounds("decision Survey canal crossings").bottom() > queue.bottom() {
        s.scroll_at(queue.center().x.into(), -1200.);
    }
    s.hit("decision Survey canal crossings");
    s.bounds("Map 1");
    s.bounds("Canal Access Map");
    s.click_target("desk queue tab");
    s.click_target("Review work approvals");

    s.bounds("Approved 31");
    assert!(
        !s.visible("reason docket-map.1"),
        "named map work is rendered under Stuck"
    );
    let in_hand = s.bounds("In hand 24");
    let map_group = s.bounds("Map 1");
    let summary = s.bounds("expand docket-map.1");
    let title = s.bounds("Survey canal crossings");
    let attribution = s.bounds("Canal Access Map");
    let stuck = s.bounds("Stuck · nobody on it 2");
    assert!(in_hand.bottom() <= map_group.top() && map_group.bottom() <= summary.top());
    assert!(summary.contains(&title.center()) && summary.contains(&attribution.center()));
    assert!(title.bottom() <= attribution.top() && summary.bottom() <= stuck.top());
    assert!(!s.visible("Remove Go docket-map.1"));
    assert!(!s.visible("Move to Backlog docket-map.1"));
    s.reveal_work_target("expand docket-map.1");
    s.hit("expand docket-map.1");
    s.bounds("Move to Backlog docket-map.1");
    s.reveal_work_target("Remove Go docket-map.1");
    s.hit("Remove Go docket-map.1");
    let saved = Repository::load(&root).unwrap();
    assert!(saved.go_source(research).is_none());
    assert!(!s.visible("Map 1"));
}
#[test]
fn ledger_independent_undo() {
    let mut s = fixture::window(658., 1800., 6500);
    let root = s.dir.path().join("docket");
    let load = || docket_core::Repository::load(&root).unwrap();
    s.hit("Undo Approved docket-dnc.38.4");
    assert_eq!(load().new_tickets().len(), 4);
    assert!(load().go_source(WORK[1].0).is_none());
    s.hit("Undo Kept docket-dnc.42.7 in Backlog");
    assert_eq!(load().new_tickets().len(), 5);
}
#[test]
fn ledger_cap_forgets_without_reverting() {
    let mut s = fixture::window(658., 2300., 6500);
    for (id, _) in NEW {
        s.hit(&format!("Approve {id}"));
    }
    s.bounds("Undo Approved docket-dnc.38.4");
    s.reveal_work_target("Remove Go docket-dnc.40.2");
    s.hit("Remove Go docket-dnc.40.2");
    assert!(!s.visible("Undo Approved docket-dnc.38.4"));
    let repo = docket_core::Repository::load(&s.dir.path().join("docket")).unwrap();
    assert!(repo.go_source(WORK[1].0).is_some());
    assert!(repo.go_source(STUCK[0].0).is_none());
}
#[test]
fn ledger_links() {
    let mut s = fixture::window(658., 1750., 6500);
    let root = s.dir.path().join("docket");
    for (id, _, label) in ASKS {
        s.hit(&format!("{label} {id}"));
        let state = s.state();
        s.shell.update(&mut s.app, |shell, _| {
            let model = shell.model.as_ref().unwrap();
            match label {
                "View step" => {
                    assert_eq!(state.decisions, "Steps");
                    assert_eq!(shell.steps.focus.as_ref(), Some(&model.steps[&root][0].id));
                }
                "View PR #482" => {
                    assert_eq!(state.decisions, "PullReading");
                    assert_eq!(
                        shell.desk.pull.as_deref(),
                        Some("https://github.com/demo/alpha/pull/482")
                    );
                }
                _ => {
                    assert_eq!(state.decisions, "Questions");
                    let q = model.questions[&root]
                        .iter()
                        .find(|q| q.header.ticket.as_deref() == Some(id))
                        .unwrap();
                    assert_eq!(state.question.as_ref(), Some(&q.header.id));
                }
            }
        });
        s.hit("Work approvals");
    }
}
#[test]
fn ledger_text_stays_in_its_cell() {
    use gpui::px;
    for (name, width, _, share) in SIZES {
        let mut s = fixture::build(width, 4000., share, true);
        let pane = s.bounds("Decision strip");
        for (id, actions, owner) in NEW
            .map(|(id, _)| (id, vec!["Approve", "Keep in Backlog"], false))
            .into_iter()
            .chain(ASKS.map(|(id, _, link)| (id, vec![link], true)))
            .chain(STUCK.map(|(id, _, _)| (id, vec!["Remove Go", "Move to Backlog"], false)))
        {
            let mut title = fixture::long_title(id);
            assert_eq!(title.len(), 160);
            if id == ASKS[0].0 {
                title.insert_str(0, "Needs design approval · ");
            }
            let row = s.bounds(&format!("ledger row {id}"));
            assert!(row.left() >= pane.left() && row.right() <= pane.right());
            let number = s.bounds(&format!("ledger number {id}"));
            let slot = if owner { "owner title" } else { "read go" };
            let cell = s.bounds(&format!("{slot} {id}"));
            let mut boxes = vec![number, cell];
            boxes.extend(
                actions
                    .iter()
                    .map(|label| s.bounds(&format!("{label} {id}"))),
            );
            for (i, rect) in boxes.iter().enumerate() {
                assert!(
                    row.left() <= rect.left()
                        && rect.right() <= row.right()
                        && row.top() <= rect.top()
                        && rect.bottom() <= row.bottom(),
                    "{name} {rect:?} {row:?}"
                );
                for other in boxes.iter().take(i) {
                    assert!(!rect.intersects(other), "{name} {rect:?} {other:?}");
                }
            }
            s.app.update(|cx| {
                let texts = &cx.global::<super::TextTargets>().0;
                for (value, rect) in [(id, number), (title.as_str(), cell)] {
                    let layout = &texts[value];
                    assert_eq!(layout.len(), value.len());
                    for (index, _) in value.char_indices() {
                        let p = layout.position_for_index(index).unwrap();
                        assert!(
                            rect.left() <= p.x
                                && p.x < rect.right()
                                && rect.top() <= p.y
                                && p.y + layout.line_height() <= rect.bottom() + px(1.),
                            "{name} {id} {index} {p:?} {rect:?}"
                        );
                    }
                }
            });
        }
    }
}
