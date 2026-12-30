use super::{Model, Session, proposed_task, saved_board};
use docket_core::{Repository, column::Column};

pub(super) mod proposal;

#[test]
fn newly_filed_work_stays_in_backlog_until_a_board_move() {
    for width in [1198., 658.] {
        let mut s = Session::sized(width, 689.);
        let root = s.dir.path().join("beta");
        let ticket = Repository::write(&root, |repo| {
            proposed_task(repo, "Remember the last folder".into(), None)
        })
        .unwrap();
        s.shell.update(&mut s.app, |shell, cx| {
            let model: &mut Model = shell.model.as_mut().unwrap();
            model.repos[1] = Repository::load(&root).unwrap().into();
            cx.notify();
        });
        s.draw();
        s.click_target("Project picker");
        s.click_target("Choose beta");
        assert_eq!(s.state().repo.as_deref(), Some("beta"));
        assert_eq!(saved_board::saved(&root, &ticket.id), Column::Backlog);
        s.click_target("Column Backlog");
        saved_board::drag_card(&mut s, &ticket.id, "Ready");
        saved_board::moved(&mut s, &root, &ticket.id, Column::Ready);
        assert_eq!(
            saved_board::saved(&s.dir.path().join("alpha"), "test-1.1"),
            Column::Backlog
        );
    }
}
