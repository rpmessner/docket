//! The settings screen end to end: opened from the Projects menu, edited by click and by key,
//! previewed and saved into an isolated settings store.
use super::project_type::{click, open_settings, session, session_sized};
use super::*;
use docket_core::{
    rules::When,
    settings::{Edit, Reading, Store},
};
use std::path::{Path, PathBuf};

/// The one project's store folder under the session's data dir, once anything was written.
fn store_dir(root: &Path) -> Option<PathBuf> {
    let Ok(dir) = fs::read_dir(root.join("data/settings/projects")) else {
        return None;
    };
    dir.flatten().map(|entry| entry.path()).next()
}

fn saved_versions(root: &Path) -> usize {
    let Some(dir) = store_dir(root) else { return 0 };
    let (Some(key), Some(data)) = (
        dir.file_name().and_then(|n| n.to_str()),
        dir.parent().and_then(Path::parent).and_then(Path::parent),
    ) else {
        return 0;
    };
    Store::at(data, key)
        .and_then(|store| store.history())
        .map_or(0, |history| history.len())
}

#[test]
fn history_takes_the_details_pane_and_restore_appends_only_after_save() {
    let (mut s, _) = session(1600., "", None);
    open_settings(&mut s, "alpha");
    click(&mut s, "Settings history");
    assert!(s.visible("No saved versions yet."));
    assert!(!s.visible("Choose Every ticket"));
    click(&mut s, "Back to settings");
    for choice in ["1", "3"] {
        s.list_key(choice);
        s.list_key("enter");
        s.list_key("enter");
    }
    click(&mut s, "Settings history");
    click(&mut s, "Preview restore version 1");
    assert!(s.visible("Restore version 1"));
    assert_eq!(saved_versions(s.dir.path()), 2);
    click(&mut s, "Save restore");
    assert_eq!(saved_versions(s.dir.path()), 3);
    click(&mut s, "Settings history");
    assert!(s.visible("Restores version 1"));
}

/// Open alpha's settings and walk down to the Approve step.
fn approve_step(s: &mut Session) {
    open_settings(s, "alpha");
    for _ in 0..5 {
        s.list_key("down");
    }
}

fn custom_step_text(s: &mut Session, label: &str, text: &str) {
    use gpui::EntityInputHandler;
    click(s, &format!("Custom step field {label}"));
    s.app
        .update_window(s.handle.into(), |_, window, cx| {
            let (_, editor) =
                crate::editor::focused_spot(window, cx).expect("focused custom step field");
            editor.update(cx, |editor, cx| {
                editor.select_all(cx);
                editor.replace_text_in_range(None, text, window, cx);
            });
        })
        .expect("type custom step field");
    s.draw();
}

#[test]
fn install_choices_appear_only_after_saving_a_replacement() {
    let (mut s, _) = session_sized(1600., 900., "", None);
    open_settings(&mut s, "alpha");
    click(&mut s, "Settings step Install");
    assert!(!s.visible("Choose Only for risky changes"));
    click(&mut s, "Settings step Custom steps");
    click(&mut s, "Replace with a step");
    custom_step_text(&mut s, "Name", "Install reports");
    custom_step_text(&mut s, "Command", "./scripts/install-reports");
    click(&mut s, "Add to draft");
    click(&mut s, "Settings step Install");
    assert!(!s.visible("Choose Only for risky changes"));
    click(&mut s, "Preview and save");
    assert!(s.visible("Stricter: starts now"));
    click(&mut s, "Save settings");
    assert!(s.visible("Choose Only for risky changes"));
    click(&mut s, "Choose Only for risky changes");
    click(&mut s, "Preview and save");
    click(&mut s, "Save settings");
    let dir = store_dir(s.dir.path()).expect("settings store");
    let saved = fs::read_to_string(dir.join("versions/2.json")).expect("version 2");
    assert!(saved.contains("\"install\": \"risky\""));
    assert!(saved.contains("\"install_step\""));
    assert!(!saved.contains("\"custom_steps\""));
}

