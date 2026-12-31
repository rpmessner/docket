//! Jev scores Ready cards: opt-in, one request per body before start, overrides,
//! failures. Every test uses the fake scorer; nothing reaches the network.
#[cfg(test)]
mod tests {
    use docket_core::{
        Repository,
        column::{Actor, Change, Column, Event, Run},
        jev::{self, Answer, Fake, JevScore, Model, Override, Settings},
        slots::Size,
    };
    use std::{fs, io::Write, path::Path};

    const BASE: &str = include_str!("fixtures/complete.ticket");

    fn git(dir: &Path) {
        let mut git = std::process::Command::new("git");
        for (key, _) in std::env::vars_os() {
            if key.as_encoded_bytes().starts_with(b"GIT_") {
                git.env_remove(key);
            }
        }
        assert!(
            git.args(["init", "-q"])
                .current_dir(dir)
                .status()
                .expect("git")
                .success()
        );
    }

    /// A repository with prefix `test` and open tickets `ids`, none approved yet.
    fn repo(ids: &[&str]) -> tempfile::TempDir {
        docket_core::herdr::isolate_client(None).expect("no live Herdr");
        let dir = tempfile::tempdir().expect("temp");
        git(dir.path());
        put(&dir.path().join("docket.toml"), "prefix = \"test\"\n");
        let folder = dir.path().join("tickets");
        fs::create_dir(&folder).expect("mkdir");
        for id in ids {
            write(dir.path(), id, BASE);
        }
        dir
    }

    fn put(path: &Path, text: &str) {
        fs::File::create(path)
            .expect("create")
            .write_all(text.as_bytes())
            .expect("write");
    }

    fn write(root: &Path, id: &str, text: &str) {
        put(
            &root.join("tickets").join(format!("{id}.md")),
            &text.replace("id: test-1", &format!("id: {id}")),
        );
    }

    fn change(root: &Path, id: &str, actor: Actor, cause: Event, run: Run) {
        let repo = Repository::load(root).expect("load");
        let card = repo.get(id).expect("ticket");
        Repository::move_column(
            root,
            id,
            card.column_move(),
            Change {
                actor,
                cause,
                run,
                public_reason: (cause == Event::CloseWithoutDelivery).then_some("done"),
                at: jiff::Timestamp::now(),
            },
        )
        .expect("move card");
    }

    fn schedule(root: &Path, id: &str) {
        change(root, id, Actor::Owner, Event::Schedule, Run::Idle);
    }

    fn opted_in() -> Settings {
        Settings::parse("[jev]\nprojects = [\"test\"]\n")
            .expect("settings")
            .with_key("dummy-test-key")
    }

    fn answer(size: Size, confidence: f64) -> Answer {
        Answer {
            jev_model: jev::MODEL.to_owned(),
            model_pick: Model::Opus,
            model_confidence: 0.9,
            size_pick: size,
            size_confidence: confidence,
        }
    }

    fn scores(root: &Path) -> std::collections::BTreeMap<String, JevScore> {
        jev::load(root).expect("scores")
    }

    #[test]
    fn a_project_not_opted_in_sends_nothing_and_ranks_medium() {
        let dir = repo(&["test-1"]);
        schedule(dir.path(), "test-1");
        let mut fake = Fake::answering(answer(Size::Small, 0.9));
        let others = Settings::parse("[jev]\nprojects = [\"docket\"]\n")
            .expect("settings")
            .with_key("dummy-test-key");
        for settings in [Settings::default().with_key("dummy-test-key"), others] {
            jev::refresh(dir.path(), &settings, &mut fake).expect("refresh");
        }
        assert_eq!(fake.calls(), 0);
        assert!(scores(dir.path()).is_empty());
        assert_eq!(jev::size(scores(dir.path()).get("test-1")), Size::Medium);
    }

    #[test]
    fn no_key_sends_nothing() {
        let dir = repo(&["test-1"]);
        schedule(dir.path(), "test-1");
        let mut fake = Fake::answering(answer(Size::Small, 0.9));
        let settings = Settings::parse("[jev]\nprojects = [\"test\"]\n").expect("settings");
        jev::refresh(dir.path(), &settings, &mut fake).expect("refresh");
        assert_eq!(fake.calls(), 0);
        assert!(scores(dir.path()).is_empty());
    }

