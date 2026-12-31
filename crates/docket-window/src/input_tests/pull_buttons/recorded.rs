use super::{Session, linked::setup};
use crate::theme::Theme;
use std::path::Path;

fn linked_session(width: u16) -> Session {
    linked_session_toned(width, None)
}

fn linked_session_toned(width: u16, tone: Option<&str>) -> Session {
    let mut s = super::project(width, 920., "photo-kit", |root| setup(root, "working"));
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        super::buttons::linked_recorded(&mut shell.pulls, &root, cx.background_executor().now());
        if let Some(tone) = tone {
            shell.model.as_mut().unwrap().theme = Theme::default()
                .resolve(Some(if tone == "light" {
                    docket_platform::Appearance::Light
                } else {
                    docket_platform::Appearance::Dark
                }))
                .pinned();
        }
    });
    s.draw();
    assert!(s.visible("Code repo ./darkroom · Work branch develop"));
    s
}

fn save_shot(s: &mut Session, folder: &Path, name: &str) {
    s.draw();
    let bytes = s.shell.update(&mut s.app, |shell, cx| {
        shell.scale = 1.;
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(docket_wire::Request::Shot);
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    std::fs::create_dir_all(folder).unwrap();
    let target = folder.join(name);
    if let Err(error) = std::fs::remove_file(&target) {
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
    }
    docket_platform::save_capture(&target, &bytes).unwrap();
}

#[test]
fn grouped_recorded_stacked_and_unrecorded_pulls() {
    let mut s = linked_session(1198);
    let root = s.dir.path().join("alpha");
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.pull_count(shell.repo)),
        Some(1)
    );
    assert!(s.visible("Pull alpha #15"));
    assert!(s.visible("Pull alpha #14"));
    assert!(s.visible("Pull alpha #9"));
    assert!(s.visible("Waiting for the one below it."));
    assert!(s.visible("Managed on GitHub (1)"));
    assert!(s.visible("Not from Docket. Managed on GitHub."));
    assert!(s.visible("Approve"));
    assert!(!s.visible("Record in Docket"));
    assert!(!s.visible("Other target branches (1)"));

    // Stacked child #15 sits above its parent #14; Managed on GitHub rule and #9 sit below #14.
    assert!(s.bounds("Pull alpha #15").origin.y < s.bounds("Pull alpha #14").origin.y);
    assert!(s.bounds("Pull alpha #14").origin.y < s.bounds("Managed on GitHub (1)").origin.y);
    assert!(s.bounds("Managed on GitHub (1)").origin.y < s.bounds("Pull alpha #9").origin.y);

    // Direct approval attempts for unrecorded (#9, index 0) and stacked (#15, index 2) are refused.
    s.shell.update(&mut s.app, |shell, cx| {
        super::buttons::try_approve(shell, &root, 0, cx);
        super::buttons::try_approve(shell, &root, 2, cx);
    });
    assert_eq!(
        s.shell.update(&mut s.app, |shell, _| {
            super::buttons::approvals(&shell.pulls, &root)
        }),
        (0, 0, false)
    );

    // Opening the unrecorded card offers Record in Docket with the owner's copy and no Approve.
    s.hit("Pull alpha #9");
    s.draw();
    assert!(s.visible("Not from Docket. Managed on GitHub."));
    assert!(s.visible("Record in Docket"));
    assert!(s.visible("Recording lets you approve it here."));
    assert!(!s.visible("Approve"));

    // Close #9 and open stacked #15: shows waiting note and no buttons.
    s.hit("Close");
    s.draw();
    s.hit("Pull alpha #15");
    s.draw();
    assert!(s.visible("Waiting for the one below it."));
    assert!(!s.visible("Approve"));
    assert!(!s.visible("Record in Docket"));
}

#[test]
fn all_projects_combined_groups_unrecorded_and_stacks() {
    let mut s = linked_session(1198);
    let root = s.dir.path().join("alpha");
    s.hit("Project picker");
    s.draw();
    s.hit("All projects");
    s.draw();
    s.hit("Pull requests");
    s.draw();
    s.shell.update(&mut s.app, |shell, cx| {
        super::buttons::linked_recorded(&mut shell.pulls, &root, cx.background_executor().now());
    });
    s.draw();
    assert!(s.visible("1 waiting"));
    assert!(s.visible("Oldest first"));
    assert!(s.visible("Pull alpha #15"));
    assert!(s.visible("Pull alpha #14"));
    assert!(s.visible("Pull alpha #9"));
    assert!(s.visible("Waiting for the one below it."));
    assert!(s.visible("Managed on GitHub (1)"));
    assert!(s.visible("Not from Docket. Managed on GitHub."));
    assert!(s.bounds("Pull alpha #15").origin.y < s.bounds("Pull alpha #14").origin.y);
    assert!(s.bounds("Pull alpha #14").origin.y < s.bounds("Managed on GitHub (1)").origin.y);
    assert!(s.bounds("Managed on GitHub (1)").origin.y < s.bounds("Pull alpha #9").origin.y);
}

