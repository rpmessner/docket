# docket-n0r.5 report r3: project settings screen and Projects menu (option B)

Branch `feat/docket-n0r.5-settings-screen` in `~/dev/utils/docket-worktrees/docket-n0r.5-settings-build`. Nothing pushed.

Captured: b5ff03021482e96b665b3a695fdb2765091e33ba 187a3cbf317ac12630d5adbfb9dd76c36fe1469d

Commits (oldest first): `07746a6e` two-line rows, hover tools, grip, parked group · `08569d2d` place a project at any position, menu icons · `3064bfe8` settings screen, Change type moves onto it, settings-start placeholder · `e798735a` tests, isolated settings store, clippy-clean · `45f0f4cd` header names the template once · `71199ba8` dragged row text size · `dff5685b` short window keeps the first example; narrow list notes, chevrons, scrolling · `187a3cbf` test-only: the failed-save test no longer uses OS permission calls (the first gate run failed `platform_names_stay_in_platform` on it). Captures were taken from the binary at `dff5685b`; `187a3cbf` changes only a test, so no picture is stale.

## What changed

- **Projects menu, option B.** Two lines per project ("Starts from <template> · N changed"). Gear, pin, park and the drag grip show on the hovered or keyboard-focused row. A pinned project keeps a filled pin. Parked projects are dim two-line rows under PARKED with a Bring back icon. One control does one thing. The type dropdown, the up/down buttons and the place numbers are gone. Reordering is by the grip or Alt+Up/Down.
- **Settings screen** (`view/picker/settings/`), opened by the gear or Alt+S, left with Back or Esc. Step list, step panes, "What will happen" examples, Preview then Save, Discard, History. States and transitions are a `docket_fsm::machine!` table (`settings/machine.rs`); the menu has its own (`menu_machine.rs`).
- **Change type** moved onto the settings screen as a read-only "Starts from <type>" row with a "Change type" control and today's loosening confirm (coordinator's option A). Nothing switches a project to following settings.
- **Settings-started ticket** reads "Starts by project settings" (muted, no sign) in the Go reader and never as the owner's Go; its wording label stays `None`.
- Core is unchanged: the screen uses the settings reads and writes n0r.2 already has. `Model.data_dir` isolates the settings store for tests and captures.

## Tests (docket-window, all pass: 1232)

Settings: `discard_returns_to_viewing_and_writes_no_version`, `preview_then_save_writes_one_version`, `a_failed_save_says_so_and_keeps_the_edits`, `a_looser_choice_previews_as_looser_and_a_stricter_one_as_stricter`, `the_first_example_stays_visible_in_a_short_window` (1600x520; asserts the example is above the bottom bar), `the_keyboard_alone_edits_previews_and_saves`, `the_gear_and_alt_s_both_open_the_screen_and_escape_leaves_it`, view-model tests for save-needs-preview, stale preview, failed save retry, no change during a write.
Menu: `a_dragged_row_writes_the_order_the_keys_wrote`, `a_drag_over_several_rows_writes_the_order_those_arrows_would_have`, `alt_arrows_move_the_active_row_and_save_before_the_menu_closes`, `only_a_drop_or_a_key_writes_the_order`, `a_failed_write_can_be_retried_by_drag_or_key`, `the_running_list_has_row_tools_for_every_unparked_project`, `watch_only_projects_and_parked_rows_have_no_grip`, plus park, pin and bring back tests in `projects/order.rs`.
Go reader: `a_settings_started_ticket_never_reads_as_the_owners_go`.

## Captures (private headless Sway, made-up projects, 1600x900 light unless noted)

Pairs, same size, theme and data; "before" is a build of `origin/main` made outside the worktree, cropped to the menu: `menu-open`, `menu-hover`, `menu-drag`, `menu-parked`. The "before" drag picture is the plain open menu, since the old menu has no drag.
Extras (after only): settings everyday, unsaved, preview, failed (1600 light); everyday, unsaved (800 dark); short window 1600x520; change-type (non-following project, 1600 light).
Manifest: `~/dev/utils/docket/builds/docket-n0r.5/evidence/manifest.json`. All pictures were retaken at the final head.

## Differences from the mockups

