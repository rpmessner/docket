use super::{Session, Write, fs};
use crate::theme::Theme;
use std::{path::Path, process::Command};

pub(super) fn setup(root: &Path, state: &str) {
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    };
    fs::File::create_new(root.join("docket.toml"))
        .unwrap()
        .write_all(b"prefix = 'photo'\ncode_repo = './darkroom'\nwork_branch = 'develop'\n")
        .unwrap();
    git(&["add", "docket.toml"]);
    git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.org",
        "commit",
        "-qm",
        "link",
    ]);
    if state != "missing" {
        git(&["init", "-q", "darkroom"]);
        git(&[
            "-C",
            "darkroom",
            "remote",
            "add",
            "origin",
            "https://github.com/silverleaf/darkroom.git",
        ]);
        if state == "unreadable" {
            let marker = root.join("darkroom/.git");
            fs::rename(&marker, root.join("detached-git")).unwrap();
            fs::File::create_new(marker)
                .unwrap()
                .write_all(b"gitdir: inaccessible\n")
                .unwrap();
        }
    }
}

fn linked(width: u16, state: &str) -> Session {
    let mut s = super::project(width, 790., "photo-kit", |root| setup(root, state));
    let root = s.dir.path().join("alpha");
    let label = match state {
        "missing" => "Code repo not found: ./darkroom",
        "unreadable" => "Can’t read code repo: ./darkroom",
        _ => "Code repo ./darkroom · Work branch develop",
    };
    assert!(s.visible(label), "{label}");
    if state == "working" {
        s.shell.update(&mut s.app, |shell, cx| {
            assert_eq!(
                shell.model.as_ref().unwrap().remotes[&root]
                    .repo()
                    .unwrap()
                    .slug(),
                "silverleaf/darkroom"
            );
            super::buttons::linked(&mut shell.pulls, &root, cx.background_executor().now());
        });
    } else {
        assert!(s.visible("Pull requests are unavailable. You can still read tickets."));
    }
    if width == 658 {
        s.hit("Tickets");
    }
    s.draw();
    assert!(s.visible(label));
    s
}

#[test]
fn losing_and_restoring_code_keeps_the_ticket_project() {
    let mut s = linked(1198, "working");
    let root = s.dir.path().join("alpha");
    let reload = |s: &mut Session| {
        let mut model = super::Model::default();
        model.add_repo(docket_core::Repository::load(&root).unwrap());
        s.shell.update(&mut s.app, |shell, cx| {
            assert!(shell.install(model, std::time::Instant::now(), cx));
            assert_eq!(shell.repo().unwrap().root, root);
            assert!(shell.pulls.numbers().get(&root).is_none_or(Vec::is_empty));
        });
        s.draw();
    };
    assert!(s.visible("pull row"));
    let code = root.join("darkroom");
    let offline = root.join("offline");
    fs::rename(&code, &offline).unwrap();
    reload(&mut s);
    assert!(s.visible("Code repo not found: ./darkroom"));
    assert!(!s.visible("pull row"));
    fs::rename(&offline, &code).unwrap();
    reload(&mut s);
    assert!(s.visible("Code repo ./darkroom · Work branch develop"));
    assert!(!s.visible("Pull requests are unavailable. You can still read tickets."));
}

#[test]
fn linked_header() {
    let out = std::env::var_os("LINKED_SHOTS");
    for state in ["working", "missing", "unreadable"] {
        for (width, tone) in [
            (658, "dark"),
            (1198, "light"),
            (658, "light"),
            (1198, "dark"),
        ] {
            if state != "working" && (width == 658) != (tone == "dark") {
                continue;
            }
            let mut s = linked(width, state);
            let Some(folder) = &out else {
                continue;
            };
            s.shell.update(&mut s.app, |shell, _| {
                shell.model.as_mut().unwrap().theme = Theme::default()
                    .resolve(Some(if tone == "light" {
                        docket_platform::Appearance::Light
                    } else {
                        docket_platform::Appearance::Dark
                    }))
                    .pinned();
            });
            s.draw();
            let bytes = s.shell.update(&mut s.app, |shell, cx| {
                shell.scale = 1.;
                shell.graph.capture_motion = Some(cx.reduce_motion());
                let (reply, bytes) = shell.request(docket_wire::Request::Shot);
                assert!(!bytes.is_empty(), "{reply:?}");
                bytes
            });
            docket_platform::save_capture(
                &Path::new(folder).join(format!("{state}-{tone}-{width}.png")),
                &bytes,
            )
            .unwrap();
        }
    }
}

