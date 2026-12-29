#![cfg(unix)]
#[cfg(test)]
mod tests {
    use docket_core::{
        design_review::Designs,
        evidence::{Source, open_local},
        question::{Action, Draft, Kind, Questions},
    };
    use std::{fs, io::Write, os::unix::fs::symlink, path::Path, process::Command};

    const BASE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const HEAD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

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

    fn write_file(path: &Path, bytes: &[u8]) {
        fs::File::create_new(path)
            .unwrap()
            .write_all(bytes)
            .unwrap();
    }

    const LINK: &str = "code_repo = './darkroom'\nwork_branch = 'develop'\n";
    const LOCAL: &str = "local_design_pictures = true\n";

    fn init_repo(root: &Path, settings: &str) {
        git(root, &["init", "-q"]);
        fs::create_dir(root.join("tickets")).unwrap();
        let toml = format!("prefix = 'photo'\n{settings}");
        fs::File::create_new(root.join("docket.toml"))
            .unwrap()
            .write_all(toml.as_bytes())
            .unwrap();
        let ticket = include_str!("fixtures/canonical.ticket")
            .replace("test-1", "photo-3")
            .replace("labels: []", "labels:\n  - design");
        fs::File::create_new(root.join("tickets/photo-3.md"))
            .unwrap()
            .write_all(ticket.as_bytes())
            .unwrap();
        git(root, &["add", "docket.toml", "tickets/photo-3.md"]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "init",
            ],
        );
        if settings == LINK {
            // Ticket folder intentionally has NO git remote.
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
                    "add",
                    "origin",
                    "https://github.com/silverleaf/darkroom.git",
                ],
            );
        }
    }

    #[test]
    fn linked_repo_uses_local_evidence_and_rejects_pr_assets() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        init_repo(root, LINK);
        assert_eq!(Source::for_repo(root), Source::Local);

        let store = Questions::open(root).unwrap();
        let remote_url = format!(
            "https://github.com/silverleaf/darkroom/blob/{BASE}/photo-3/album/marked.png?raw=true"
        );
        // Linked repo must reject pr-assets URLs in design questions.
        assert!(
            store
                .create_design(
                    Draft {
                        ticket: Some("photo-3".into()),
                        pull: None,
                        kind: Kind::Design,
                        title: "Pick album view".into(),
                        ask: "Compare album options.".into(),
                        recommendation: Some("Marked".into()),
                        options: vec!["Marked".into()],
                        evidence: vec![remote_url.clone()],
                        asked_by: None,
                    },
                    serde_json::from_str(&format!(r#"{{"Marked":{{"album":["{remote_url}"]}}}}"#))
                        .unwrap(),
                    None,
                )
                .is_err()
        );

        // Local relative PNG paths work even with no remote on the ticket repo.
        let proposal = "builds/photo-3/design/album/marked.png";
        let q = store
            .create_design(
                Draft {
                    ticket: Some("photo-3".into()),
                    pull: None,
                    kind: Kind::Design,
                    title: "Pick album view".into(),
                    ask: "Compare album options.".into(),
                    recommendation: Some("Marked".into()),
                    options: vec!["Marked".into()],
                    evidence: vec![proposal.into()],
                    asked_by: None,
                },
                serde_json::from_str(&format!(r#"{{"Marked":{{"album":["{proposal}"]}}}}"#))
                    .unwrap(),
                None,
            )
            .unwrap();
        store
            .respond(&q, Action::Pick(vec!["Marked".into()]))
            .unwrap();
        let (_, verdict) = store.show_with_design(&q.header.id).unwrap();
        let verdict = verdict.unwrap();
        assert!(verdict.design_approved);

        let designs = Designs::load(root).unwrap();
        assert_eq!(designs.source(), Source::Local);

        let body = |before: &str, after: &str| {
            format!(
                "## Summary\nTickets: photo-3\nDesign: photo-3 {} {} Marked\nVisual change: photo-3/album: Update album view\n\n## Evidence\nCaptured: {BASE} {HEAD}\n\n| Change | Before | After |\n| --- | --- | --- |\n| photo-3/album | ![before]({before}) | ![after]({after}) |",
                q.header.id, verdict.proposal
            )
        };

        // Valid local paths pass Designs::check (window validates files separately).
        let ok_body = body("builds/photo-3/before.png", "builds/photo-3/after.png");
        let review = designs.check(&ok_body, "feat/photo-3", "silverleaf/darkroom", BASE, HEAD);
        assert_eq!(review.source, Source::Local);
        assert_eq!(review.gaps, []);
        assert_eq!(review.images.len(), 2);

        // pr-assets URLs, escapes, reused proposals, and duplicates are rejected.
        for bad in [
            body(&remote_url, "builds/photo-3/after.png"),
            body("../escape.png", "builds/photo-3/after.png"),
            body(proposal, "builds/photo-3/after.png"),
            body("builds/photo-3/same.png", "builds/photo-3/same.png"),
        ] {
            let r = designs.check(&bad, "feat/photo-3", "silverleaf/darkroom", BASE, HEAD);
            assert!(!r.gaps.is_empty(), "expected gap for:\n{bad}");
        }

        // check_body catches missing local files on disk and passes once present.
        let missing = designs.check_body(&ok_body, BASE, HEAD, &["photo-3"]);
        assert_eq!(missing.gaps.len(), 2);
        assert!(
            missing
                .gaps
                .iter()
                .all(|g| g.reason == "missing on this machine")
        );

        fs::create_dir_all(root.join("builds/photo-3")).unwrap();
        write_file(&root.join("builds/photo-3/before.png"), b"png");
        // A symlink pointing outside the ticket checkout must be rejected.
        let outside = tempfile::NamedTempFile::new().unwrap();
        symlink(outside.path(), root.join("builds/photo-3/after.png")).unwrap();
        assert!(open_local(root, "builds/photo-3/after.png").is_err());
        let escaped = designs.check_body(&ok_body, BASE, HEAD, &["photo-3"]);
        assert_eq!(escaped.gaps.len(), 1);
        assert_eq!(escaped.gaps[0].item, "After");

        fs::remove_file(root.join("builds/photo-3/after.png")).unwrap();
        write_file(&root.join("builds/photo-3/after.png"), b"png");
        let present = designs.check_body(&ok_body, BASE, HEAD, &["photo-3"]);
        assert_eq!(present.gaps, []);
    }

    #[test]
    fn unlinked_repo_opts_in_to_local_pictures_without_a_remote() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        init_repo(root, LOCAL);
        git(root, &["remote", "remove", "origin"]);
        let picture = "builds/photo-3/evidence/marked.png";
        fs::create_dir_all(root.join("builds/photo-3/evidence")).unwrap();
        write_file(
            &root.join(picture),
            include_bytes!("../../docket-platform/icons/docket-16.png"),
        );

        let store = Questions::open(root).unwrap();
        let q = store
            .create_design(
                Draft {
                    ticket: Some("photo-3".into()),
                    pull: None,
                    kind: Kind::Design,
                    title: "Pick album view".into(),
                    ask: "Compare album options.".into(),
                    recommendation: None,
                    options: vec!["Marked".into()],
                    evidence: vec![picture.into()],
                    asked_by: None,
                },
                serde_json::from_str(&format!(
                    r#"{{"Marked":{{"album":{{"after":"{picture}"}}}}}}"#
                ))
                .unwrap(),
                None,
            )
            .unwrap();
        store
            .respond(&q, Action::Pick(vec!["Marked".into()]))
            .unwrap();
        let (_, verdict) = store.show_with_design(&q.header.id).unwrap();
        let verdict = verdict.unwrap();
        assert!(verdict.design_approved);
        assert_eq!(verdict.approved_option.as_deref(), Some("Marked"));
    }

    #[test]
    fn local_pictures_stay_off_until_the_main_checkout_commits_true() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        init_repo(root, "local_design_pictures = false\n");
        fs::File::create(root.join("docket.toml"))
            .unwrap()
            .write_all(format!("prefix = 'photo'\n{LOCAL}").as_bytes())
            .unwrap();
        assert_eq!(Source::for_repo(root), Source::PrAssets);
    }

    #[test]
    fn unlinked_repo_keeps_pr_assets_and_rejects_local_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        init_repo(root, "");
        assert_eq!(Source::for_repo(root), Source::PrAssets);

        let store = Questions::open(root).unwrap();
        // Local paths must be rejected on an unlinked repo.
        assert!(
            store
                .create_design(
                    Draft {
                        ticket: Some("photo-3".into()),
                        pull: None,
                        kind: Kind::Design,
                        title: "Pick album view".into(),
                        ask: "Compare album options.".into(),
                        recommendation: Some("Marked".into()),
                        options: vec!["Marked".into()],
                        evidence: vec!["builds/photo-3/marked.png".into()],
                        asked_by: None,
                    },
                    serde_json::from_str(r#"{"Marked":{"album":["builds/photo-3/marked.png"]}}"#)
                        .unwrap(),
                    None,
                )
                .is_err()
        );
    }
}