#[test]
fn custom_steps_stay_in_the_draft_until_preview_and_save() {
    let (mut s, _) = session_sized(1600., 900., "", None);
    open_settings(&mut s, "alpha");
    click(&mut s, "Settings step Before the pull request");
    click(&mut s, "Add a step");
    custom_step_text(&mut s, "Name", "Build samples");
    custom_step_text(&mut s, "Command", "./scripts/build-samples");
    custom_step_text(&mut s, "Time limit (seconds)", "0");
    assert!(s.visible("Enter a whole number greater than 0."));
    s.list_key("enter");
    assert!(s.visible("Add to draft"));
    assert!(!s.visible("Preview and save"));
    custom_step_text(&mut s, "Time limit (seconds)", "300");
    click(&mut s, "Add to draft");
    assert!(s.visible("Edit custom step 1"));
    assert_eq!(saved_versions(s.dir.path()), 0);
    click(&mut s, "Preview and save");
    assert!(s.visible("Stricter: starts now"));
    click(&mut s, "Save settings");
    assert_eq!(saved_versions(s.dir.path()), 1);
    let dir = store_dir(s.dir.path()).expect("settings store");
    let saved = fs::read_to_string(dir.join("versions/1.json")).expect("version 1");
    assert!(saved.contains("./scripts/build-samples"));

    click(&mut s, "Edit custom step 1");
    custom_step_text(&mut s, "Command", "./scripts/check-samples");
    click(&mut s, "Apply to draft");
    assert!(
        fs::read_to_string(dir.join("draft.json"))
            .unwrap()
            .contains("./scripts/check-samples")
    );
    click(&mut s, "Use custom steps template");
    assert!(!s.visible("Edit custom step 1"));
    click(&mut s, "Discard changes");
    assert!(s.visible("Edit custom step 1"));
    click(&mut s, "Remove custom step 1");
    assert!(s.visible("Add a step"));
    click(&mut s, "Preview and save");
    assert!(s.visible("Looser: only for builds that start later"));
    click(&mut s, "Save settings");
    let saved = fs::read_to_string(dir.join("versions/2.json")).expect("version 2");
    assert!(!saved.contains("custom_steps"));
}

#[test]
fn moving_is_explicit_and_return_disappears_after_the_last_move() {
    let (mut s, _) = session(1200., "type = 37", None);
    let data = s.dir.path().join("data");
    let alpha = Store::at(&data, "alpha").unwrap();
    let beta = Store::at(&data, "beta").unwrap();
    open_settings(&mut s, "alpha");
    click(&mut s, "Compare before and after");
    assert!(s.visible("Confirm move"));
    assert!(!alpha.follows());
    s.list_key("escape");
    assert!(s.visible("Compare before and after"));
    click(&mut s, "Compare before and after");
    click(&mut s, "Confirm move");
    assert!(s.visible("Return to type"));
    assert!(alpha.follows());
    assert!(!beta.follows());
    click(&mut s, "Return to type");
    assert!(!alpha.follows());
    click(&mut s, "Compare before and after");
    click(&mut s, "Confirm move");
    click(&mut s, "Back from settings");
    open_settings(&mut s, "beta");
    click(&mut s, "Compare before and after");
    assert!(s.visible("Production fallback"));
    click(&mut s, "Confirm move");
    assert!(beta.follows());
    assert!(!s.visible("Return to type"));
    assert!(!s.visible("Compare before and after"));
}

#[test]
fn the_gear_and_alt_s_both_open_the_screen_and_escape_leaves_it() {
    let (mut s, _) = session(1600., "", None);
    open_settings(&mut s, "alpha");
    assert!(s.visible("Back from settings"));
    s.list_key("escape");
    assert!(!s.visible("Back from settings"));

    s.hit("Project picker");
    s.draw();
    // Alt acts on the row the arrow keys are on: the first row is All projects, then alpha.
    s.list_key("down");
    s.list_key("alt-s");
    assert!(s.visible("Back from settings"));
    click(&mut s, "Back from settings");
    assert!(!s.visible("Back from settings"));
}

