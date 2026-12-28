use super::{
    Copied, Direction, Document, Edit, Effective, Error, Phase, Reading, Saved, Store, flow,
    format::{CustomStep, FORMAT, StepPoint, Unusable, Values},
    preview,
};
use crate::rules::{DesignPick, GoScope, Risk, Settings, Template, When};
use jiff::Timestamp;
use std::{fs, path::Path};

/// `fs::write` is not allowed; tests write corrupt and copied files this way.
fn put(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> std::io::Result<()> {
    use std::io::Write as _;
    fs::File::create(path)?.write_all(bytes.as_ref())
}

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn noon() -> Timestamp {
    at("2026-12-25T12:00:00Z")
}

fn edit(text: &str) -> Edit {
    Edit::parse(text).unwrap()
}

fn store(data: &Path) -> Store {
    Store::at(data, "scratch").unwrap()
}

/// Edit, preview and save in one go.
fn save(store: &Store, edits: &[&str], why: Option<&str>, now: Timestamp) -> u32 {
    let edits: Vec<_> = edits.iter().map(|e| edit(e)).collect();
    store.change(&edits, now).unwrap();
    store.preview(now).unwrap();
    match store.save(why, now).unwrap() {
        Saved::Written { version } => version,
        Saved::Changed(_) => panic!("expected a save"),
    }
}

fn document(edits: &[&str]) -> Document {
    let mut document = Document::starting("scratch", Template::Production);
    for text in edits {
        edit(text).apply(&mut document).unwrap();
    }
    document
}

// --- the preview's stricter/looser split ---

#[test]
fn preview_splits_by_direction() {
    // (edits applied to the Production template, setting, expected direction)
    let table: &[(&[&str], &str, Direction)] = &[
        (&["approve=risky"], "approve", Direction::Looser),
        (&["approve=never"], "approve", Direction::Looser),
        (&["try_it=risky"], "try_it", Direction::Looser),
        (&["install=never"], "install", Direction::Looser),
        (&["design=never"], "design", Direction::Looser),
        (&["review=risky"], "review", Direction::Looser),
        (&["go=bugs_and_chores"], "go", Direction::Looser),
        (&["go=every_ticket"], "go", Direction::Stricter),
        (&["design_pick=agent"], "design_pick", Direction::Looser),
        (
            &["visual_skips_review=true"],
            "visual_skips_review",
            Direction::Looser,
        ),
        (&["checklist=visual"], "checklist", Direction::Looser),
        (
            &["checklist=visual,hard_to_undo,named_folders,new_dependency,size"],
            "checklist",
            Direction::Stricter,
        ),
    ];
    for (edits, setting, direction) in table {
        let shown = preview(&document(&[]), &document(edits)).unwrap();
        let all: Vec<_> = shown.stricter.iter().chain(&shown.looser).collect();
        assert!(!all.is_empty(), "{edits:?}");
        for line in &all {
            assert_eq!(&line.setting, setting, "{edits:?}");
        }
        assert!(
            all.iter().all(|l| l.direction == *direction),
            "{edits:?}: {all:?}"
        );
        let side = if *direction == Direction::Stricter {
            &shown.stricter
        } else {
            &shown.looser
        };
        assert_eq!(side.len(), all.len(), "{edits:?}");
    }
}

#[test]
fn the_size_limit_matters_only_while_size_is_ticked() {
    let ticked = "checklist=visual,hard_to_undo,named_folders,new_dependency,size";
    let none = preview(&document(&[]), &document(&["size_over=200"])).unwrap();
    assert!(
        none.is_empty(),
        "size is not ticked, so the limit changes nothing"
    );
    let base = document(&[ticked]);
    let lower = preview(
        &document(&[ticked, "size_over=500"]),
        &document(&[ticked, "size_over=200"]),
    )
    .unwrap();
    assert_eq!((lower.stricter.len(), lower.looser.len()), (1, 0));
    let higher = preview(
        &document(&[ticked, "size_over=200"]),
        &document(&[ticked, "size_over=500"]),
    )
    .unwrap();
    assert_eq!((higher.stricter.len(), higher.looser.len()), (0, 1));
    let removed = preview(&document(&[ticked, "size_over=200"]), &base).unwrap();
    assert_eq!((removed.stricter.len(), removed.looser.len()), (0, 1));
}

#[test]
fn going_back_is_the_opposite_direction() {
    let loose = document(&["approve=never", "go=bugs_and_chores"]);
    let shown = preview(&loose, &document(&[])).unwrap();
    assert_eq!(shown.looser.len(), 0);
    let settings: Vec<_> = shown.stricter.iter().map(|l| l.setting.as_str()).collect();
    assert_eq!(settings, ["go", "approve"]);
}

#[test]
fn a_mixed_checklist_change_names_each_side() {
    // Dropping visual loosens; adding size tightens. Both lines show, each in its own column.
    let after = document(&["checklist=hard_to_undo,named_folders,new_dependency,size"]);
    let shown = preview(&document(&[]), &after).unwrap();
    assert_eq!(shown.looser.len(), 1);
    assert_eq!(shown.looser[0].before, "visual");
    assert_eq!(shown.stricter.len(), 1);
    assert_eq!(shown.stricter[0].after, "size");
}

fn step(command: &str, point: StepPoint, limit: u32) -> CustomStep {
    CustomStep {
        name: "install".into(),
        point,
        command: command.into(),
        limit_seconds: limit,
    }
}

#[test]
fn a_custom_step_changed_without_an_obvious_direction_counts_as_looser() {
    let with = |s: CustomStep| {
        let mut d = document(&[]);
        d.custom_steps.push(s);
        d
    };
    let base = with(step("make", StepPoint::AfterMerge, 60));
    for changed in [
        step("make all", StepPoint::AfterMerge, 60),
        step("make", StepPoint::AfterMerge, 600),
        step("make", StepPoint::AfterMerge, 10),
        step("make", StepPoint::BeforePullRequest, 60),
    ] {
        let shown = preview(&base, &with(changed.clone())).unwrap();
        assert!(shown.stricter.is_empty(), "{changed:?}");
        assert_eq!(shown.looser.len(), 1, "{changed:?}");
    }
    // Adding a step is stricter, removing one looser.
    let added = preview(&document(&[]), &base).unwrap();
    assert_eq!((added.stricter.len(), added.looser.len()), (1, 0));
    let removed = preview(&base, &document(&[])).unwrap();
    assert_eq!((removed.stricter.len(), removed.looser.len()), (0, 1));
}

#[test]
fn a_template_switch_is_judged_on_what_it_changes() {
    let mut proto = document(&[]);
    edit("template=prototyping").apply(&mut proto).unwrap();
    let shown = preview(&document(&[]), &proto).unwrap();
    let settings: Vec<_> = shown.looser.iter().map(|l| l.setting.as_str()).collect();
    assert_eq!(settings, ["review", "approve"]);
    assert_eq!(shown.stricter.len(), 0);
}

#[test]
fn a_saved_install_replacement_uses_the_install_policy_and_is_not_a_generic_step() {
    let data = tempfile::tempdir().unwrap();
    let store = store(data.path());
    let point = StepPoint::AfterMerge;
    let install = step("./scripts/install", point, 300);
    let extra = step("./scripts/smoke", point, 30);
    assert_eq!(
        store
            .change(
                &[
                    Edit::ReplaceInstall {
                        from: None,
                        step: install.clone()
                    },
                    Edit::CustomSteps {
                        point,
                        from: vec![],
                        to: vec![extra.clone()]
                    },
                    Edit::Install(When::Risky),
                ],
                noon()
            )
            .unwrap(),
        Phase::Unsaved
    );
    assert_eq!(
        store.unsaved().unwrap().install_step.as_ref(),
        Some(&install)
    );
    let Copied::Saved(before) = store.rule_copy("scratch-1", noon()).unwrap() else {
        panic!("expected a rule copy")
    };
    assert_eq!(before.install_step, None);
    let shown = store.preview(noon()).unwrap();
    assert!(
        shown
            .preview
            .stricter
            .iter()
            .any(|line| line.setting == "install_step")
    );
    assert!(matches!(
        store.save(None, noon()),
        Ok(Saved::Written { version: 1 })
    ));
    let Copied::Saved(after) = store.rule_copy("scratch-2", noon()).unwrap() else {
        panic!("expected a rule copy")
    };
    assert_eq!(after.values.install, When::Risky);
    assert_eq!(after.install_step, Some(install));
    assert_eq!(after.custom_steps, [extra]);
    let wire = serde_json::to_string(&after).unwrap();
    assert_eq!(wire.matches("./scripts/install").count(), 1);
    assert!(wire.contains("\"install_step\":{"));
}

#[test]
fn a_custom_step_is_previewed_before_it_is_saved() {
    let data = tempfile::tempdir().unwrap();
    let store = store(data.path());
    let point = StepPoint::BeforePullRequest;
    let build = step("./scripts/build-samples", point, 300);
    assert_eq!(
        store
            .change(
                &[Edit::CustomSteps {
                    point,
                    from: vec![],
                    to: vec![build.clone()]
                }],
                noon()
            )
            .unwrap(),
        Phase::Unsaved,
    );
    assert_eq!(
        store.unsaved().unwrap().custom_steps.as_slice(),
        std::slice::from_ref(&build)
    );
    let Reading::Readable { document, .. } = store.read(noon()) else {
        panic!("expected readable settings");
    };
    assert_eq!(document.custom_steps.len(), 0);
    let shown = store.preview(noon()).unwrap();
    assert_eq!(shown.preview.stricter.len(), 1);
    assert!(
        shown.preview.stricter[0]
            .after
            .contains("./scripts/build-samples")
    );
    assert!(matches!(
        store.save(None, noon()),
        Ok(Saved::Written { version: 1 })
    ));
    let Reading::Readable { document, .. } = store.read(noon()) else {
        panic!("expected readable settings");
    };
    assert_eq!(document.custom_steps, [build]);
}

#[test]
fn a_step_edit_checks_its_own_point_without_touching_the_other_point() {
    let data = tempfile::tempdir().unwrap();
    let store = store(data.path());
    let before = StepPoint::BeforePullRequest;
    let after = StepPoint::AfterMerge;
    let build = step("make samples", before, 300);
    let install = step("make demo", after, 60);
    for (point, step) in [(before, build.clone()), (after, install.clone())] {
        store
            .change(
                &[Edit::CustomSteps {
                    point,
                    from: vec![],
                    to: vec![step],
                }],
                noon(),
            )
            .unwrap();
    }
    assert!(matches!(
        store.change(
            &[Edit::CustomSteps {
                point: before,
                from: vec![],
                to: vec![]
            }],
            noon()
        ),
        Err(Error::Invalid(_))
    ));
    assert_eq!(
        store.unsaved().unwrap().custom_steps,
        [build.clone(), install.clone()]
    );
    store
        .change(
            &[Edit::CustomSteps {
                point: before,
                from: vec![build],
                to: vec![],
            }],
            noon(),
        )
        .unwrap();
    assert_eq!(store.unsaved().unwrap().custom_steps, [install]);
}

#[test]
fn removing_the_only_new_step_clears_the_unneeded_draft() {
    let data = tempfile::tempdir().unwrap();
    let store = store(data.path());
    let point = StepPoint::BeforePullRequest;
    let build = step("make samples", point, 300);
    store
        .change(
            &[Edit::CustomSteps {
                point,
                from: vec![],
                to: vec![build.clone()],
            }],
            noon(),
        )
        .unwrap();
    assert_eq!(
        store
            .change(
                &[Edit::CustomSteps {
                    point,
                    from: vec![build],
                    to: vec![]
                }],
                noon()
            )
            .unwrap(),
        Phase::Viewing
    );
    assert!(store.unsaved().is_none());
}

#[test]
fn the_preview_counts_editing_a_step_name_as_a_change_to_that_step() {
    let mut before = document(&[]);
    before
        .custom_steps
        .push(step("make samples", StepPoint::BeforePullRequest, 300));
    let mut after = before.clone();
    after.custom_steps[0].name = "Build changed samples".into();
    let shown = preview(&before, &after).unwrap();
    assert_eq!(shown.stricter.len(), 0);
    assert_eq!(shown.looser.len(), 1);
    assert!(shown.looser[0].after.contains("Build changed samples"));
}

#[test]
fn the_preview_counts_an_added_step_even_if_another_step_has_the_same_name() {
    let point = StepPoint::BeforePullRequest;
    let build = step("make samples", point, 300);
    let mut before = document(&[]);
    before.custom_steps.push(build.clone());
    let mut after = before.clone();
    after.custom_steps.push(build);
    let shown = preview(&before, &after).unwrap();
    assert_eq!(shown.stricter.len(), 1);
    assert_eq!(shown.looser.len(), 0);
}

// --- the stored format ---

#[test]
fn a_document_keeps_only_what_differs_from_its_template() {
    let mut d = document(&["approve=risky"]);
    assert_eq!(d.changed_count(), 1);
    edit("approve=always").apply(&mut d).unwrap();
    assert_eq!(
        d.changed_count(),
        0,
        "equal to the template is not a change"
    );
    edit("approve=never").apply(&mut d).unwrap();
    edit("approve=template").apply(&mut d).unwrap();
    assert_eq!(d.changed_count(), 0);
    let text = serde_json::to_string(&d).unwrap();
    assert!(text.contains(&format!("\"format\":{FORMAT}")), "{text}");
    assert!(text.contains("\"template_version\":1"), "{text}");
    assert!(text.contains("\"changed\":{}"), "{text}");
}

#[test]
fn a_document_expresses_everything_rules_settings_holds() {
    for template in [
        Template::Production,
        Template::Personal,
        Template::Prototyping,
    ] {
        let settings = Settings::template(template);
        let mut d = Document::starting("scratch", template);
        assert_eq!(d.values().unwrap().settings(), settings);
        // Every field changed, then read back through the stored bytes.
        for text in [
            "go=every_ticket",
            "design_pick=agent",
            "design=risky",
            "review=risky",
            "visual_skips_review=true",
            "try_it=never",
            "approve=risky",
            "install=never",
            "checklist=visual,size",
            "size_over=300",
        ] {
            edit(text).apply(&mut d).unwrap();
        }
        d.custom_steps
            .push(step("make install", StepPoint::AfterMerge, 120));
        let again = Document::parse(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert_eq!(again, d);
        let now = again.values().unwrap().settings();
        assert_eq!(now.go, GoScope::EveryTicket);
        assert_eq!(now.design_pick, DesignPick::Agent);
        assert_eq!(
            (now.design, now.review, now.try_it, now.approve),
            (When::Risky, When::Risky, When::Never, When::Risky)
        );
        assert_eq!(now.install, When::Never);
        assert!(now.visual_skips_review);
        assert!(now.checklist.ticked.has(Risk::Visual) && now.checklist.ticked.has(Risk::Size));
        assert!(!now.checklist.ticked.has(Risk::HardToUndo));
        assert_eq!(now.checklist.size_over, Some(300));
        assert_eq!(Values::of(&now).settings(), now);
    }
}

#[test]
fn a_docket_update_alone_changes_no_project() {
    // The frozen template tables of version 1. A document that recorded version 1 keeps
    // resolving to these, whatever newer tables docket ships.
    let frozen = [
        ("production", When::Always, When::Always),
        ("personal", When::Always, When::Never),
        ("prototyping", When::Never, When::Never),
    ];
    for (template, review, approve) in frozen {
        let bytes = format!(
            r#"{{"format":1,"project":"scratch","template":"{template}","template_version":1,"changed":{{}}}}"#
        );
        let s = Document::parse(bytes.as_bytes())
            .unwrap()
            .values()
            .unwrap()
            .settings();
        assert_eq!((s.review, s.approve), (review, approve), "{template:?}");
        assert_eq!(s.install, When::Always, "{template:?}");
        assert_eq!(
            (s.go, s.design, s.try_it, s.design_pick),
            (
                GoScope::Epics,
                When::Always,
                When::Always,
                DesignPick::Owner
            )
        );
    }
    // A table this docket does not know is unreadable, never replaced by the newest one.
    let mut future = Document::starting("scratch", Template::Production);
    future.template_version = 999;
    assert_eq!(
        future.values().unwrap_err(),
        Unusable::TemplateVersion(Template::Production, 999)
    );
}

#[test]
fn reading_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["approve=risky"], None, noon());
    let before = tree(dir.path());
    for _ in 0..2 {
        assert!(matches!(
            store.read(noon()),
            Reading::Readable { version: 1, .. }
        ));
        store.history().unwrap();
        assert_eq!(store.phase(noon()), Phase::Viewing);
    }
    assert_eq!(tree(dir.path()), before);
}