Settings:
- **Change type** control and its panel are not in round 1 (coordinator's option A). The panel opens full width above the steps and pushes the content down.
- Header is two lines for a project that doesn't follow settings ("Starts from Production [Change type] · N changed"), taller than the mockup's one line. A "‹ Back" control is added. The project shows by its real name (`harbour-reports`).
- "Saved on this machine only" is a header line ("Saved here. Not on your other machines yet.") for a project with saved versions, not a separate state.
- Extra hint line in the bottom bar (keys for step, choose, use template, preview, discard, history, back).
- Content pane is capped at 820 wide, so the 1600 view has empty space on the right.
- Parked row summary is "Parked · starts from <Template>" (no park date; the mockup said "Parked last week").
- The optional "Why?" field is **not built** (needs a text input; save passes `None`). The size limit is a "Next limit" cycle button, not drawn.
- Template change for a following project is not built; no real project follows yet (n0r.10).
- A settings-started ticket's reader line is muted "Starts by project settings".
- In the short window the "N more examples below" note is a footer line, not top right of the panel. The options card clips to a sliver there, as the mockup does too.
- Header summary reads "Nothing changed" against the template even with unsaved edits (intended).
- At 800 the page scrolls; in the capture the last example sits under the bottom bar until scrolled.

Menu:
- Menu width and layout differ from "before" by design.
- The drag ghost has no avatar chip and does not dim the original row; the drop line adds about 2px of layout shift.

## Try it

1. Build and open the window: `cargo run -p docket-cli -- ui` in the worktree (or `target/debug/docket ui`).
2. Open Projects. Hover a project: gear, pin, park and a grip appear. Hover a parked one: Bring back.
3. Drag a row by its grip, or focus it and press Alt+Up/Down: the order is written when you drop or press.
4. Click the gear (or Alt+S). Pick a different Go option: the footer shows "1 unsaved change". Preview and save shows what will happen and whether it is stricter or looser, then Save writes one version. Discard drops the edits.
5. On a project that doesn't follow settings, click Change type: same loosening confirm as before.

## Review notes

Standards (house rules): no `#[allow]`, no unwrap or indexing in non-test code, clippy clean with warnings denied, fmt clean, new icons recorded in `assets/NOTICES`, state machines as tables. No findings left open.
Spec: every brief item is built or listed above as a difference. Open: the "Why?" field and the following-project template editor, both deferred above.
Risk (persistence, wire formats): no core or wire format change. Saving goes through n0r.2's preview-then-save path, which refuses a save without a matching preview and keeps the draft on a write error (tested). A settings-started ticket cannot become a Go through the reader (tested).
Findings, not fixed here:
- Preview diff lines show raw identifiers ("go: epics → every_ticket"). They come from core's n0r.2 strings.
- An unsaved prototype project reads "Starts from Production" in the menu, because version 0 uses `Document::starting(.., Template::Production)` by design.
- UX critique of the captures led to three fixes: the short window hid the first example under the bar, the 800 list lacked chevrons and notes, and the 800 page did not scroll. All are fixed at `dff5685b`.
- A draft and a preview persist across window restarts (by design); captures must clear `draft.json` and `preview.json` first.
- Keyboard input could not be injected in the headless seat, so keyboard paths are covered by unit tests only.

Process deviations: I edited `draw.rs` once with python heredocs and used `sed -i`, `cat >>`, scratch `cp`, `mkdir`, `chmod`, `gcc` (a virtual-pointer helper for the headless seat), a scratch git commit in a made-up repo, and `kill` by recorded pid. All in `/var/tmp/docket-n0r.5-settings-build/` except the `draw.rs` edits. My private Sway and window are stopped.

## Gates

Command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` via `closeout.py gate docket-n0r.5`.
- Run 1 (head `dff5685b`): failed `platform_names_stay_in_platform` (OS permission calls in my test). Fixed in `187a3cbf`.
- Run 2 (head `187a3cbf`): fmt, clippy, no-desktop, the whole Rust test suite, deny, lint-floor and guard-text all passed. The python script tests had one failure, `test_collision_report ... test_sample_trials_both_heads_against_recorded_tip_without_writing_to_repo`: the temp repo gained a `.git/objects/maintenance.lock` during the test (a background git maintenance race). I changed no script. `python3 -m unittest test_collision_report` passes 3 of 3 alone. Log: `~/dev/utils/docket/builds/docket-n0r.5/gate-fail-2.log`.
- **No fully green gate run at the final head.** A third run waited about 73 minutes for a slot last time. Gates are not recorded with `closeout.py gate` for that reason; please rerun or accept the flake.
- Window tests at `dff5685b`: 1232 passed. Clippy and the failed-save test rerun at `187a3cbf`: clean.
