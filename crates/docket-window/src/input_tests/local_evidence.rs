use super::{COMPLETE, Model, Session, Write, fs};
use crate::{
    paired::Entry,
    pulls::tests::{HEAD, stub},
    theme::Theme,
    viewer::Viewer,
};
use docket_core::question::{Action, Draft, Kind, Questions};
use std::{path::Path, process::Command, sync::Arc};

const BASE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn git(root: &Path, args: &[&str]) {
    assert!(
        Command::new("git")
            .current_dir(root)
            .args(args)
            .status()
            .unwrap()
            .success()
    );
}

fn setup_repo(root: &Path, linked: bool) {
    let toml = if linked {
        "prefix = 'photo'\ncode_repo = './darkroom'\nwork_branch = 'develop'\n"
    } else {
        "prefix = 'photo'\n"
    };
    fs::File::create_new(root.join("docket.toml"))
        .unwrap()
        .write_all(toml.as_bytes())
        .unwrap();
    let ticket = COMPLETE
        .replace("test-1", "photo-3")
        .replace("Read me", "Show album previews")
        .replace("labels: []", "labels:\n  - design");
    fs::File::create_new(root.join("tickets/photo-3.md"))
        .unwrap()
        .write_all(ticket.as_bytes())
        .unwrap();
    git(root, &["add", "docket.toml", "tickets/photo-3.md"]);
    commit_config(root);
    if linked {
        git(root, &["init", "-q", "darkroom"]);
        git(
            &root.join("darkroom"),
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/silverleaf/darkroom.git",
            ],
        );
    } else {
        git(
            root,
            &[
                "remote",
                "set-url",
                "origin",
                "https://github.com/silverleaf/darkroom.git",
            ],
        );
    }
}

fn commit_config(root: &Path) {
    git(
        root,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "commit",
            "-qm",
            "config",
        ],
    );
}

fn write_png(path: &Path, after: bool, light: bool) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let img = image::RgbImage::from_fn(360, 180, |x, y| {
        let bg = if light { [244, 245, 248] } else { [26, 27, 38] };
        let panel = if light { [255, 255, 255] } else { [36, 40, 59] };
        let accent = if after {
            if light {
                [37, 99, 235]
            } else {
                [122, 162, 247]
            }
        } else {
            [115, 218, 202]
        };
        if y < 24 {
            image::Rgb(if light { [232, 235, 242] } else { [22, 22, 30] })
        } else if (36..156).contains(&y) && (24..336).contains(&x) {
            if (48..68).contains(&y) && (40..200).contains(&x) {
                image::Rgb(accent)
            } else {
                image::Rgb(panel)
            }
        } else {
            image::Rgb(bg)
        }
    });
    img.save(path).unwrap();
}

fn synthetic_render_image(after: bool, light: bool) -> Arc<gpui::RenderImage> {
    let bgra = |[r, g, b]: [u8; 3]| image::Rgba([b, g, r, 255]);
    let data = image::RgbaImage::from_fn(960, 480, |x, y| {
        let bg = if light { [244, 245, 248] } else { [26, 27, 38] };
        let panel = if light { [255, 255, 255] } else { [36, 40, 59] };
        let accent = if after {
            if light {
                [37, 99, 235]
            } else {
                [122, 162, 247]
            }
        } else {
            [115, 218, 202]
        };
        if y < 44 {
            bgra(if light { [232, 235, 242] } else { [22, 22, 30] })
        } else if (76..436).contains(&y) && (48..912).contains(&x) {
            if (96..132).contains(&y) && (72..480).contains(&x) {
                bgra(accent)
            } else {
                bgra(panel)
            }
        } else {
            bgra(bg)
        }
    });
    Arc::new(gpui::RenderImage::new([image::Frame::new(data)]))
}