fn tree(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_owned()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push((
                    path.strip_prefix(root).unwrap().display().to_string(),
                    fs::read(&path).unwrap(),
                ));
            }
        }
    }
    files.sort();
    files
}

#[test]
fn a_newer_format_is_unreadable() {
    let text = serde_json::to_string(&document(&[])).unwrap();
    let newer = text.replace("\"format\":1", "\"format\":2");
    assert_eq!(
        Document::parse(newer.as_bytes()).unwrap_err(),
        Unusable::Format(2)
    );
    let surprise = text.replace("\"changed\":{}", "\"changed\":{},\"surprise\":true");
    assert!(matches!(
        Document::parse(surprise.as_bytes()),
        Err(Unusable::Malformed(_))
    ));
}

#[test]
fn edits_name_their_problem() {
    for bad in [
        "approve",
        "approve=sometimes",
        "colour=red",
        "size_over=big",
        "checklist=visual,smell",
        "visual_skips_review=maybe",
    ] {
        assert!(Edit::parse(bad).is_err(), "{bad}");
    }
}

// --- the save rules ---

#[test]
fn a_save_writes_exactly_what_the_last_preview_showed() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    store.change(&[edit("approve=risky")], noon()).unwrap();
    let shown = store.preview(noon()).unwrap();
    assert_eq!(shown.base_version, 0);
    assert_eq!(shown.preview.looser.len(), 1);
    // More edits invalidate the preview: saving now is refused.
    assert_eq!(
        store.change(&[edit("review=never")], noon()).unwrap(),
        Phase::Unsaved
    );
    assert!(matches!(
        store.save(None, noon()),
        Err(Error::Refused(flow::Refused::NoPreview))
    ));
    assert_eq!(store.history().unwrap().len(), 0);
    // Preview again, then save: the saved settings are the previewed ones.
    let shown = store.preview(noon()).unwrap();
    assert_eq!(shown.preview.looser.len(), 2);
    assert!(matches!(
        store.save(None, noon()).unwrap(),
        Saved::Written { version: 1 }
    ));
    let Reading::Readable { version, document } = store.read(noon()) else {
        panic!()
    };
    assert_eq!(version, 1);
    assert_eq!(document, self::document(&["approve=risky", "review=never"]));
    assert_eq!(store.phase(noon()), Phase::Viewing);
    assert!(store.unsaved().is_none());
}

