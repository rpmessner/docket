use super::*;
use docket_core::graph::State::*;

#[test]
fn board_columns_and_restoration() {
    for row in mode::TABLE {
        for &state in row.from {
            assert_eq!(mode::step(state, row.event), row.result);
        }
    }
    let mut view = Filters::default();
    assert!(!view.board.visible(Closed));
    view.board = mode::step(view.board, mode::Event::Done).unwrap().to;
    assert!(view.board.visible(Closed));
    view.board = mode::step(view.board, mode::Event::Blocked).unwrap().to;
    assert!(view.board.visible(Blocked));
    assert!(
        ![Building, Ready, Closed]
            .into_iter()
            .any(|s| view.board.visible(s))
    );
    view.board = mode::step(view.board, mode::Event::Blocked).unwrap().to;
    assert!(view.board.visible(Closed));
}

#[test]
fn words_and_presets_include_closed_and_clear_independently() {
    let mut view = Filters::default();
    assert_eq!(view.empty(0), "This repo has no tickets yet.");
    let mut rows = [
        row("test-1", Ready, 1, 4, 2),
        row("test-2", Closed, 0, 2, 1),
        row("test-3", Ready, 3, 6, 0),
    ];
    assert_eq!(view.select(&rows), [0, 2]);
    view.query = "  MAP  TEST-2 ".into();
    assert_eq!(view.select(&rows), Vec::<usize>::new());
    assert_eq!(view.empty(rows.len()), "No tickets match these filters.");
    view.status.insert(TicketState::Done);
    assert_eq!(view.select(&rows), [1]);
    view.query.push_str(" missing");
    assert_eq!(view.select(&rows), Vec::<usize>::new());
    rows[1].epic = Some("test-9".into());
    view.preset(Some("test-9"), Closed);
    assert_eq!(view.select(&rows), [1]);
    view.epic = None;
    assert_eq!(view.select(&rows), [1]);
    view.clear();
    assert_eq!(view.select(&rows), [1, 0, 2]);
    view.sort = Sort::Age;
    assert_eq!(view.select(&rows), [2, 0, 1]);
    view.sort = Sort::Changed;
    assert_eq!(view.select(&rows), [2, 1, 0]);
}

#[test]
fn no_project_preset_excludes_epics_and_reaches_the_end_of_a_large_list() {
    let mut rows: Vec<_> = (0..2000)
        .map(|i| row(&format!("test-{i}"), Closed, 1, 7, 1))
        .collect();
    rows[0].progress = Some(EpicProgress::default());
    rows[1].epic = Some("test-0".into());
    let mut view = Filters::default();
    view.preset(None, Closed);
    assert_eq!(view.select(&rows).len(), 1998);
    view.query = "1999 map".into();
    assert_eq!(view.select(&rows), [1999]);
}

fn row(id: &str, state: State, priority: u8, age: i32, changed: i32) -> Row {
    Row {
        id: id.into(),
        title: "Offline Map".into(),
        priority,
        age,
        changed,
        epic: None,
        progress: None,
        display: Display {
            status: StatusLabel(
                ORDER
                    .into_iter()
                    .find(|&item| StatusLabel(Some(item)).lane() == state),
            ),
            reason: None,
        },
    }
}
