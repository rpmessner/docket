use super::*;
use crate::Model;
use docket_core::question::{Draft, Questions};
use std::{fs, io::Write as _, process::Command};

struct Fixture {
    dir: tempfile::TempDir,
    store: Questions,
    reader: Questions,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("scratch");
        let root = dir.path();
        for args in [
            vec!["init", "-q"],
            vec!["remote", "add", "origin", "git@github.com:demo/alpha.git"],
            vec!["worktree", "add", "-q", "--orphan", "-b", "other", "linked"],
        ] {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(root)
                    .env("HOME", root)
                    .status()
                    .expect("git")
                    .success()
            );
        }
        fs::create_dir(root.join("tickets")).expect("tickets");
        fs::File::create_new(root.join("tickets/test-1.md"))
            .expect("ticket")
            .write_all(include_bytes!(
                "../../../../docket-core/tests/fixtures/canonical.ticket"
            ))
            .expect("fixture");
        for repo in [root.to_owned(), root.join("linked")] {
            fs::File::create_new(repo.join("docket.toml"))
                .expect("config")
                .write_all(b"prefix='test'\n")
                .expect("prefix");
        }
        let store = Questions::open(root).expect("writer");
        let reader = Questions::open(&root.join("linked")).expect("reader");
        Self { dir, store, reader }
    }

    fn propose(&self, previous: Option<String>) -> Question {
        let revision = if previous.is_some() { "b" } else { "a" }.repeat(40);
        let url = |file: &str| {
            format!("https://github.com/demo/alpha/blob/{revision}/test-1/{file}.png?raw=true")
        };
        let before = url("zoom/before");
        let after = url("zoom/after");
        let badge = url("badge/blue");
        let missing = url("badge/404");
        let mapping = format!(
            r#"{{"Red":{{"badge":["{missing}"]}},"Blue":{{"zoom":["{before}","{after}"],"badge":["{badge}"]}},"Neither":{{}}}}"#
        );
        self.store
            .create_design(
                Draft {
                    ticket: Some("test-1".into()),
                    pull: None,
                    kind: Kind::Design,
                    title: "Review".into(),
                    ask: "Compare zoom and badge".into(),
                    recommendation: None,
                    options: vec!["Blue".into(), "Red".into(), "Neither".into()],
                    evidence: vec![before, after, badge, missing],
                    asked_by: None,
                },
                serde_json::from_str(&mapping).expect("mapping"),
                previous,
            )
            .expect("proposal")
    }
}

impl Fixture {
    fn window(&self) -> Shell {
        let root = self.dir.path();
        let mut shell = Shell::empty(None);
        let mut model = Model::default();
        model.add_repo(docket_core::Repository::load(root).expect("repo"));
        model.roots.insert(root.to_owned(), root.to_owned());
        model
            .questions
            .insert(root.to_owned(), self.store.list().expect("cards"));
        shell.model = Some(model);
        shell
    }

    fn verdict(&self, id: &str, option: Option<&str>) -> String {
        let (_, verdict) = self.reader.show_with_design(id).expect("linked read");
        let v = verdict.expect("design");
        assert_eq!(v.design_approved, option.is_some());
        assert_eq!(v.approved_option.as_deref(), option);
        assert_eq!(v.proposal.len(), 64);
        v.proposal
    }
}

impl Fixture {
    fn answer(&self, id: &str, response: Response) {
        let mut shell = self.window();
        let mut review = Review::new(shell.question(id).expect("card")).expect("review");
        if matches!(&response,Response::Pick(items) if items.iter().any(|name| name == "Blue")) {
            let dir = self.dir.path();
            image::RgbImage::new(20, 10)
                .save(dir.join("fixture.png"))
                .expect("png");
            crate::pulls::tests::stub(
                dir,
                &format!("exec /bin/cat '{}/fixture.png'", dir.display()),
            );
            for job in review.request() {
                assert!(review.finish(job.run(&dir.join("pull-images"), Some(dir.as_os_str()))));
            }
        }
        shell.inbox.design = Some(review);
        shell.respond(id, response).expect("save");
    }

    // Contract tests can keep this fixture alive and run a reader in linked/.
    fn approved() -> (Self, String, String) {
        let f = Self::new();
        let id = f.propose(None).header.id;
        let proposal = f.verdict(&id, None);
        f.answer(&id, Response::Pick(vec!["Blue".into()]));
        assert_eq!(f.verdict(&id, Some("Blue")), proposal);
        (f, id, proposal)
    }
}

