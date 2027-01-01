use super::*;
use docket_core::{
    Repository,
    column::{Actor, Change, Event, Run},
};

fn open(width: f32, done: usize, title: &str) -> Session {
    let mut s = Session::sized(width, 689.);
    let root = s.dir.path().join("alpha");
    Repository::write(&root, |repo| {
        let mut epic = repo.get("test-1").unwrap().clone();
        epic.title = title.into();
        Ok(epic)
    })
    .unwrap();
    for (index, title) in ["Check the map", "Print the legend"]
        .into_iter()
        .enumerate()
    {
        let ticket = Repository::write(&root, |repo| {
            let mut ticket = if index == 0 {
                repo.get("test-1.1").unwrap().clone()
            } else {
                let mut task = proposed_task(repo, title.into(), Some("test-1".into()))?;
                task.blocked_by.push("test-1.1".into());
                task
            };
            ticket.title = if index == 0 { "Check the full harbor map and mark the ferry route from the visitor desk to the far end of the pier" } else { title }.into();
            Ok(ticket)
        })
        .unwrap();
        if index < done {
            Repository::move_column(
                &root,
                &ticket.id,
                ticket.column_move(),
                Change {
                    actor: Actor::Owner,
                    cause: Event::CloseWithoutDelivery,
                    run: Run::Idle,
                    public_reason: Some("Verified"),
                    at: jiff::Timestamp::now(),
                },
            )
            .unwrap();
        }
    }
    s.shell.update(&mut s.app, |shell, cx| {
        let mut model = Model::default();
        model.add_repo(Repository::load(&root).expect("repo"));
        assert!(shell.install(model, std::time::Instant::now(), cx));
    });
    s.draw();
    s
}

#[test]
fn finished_linked_cards_use_the_done_column_label() {
    for width in [658., 1198.] {
        let mut s = open(width, 2, "Release the atlas");
        s.graph();
        assert!(s.visible("Graph node test-1.1 Done"));
        assert!(!s.visible("test-1.1 holds up 1"));
    }
}

#[test]
fn graph_card_text_stays_inside_card_in_narrow_panes() {
    let single = f32::from(u16::try_from(crate::theme::Theme::SINGLE_TRIM).unwrap());
    let title = "Navigation and views: structure the window around what the owner is doing";
    for pane in [536., 658., 767.] {
        let mut s = open(pane + single, 2, title);
        s.graph();
        let card = s.bounds("test-1.1");
        let caption = s.bounds("node test-1.1 title");
        assert!(
            caption.left() >= card.left()
                && caption.right() <= card.right()
                && caption.top() >= card.top()
                && caption.bottom() <= card.bottom(),
            "{pane}: title {caption:?} escaped card {card:?}"
        );
    }
}