fn pr_json(body: &str) -> String {
    let encoded = serde_json::to_string(body).unwrap();
    format!(
        r#"[{{"number":14,"title":"Keep album previews on this machine","url":"https://github.com/silverleaf/darkroom/pull/14","headRefName":"feat/photo-3-album","headRefOid":"{HEAD}","baseRefName":"develop","baseRefOid":"{BASE}","body":{encoded},"createdAt":"2026-12-17T10:00:00Z","isDraft":false,"mergeable":"MERGEABLE","files":[],"statusCheckRollup":[{{"__typename":"CheckRun","name":"tests","status":"COMPLETED","conclusion":"SUCCESS"}}]}}]"#
    )
}

fn wait_visible(s: &mut Session, label: &str) {
    for _ in 0..80 {
        s.app.background_executor().run_until_parked();
        s.draw();
        if s.visible(label) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    s.draw();
    if !s.visible(label) {
        let mut shown: Vec<String> = s
            .app
            .update(|cx| cx.global::<super::Targets>().0.keys().cloned().collect());
        shown.retain(|name| {
            [
                "ready",
                "Not ready",
                "missing",
                "Missing",
                "picture",
                "Before",
                "After",
            ]
            .iter()
            .any(|word| name.contains(word))
        });
        shown.sort();
        panic!("expected visible: {label}\nshown: {shown:#?}");
    }
}

#[test]
fn linked_repo_loads_local_design_question_without_gh_and_opens_local_viewer() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    setup_repo(&root, true);

    let quiet = "builds/photo-3/design/album/quiet.png";
    let marked = "builds/photo-3/design/album/marked.png";
    write_png(&root.join(quiet), false, false);
    write_png(&root.join(marked), true, false);

    let store = Questions::open(&root).unwrap();
    let _q = store
        .create_design(
            Draft {
                ticket: Some("photo-3".into()),
                pull: None,
                kind: Kind::Design,
                title: "Album preview style".into(),
                ask: "Compare album options.".into(),
                recommendation: Some("Marked".into()),
                options: vec!["Quiet".into(), "Marked".into()],
                evidence: vec![quiet.into(), marked.into()],
                asked_by: None,
            },
            serde_json::from_str(&format!(
                r#"{{"Quiet":{{"album":{{"after":"{quiet}"}}}},"Marked":{{"album":{{"after":"{marked}"}}}}}}"#
            ))
            .unwrap(),
            None,
        )
        .unwrap();

    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    model.questions.insert(root, store.list().unwrap());
    shell.model = Some(model);
    // Any gh call would fail loudly.
    stub(dir.path(), "exit 1");

    let mut s = Session::with_shell(shell, dir, 1198., 790.);
    s.hit("Questions");
    s.draw();
    assert!(s.visible("View 2 local images"));
    assert!(s.visible("On this machine"));
    s.hit("Review options");
    wait_visible(&mut s, "album/marked.png");
    assert!(s.visible("View 2 local images"));
    assert!(s.visible("On this machine"));

    s.hit("View 2 local images");
    s.draw();
    assert!(s.visible("Image viewer"));
    assert!(s.visible("On this machine"));
    assert!(s.visible("viewer caption"));
    s.hit("Open in image viewer");
    s.draw();
    let recorded = s
        .shell
        .read_with(&s.app, |shell, _| shell.evidence.recorded.clone());
    assert!(
        recorded
            .as_deref()
            .is_some_and(|p| p.ends_with("builds/photo-3/design/album/quiet.png")
                || p.ends_with("builds/photo-3/design/album/marked.png")),
        "{recorded:?}"
    );
}