#[test]
fn a_window_cannot_save_a_preview_replaced_by_another_owner_command() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    store.change(&[edit("approve=risky")], noon()).unwrap();
    let first = store.preview(noon()).unwrap();
    store.change(&[edit("review=never")], noon()).unwrap();
    store.preview(noon()).unwrap();
    let Ok(Saved::Changed(current)) = store.save_shown(&first, None, noon()) else {
        panic!("expected a new preview")
    };
    assert_eq!(store.history().unwrap().len(), 0);
    assert_eq!(current.preview.looser.len(), 2);
    assert!(matches!(
        store.save_shown(&current, None, noon()),
        Ok(Saved::Written { version: 1 })
    ));
}

#[test]
fn a_save_after_the_stored_settings_changed_writes_nothing_and_previews_again() {
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    store.change(&[edit("approve=risky")], noon()).unwrap();
    store.preview(noon()).unwrap();
    // Another machine saves a different change before this one saves.
    save(
        &self::store(elsewhere.path()),
        &["go=every_ticket"],
        Some("elsewhere"),
        noon(),
    );
    fs::create_dir_all(dir.path().join("settings/projects/scratch/versions")).unwrap();
    fs::copy(
        elsewhere
            .path()
            .join("settings/projects/scratch/versions/1.json"),
        dir.path().join("settings/projects/scratch/versions/1.json"),
    )
    .unwrap();
    let Saved::Changed(shown) = store.save(None, noon()).unwrap() else {
        panic!("expected a new preview")
    };
    assert_eq!(shown.base_version, 1);
    assert_eq!(store.history().unwrap().len(), 1, "nothing was written");
    // The edits are still there, now compared with what is stored.
    assert_eq!(store.phase(noon()), Phase::Preview);
    assert_eq!(store.unsaved().unwrap().changed.approve, Some(When::Risky));
    assert!(matches!(
        store.save(Some("now"), noon()).unwrap(),
        Saved::Written { version: 2 }
    ));
    let Reading::Readable { document, .. } = store.read(noon()) else {
        panic!()
    };
    assert_eq!(document.values().unwrap().go, GoScope::EveryTicket);
    assert_eq!(document.values().unwrap().approve, When::Risky);
}

