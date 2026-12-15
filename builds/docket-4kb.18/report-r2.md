# docket-4kb.18 — Dock

## Summary

Tickets: docket-4kb.18

Design: docket-4kb.18 docket-q-68fc435f13d05db7 457a920c99b70e5fe65f29b8bf7fa1b3421227487bb2046ae07c677e0fee1983 Dock

Visual change: docket-4kb.18/viewer-658: Picture caption and controls move below the image. Comparison tools sit below the stacked pair. Ticket document navigation sits below the text.

Visual change: docket-4kb.18/viewer-1198: Dock wraps by tool group inside the split reader. Paired comparisons stay side by side. Design options, change, file and any reason Paired is unavailable are inside the dock.

Clean branch `feat/docket-4kb.18-viewer-dock`. Commits `7ebf4f9` (Dock), `3ce40d5` (integration), `6e6f8d9` (focus return), `77f9cdc` (ordinary capture test), `69f7ec4` (integration with reader bookends, keyboard regression test and shared assets), `0761559` (integration 1ac434d after PRs 241/242). The merge removed `Theme::compact_button` after a repository-wide Rust search found only its definition, and changed the Atlas fixture to click the renamed Hide decisions toggle. No push, PR, install or ticket close by this build session. No child agents, scratch terminals or desktop windows.

## Evidence

Captured: 1ac434d970db6621fd9838393bb47fb98e8b1997 0761559ce01eac817976150610a19a8968d1a38a

`/home/rpmessner/dev/utils/docket/builds/docket-4kb.18/evidence/{viewer-658,viewer-1198}/` each has `before.png`, `after.png` (picture), `after-compare.png`, `after-document.png`. Whole GPUI windows, 1×, 850 px high. Same Atlas fixture, 36 tickets across six epics, 160-character title, docket-dnc.37.17. Before used an isolated archive of 1ac434d plus the capture helper with a separate Cargo target, since deleted. All eight files compared byte for byte with their final renders. Compared with the 7584215 round, the only changed pixels on both sides were the new Hide decisions icon replacing Focus tickets on the wide split (x=663–769, y=64–95). Both comparisons and all narrow captures were unchanged.

Local design-question captures (1×, 900 px high):
- `/home/rpmessner/dev/utils/docket-dock/.pi/after-1ac434d/offscreen-fixture-658-dock-design.png`
- `/home/rpmessner/dev/utils/docket-dock/.pi/after-1ac434d/offscreen-fixture-1198-dock-design.png`

**Differences from the pick.** The merged panel frames inset the strip and footer, add rounded borders, highlight the active pane and change the split gutter. At 658 the picture/compare dock sides move in 7 px, the document bar starts at x=23 rather than 16. At 1198 the picture dock starts at x=796 rather than 791, the document bar at 794 rather than 796; the wide comparison still fills the window below the strip. Picture/document bars move up 13 px, comparison about 12–13 px. Images scale with that space; the narrow comparison charts are slightly smaller and the hint row follows the frame. The wide List has less room for titles and shows part of the last row; the document wraps differently and shows less of Civic Hall. The long fixture title has a final period beyond the ellipsis. No other visible differences found in the pictured modes. The unpictured design viewer adds option segments, retains thumbnails for named designs and wraps controls in the split. No loose toolbar or fallback line above the picture.

## Where the grid went

There are two different rules. `fa0d58b` added the **review-card grid**. It requires named sides throughout the design (`question/design.rs:110–146,181–222`). Each pictured option supplies one `after` per pictured change. A `before` can be filed once per change and is shared by name across options; it is optional. Omit it and the grid still appears, with No Before. In the viewer that change is After only, with Paired unavailable, and moving back to a pair restores the preference. Legacy arrays never produce that grid. The older card can label pairs when consecutive same-change filenames are labelled before/after.