#[test]
fn off_target_pulls_grouped_and_refused() {
    let mut s = super::project(1198, 790., "photo-kit", |root| setup(root, "working"));
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        super::buttons::linked_target_branch(
            &mut shell.pulls,
            &root,
            cx.background_executor().now(),
        );
    });
    s.draw();
    assert!(s.visible("Code repo ./darkroom · Work branch develop"));
    assert!(s.visible("Other target branches (1)"));
    assert!(s.visible("You merge and deploy this one yourself."));
    assert!(s.visible("Approve"));
    // Actionable PR #12 sits above the muted heading; off-target PR #11 sits below it.
    assert!(s.bounds("Pull alpha #12").origin.y < s.bounds("Other target branches (1)").origin.y);
    assert!(s.bounds("Other target branches (1)").origin.y < s.bounds("Pull alpha #11").origin.y);
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.pull_count(shell.repo)),
        Some(1)
    );

    // Window refuses to approve an off-target PR directly.
    s.shell.update(&mut s.app, |shell, cx| {
        super::buttons::try_approve(shell, &root, 0, cx);
    });
    assert_eq!(
        s.shell.update(&mut s.app, |shell, _| {
            super::buttons::approvals(&shell.pulls, &root)
        }),
        (0, 0, false)
    );

    // An already-approved PR whose target changes on the forge stops being approved.
    s.shell.update(&mut s.app, |shell, _| {
        super::buttons::record_receipt(&mut shell.pulls, &root, 1);
    });
    s.draw();
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.pull_count(shell.repo)),
        Some(0)
    );
    assert!(!s.visible("Approve"));
    assert!(s.visible("Other target branches (1)"));

    s.shell.update(&mut s.app, |shell, _| {
        super::buttons::set_base_ref(&mut shell.pulls, &root, 1, "main");
        assert_eq!(
            super::buttons::row_state(&shell.pulls, &root, 1),
            (false, false)
        );
    });
    s.draw();
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.pull_count(shell.repo)),
        Some(0)
    );
    assert!(s.visible("Other target branches (2)"));
    assert!(!s.visible("Approve"));
    assert!(s.bounds("Other target branches (2)").origin.y < s.bounds("Pull alpha #12").origin.y);

    // Expanded card view also shows the off-target note and no Approve button.
    s.hit("Pull alpha #11");
    s.draw();
    assert!(s.visible("You merge and deploy this one yourself."));
    assert!(!s.visible("Approve"));
}

#[test]
fn unlinked_repo_keeps_approving_any_target_branch() {
    let mut s = super::project(1198, 790., "photo-kit", |_| {});
    let root = s.dir.path().join("alpha");
    s.shell.update(&mut s.app, |shell, cx| {
        super::buttons::seed(
            &mut shell.pulls,
            &root,
            &["ready"],
            false,
            cx.background_executor().now(),
        );
        super::buttons::set_base_ref(&mut shell.pulls, &root, 0, "release/2.4");
    });
    s.draw();
    assert_eq!(
        s.shell
            .update(&mut s.app, |shell, _| shell.pull_count(shell.repo)),
        Some(1)
    );
    assert!(!s.visible("Other target branches (1)"));
    assert!(!s.visible("You merge and deploy this one yourself."));
    assert!(s.visible("Approve"));
}

#[test]
fn capture_target_branch() {
    let out = std::env::var_os("TARGET_BRANCH_SHOTS");
    for (width, tone) in [
        (658, "dark"),
        (658, "light"),
        (1198, "dark"),
        (1198, "light"),
    ] {
        let mut s = super::project(width, 790., "photo-kit", |root| setup(root, "working"));
        let root = s.dir.path().join("alpha");
        s.shell.update(&mut s.app, |shell, cx| {
            super::buttons::linked_target_branch(
                &mut shell.pulls,
                &root,
                cx.background_executor().now(),
            );
            shell.model.as_mut().unwrap().theme =
                Theme::default().resolve(Some(if tone == "light" {
                    docket_platform::Appearance::Light
                } else {
                    docket_platform::Appearance::Dark
                }));
        });
        s.draw();
        assert!(s.visible("Code repo ./darkroom · Work branch develop"));
        assert!(s.visible("Other target branches (1)"));
        assert!(s.visible("You merge and deploy this one yourself."));
        assert!(s.visible("Pull alpha #11"));
        assert!(s.visible("Pull alpha #12"));
        let Some(folder) = &out else {
            continue;
        };
        let bytes = s.shell.update(&mut s.app, |shell, cx| {
            shell.scale = 1.;
            shell.graph.capture_motion = Some(cx.reduce_motion());
            let (reply, bytes) = shell.request(docket_wire::Request::Shot);
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        docket_platform::save_capture(
            &Path::new(folder).join(format!("{tone}-{width}.png")),
            &bytes,
        )
        .unwrap();
    }
}