#[test]
fn overlapping_stale_edits_cannot_be_saved_without_a_choice() {
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let local = store(dir.path());
    let remote = store(elsewhere.path());
    for store in [&local, &remote] {
        save(store, &["approve=risky"], None, noon());
    }
    local.change(&[edit("approve=always")], noon()).unwrap();
    local.preview(noon()).unwrap();
    save(&remote, &["approve=never"], None, noon());
    let path = "settings/projects/scratch/versions/2.json";
    fs::copy(elsewhere.path().join(path), dir.path().join(path)).unwrap();
    let Ok(Saved::Changed(shown)) = local.save(None, noon()) else {
        panic!("expected a fresh preview")
    };
    let [conflict] = shown.conflicts.as_slice() else {
        panic!("expected one overlap")
    };
    assert_eq!(conflict.setting, "approve");
    assert_eq!(conflict.meanwhile, "always");
    assert!(matches!(local.save(None, noon()), Err(Error::Invalid(_))));
    assert_eq!(local.history().unwrap().len(), 2);
    let shown = local
        .resolve("approve", super::Keep::Elsewhere, noon())
        .unwrap();
    assert_eq!(shown.conflicts, []);
    assert!(
        matches!(local.effective(noon()), Some(Effective::Current(values)) if values.approve == When::Always)
    );
    assert!(matches!(local.save(None, noon()), Err(Error::Invalid(_))));
    local.discard(noon()).unwrap();
    assert!(
        matches!(local.effective(noon()), Some(Effective::Current(values)) if values.approve == When::Never)
    );
}