#[test]
fn repository_setup_copies_commands_and_escape_returns_to_settings() {
    let (mut s, _) = session(800., "", None);
    let root = s.dir.path().to_owned();
    open_settings(&mut s, "alpha");
    assert!(!s.visible("Private settings repository"));
    click(&mut s, "Set up the repository");
    assert!(s.visible("Private settings repository"));
    click(&mut s, "Copy the connect command");
    assert_eq!(
        s.clipboard().as_deref(),
        Some("docket settings connect '<ssh url>' '<label>' --owner")
    );
    click(&mut s, "Copy the sync command");
    assert_eq!(
        s.clipboard().as_deref(),
        Some("docket settings sync --owner")
    );
    assert!(!root.join("data/settings").exists());
    s.list_key("escape");
    assert!(!s.visible("Private settings repository"));
    assert!(s.visible("Set up the repository"));
    assert!(s.visible("Back from settings"));
}

#[test]
fn model_defaults_opens_from_the_entry_above_the_projects_filter() {
    let (mut s, _) = session(1600., "", None);
    s.hit("Project picker");
    s.draw();
    assert!(s.bounds("Model defaults").bottom() < s.bounds("Projects filter").top());
    click(&mut s, "Model defaults");
    assert!(s.visible("‹ Back"));
    assert!(!s.visible("Back from settings"));
    assert!(!s.visible("Projects filter"));
    click(&mut s, "‹ Back");
    assert!(s.visible("Model defaults"));
    assert!(s.visible("Projects filter"));
}

#[test]
fn tab_and_enter_open_model_defaults_without_selecting_a_project() {
    let (mut s, _) = session(1600., "", None);
    s.hit("Project picker");
    s.draw();
    s.list_key("tab");
    s.list_key("enter");
    assert!(s.visible("‹ Back"));
    assert!(!s.visible("Projects filter"));
    s.list_key("escape");
    assert!(s.visible("Model defaults"));
    assert!(s.visible("Projects filter"));
}

#[test]
fn discard_returns_to_viewing_and_writes_no_version() {
    let (mut s, _) = session(1600., "", None);
    let root = s.dir.path().to_owned();
    approve_step(&mut s);
    assert!(!s.visible("Discard changes"));
    s.list_key("3");
    assert!(s.visible("Discard changes"));
    s.list_key("d");
    assert!(!s.visible("Discard changes"));
    assert!(!s.visible("Preview and save"));
    assert_eq!(saved_versions(&root), 0);
}

#[test]
fn preview_then_save_writes_one_version() {
    let (mut s, _) = session(1600., "", None);
    let root = s.dir.path().to_owned();
    approve_step(&mut s);
    s.list_key("3");
    click(&mut s, "Preview and save");
    assert!(s.visible("Save settings"));
    // Nothing is a version until Save.
    assert_eq!(saved_versions(&root), 0);
    click(&mut s, "Save settings");
    assert_eq!(saved_versions(&root), 1);
    assert!(!s.visible("Save settings"));
    assert!(!s.visible("Discard changes"));
}

#[test]
fn the_keyboard_alone_edits_previews_and_saves() {
    let (mut s, _) = session(1600., "", None);
    let root = s.dir.path().to_owned();
    approve_step(&mut s);
    s.list_key("3");
    s.list_key("enter");
    assert!(s.visible("Save settings"));
    // Escape keeps editing, Enter previews again, Enter saves.
    s.list_key("escape");
    assert!(!s.visible("Save settings"));
    assert!(s.visible("Discard changes"));
    s.list_key("enter");
    s.list_key("enter");
    assert_eq!(saved_versions(&root), 1);
    s.list_key("h");
    s.list_key("escape");
    s.list_key("escape");
    assert!(!s.visible("Back from settings"));
}

#[test]
fn a_looser_choice_previews_as_looser_and_a_stricter_one_as_stricter() {
    let (mut s, _) = session(1600., "", None);
    approve_step(&mut s);
    s.list_key("3");
    s.list_key("enter");
    assert!(s.visible("Looser: only for builds that start later"));
    assert!(!s.visible("Stricter: starts now"));
    s.list_key("enter");
    assert_eq!(saved_versions(s.dir.path()), 1);

    // With the looser choice saved, going back to the stricter one starts at once.
    s.list_key("1");
    s.list_key("enter");
    assert!(s.visible("Stricter: starts now"));
    assert!(!s.visible("Looser: only for builds that start later"));
}