    #[test]
    fn a_key_file_that_is_missing_or_empty_is_no_key() {
        let dir = tempfile::tempdir().expect("temp");
        let empty = dir.path().join("empty");
        put(&empty, "\n");
        for path in [dir.path().join("missing"), empty] {
            let text = format!(
                "[jev]\nprojects = [\"test\"]\nkey_file = \"{}\"\n",
                path.display()
            );
            assert!(!Settings::parse(&text).expect("settings").has_key());
        }
        let key = dir.path().join("key");
        put(&key, "dummy-test-key\n");
        let text = format!(
            "[jev]\nprojects = [\"test\"]\nkey_file = \"{}\"\n",
            key.display()
        );
        let settings = Settings::parse(&text).expect("settings");
        assert!(settings.has_key());
        assert!(!format!("{settings:?}").contains("dummy-test-key"));
    }

    #[test]
    fn key_sources_are_exclusive_and_the_reference_must_be_op() {
        let both = "[jev]\nprojects = [\"test\"]\nkey_ref = \"op://V/I/f\"\nkey_file = \"/x\"\n";
        assert!(Settings::parse(both).is_err());
        let not_op = "[jev]\nprojects = [\"test\"]\nkey_ref = \"dummy-test-key\"\n";
        assert!(Settings::parse(not_op).is_err());
    }

    #[test]
    fn a_key_reference_without_the_opt_in_reads_nothing() {
        let settings = Settings::parse("[jev]\nkey_ref = \"op://V/I/f\"\n").expect("settings");
        assert!(!settings.has_key());
    }

    #[test]
    fn scores_ready_once_and_rescores_body_edits_only_before_start() {
        let dir = repo(&["test-1", "test-2"]);
        let mut fake = Fake::answering(answer(Size::Small, 0.9));
        let settings = opted_in();
        jev::refresh(dir.path(), &settings, &mut fake).expect("refresh");
        assert_eq!(fake.calls(), 0, "nothing is Ready yet");

        schedule(dir.path(), "test-1");
        jev::refresh(dir.path(), &settings, &mut fake).expect("refresh");
        assert_eq!(fake.calls(), 1);
        jev::refresh(dir.path(), &settings, &mut fake).expect("refresh");
        assert_eq!(fake.calls(), 1, "an unchanged body is not scored again");
        let first = scores(dir.path())["test-1"].clone();

        write(
            dir.path(),
            "test-1",
            &BASE.replace("Hello.", "Hello again."),
        );
        jev::refresh(dir.path(), &settings, &mut fake).expect("refresh");
        jev::refresh(dir.path(), &settings, &mut fake).expect("refresh");
        assert_eq!(fake.calls(), 2, "a body edit rescores once");
        let second = scores(dir.path())["test-1"].clone();
        assert_ne!(
            first.score.expect("first").body_hash,
            second.score.expect("second").body_hash
        );

        change(
            dir.path(),
            "test-1",
            Actor::Coordinator,
            Event::PickUp,
            Run::Running,
        );
        let started = BASE.replace("Hello.", "Hello, started.");
        write(dir.path(), "test-1", &started);
        jev::refresh(dir.path(), &settings, &mut fake).expect("refresh");
        assert_eq!(fake.calls(), 2, "after start, no request");
    }

    #[test]
    fn each_record_names_the_pinned_model_and_low_confidence_ranks_medium() {
        let dir = repo(&["test-1", "test-2"]);
        schedule(dir.path(), "test-1");
        jev::refresh(
            dir.path(),
            &opted_in(),
            &mut Fake::answering(answer(Size::Large, 0.9)),
        )
        .expect("refresh");
        schedule(dir.path(), "test-2");
        jev::refresh(
            dir.path(),
            &opted_in(),
            &mut Fake::answering(answer(Size::Small, 0.5)),
        )
        .expect("refresh");
        let all = scores(dir.path());
        for id in ["test-1", "test-2"] {
            let score = all[id].score.as_ref().expect("score");
            assert_eq!(score.jev_model, "jev-1.16.0");
            assert_eq!(score.model_pick, Model::Opus);
        }
        assert_eq!(jev::size(all.get("test-1")), Size::Large);
        assert_eq!(
            all["test-2"].score.as_ref().expect("score").size_pick,
            Size::Small
        );
        assert_eq!(
            jev::size(all.get("test-2")),
            Size::Medium,
            "0.5 is below 0.55"
        );
        assert_eq!(all["test-1"].model(), Some(Model::Opus));
    }