#[test]
fn nothing_saves_or_changes_while_settings_cannot_be_read() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["approve=risky"], None, noon());
    store.change(&[edit("review=never")], noon()).unwrap();
    store.preview(noon()).unwrap();
    let version = dir.path().join("settings/projects/scratch/versions/1.json");
    let good = fs::read(&version).unwrap();
    put(&version, b"{ not json").unwrap();
    assert_eq!(store.phase(noon()), Phase::CantRead);
    assert!(matches!(
        store.save(None, noon()),
        Err(Error::Unreadable(_))
    ));
    assert!(matches!(
        store.change(&[edit("go=epics")], noon()),
        Err(Error::Unreadable(_))
    ));
    assert!(matches!(store.preview(noon()), Err(Error::Unreadable(_))));
    assert!(matches!(
        store.restore(1, noon()),
        Err(Error::Unreadable(_))
    ));
    // The edits survive until discarded, and come back when the settings can be read again.
    assert!(store.unsaved().is_some());
    put(&version, good).unwrap();
    assert_eq!(store.phase(noon()), Phase::Preview);
}

#[test]
fn unreadable_settings_give_the_last_good_copy_and_its_age() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["approve=risky"], None, noon());
    put(
        dir.path().join("settings/projects/scratch/versions/1.json"),
        b"garbage",
    )
    .unwrap();
    let later = at("2026-12-25T14:30:00Z");
    let reading = store.read(later);
    let Some(Effective::LastGood {
        values,
        age_seconds,
    }) = reading.effective()
    else {
        panic!("{reading:?}")
    };
    assert_eq!(age_seconds, 2 * 3600 + 30 * 60);
    assert_eq!(values.approve, When::Risky);
    let Reading::Unreadable {
        last_good: Some(good),
        ..
    } = reading
    else {
        panic!()
    };
    assert_eq!((good.version, good.age_seconds), (1, 9000));
}