#[test]
fn an_overlapping_save_waits_for_a_choice_then_saves_the_fresh_preview() {
    let (mut s, _) = session(1600., "", None);
    approve_step(&mut s);
    s.list_key("3");
    s.list_key("enter");
    s.list_key("enter");
    s.list_key("2");
    s.list_key("enter");
    let local = store_dir(s.dir.path()).unwrap();
    let project = local.file_name().unwrap().to_str().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let remote = Store::at(elsewhere.path(), project).unwrap();
    let when = jiff::Timestamp::now();
    for approve in [When::Never, When::Always] {
        remote.change(&[Edit::Approve(approve)], when).unwrap();
        remote.preview(when).unwrap();
        remote.save(None, when).unwrap();
    }
    fs::copy(
        elsewhere
            .path()
            .join("settings/projects")
            .join(project)
            .join("versions/2.json"),
        local.join("versions/2.json"),
    )
    .unwrap();
    s.list_key("enter");
    assert!(s.visible("Settings changed elsewhere"));
    assert_eq!(saved_versions(s.dir.path()), 2);
    s.list_key("enter");
    assert_eq!(saved_versions(s.dir.path()), 2);
    click(&mut s, "Approve: Your edit");
    assert!(!s.visible("Approve: Your edit"));
    assert_eq!(saved_versions(s.dir.path()), 2);
    click(&mut s, "Save settings");
    let Reading::Readable {
        version: 3,
        document,
    } = Store::at(&s.dir.path().join("data"), project)
        .unwrap()
        .read(when)
    else {
        panic!("expected a third version")
    };
    assert_eq!(document.values().unwrap().approve, When::Risky);
}

#[test]
fn a_read_failure_during_save_keeps_edits_but_requires_a_new_preview() {
    let (mut s, _) = session(1600., "", None);
    let root = s.dir.path().to_owned();
    approve_step(&mut s);
    s.list_key("3");
    s.list_key("enter");
    let dir = store_dir(&root).expect("the draft lives in the store");
    // A file where the versions folder belongs makes the read fail on any platform.
    let blocker = dir.join("versions");
    fs::File::create(&blocker).expect("block");
    click(&mut s, "Save settings");
    assert!(s.visible("Everything needs your Approve"));
    assert!(!s.visible("Choose Every ticket"));
    assert!(!s.visible("Save settings"));
    assert!(!s.visible("Discard changes"));
    fs::remove_file(&blocker).expect("unblock");
    click(&mut s, "Try again");
    assert_eq!(saved_versions(&root), 0);
    // The edits are still there to preview again.
    assert!(s.visible("Preview and save"));
    assert!(s.visible("Discard changes"));
}

#[test]
fn an_unreadable_current_version_leaves_only_readable_history_to_browse() {
    let (mut s, _) = session(1600., "", None);
    approve_step(&mut s);
    for choice in ["3", "2"] {
        s.list_key(choice);
        s.list_key("enter");
        s.list_key("enter");
    }
    let current = store_dir(s.dir.path()).unwrap().join("versions/2.json");
    let healthy = fs::read(&current).unwrap();
    fs::File::create(&current)
        .unwrap()
        .write_all(b"not json")
        .unwrap();
    click(&mut s, "Settings history");
    assert!(s.visible("Using the last good copy"));
    assert!(!s.visible("Preview restore version 1"));
    assert!(!s.visible("No saved versions yet."));
    click(&mut s, "Back to settings");
    assert!(!s.visible("Choose Only for risky changes"));
    click(&mut s, "Go back to a version");
    assert!(s.visible("Back to settings"));
    fs::File::create(&current)
        .unwrap()
        .write_all(&healthy)
        .unwrap();
    click(&mut s, "Try again");
    assert!(s.visible("Choose Only for risky changes"));
    assert!(!s.visible("Save settings"));
}

