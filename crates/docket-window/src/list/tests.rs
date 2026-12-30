use super::*;
use docket_core::graph::State::*;

#[test]
fn words_and_presets_include_closed_and_clear_independently() {
    let mut view = Filters::default();
    assert_eq!(view.empty(0), "This repo has no tickets yet.");
    let rows = [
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
    view.preset(Closed);
    assert_eq!(view.select(&rows), [1]);
    view.clear();
    assert_eq!(view.select(&rows), [1, 0, 2]);
    view.sort = Sort::Age;
    assert_eq!(view.select(&rows), [2, 0, 1]);
    view.sort = Sort::Changed;
    assert_eq!(view.select(&rows), [2, 1, 0]);
}

#[test]
fn search_reaches_the_end_of_a_large_list() {
    let rows: Vec<_> = (0..2000)
        .map(|i| row(&format!("test-{i}"), Closed, 1, 7, 1))
        .collect();
    let mut view = Filters::default();
    view.preset(Closed);
    assert_eq!(view.select(&rows).len(), 2000);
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
            column: None,
            reason: None,
            raw_reason: None,
        },
    }
}