#[test]
fn linked_worktree_tracks_owner_actions_and_replacement() {
    let (f, id, proposal) = Fixture::approved();
    for response in [
        Response::Pick(vec!["Neither".into()]),
        Response::Write("yes".into()),
        Response::Pick(vec!["Blue".into()]),
    ] {
        f.answer(&id, Response::Reopen);
        assert_eq!(f.verdict(&id, None), proposal);
        let expected =
            matches!(&response,Response::Pick(items) if items == &["Blue"]).then_some("Blue");
        f.answer(&id, response);
        assert_eq!(f.verdict(&id, expected), proposal);
    }
    let mut shell = f.window();
    shell.inbox.design = Some(Review::new(shell.question(&id).expect("old")).expect("review"));
    let next = f.propose(Some(id.clone()));
    let new_id = &next.header.id;
    assert_ne!(f.verdict(new_id, None), proposal);
    assert_eq!(f.verdict(&id, None), proposal);
    assert!(shell.respond(&id, Response::Reopen).is_err());
    let mut fresh = f.window();
    assert_eq!(fresh.superseded_by(&id), Some(new_id.as_str()));
    assert!(fresh.respond(&id, Response::Reopen).is_err());
    f.answer(new_id, Response::Pick(vec!["Blue".into()]));
    f.verdict(new_id, Some("Blue"));
    assert_eq!(f.verdict(&id, None), proposal);
}

#[test]
fn stale_completion_cannot_enable_even_the_same_urls() {
    let f = Fixture::new();
    let q = f.propose(None);
    let mut stale = Review::new(&q).expect("review");
    let mut current = Review::new(&q).expect("review");
    assert_eq!(current.request().len(), 4);
    for job in stale.request() {
        assert!(!current.finish((job, Err("old response"))));
    }
    assert!(current.request().is_empty());
    assert!(!current.can_pick(&q, "Blue"));
    let mut broken = q;
    broken.evidence.reverse();
    assert!(Review::new(&broken).is_err());
}

#[test]
fn every_picture_transition_is_declared() {
    let mut pairs = 0_usize;
    for row in TABLE {
        for &from in row.from {
            pairs = pairs.saturating_add(1);
            let allowed = match row.event {
                Event::Request => matches!(from, State::Idle | State::Failed),
                Event::Success | Event::Failure => from == State::Loading,
            };
            assert_eq!(step(from, row.event).is_ok(), allowed);
        }
    }
    assert_eq!(pairs, 12);
}

#[test]
fn model_rejects_an_unloaded_pick() {
    let f = Fixture::new();
    let q = f.propose(None);
    let mut shell = f.window();
    shell.inbox.design = Some(Review::new(&q).expect("review"));
    assert!(
        shell
            .respond(&q.header.id, Response::Pick(vec!["Blue".into()]))
            .is_err()
    );
    f.verdict(&q.header.id, None);
}

#[test]
fn opted_in_project_loads_a_local_design_picture_without_a_code_link() {
    let f = Fixture::new();
    let root = f.dir.path();
    fs::OpenOptions::new()
        .append(true)
        .open(root.join("docket.toml"))
        .expect("config")
        .write_all(b"local_design_pictures = true\n")
        .expect("setting");
    for args in [
        &["add", "docket.toml"][..],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "Keep pictures local",
        ],
        &["remote", "remove", "origin"],
    ] {
        let out = Command::new("git")
            .args(args)
            .current_dir(root)
            .env("HOME", root)
            .output()
            .expect("git");
        assert!(out.status.success(), "{out:?}");
    }
    let picture = "builds/test-1/evidence/blue.png";
    fs::create_dir_all(root.join("builds/test-1/evidence")).expect("evidence");
    image::RgbImage::new(20, 10)
        .save(root.join(picture))
        .expect("png");
    let q = f
        .store
        .create_design(
            Draft {
                ticket: Some("test-1".into()),
                pull: None,
                kind: Kind::Design,
                title: "Review".into(),
                ask: "Compare badge options".into(),
                recommendation: None,
                options: vec!["Blue".into()],
                evidence: vec![picture.into()],
                asked_by: None,
            },
            serde_json::from_str(&format!(
                r#"{{"Blue":{{"badge":{{"after":"{picture}"}}}}}}"#
            ))
            .expect("mapping"),
            None,
        )
        .expect("proposal");

    let mut app = gpui::HeadlessAppContext::new(docket_platform::headless_text_system());
    let shell = app.new(|_| f.window());
    shell.update(&mut app, |s, cx| {
        s.load_design(&q.header.id, false, None, cx);
    });
    app.run_until_parked();
    shell.update(&mut app, |s, _| {
        let review = s.inbox.design.as_ref().expect("design card");
        assert!(review.can_pick(&q, "Blue"), "local picture did not load");
        let viewer = review.viewer("Blue", None).expect("slideshow");
        assert_eq!(viewer.path(), Some(picture));
    });
}

