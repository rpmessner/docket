use super::Session;
use crate::pulls::tests::{
    ATLAS_REMOTE,
    open_pulls::{FIRST, OTHER, SECOND, UNRECORDED, seed, seed_other_states},
};

fn atlas() -> Session {
    let mut s = Session::sized(658., 854.);
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, _| {
        seed(&mut shell.pulls, &root, 0);
        shell
            .model
            .as_mut()
            .unwrap()
            .remotes
            .insert(root, docket_core::forge::Remote::parse(ATLAS_REMOTE));
    });
    s.draw();
    s.hit("Decisions");
    s.choose_desk_queue("Pull requests");
    s
}

#[test]
fn github_only_pulls_appear_below_waiting_rows_without_approval_actions() {
    let mut s = atlas();
    let last_waiting = s.bounds(&format!("decision {SECOND}"));
    let other = s.bounds("Other target branches (1)");
    let managed = s.bounds("Managed on GitHub (1)");
    let license = s.bounds(OTHER);
    let typos = s.bounds(UNRECORDED);
    assert!(last_waiting.bottom() <= other.top());
    assert!(other.bottom() <= license.top() && license.bottom() <= managed.top());
    assert!(managed.bottom() <= typos.top());
    s.bounds("chore/atlas-24-map-license → main");
    s.bounds("Targets main, not the work branch (work/atlas).");
    s.bounds("docs/trail-guide-typos → work/atlas");
    s.bounds("Not opened by docket.");
    assert!(!s.visible("Approve") && !s.visible("Record") && !s.visible("Record pull request"));
    for number in [82, 84] {
        let url = format!("{ATLAS_REMOTE}/pull/{number}");
        s.click_target(&format!("Open on GitHub {url}"));
        assert_eq!(
            s.shell
                .read_with(&s.app, |shell, _| shell.evidence.recorded.clone()),
            Some(url)
        );
    }

    s.click_target(&format!("decision {FIRST}"));
    assert_eq!(s.state().decisions, "PullReading");
    s.bounds("Approve");
}

#[test]
fn pull_list_count_includes_github_rows_without_inflating_needs_you() {
    let mut s = atlas();
    s.bounds("2 waiting · 4 open on GitHub");
    s.hit("Needs you");
    assert!(!s.visible("Managed on GitHub (1)"));
    assert!(!s.visible(&format!("decision {UNRECORDED}")));
    assert!(!s.visible(&format!("decision {OTHER}")));
    s.click_target("Switch queue");
    s.bounds("Pull requests · 2");
}

#[test]
fn count_stays_visible_when_github_groups_require_scrolling() {
    let mut s = atlas();
    let root = s.dir.path().join("alpha");
    s.shell
        .update(&mut s.app, |shell, _| seed(&mut shell.pulls, &root, 36));
    s.draw();
    let queue = s.bounds("review desk queue");
    let count = "38 waiting · 40 open on GitHub";
    let header = s.bounds(count);
    assert!(queue.contains(&header.center()));
    let group = "Managed on GitHub (1)";
    assert!(!s.visible(group) || s.bounds(group).top() >= queue.bottom());
    s.scroll_at(queue.center().x.into(), -2500.);
    assert!(queue.contains(&s.bounds(group).center()));
    assert_eq!(s.bounds(count), header);
}

#[test]
fn other_nonwaiting_states_are_listed_in_the_two_github_groups() {
    let mut s = atlas();
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, _| {
        seed_other_states(&mut shell.pulls, &root);
    });
    s.draw();
    s.bounds("2 waiting · 8 open on GitHub");
    let other = s.bounds("Other target branches (3)");
    let managed = s.bounds("Managed on GitHub (3)");
    for reason in ["Stacked on #81.", "Release branch."] {
        let reason = s.bounds(reason);
        assert!(other.bottom() <= reason.top() && reason.bottom() <= managed.top());
    }
    for reason in ["Approved, waiting for merge.", "Sent back."] {
        assert!(managed.bottom() <= s.bounds(reason).top());
    }
}
