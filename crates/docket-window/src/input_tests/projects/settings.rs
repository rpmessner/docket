//! The settings screen end to end: opened from the Projects menu, edited by click and by key,
//! previewed and saved into an isolated settings store.
use super::project_type::{click, open_settings, session, session_sized};
use super::*;
use docket_core::settings::Store;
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
fn a_failed_save_says_so_and_keeps_the_edits() {
    let (mut s, _) = session(1600., "", None);
    let root = s.dir.path().to_owned();
    approve_step(&mut s);
    s.list_key("3");
    s.list_key("enter");
    let dir = store_dir(&root).expect("the draft lives in the store");
    // A file where the versions folder belongs makes the write fail on any platform.
    let blocker = dir.join("versions");
    fs::File::create(&blocker).expect("block");
    click(&mut s, "Save settings");
    fs::remove_file(&blocker).expect("unblock");
    assert_eq!(saved_versions(&root), 0);
    // The edits are still there to preview again.
    assert!(s.visible("Preview and save"));
    assert!(s.visible("Discard changes"));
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
