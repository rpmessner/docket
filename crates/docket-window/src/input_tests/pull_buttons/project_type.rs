use super::{Session, stub};
use crate::pulls::tests::project_type::{
    move_head, seed_mixed, seed_personal, seed_records_fallback,
};

const GATE: &str = "Waiting for gate at this head";
const REVIEW: &str = "Waiting for review at this head";
const BUILD: &str = "Waiting for build and tests at this head";
const PROTECTED: &str = "Needs Approve: changes protected paths";

#[test]
fn personal_card_shows_both_outstanding_requirements() {
    let mut s = personal();
    assert!(s.visible("Personal"));
    assert_eq!(visible_chips(&mut s, "alpha", 7), [GATE, REVIEW]);
    let branch = s.bounds("https://github.com/demo/alpha/pull/7 branch");
    let gate = s.bounds(&chip("alpha", 7, GATE));
    assert!(gate.left() > branch.right() && gate.top() < branch.bottom());
}

#[test]
fn personal_cards_remove_each_chip_as_its_requirement_is_met() {
    let mut s = personal();
    assert_eq!(visible_chips(&mut s, "alpha", 8), [REVIEW]);
    assert_eq!(visible_chips(&mut s, "alpha", 9), Vec::<&str>::new());
}

#[test]
fn an_older_heads_requirements_do_not_render_on_a_new_head() {
    let mut s = personal();
    s.shell.update(&mut s.app, |shell, _| {
        move_head(&mut shell.pulls, &s.dir.path().join("alpha"));
    });
    s.draw();
    assert!(s.visible("https://github.com/demo/alpha/pull/7 branch"));
    assert_eq!(visible_chips(&mut s, "alpha", 7), Vec::<&str>::new());
}

#[test]
fn all_projects_keeps_requirements_on_the_branch_row_of_full_cards() {
    let mut s = pulls(true);
    s.shell.update(&mut s.app, |shell, cx| {
        seed_mixed(
            &mut shell.pulls,
            s.dir.path(),
            cx.background_executor().now(),
        );
    });
    s.draw();
    assert!(s.visible("Production") && s.visible("Prototyping"));
    assert_eq!(visible_chips(&mut s, "alpha", 7), Vec::<&str>::new());
    assert_eq!(visible_chips(&mut s, "beta", 7), [BUILD]);
    assert_eq!(visible_chips(&mut s, "beta", 8), [PROTECTED]);
    let branch = s.bounds("https://github.com/demo/beta/pull/7 branch");
    let build = s.bounds(&chip("beta", 7, BUILD));
    assert!(build.left() > branch.right() && build.top() < branch.bottom());
    assert!(s.visible("Approve"));
}

#[test]
fn a_verdict_allowed_by_another_route_does_not_list_typed_requirements() {
    let mut s = pulls(false);
    s.shell.update(&mut s.app, |shell, cx| {
        seed_records_fallback(
            &mut shell.pulls,
            s.dir.path(),
            cx.background_executor().now(),
        );
    });
    s.draw();
    assert!(s.visible("Personal"));
    assert_eq!(visible_chips(&mut s, "alpha", 7), Vec::<&str>::new());
}

fn personal() -> Session {
    let mut s = pulls(false);
    s.shell.update(&mut s.app, |shell, cx| {
        seed_personal(
            &mut shell.pulls,
            s.dir.path(),
            cx.background_executor().now(),
        );
    });
    s.draw();
    s
}

fn pulls(all_projects: bool) -> Session {
    let mut s = Session::sized(658., 1000.);
    stub(s.dir.path(), "echo '[]'");
    if all_projects {
        s.hit("All projects tab");
    }
    s.hit("Decisions");
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s
}

fn chip(project: &str, number: u64, reason: &str) -> String {
    format!("https://github.com/demo/{project}/pull/{number} {reason}")
}

fn visible_chips(s: &mut Session, project: &str, number: u64) -> Vec<&'static str> {
    [GATE, REVIEW, BUILD, PROTECTED]
        .into_iter()
        .filter(|reason| s.visible(&chip(project, number, reason)))
        .collect()
}