#[test]
fn linked_repo_missing_local_picture_blocks_approval_and_recovers_on_check_again() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    setup_repo(&root, true);

    let proposal = "builds/photo-3/design/album/marked.png";
    let before = "builds/photo-3/before.png";
    let after = "builds/photo-3/after.png";
    write_png(&root.join(proposal), true, false);
    write_png(&root.join(before), false, false);
    // Intentionally omit `after` initially.

    let store = Questions::open(&root).unwrap();
    let q = store
        .create_design(
            Draft {
                ticket: Some("photo-3".into()),
                pull: None,
                kind: Kind::Design,
                title: "Album preview style".into(),
                ask: "Compare album options.".into(),
                recommendation: Some("Marked".into()),
                options: vec!["Marked".into()],
                evidence: vec![proposal.into()],
                asked_by: None,
            },
            serde_json::from_str(&format!(r#"{{"Marked":{{"album":["{proposal}"]}}}}"#)).unwrap(),
            None,
        )
        .unwrap();
    store
        .respond(&q, Action::Pick(vec!["Marked".into()]))
        .unwrap();
    let (_, verdict) = store.show_with_design(&q.header.id).unwrap();
    let verdict = verdict.unwrap();

    let body = format!(
        "## Summary\nTickets: photo-3\nDesign: photo-3 {} {} Marked\nVisual change: photo-3/album: Update album view\n\n## Evidence\nCaptured: {BASE} {HEAD}\n\n| Change | Before | After |\n| --- | --- | --- |\n| photo-3/album | ![before]({before}) | ![after]({after}) |",
        q.header.id, verdict.proposal
    );
    let json = pr_json(&body);
    let pr_file = dir.path().join("prs.json");
    fs::File::create_new(&pr_file)
        .unwrap()
        .write_all(json.as_bytes())
        .unwrap();
    stub(
        dir.path(),
        &format!(
            "if [ \"$1\" = \"pr\" ]; then /bin/cat '{}'; else exit 99; fi",
            pr_file.display()
        ),
    );

    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    shell.model = Some(model);

    let mut s = Session::with_shell(shell, dir, 1198., 790.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.set_split(Some(48)).unwrap();
    });
    s.draw();
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    wait_visible(&mut s, "Not ready · 1 local picture missing");

    assert!(s.visible("On this machine"));
    assert!(s.visible("Check again"));
    assert!(s.visible("Missing local picture blocks approval"));
    assert!(s.visible("Send back for a fix"));
    assert!(s.visible("View 1 change"));

    // Approval check itself must also refuse while the local picture is missing.
    let recheck_err = s
        .shell
        .read_with(&s.app, |shell, _| shell.recheck_first_pull(&root).is_err());
    assert!(recheck_err);

    // Restore the missing file on disk and click Check again.
    write_png(&root.join(after), true, false);
    s.hit("Check again");
    wait_visible(&mut s, "Design evidence ready · 2 local pictures");

    assert!(s.visible("On this machine"));
    assert!(s.visible("View 1 change"));

    // Deleting the file after Checked must still block Pull::recheck.
    fs::remove_file(root.join(after)).unwrap();
    let blocked_after_delete = s
        .shell
        .read_with(&s.app, |shell, _| shell.recheck_first_pull(&root).is_err());
    assert!(blocked_after_delete);
}

const REMOTE_PICTURE: &str = "https://user-images.githubusercontent.com/123/album.png";

fn opted_in_pull_gallery(marked: bool) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    setup_repo(&root, false);
    fs::OpenOptions::new()
        .append(true)
        .open(root.join("docket.toml"))
        .unwrap()
        .write_all(b"local_design_pictures = true\n")
        .unwrap();
    git(&root, &["add", "docket.toml"]);
    commit_config(&root);

    let json = if marked {
        pr_json(&seed_approved_pull(&root, true, false, false))
    } else {
        pr_json(&format!("![album]({REMOTE_PICTURE})")).replace("feat/photo-3-album", "feat/albums")
    };
    let pr_file = dir.path().join("prs.json");
    fs::File::create_new(&pr_file)
        .unwrap()
        .write_all(json.as_bytes())
        .unwrap();
    let api = if marked {
        "exit 99".to_owned()
    } else {
        let png = dir.path().join("remote.png");
        write_png(&png, true, false);
        format!("exec /bin/cat '{}'", png.display())
    };
    stub(
        dir.path(),
        &format!(
            "if [ \"$1\" = pr ]; then exec /bin/cat '{}'; else {api}; fi",
            pr_file.display()
        ),
    );

    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, 1198., 790.);
    s.shell.update(&mut s.app, |shell, _| {
        shell.set_split(Some(48)).unwrap();
    });
    s.draw();
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    s
}