The **viewer** (`70caa53`, `questions/design.rs:160`, `paired.rs:150`, `viewer/compare.rs`) maps a legacy array of exactly two URLs to a pair by position, not filename. One or more than two become singles. The owner's two changes each had three images per option, so six singles and no pairs. For pulls, an explicit two-column Before / After table row needs one distinct image per side, or `new` on the left and an After. A loaded explicit new row counts; a failed half does not borrow the next image. The full-gallery fallback appears only for screenshot galleries when no loaded change has an After partner or explicit After-only marker, or not all loaded URLs can be matched in order. One valid row is enough to retain other unmatched singles, which display alone. Local step pictures never get a mode switch. A saved Single preference also shows one at a time but does not disable Paired when rows exist. No rule changed. Recommend named changes for each comparable view, not guessing pairs from a three-image list. Worked JSON and evidence order sent to t1fx.

## Review and verification

Reviewed in session against `3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c...HEAD`, isolating the 18 Dock source, asset and test files against 1ac434d from the integrated PRs.

- Standards: fixed the ignored export flagged by the text guard (`dock_windows` now checks navigation every run), reused merged Scan and ExternalLink and verified Plus/Minus against Lucide Static 0.468.0. No protected changes, new expectations or duplicate state machine. The initial prototype restore refusal and blocked quoted notification were reported to t1fx; no restore was retried. The coordinator approved independent fixtures and the isolated archives.
- Spec: fixed lost focus when a document tool disappears (`view.rs:reader_keys`), added viewer Tab routing and updated the arrow target and letterbox click for the new image position. `dock_contains_caption_and_tools` measures 658, 1198 and the minimum split, including native three-dot ink in a 160-character caption and the ticket number between Back and Close. Mouse, left/right, +/−, Escape, Fit, backdrop, external targets, side selection, named and legacy options exercised. The new Back → ticket Close keyboard test failed before the reader merge and passed after it.
- Risk: existing viewer and mode transitions still own movement and saved preferences. `paired_preference_survives_single_fallback`, `paired_pull_changes`, `reader_keyboard_at_scroll_extremes`, `document_dock_returns_keyboard_to_list_reader`, and `right_reader_replaces_then_returns_to_open_pull` all passed. No new persistent format, wire change, public API, shared config or concurrency. No open Critical or Important findings. Ready.
- UX critique: composition passes for balance, whitespace, rhythm and grouping. The count stays between arrows, zoom and exit groups wrap intact. Affordance passes for clickability, state visibility, action clarity and discovery: selected segments are filled; disabled Paired has a persistent reason plus tooltip. Fixed the keyboard discovery issue with Tab and tested focus names and Enter. Brand skipped: no mood, voice or tokens file. Partial rows at the edge of scrollable List/document viewports are not dock cells; no change to those scroll views.

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` **exit 0**. `docket-window`: 538 passed, 0 failed, 0 ignored. Workspace tests, format and warning-denied Clippy passed. `advisories ok, bans ok, licenses ok, sources ok`; `lint floor ok (68 entries, 6 crates)`; `text guard ok (916 tests, 0 expectations)`; Python `Ran 10 tests ... OK`. Full log `.pi/gate-1ac434d.log`. Focused merged run: 13 passed. `git diff --check` clean. Main checkout `docket check` valid, unrelated lqi age and claimed/nothing-running warnings only.

## Not converted

`evidence.rs::step_document` (Back to steps) and remote readers, per coordinator. Right-click menus are separate. The design review card is unchanged by this build.

## Not verified

No live desktop, OS external-app launch, manual hover timing or other platform check. Headless tests record the external target. Publication and owner trial remain with the coordinator.

## Try it

After the coordinator installs this head, open a step picture. Try the arrows, +/−, Fit, and click the empty area outside the image. Reopen it and press Escape. Open a pull with a Before / After table, choose Paired, select After then Single: the After should remain selected. In a design with three screenshots per change, switch options and hover Paired for the reason. In List open a ticket's brief.md, Tab to Back to ticket, Enter, then Tab to Close and Enter. You should return to List. Narrow the reader: controls should wrap inside the dock and long captions end in an ellipsis.

Native GPUI, no browser preview unit, URL, database, walkthrough or video. For a repeatable local trial from this worktree, set `out=$(mktemp -d)` then run `DOCKET_DOCK_SHOTS="$out" DOCKET_DESIGN_SHOTS="$out" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --lib --locked dock_`. Synthetic data is generated by the tests; inspect the eight PNGs in `$out`.
