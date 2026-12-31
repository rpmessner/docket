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
                proposed_task(repo, title.into(), Some("test-1".into()))?
            };
            ticket.title = title.into();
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
fn finished_graph_counts_done_children_without_a_close_epic_control() {
    for width in [658., 1198.] {
        for done in 0..=2 {
            let mut s = open(width, done, "Release the atlas");
            s.graph();
            s.bounds(&format!("Graph count Done ({done})"));
            assert!(!s.visible("test-1 Close epic"));
            if done == 2
                && let Some(dir) = std::env::var_os("DOCKET_FINISHED_SHOTS")
            {
                s.save_offscreen_fixture(dir, &format!("{width}-Graph"));
            }
        }
    }
}

#[test]
fn graph_card_text_stays_inside_card_in_narrow_panes() {
    let single = f32::from(u16::try_from(crate::theme::Theme::SINGLE_TRIM).unwrap());
    let title = "Navigation and views: structure the window around what the owner is doing";
    for pane in [536., 658., 767.] {
        let mut s = open(pane + single, 2, title);
        s.graph();
        s.hit("Epic map");
        let card = s.bounds("tile-test-1");
        let caption = s.bounds("tile title test-1");
        assert!(
            caption.left() >= card.left()
                && caption.right() <= card.right()
                && caption.top() >= card.top()
                && caption.bottom() <= card.bottom(),
            "{pane}: title {caption:?} escaped card {card:?}"
        );
    }
}