#[test]
fn a_missing_newest_version_does_not_revert_to_an_older_version() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["approve=never"], None, noon());
    save(&store, &["approve=always"], None, noon());
    fs::remove_file(dir.path().join("settings/projects/scratch/versions/2.json")).unwrap();
    assert!(matches!(
        store.read(noon()).effective(),
        Some(Effective::LastGood { values, .. }) if values.approve == When::Always
    ));
    assert!(matches!(
        store.restore(1, noon()),
        Err(Error::Unreadable(_))
    ));
}

#[test]
fn with_no_last_good_copy_everything_needs_approve() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["approve=never"], None, noon());
    let project = dir.path().join("settings/projects/scratch");
    put(project.join("versions/1.json"), b"garbage").unwrap();
    fs::remove_file(project.join("last-good.json")).unwrap();
    assert_eq!(store.read(noon()).effective(), None);
    // A version from a newer docket is the same: unreadable, never guessed at.
    put(
        project.join("versions/1.json"),
        br#"{"format":2,"number":1,"at":"x","by":"owner","document":{}}"#,
    )
    .unwrap();
    assert_eq!(store.read(noon()).effective(), None);
}

#[test]
fn a_project_that_never_saved_reads_as_its_starting_template() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let Reading::Readable {
        version: 0,
        document,
    } = store.read(noon())
    else {
        panic!()
    };
    assert_eq!(document.template, Template::Production);
    assert_eq!(document.changed_count(), 0);
    assert_eq!(store.history().unwrap().len(), 0);
    assert!(
        !dir.path().join("settings").exists(),
        "reading creates nothing"
    );
}

#[test]
fn a_save_that_would_change_nothing_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["approve=risky"], None, noon());
    // Edit away and back again: the edits equal what is stored.
    store.change(&[edit("approve=never")], noon()).unwrap();
    store.change(&[edit("approve=risky")], noon()).unwrap();
    assert_eq!(store.preview(noon()).unwrap().preview.stricter.len(), 0);
    assert!(matches!(store.save(None, noon()), Err(Error::Invalid(_))));
    assert_eq!(store.history().unwrap().len(), 1);
    assert_eq!(store.discard(noon()).unwrap(), Phase::Viewing);
}