#[test]
fn the_first_example_stays_visible_in_a_short_window() {
    let (mut s, _) = session_sized(1600., 520., "", None);
    open_settings(&mut s, "alpha");
    // With an edit the bottom bar shows too; the example must sit above it, not under it.
    click(&mut s, "Choose Every ticket");
    assert!(s.visible("Example A small bug fix: 1 file, 12 lines"));
    assert!(!s.visible("Example A visual change: 3 files, 140 lines"));
    let first = s.bounds("Example A small bug fix: 1 file, 12 lines");
    let bar = s.bounds("Preview and save");
    assert!(f32::from(first.bottom()) <= f32::from(bar.top()));
}

#[test]
fn the_size_limit_is_chosen_from_a_visible_list_of_values() {
    let (mut s, _) = session_sized(1600., 900., "", None);
    let root = s.dir.path().to_owned();
    approve_step(&mut s);
    for lines in [100, 200, 400, 800, 1600] {
        assert!(s.visible(&format!("Size limit {lines}")), "{lines}");
    }
    assert!(!s.visible("Next size limit"));
    assert!(!s.visible("Discard changes"));
    click(&mut s, "Size limit 800");
    // Choosing a value ticks the row and counts as an edit.
    assert!(s.visible("Discard changes"));
    click(&mut s, "Preview and save");
    let dir = store_dir(&root).expect("the draft lives in the store");
    let draft = fs::read_to_string(dir.join("draft.json")).expect("draft");
    assert!(draft.contains("800"), "{draft}");
    click(&mut s, "Save settings");
    assert_eq!(saved_versions(&root), 1);
}

#[test]
fn a_changed_approve_and_a_changed_size_offer_the_template_back() {
    let (mut s, _) = session_sized(1600., 900., "", None);
    approve_step(&mut s);
    assert!(!s.visible("Use the template's risks"));
    s.list_key("3");
    assert!(s.visible("Use Always"));
    click(&mut s, "Size limit 400");
    assert!(s.visible("Use the template's risks"));
    click(&mut s, "Use the template's risks");
    assert!(!s.visible("Use the template's risks"));
}

#[test]
fn a_reason_typed_in_the_preview_is_saved_with_the_version_and_history_shows_it() {
    use gpui::EntityInputHandler;
    let (mut s, _) = session_sized(1600., 900., "", None);
    let root = s.dir.path().to_owned();
    approve_step(&mut s);
    click(&mut s, "Size limit 400");
    click(&mut s, "Preview and save");
    let editor = s
        .shell
        .update(&mut s.app, |shell, _| {
            shell.settings.as_ref().and_then(|x| x.why.clone())
        })
        .expect("the preview offers a Why? field");
    s.app
        .update_window(s.handle.into(), |_, w, cx| {
            editor.update(cx, |input, cx| {
                assert!(input.focus.is_focused(w), "the cursor starts in the field");
                input.replace_text_in_range(None, "Big diffs hide bugs", w, cx);
            });
        })
        .unwrap();
    s.draw();
    // A picture is drawn in another app, so its copy holds the text, not the live field.
    let picture = s
        .shell
        .update(&mut s.app, |shell, _| {
            shell
                .settings
                .as_ref()
                .map(crate::view::SettingsScreen::for_picture)
        })
        .expect("screen");
    assert!(picture.why.is_none() && picture.why_static);
    assert_eq!(picture.why_text, "Big diffs hide bugs");
    click(&mut s, "Save settings");
    let dir = store_dir(&root).expect("store");
    let saved = fs::read_to_string(dir.join("versions/1.json")).expect("version 1");
    assert!(saved.contains("Big diffs hide bugs"), "{saved}");
    click(&mut s, "Settings history");
    let key = dir.file_name().and_then(|n| n.to_str()).expect("key");
    let history = Store::at(&root.join("data"), key)
        .and_then(|store| store.history())
        .expect("history");
    assert_eq!(
        history.last().and_then(|e| e.why.as_deref()),
        Some("Big diffs hide bugs")
    );
}