#[test]
fn reopening_a_question_reuses_decoded_images_without_disk_or_gh() {
    let f = Fixture::new();
    let q = f.propose(None);
    let dir = f.dir.path();
    image::RgbImage::new(20, 10)
        .save(dir.join("fixture.png"))
        .expect("png");
    crate::pulls::tests::stub(
        dir,
        &format!("exec /bin/cat '{}/fixture.png'", dir.display()),
    );
    let mut app = gpui::HeadlessAppContext::new(docket_platform::headless_text_system());
    let shell = app.new(|_| {
        let mut shell = f.window();
        shell.journal = Some(crate::journal::Journal(dir.to_owned()));
        shell.pulls.path = Some(dir.into());
        shell
    });
    let open = |app: &mut gpui::HeadlessAppContext| {
        shell.update(app, |s, cx| {
            s.inbox.design = None;
            s.load_design(&q.header.id, false, None, cx);
        });
        app.run_until_parked();
        shell.update(app, |s, _| {
            let review = s.inbox.design.as_ref().expect("review");
            assert!(review.can_pick(&q, "Blue") && review.can_pick(&q, "Red"));
            review
                .pictures
                .iter()
                .map(|p| {
                    Arc::clone(
                        p.result
                            .as_ref()
                            .expect("settled")
                            .as_ref()
                            .expect("loaded"),
                    )
                })
                .collect::<Vec<_>>()
        })
    };
    let first = open(&mut app);
    fs::rename(dir.join("pull-images"), dir.join("offline")).expect("move cache");
    crate::pulls::tests::stub(dir, "exit 1");
    let second = open(&mut app);
    assert!(first.iter().zip(second).all(|(a, b)| Arc::ptr_eq(a, &b)));
    assert!(!dir.join("pull-images").exists());
}

#[test]
fn pictured_options_must_load_before_pick() {
    let f = Fixture::new();
    let q = f.propose(None);
    let mut review = Review::new(&q).expect("review");
    assert!(!review.can_pick(&q, "Blue"));
    assert!(review.can_pick(&q, "Neither"));
    assert!(!review.can_pick(&q, "missing"));
    let dir = f.dir.path();
    image::RgbImage::new(20, 10)
        .save(dir.join("fixture.png"))
        .expect("png");
    crate::pulls::tests::stub(
        dir,
        &format!(
            "case \"$4\" in *404*) exit 1;; esac\nexec /bin/cat '{}/fixture.png'",
            dir.display()
        ),
    );
    let cache = dir.join("pull-images");
    let jobs = review.request();
    assert_eq!(jobs.len(), 4);
    assert!(review.request().is_empty());
    assert_eq!(
        review
            .pictures
            .iter()
            .map(|p| p.change.as_str())
            .collect::<Vec<_>>(),
        ["zoom", "zoom", "badge", "badge"]
    );
    // Settle the failure first and the first Blue picture last.
    std::thread::scope(|scope| {
        let workers: Vec<_> = jobs
            .into_iter()
            .map(|job| scope.spawn(|| job.run(&cache, Some(dir.as_os_str()))))
            .collect();
        for worker in workers.into_iter().rev() {
            assert!(review.finish(worker.join().expect("picture")));
            assert!(!review.can_pick(&q, "Blue"));
            assert!(!review.can_pick(&q, "Red"));
        }
    });
    assert!(!review.can_pick(&q, "Red"));
    assert!(review.viewer("Red", None).is_err());
    let viewer = review.viewer("Blue", None).expect("slideshow");
    assert_eq!(viewer.path(), q.evidence.first().map(String::as_str));
    let mut retry = review.request();
    assert_eq!(retry.len(), 1);
    crate::pulls::tests::stub(
        dir,
        &format!("exec /bin/cat '{}/fixture.png'", dir.display()),
    );
    assert!(
        review.finish(
            retry
                .pop()
                .expect("retry")
                .run(&cache, Some(dir.as_os_str()))
        )
    );
    assert!(review.can_pick(&q, "Blue"));
    assert!(review.can_pick(&q, "Red"));
    assert!(review.viewer("Red", None).is_ok());
    assert!(
        !f.reader
            .show_with_design(&q.header.id)
            .expect("show")
            .1
            .expect("design")
            .design_approved
    );
}