#[test]
fn changing_back_to_what_is_stored_leaves_nothing_unsaved() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    assert_eq!(
        store.change(&[edit("approve=risky")], noon()).unwrap(),
        Phase::Unsaved
    );
    assert_eq!(
        store.change(&[edit("approve=always")], noon()).unwrap(),
        Phase::Unsaved
    );
    assert_eq!(store.discard(noon()).unwrap(), Phase::Viewing);
    assert!(store.unsaved().is_none());
    assert!(matches!(
        store.preview(noon()),
        Err(Error::Refused(flow::Refused::NothingToPreview))
    ));
}

#[test]
fn a_template_update_waits_for_save_and_keeps_explicit_values() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["go=every_ticket"], None, noon());
    let shown = store.preview_template_to(2, noon()).unwrap();
    assert_eq!(
        shown
            .preview
            .looser
            .iter()
            .map(|l| l.setting.as_str())
            .collect::<Vec<_>>(),
        ["try_it"]
    );
    assert_eq!(store.history().unwrap().len(), 1);
    assert!(matches!(
        store.save(None, noon()),
        Ok(Saved::Written { version: 2 })
    ));
    let Reading::Readable { document, .. } = store.read(noon()) else {
        panic!()
    };
    assert_eq!(document.template_version, 2);
    assert_eq!(
        document.changed.go,
        Some(GoScope::EveryTicket),
        "keep the override even if it now equals the template"
    );
    assert_eq!(document.values().unwrap().try_it, When::Risky);
    assert_eq!(
        shown
            .template_update
            .unwrap()
            .kept
            .get("go")
            .map(String::as_str),
        Some("every_ticket")
    );
    store.change(&[edit("approve=risky")], noon()).unwrap();
    assert_eq!(
        store.unsaved().unwrap().changed.go,
        Some(GoScope::EveryTicket)
    );
}

// --- history and restore ---

#[test]
fn restore_is_saved_as_a_new_version_and_history_shows_who_when_and_why() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let t1 = at("2026-12-25T10:00:00Z");
    let t2 = at("2026-12-25T11:00:00Z");
    let t3 = at("2026-12-25T12:00:00Z");
    save(&store, &["approve=risky"], Some("trial"), t1);
    save(&store, &["approve=never"], None, t2);
    let shown = store.restore(1, t3).unwrap();
    assert_eq!(shown.restores, Some(1));
    // Restoring approve=risky from approve=never tightens.
    assert_eq!(shown.preview.stricter.len(), 1);
    assert_eq!(store.phase(t3), Phase::Preview);
    assert!(matches!(
        store.save(Some("went back"), t3).unwrap(),
        Saved::Written { version: 3 }
    ));
    let history = store.history().unwrap();
    let words: Vec<_> = history
        .iter()
        .map(|e| {
            (
                e.version,
                e.at.as_str(),
                e.by.as_str(),
                e.why.as_deref(),
                e.restores,
            )
        })
        .collect();
    assert_eq!(
        words,
        [
            (1, "2026-12-25T10:00:00Z", "owner", Some("trial"), None),
            (2, "2026-12-25T11:00:00Z", "owner", None, None),
            (
                3,
                "2026-12-25T12:00:00Z",
                "owner",
                Some("went back"),
                Some(1)
            ),
        ]
    );
    let Reading::Readable {
        version: 3,
        document,
    } = store.read(t3)
    else {
        panic!()
    };
    assert_eq!(document, self::document(&["approve=risky"]));
    // Versions are never rewritten: version 2 still holds approve=never.
    let old =
        fs::read_to_string(dir.path().join("settings/projects/scratch/versions/2.json")).unwrap();
    assert!(old.contains("\"approve\": \"never\""));
}

#[test]
fn restore_refuses_unsaved_edits_an_unknown_version_and_the_current_one() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["approve=risky"], None, noon());
    assert!(matches!(store.restore(9, noon()), Err(Error::Invalid(_))));
    assert!(matches!(store.restore(1, noon()), Err(Error::Invalid(_))));
    save(&store, &["approve=never"], None, noon());
    store
        .change(&[edit("go=epics"), edit("review=never")], noon())
        .unwrap();
    assert!(matches!(
        store.restore(1, noon()),
        Err(Error::Refused(flow::Refused::EditsPending))
    ));
}

// --- rule copies ---

#[test]
fn a_rule_copy_without_install_keeps_installing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rule-copies/scratch/scratch-1.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    put(
        path,
        r#"{
            "format": 1, "ticket": "scratch-1", "project": "scratch", "settings_version": 1,
            "saved_at": "2026-12-25T12:00:00Z", "source": "saved",
            "values": {"go": "epics", "design_pick": "owner", "design": "always",
                       "review": "always", "visual_skips_review": false, "try_it": "always",
                       "approve": "risky", "checklist": {"ticked": ["visual"]}}
        }"#,
    )
    .unwrap();
    let copy = store(dir.path())
        .existing_copy("scratch-1")
        .unwrap()
        .unwrap();
    assert_eq!(copy.values.settings().install, When::Always);
    assert_eq!(copy.values.settings().approve, When::Risky);
    let json = serde_json::to_value(copy).unwrap();
    assert_eq!(json["values"]["install"], "always");
}

