use super::*;
use crate::settings::{
    Edit, Saved,
    format::{CustomStep, StepPoint},
};

fn put(path: &Path, text: &str) {
    fs::File::create_new(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

struct Scratch {
    dir: tempfile::TempDir,
    data: PathBuf,
    registry: PathBuf,
    main: PathBuf,
    other: PathBuf,
}

impl Scratch {
    fn new(kind: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let main = root.join("main");
        let other = root.join("other");
        let registry = root.join("registry");
        fs::create_dir(&registry).unwrap();
        for (path, prefix) in [(&main, "demo"), (&other, "extra")] {
            fs::create_dir(path).unwrap();
            assert!(
                std::process::Command::new("git")
                    .args(["init", "-q"])
                    .current_dir(path)
                    .status()
                    .unwrap()
                    .success()
            );
            Repository::init(path, prefix).unwrap();
        }
        put(
            &registry.join("projects.toml"),
            &format!(
                "[[repos]]\nkey = 'main'\npath = {main:?}\ntype = {kind}\nprotected_paths = ['schema/', 'release/']\n\
             [[repos]]\nkey = 'other'\npath = {other:?}\n"
            ),
        );
        Self {
            dir,
            data: root.join("data"),
            registry,
            main,
            other,
        }
    }

    fn main(&self) -> Project {
        Project::at(&self.data, &self.registry, &self.main, &[])
    }

    fn other(&self) -> Project {
        Project::at(&self.data, &self.registry, &self.other, &[])
    }

    fn store(&self, key: &str) -> Store {
        Store::at(&self.data, key).unwrap()
    }
}

fn at() -> Timestamp {
    "2026-12-27T12:00:00Z".parse().unwrap()
}

fn change(store: &Store, edit: Edit) {
    store.change(&[edit], at()).unwrap();
    store.preview(at()).unwrap();
    assert!(matches!(
        store.save(None, at()).unwrap(),
        Saved::Written { .. }
    ));
}

#[test]
fn skipping_a_visual_trial_refuses_confirmation() {
    let scratch = Scratch::new("'production'");
    let project = scratch.main();
    let store = scratch.store("main");
    let matches = project.compare(at()).unwrap();
    assert!(matches.can_confirm());
    assert!(!store.follows());
    change(&store, Edit::TryIt(When::Never));
    let differs = project.compare(at()).unwrap();
    assert!(!differs.can_confirm());
    assert_eq!(differs.differences, ["Try it", "Who runs builds"]);
    assert_eq!(differs.after_handler, Handler::Coordinator);
    assert!(project.confirm(&differs, at()).is_err());
    assert!(project.confirm(&matches, at()).is_err());
    assert!(!store.follows_path().exists());
}

#[test]
fn a_saved_install_command_is_a_move_difference() {
    let scratch = Scratch::new("'production'");
    let project = scratch.main();
    let store = scratch.store("main");
    project
        .confirm(&project.compare(at()).unwrap(), at())
        .unwrap();
    assert_eq!(project.handler(at()).unwrap(), Handler::Runner);
    change(
        &store,
        Edit::ReplaceInstall {
            from: None,
            step: CustomStep {
                name: "Install sample".into(),
                command: "./install-sample".into(),
                point: StepPoint::AfterMerge,
                limit_seconds: 60,
            },
        },
    );
    assert_eq!(project.handler(at()).unwrap(), Handler::Coordinator);
    project.return_to_type(at()).unwrap();
    assert_eq!(project.handler(at()).unwrap(), Handler::Runner);
    let shown = project.compare(at()).unwrap();
    assert_eq!(shown.differences, ["Install command", "Who runs builds"]);
    assert_eq!(shown.after_handler, Handler::Coordinator);
    assert!(project.confirm(&shown, at()).is_err());
    assert!(!store.follows());
}

#[test]
fn an_unreadable_type_moves_as_production_with_its_extra_folders() {
    let scratch = Scratch::new("37");
    let project = scratch.main();
    let store = scratch.store("main");
    let shown = project.compare(at()).unwrap();
    assert!(shown.fallback);
    assert_eq!(shown.before_handler, Handler::Coordinator);
    assert_eq!(shown.after_handler, Handler::Coordinator);
    assert_eq!(shown.before_paths, ["schema/", "release/"]);
    assert_eq!(shown.after_paths, shown.before_paths);
    assert!(shown.can_confirm());
    project.confirm(&shown, at()).unwrap();
    assert_eq!(
        fs::read_to_string(store.follows_path()).unwrap(),
        "follows\n"
    );
    let (doc, _) = store.effective_source(at()).unwrap();
    assert_eq!(doc.template, Template::Production);
    assert_eq!(
        doc.protected_paths,
        Some(vec!["schema/".into(), "release/".into()])
    );
    assert!(!scratch.store("other").follows());
}

#[test]
fn shared_edits_sync_without_moving_or_returning_the_other_machine() {
    use crate::settings::SyncStatus;
    use std::process::Command;

    let a = Scratch::new("'production'");
    let b = Scratch::new("'production'");
    let remote = a.dir.path().join("private.git");
    assert!(
        Command::new("git")
            .args(["init", "--bare", "-q"])
            .arg(&remote)
            .status()
            .unwrap()
            .success()
    );
    let a_project = a.main();
    let b_project = b.main();
    let a_store = a_project.store("main").unwrap();
    let b_store = b_project.store("main").unwrap();
    a_store
        .configure_sync(remote.to_str().unwrap(), "studio")
        .unwrap();
    b_store
        .configure_sync(remote.to_str().unwrap(), "laptop")
        .unwrap();

    a_project
        .confirm(&a_project.compare(at()).unwrap(), at())
        .unwrap();
    assert_eq!(a_store.sync(at()), SyncStatus::Synced);
    assert_eq!(b_store.sync(at()), SyncStatus::Synced);
    assert!(!b_store.follows());
    assert_eq!(
        b_store.effective_source(at()).unwrap().0.protected_paths,
        None
    );
    b_project
        .confirm(&b_project.compare(at()).unwrap(), at())
        .unwrap();

    change(&a_store, Edit::Review(When::Never));
    assert_eq!(b_store.sync(at()), SyncStatus::Synced);
    assert!(b_store.follows());
    assert_eq!(
        b_store.effective(at()).unwrap().values().review,
        When::Never
    );
    assert_eq!(
        b_store.effective_source(at()).unwrap().0.protected_paths,
        Some(vec!["schema/".into(), "release/".into()])
    );

    a_project.return_to_type(at()).unwrap();
    change(&b_store, Edit::TryIt(When::Never));
    assert_eq!(a_store.sync(at()), SyncStatus::Synced);
    assert!(!a_store.follows());
    assert!(b_store.follows());
    let comparison = a_project.compare(at()).unwrap();
    assert!(comparison.differences.contains(&"Try it"));
    assert!(comparison.differences.contains(&"Review"));
    assert!(!comparison.can_confirm());

    change(&b_store, Edit::Template(Template::Personal));
    assert_eq!(a_store.sync(at()), SyncStatus::Synced);
    assert_eq!(
        a_store.effective_source(at()).unwrap().0.template,
        Template::Personal
    );
    assert_eq!(
        a_project.overview().unwrap(),
        Overview::UsesType {
            template: Template::Production,
            fallback: false
        },
    );
    let shown = a_project.compare(at()).unwrap();
    assert!(shown.differences.contains(&"Template"));
    assert!(!shown.can_confirm());
}

#[test]
fn return_is_available_until_the_last_move() {
    let scratch = Scratch::new("'production'");
    let main = scratch.main();
    let other = scratch.other();
    let confirm = |project: &Project| {
        project
            .confirm(&project.compare(at()).unwrap(), at())
            .unwrap();
    };
    confirm(&main);
    assert_eq!(
        main.overview().unwrap(),
        Overview::MayReturn { remaining: 1 }
    );
    main.return_to_type(at()).unwrap();
    assert!(!scratch.store("main").follows());
    confirm(&main);
    confirm(&other);
    assert_eq!(main.overview().unwrap(), Overview::Finished);
    assert_eq!(other.overview().unwrap(), Overview::Finished);
    assert!(main.return_to_type(at()).is_err());
    assert!(other.return_to_type(at()).is_err());
    let new = scratch.store("new");
    assert!(new.follows());
    assert_eq!(
        new.effective_source(at()).unwrap().0.template,
        Template::Production
    );
}

#[test]
fn every_move_and_return_is_in_settings_history() {
    let scratch = Scratch::new("'production'");
    let project = scratch.main();
    let store = scratch.store("main");
    project
        .confirm(&project.compare(at()).unwrap(), at())
        .unwrap();
    project.return_to_type(at()).unwrap();
    project
        .confirm(&project.compare(at()).unwrap(), at())
        .unwrap();
    let reasons = store
        .history()
        .unwrap()
        .into_iter()
        .map(|row| row.why.unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        reasons,
        [
            "Moved from project type",
            "Returned to project type",
            "Moved from project type"
        ]
    );
}

#[test]
fn an_offline_registered_project_does_not_end_the_return_window() {
    let scratch = Scratch::new("'production'");
    fs::rename(&scratch.other, scratch.other.with_extension("offline")).unwrap();
    let project = scratch.main();
    project
        .confirm(&project.compare(at()).unwrap(), at())
        .unwrap();
    assert_eq!(
        project.overview().unwrap(),
        Overview::MayReturn { remaining: 1 }
    );
    assert!(!scratch.store("other").follows());
}

#[test]
fn a_failed_marker_write_keeps_the_type_selected() {
    let scratch = Scratch::new("'production'");
    let project = scratch.main();
    let store = scratch.store("main");
    let shown = project.compare(at()).unwrap();
    fs::create_dir_all(store.follows_path()).unwrap();
    assert!(project.confirm(&shown, at()).is_err());
    assert!(matches!(
        project.overview().unwrap(),
        Overview::UsesType { .. }
    ));
    assert!(!store.follows());
    assert_eq!(store.history().unwrap(), []);
}

#[test]
fn restoring_a_version_from_before_the_move_keeps_the_imported_folders() {
    let scratch = Scratch::new("'production'");
    let store = scratch.store("main");
    change(&store, Edit::Go(crate::rules::GoScope::EveryTicket));
    change(&store, Edit::Go(crate::rules::GoScope::Epics));
    let project = scratch.main();
    project
        .confirm(&project.compare(at()).unwrap(), at())
        .unwrap();
    store.restore(1, at()).unwrap();
    store.save(None, at()).unwrap();
    let (doc, _) = store.effective_source(at()).unwrap();
    assert_eq!(
        doc.protected_paths,
        Some(vec!["schema/".into(), "release/".into()])
    );
    assert_eq!(doc.values().unwrap().go, crate::rules::GoScope::EveryTicket);
}

#[test]
fn a_build_already_underway_gets_the_type_rules_not_its_standby_settings_copy() {
    let scratch = Scratch::new("'production'");
    let main = scratch.main();
    let store = scratch.store("main");
    let id = "demo-1";
    put(
        &scratch.main.join("tickets/demo-1.md"),
        "---\nid: demo-1\ntitle: Build underway\nstatus: in_progress\ntype: bug\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-27\nclosed: null\nclose_reason: null\n---\n",
    );
    let build = scratch.main.join("builds").join(id);
    fs::create_dir_all(&build).unwrap();
    put(&build.join("loop.md"), "# Build loop\n");
    change(&store, Edit::Approve(When::Never));
    store.rule_copy(id, at()).unwrap();
    assert_eq!(
        store.existing_copy(id).unwrap().unwrap().values.approve,
        When::Never
    );
    change(&store, Edit::Approve(When::Always));
    main.confirm(&main.compare(at()).unwrap(), at()).unwrap();
    let copy = store.existing_copy(id).unwrap().unwrap();
    assert_eq!(copy.source, "before_move");
    assert_eq!(copy.values.approve, When::Always);
    assert!(copy.install_step.is_none());
    assert!(store.copy_path(id).is_file());
    assert!(store.existing_copy("demo-2").unwrap().is_none());
}