#[test]
fn opted_in_unmarked_pull_gallery_still_shows_github_images() {
    let mut s = opted_in_pull_gallery(false);
    wait_visible(&mut s, "View 1 picture");
    s.hit("View 1 picture");
    wait_visible(&mut s, "Image viewer");
    assert_eq!(s.state().viewer.as_deref(), Some(REMOTE_PICTURE));
}

#[test]
fn opted_in_design_pull_gallery_shows_local_images() {
    let mut s = opted_in_pull_gallery(true);
    wait_visible(&mut s, "Design evidence ready · 2 local pictures");
    s.hit("View 1 change");
    wait_visible(&mut s, "Open comparison 1");
    s.hit("Open comparison 1");
    wait_visible(&mut s, "Image viewer");
    assert_eq!(
        s.state().viewer.as_deref(),
        Some("builds/photo-3/before.png")
    );
}

fn set_tone(s: &mut Session, light: bool) {
    s.shell.update(&mut s.app, |shell, _| {
        shell.model.as_mut().unwrap().theme = Theme::default().resolve(Some(if light {
            docket_platform::Appearance::Light
        } else {
            docket_platform::Appearance::Dark
        }));
    });
    s.draw();
}

fn save_shot(s: &mut Session, out: &Path, filename: &str) {
    let bytes = s.shell.update(&mut s.app, |shell, cx| {
        shell.scale = 1.;
        shell.graph.capture_motion = Some(cx.reduce_motion());
        let (reply, bytes) = shell.request(docket_wire::Request::Shot);
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    fs::create_dir_all(out).unwrap();
    let target = out.join(filename);
    if target.exists() {
        fs::remove_file(&target).unwrap();
    }
    docket_platform::save_capture(&target, &bytes).unwrap();
}

fn seed_approved_pull(root: &Path, linked: bool, missing: bool, light: bool) -> String {
    let (proposal, before, after) = if linked {
        (
            "builds/photo-3/design/album/marked.png".to_owned(),
            "builds/photo-3/before.png".to_owned(),
            "builds/photo-3/after.png".to_owned(),
        )
    } else {
        (
            format!(
                "https://github.com/silverleaf/darkroom/blob/{BASE}/photo-3/album/marked.png?raw=true"
            ),
            format!(
                "https://github.com/silverleaf/darkroom/blob/{BASE}/photo-3/album/before.png?raw=true"
            ),
            format!(
                "https://github.com/silverleaf/darkroom/blob/{BASE}/photo-3/album/after.png?raw=true"
            ),
        )
    };
    if linked {
        write_png(&root.join(&proposal), true, light);
        write_png(&root.join(&before), false, light);
        if !missing {
            write_png(&root.join(&after), true, light);
        }
    }
    let store = Questions::open(root).unwrap();
    let q = store
        .create_design(
            Draft {
                ticket: Some("photo-3".into()),
                pull: None,
                kind: Kind::Design,
                title: "Album preview style".into(),
                ask: "Compare album options.".into(),
                recommendation: Some("Marked".into()),
                options: vec!["Marked".into()],
                evidence: vec![proposal.clone()],
                asked_by: None,
            },
            serde_json::from_str(&format!(r#"{{"Marked":{{"album":["{proposal}"]}}}}"#)).unwrap(),
            None,
        )
        .unwrap();
    store
        .respond(&q, Action::Pick(vec!["Marked".into()]))
        .unwrap();
    let verdict = store.show_with_design(&q.header.id).unwrap().1.unwrap();
    let after_cell = if !linked && missing {
        String::new()
    } else {
        format!("![after]({after})")
    };
    format!(
        "## Summary\nTickets: photo-3\nDesign: photo-3 {} {} Marked\nVisual change: photo-3/album: Update album view\n\n## Evidence\nCaptured: {BASE} {HEAD}\n\n| Change | Before | After |\n| --- | --- | --- |\n| photo-3/album | ![before]({before}) | {after_cell} |",
        q.header.id, verdict.proposal
    )
}

fn capture_pull(out: &Path, filename: &str, width: u16, light: bool, linked: bool, missing: bool) {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    setup_repo(&root, linked);
    let body = seed_approved_pull(&root, linked, missing, light);
    let json = pr_json(&body);
    let pr_file = dir.path().join("prs.json");
    fs::File::create_new(&pr_file)
        .unwrap()
        .write_all(json.as_bytes())
        .unwrap();
    let png_file = dir.path().join("stub.png");
    write_png(&png_file, true, light);
    stub(
        dir.path(),
        &format!(
            "if [ \"$1\" = \"pr\" ]; then /bin/cat '{}'; else /bin/cat '{}'; fi",
            pr_file.display(),
            png_file.display()
        ),
    );
    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, f32::from(width), 790.);
    set_tone(&mut s, light);
    if width == 658 {
        s.hit("Decisions");
    } else {
        s.shell.update(&mut s.app, |shell, _| {
            shell.set_split(Some(48)).unwrap();
        });
        s.draw();
    }
    s.reveal("Pull requests", "›");
    s.hit("Pull requests");
    let expected = match (linked, missing) {
        (true, true) => "Not ready · 1 local picture missing",
        (true, false) => "Design evidence ready · 2 local pictures",
        (false, true) => "Not ready · 1 of 1 change needs fixes",
        (false, false) => "Design evidence ready · 1 change · 2 pictures",
    };
    wait_visible(&mut s, expected);
    save_shot(&mut s, out, filename);
}

fn capture_design_card(out: &Path, filename: &str, width: u16, light: bool, linked: bool) {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    setup_repo(&root, linked);

    let mut evidence = Vec::new();
    let mut quiet_entries = Vec::new();
    let mut marked_entries = Vec::new();
    for (idx, change) in ["album-grid", "album-detail", "toolbar", "empty-state"]
        .into_iter()
        .enumerate()
    {
        let (q_ref, m_ref) = if linked {
            let q = format!("builds/photo-3/design/{change}/quiet.png");
            let m = format!("builds/photo-3/design/{change}/marked.png");
            write_png(&root.join(&q), false, light);
            write_png(&root.join(&m), true, light);
            (q, m)
        } else {
            (
                format!(
                    "https://github.com/silverleaf/darkroom/blob/{BASE}/photo-3/{change}/quiet-{idx}.png?raw=true"
                ),
                format!(
                    "https://github.com/silverleaf/darkroom/blob/{BASE}/photo-3/{change}/marked-{idx}.png?raw=true"
                ),
            )
        };
        quiet_entries.push(format!(r#""{change}":{{"after":"{q_ref}"}}"#));
        marked_entries.push(format!(r#""{change}":{{"after":"{m_ref}"}}"#));
        evidence.push((q_ref, m_ref));
    }
    let ordered: Vec<String> = evidence
        .iter()
        .map(|(q, _)| q.clone())
        .chain(evidence.iter().map(|(_, m)| m.clone()))
        .collect();
    let mapping = format!(
        r#"{{"Quiet":{{{}}},"Marked":{{{}}}}}"#,
        quiet_entries.join(","),
        marked_entries.join(",")
    );

    let store = Questions::open(&root).unwrap();
    let _q = store
        .create_design(
            Draft {
                ticket: Some("photo-3".into()),
                pull: None,
                kind: Kind::Design,
                title: "Album previews on this machine".into(),
                ask: "Compare album-grid, album-detail, toolbar and empty-state.".into(),
                recommendation: Some("Marked".into()),
                options: vec!["Quiet".into(), "Marked".into()],
                evidence: ordered,
                asked_by: None,
            },
            serde_json::from_str(&mapping).unwrap(),
            None,
        )
        .unwrap();

    let png_file = dir.path().join("stub.png");
    write_png(&png_file, true, light);
    stub(dir.path(), &format!("/bin/cat '{}'", png_file.display()));

    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    model.questions.insert(root, store.list().unwrap());
    shell.model = Some(model);

    let mut s = Session::with_shell(shell, dir, f32::from(width), 790.);
    set_tone(&mut s, light);
    if width == 658 {
        s.hit("Decisions");
    } else {
        s.shell.update(&mut s.app, |shell, _| {
            shell.set_split(Some(48)).unwrap();
        });
        s.draw();
    }
    s.hit("Questions");
    s.draw();
    s.hit("Review options");
    wait_visible(
        &mut s,
        if linked {
            "album-grid/marked.png"
        } else {
            "album-grid/marked-0.png"
        },
    );
    assert!(s.visible(if linked {
        "View 8 local images"
    } else {
        "View 8 images"
    }));
    save_shot(&mut s, out, filename);
}

fn capture_viewer(out: &Path, filename: &str, width: u16, light: bool, linked: bool, paired: bool) {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    setup_repo(&root, linked);
    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    shell.model = Some(model);
    let mut s = Session::with_shell(shell, dir, f32::from(width), 790.);
    set_tone(&mut s, light);
    if width == 658 {
        s.hit("Decisions");
    } else {
        s.shell.update(&mut s.app, |shell, _| {
            shell.set_split(Some(48)).unwrap();
        });
        s.draw();
    }
    let before_path = if linked {
        "builds/photo-3/before.png".to_owned()
    } else {
        format!(
            "https://github.com/silverleaf/darkroom/blob/{BASE}/photo-3/album/before.png?raw=true"
        )
    };
    let after_path = if linked {
        "builds/photo-3/after.png".to_owned()
    } else {
        format!(
            "https://github.com/silverleaf/darkroom/blob/{BASE}/photo-3/album/after.png?raw=true"
        )
    };
    let before_img = synthetic_render_image(false, light);
    let after_img = synthetic_render_image(true, light);
    let local_root = linked.then(|| root.clone());
    s.shell.update(&mut s.app, |shell, _| {
        let entries = if paired {
            vec![Entry::Pair {
                caption: "album".into(),
                before: Some(before_path.clone()),
                after: after_path.clone(),
            }]
        } else {
            Vec::new()
        };
        let images = if paired {
            vec![(before_path, before_img), (after_path.clone(), after_img)]
        } else {
            vec![(after_path.clone(), after_img)]
        };
        shell.viewer =
            Some(Viewer::screenshots_with_root(images, &after_path, entries, local_root).unwrap());
    });
    s.draw();
    if paired && s.visible("Paired") {
        s.hit("Paired");
        s.draw();
    }
    save_shot(&mut s, out, filename);
}

#[test]
fn capture_local_evidence() {
    let Ok(target) = std::env::var("DOCKET_CAPTURE_LOCAL_EVIDENCE") else {
        return;
    };
    let out = Path::new(&target);
    // 7 changes, each with its own distinct Before (unlinked pr-assets) and After (linked Marked).
    capture_pull(
        out,
        "pull-ready-dark-1198-before.png",
        1198,
        false,
        false,
        false,
    );
    capture_pull(
        out,
        "pull-ready-dark-1198-after.png",
        1198,
        false,
        true,
        false,
    );

    capture_pull(
        out,
        "pull-missing-dark-658-before.png",
        658,
        false,
        false,
        true,
    );
    capture_pull(
        out,
        "pull-missing-dark-658-after.png",
        658,
        false,
        true,
        true,
    );

    capture_pull(
        out,
        "pull-missing-light-1198-before.png",
        1198,
        true,
        false,
        true,
    );
    capture_pull(
        out,
        "pull-missing-light-1198-after.png",
        1198,
        true,
        true,
        true,
    );

    capture_design_card(out, "design-card-dark-1198-before.png", 1198, false, false);
    capture_design_card(out, "design-card-dark-1198-after.png", 1198, false, true);

    capture_design_card(out, "design-card-light-658-before.png", 658, true, false);
    capture_design_card(out, "design-card-light-658-after.png", 658, true, true);

    capture_viewer(out, "viewer-dark-1198-before.png", 1198, false, false, true);
    capture_viewer(out, "viewer-dark-1198-after.png", 1198, false, true, true);

    capture_viewer(out, "viewer-light-658-before.png", 658, true, false, false);
    capture_viewer(out, "viewer-light-658-after.png", 658, true, true, false);
}