#[test]
fn a_rule_copy_is_saved_once_from_the_stored_settings() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["approve=risky", "install=risky"], None, noon());
    let Copied::Saved(copy) = store.rule_copy("scratch-1", noon()).unwrap() else {
        panic!()
    };
    assert_eq!(
        (
            copy.settings_version,
            copy.source.as_str(),
            copy.values.approve,
            copy.values.install,
        ),
        (1, "saved", When::Risky, When::Risky)
    );
    let path = dir.path().join("rule-copies/scratch/scratch-1.json");
    assert!(path.is_file());
    // The settings change afterwards; the build keeps what it started with.
    save(&store, &["approve=never", "install=never"], None, noon());
    let Copied::Existing(again) = store
        .rule_copy("scratch-1", at("2026-12-25T13:00:00Z"))
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(again, copy);
    let Copied::Saved(other) = store.rule_copy("scratch-2", noon()).unwrap() else {
        panic!()
    };
    assert_eq!(
        (
            other.settings_version,
            other.values.approve,
            other.values.install
        ),
        (2, When::Never, When::Never)
    );
    // Running builds are named by their copies, and never sit in a work folder.
    store.change(&[edit("review=never")], noon()).unwrap();
    assert_eq!(
        store.preview(noon()).unwrap().effects.running_builds,
        ["scratch-1", "scratch-2"]
    );
}

#[test]
fn a_rule_copy_of_unreadable_settings_is_the_last_good_copy_or_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["approve=risky"], None, noon());
    let project = dir.path().join("settings/projects/scratch");
    put(project.join("versions/1.json"), b"garbage").unwrap();
    let Copied::Saved(copy) = store.rule_copy("a-1", noon()).unwrap() else {
        panic!()
    };
    assert_eq!(
        (copy.source.as_str(), copy.settings_version),
        ("last_good", 1)
    );
    fs::remove_file(project.join("last-good.json")).unwrap();
    assert!(matches!(
        store.rule_copy("a-2", noon()).unwrap(),
        Copied::None(_)
    ));
    assert!(!dir.path().join("rule-copies/scratch/a-2.json").exists());
}

#[test]
fn a_rule_copy_of_a_project_with_no_saves_is_the_starting_template() {
    let dir = tempfile::tempdir().unwrap();
    let Copied::Saved(copy) = store(dir.path()).rule_copy("a-1", noon()).unwrap() else {
        panic!()
    };
    assert_eq!(
        (copy.settings_version, copy.source.as_str()),
        (0, "starting_template")
    );
    assert_eq!(
        copy.values,
        Values::of(&Settings::template(Template::Production))
    );
}

#[test]
fn names_that_could_leave_the_settings_folders_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    for bad in ["", ".", "..", "../x", "a/b", ".hidden"] {
        assert!(Store::at(dir.path(), bad).is_err(), "{bad:?}");
        assert!(store(dir.path()).rule_copy(bad, noon()).is_err(), "{bad:?}");
    }
}

// --- following the settings (docket-n0r.3) ---

#[test]
fn a_project_follows_its_settings_only_when_the_marker_file_is_there() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    assert!(!store.follows());
    // Saving settings is not switching over.
    save(&store, &["approve=risky"], None, noon());
    assert!(!store.follows());
    let marker = dir.path().join("settings/projects/scratch/follows");
    assert_eq!(store.follows_path(), marker);
    put(&marker, "follows\n").unwrap();
    assert!(store.follows());
    // Another project is unaffected.
    assert!(!Store::at(dir.path(), "other").unwrap().follows());
}

#[test]
fn an_existing_copy_is_read_without_ever_creating_one() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    save(&store, &["approve=risky"], None, noon());
    assert!(store.existing_copy("scratch-1").unwrap().is_none());
    assert!(!store.copy_path("scratch-1").exists());
    store.rule_copy("scratch-1", noon()).unwrap();
    let copy = store.existing_copy("scratch-1").unwrap().unwrap();
    assert_eq!(copy.values.approve, When::Risky);
    // A copy that can't be read is an error, never "no copy".
    put(store.copy_path("scratch-2"), "{ not json").unwrap();
    assert!(store.existing_copy("scratch-2").is_err());
    assert!(store.existing_copy("../x").is_err());
}