    #[test]
    fn an_override_with_a_reason_wins_and_survives_a_rescore() {
        let dir = repo(&["test-1"]);
        schedule(dir.path(), "test-1");
        let mut fake = Fake::answering(answer(Size::Large, 0.95));
        jev::refresh(dir.path(), &opted_in(), &mut fake).expect("refresh");
        let set = Override::new(
            Some(Size::Small),
            Some(Model::Sonnet),
            "Only the docs change",
            "t2j6",
        )
        .expect("override");
        let record = jev::set_override(dir.path(), "test-1", Some(set)).expect("override");
        assert_eq!(record.size(), Size::Small);
        assert_eq!(record.model(), Some(Model::Sonnet));
        assert_eq!(record.score.as_ref().expect("kept").size_pick, Size::Large);

        write(
            dir.path(),
            "test-1",
            &BASE.replace("Hello.", "Hello again."),
        );
        jev::refresh(dir.path(), &opted_in(), &mut fake).expect("refresh");
        assert_eq!(fake.calls(), 2);
        let after = &scores(dir.path())["test-1"];
        assert_eq!(after.size(), Size::Small);
        let kept = after.r#override.as_ref().expect("override kept");
        assert_eq!(kept.reason, "Only the docs change");
        assert_eq!(kept.by, "t2j6");

        let cleared = jev::set_override(dir.path(), "test-1", None).expect("clear");
        assert_eq!(cleared.size(), Size::Large);
    }

    #[test]
    fn an_override_needs_a_reason_and_a_value() {
        assert!(Override::new(Some(Size::Small), None, " ", "t1").is_err());
        assert!(Override::new(None, None, "why", "t1").is_err());
    }

    #[test]
    fn an_override_works_without_jev() {
        let dir = repo(&["test-1"]);
        let set = Override::new(Some(Size::Large), None, "Touches every crate", "t2j6")
            .expect("override");
        let record = jev::set_override(dir.path(), "test-1", Some(set)).expect("override");
        assert!(record.score.is_none());
        assert_eq!(jev::size(scores(dir.path()).get("test-1")), Size::Large);
        jev::set_override(dir.path(), "test-1", None).expect("clear");
        assert!(scores(dir.path()).is_empty(), "nothing left to keep");
        assert!(
            jev::set_override(dir.path(), "test-9", None).is_err(),
            "unknown ticket"
        );
    }

    #[test]
    fn jev_down_leaves_the_card_ready_and_ranks_medium() {
        let dir = repo(&["test-1", "test-2"]);
        schedule(dir.path(), "test-1");
        schedule(dir.path(), "test-2");
        let mut fake = Fake::failing();
        jev::refresh(dir.path(), &opted_in(), &mut fake).expect("refresh");
        assert_eq!(fake.calls(), 1, "the first failure ends the pass");
        assert!(scores(dir.path()).is_empty());
        let repo = Repository::load(dir.path()).expect("load");
        assert_eq!(repo.get("test-1").expect("ticket").column(), Column::Ready);
        assert_eq!(jev::size(scores(dir.path()).get("test-1")), Size::Medium);
    }

    #[cfg(unix)]
    #[test]
    fn records_outlive_the_ready_card_at_close() {
        let dir = repo(&["test-1"]);
        let alias = tempfile::tempdir().expect("alias folder");
        let root = alias.path().join("checkout");
        // Git reports the physical path, as with macOS's /var -> /private/var.
        std::os::unix::fs::symlink(dir.path(), &root).expect("checkout alias");
        schedule(&root, "test-1");
        jev::refresh(
            &root,
            &opted_in(),
            &mut Fake::answering(answer(Size::Large, 0.9)),
        )
        .expect("refresh");
        change(
            &root,
            "test-1",
            Actor::Owner,
            Event::CloseWithoutDelivery,
            Run::Idle,
        );
        let repo = Repository::load(&root).unwrap();
        assert_eq!(repo.get("test-1").unwrap().column(), Column::Done);
        assert_eq!(jev::size(scores(&root).get("test-1")), Size::Large);
    }

    #[test]
    fn grouping_tickets_are_not_scored_but_ready_children_are() {
        let dir = repo(&["test-1", "test-2"]);
        write(
            dir.path(),
            "test-1",
            &BASE.replace("type: task", "type: epic"),
        );
        write(
            dir.path(),
            "test-2",
            &BASE.replace("parent: null", "parent: test-1"),
        );
        schedule(dir.path(), "test-2");
        let mut fake = Fake::answering(answer(Size::Small, 0.9));
        jev::refresh(dir.path(), &opted_in(), &mut fake).expect("refresh");
        assert_eq!(fake.calls(), 1);
        assert_eq!(scores(dir.path()).keys().collect::<Vec<_>>(), ["test-2"]);
    }
}