#[test]
fn unlinked_repo_ignores_recorded_pulls() {
    let mut s = super::project(1198, 790., "photo-kit", |_| {});
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        super::buttons::seed(
            &mut shell.pulls,
            &root,
            &["ready", "ready"],
            false,
            cx.background_executor().now(),
        );
        super::buttons::set_base_ref(&mut shell.pulls, &root, 1, "feat/photo-kit-album");
    });
    s.draw();
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.pull_count(shell.repo)),
        Some(2)
    );
    assert!(!s.visible("Managed on GitHub (1)"));
    assert!(!s.visible("Not from Docket. Managed on GitHub."));
    assert!(!s.visible("Waiting for the one below it."));
    assert!(s.visible("Approve"));
}

#[test]
fn recording_an_unrecorded_pull_commits_and_makes_it_approvable() {
    let mut s = super::project(1198, 790., "photo-kit", |root| setup(root, "working"));
    let root = s.dir.path().join("alpha");
    super::Write::write_all(
        &mut super::fs::File::create(root.join(".gitignore")).unwrap(),
        b"darkroom/\n",
    )
    .unwrap();
    for args in [
        &["add", ".gitignore", "tickets"][..],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "commit",
            "-qm",
            "tickets",
        ][..],
    ] {
        assert!(
            std::process::Command::new("git")
                .current_dir(&root)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    s.shell.update(&mut s.app, |shell, cx| {
        super::buttons::linked_branch_recorded(
            &mut shell.pulls,
            &root,
            cx.background_executor().now(),
        );
    });
    s.draw();
    // #14 and #15 are recognized purely by their build branch names + existing tickets.
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.pull_count(shell.repo)),
        Some(1)
    );
    assert!(s.visible("Waiting for the one below it."));
    assert!(s.visible("Managed on GitHub (1)"));

    // Open the card without landing on a link in the middle of the row.
    let row = s.bounds("Pull alpha #9");
    let left = u32::from(row.left()).saturating_add(16);
    let top = u32::from(row.top()).saturating_add(18);
    s.click(
        gpui::Pixels::from(left).into(),
        gpui::Pixels::from(top).into(),
    );
    s.draw();
    assert!(s.visible("Record in Docket"));
    assert!(!s.visible("Approve"));
    s.hit("Record in Docket");
    for _ in 0..80 {
        s.app.background_executor().run_until_parked();
        s.draw();
        if s.visible("Approve") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    assert!(s.visible("Approve"));
    assert!(!s.visible("Record in Docket"));

    // Committed recorded-pulls.txt exists in the ticket folder (never in the code repo).
    let loaded = docket_core::pull::recorded::Recorded::load(&root).unwrap();
    assert!(loaded.contains_url("https://github.com/silverleaf/darkroom/pull/9"));
    assert!(!root.join("darkroom/recorded-pulls.txt").exists());

    // Closing #9 shows 2 waiting (#9 and #14) and no Managed on GitHub section.
    s.hit("Close");
    s.draw();
    assert!(!s.visible("Managed on GitHub (1)"));
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.pull_count(shell.repo)),
        Some(2)
    );
}

#[test]
fn target_build_branch_without_open_parent_still_shows_stacked() {
    let mut s = super::project(1198, 790., "photo-kit", |root| setup(root, "working"));
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        super::buttons::linked_branch_recorded(
            &mut shell.pulls,
            &root,
            cx.background_executor().now(),
        );
        // Point #15 at a Docket build branch for an existing ticket that has no open PR.
        super::buttons::set_base_ref(&mut shell.pulls, &root, 2, "feat/photo-kit.39-unopened");
    });
    s.draw();
    assert!(s.visible("Pull alpha #15"));
    assert!(s.visible("Waiting for the one below it."));
    assert!(!s.visible("You merge and deploy this one yourself."));
    assert!(!s.visible("Other target branches (1)"));
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.pull_count(shell.repo)),
        Some(1)
    );
}

#[test]
fn capture_recorded_pulls() {
    let out = std::env::var_os("RECORDED_SHOTS").map(std::path::PathBuf::from);
    for (kind, width, tone) in [
        ("list", 658, "dark"),
        ("list", 1198, "light"),
        ("record", 658, "light"),
        ("record", 1198, "dark"),
    ] {
        let mut s = linked_session_toned(width, Some(tone));
        assert!(s.visible("Pull alpha #14"));
        assert!(s.visible("Pull alpha #15"));
        assert!(s.visible("Waiting for the one below it."));
        assert!(s.bounds("Pull alpha #15").origin.y < s.bounds("Pull alpha #14").origin.y);
        assert_eq!(
            s.shell
                .update(&mut s.app, |shell, _| shell.pull_count(shell.repo)),
            Some(1)
        );
        if kind == "record" {
            s.hit("Pull alpha #9");
            s.draw();
            assert!(s.visible("Not from Docket. Managed on GitHub."));
            assert!(s.visible("Record in Docket"));
            assert!(s.visible("Recording lets you approve it here."));
        }
        if let Some(folder) = &out {
            save_shot(&mut s, folder, &format!("{kind}-{tone}-{width}.png"));
        }
    }
}
