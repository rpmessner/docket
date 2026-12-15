# docket-4kb.2 — Tab row

Built on `feat/docket-4kb.2-toggle-icon`, clean at `ae0898a0fd68649fd4986b7a24a13f03a23b4ea6`. Merged `origin/feat/docket-dnc.37.3-split-desk` through 7584215 for PR 241. Only `assets/NOTICES` conflicted. Verified the result contains exactly the union of the parents’ entries, preserving both orders. No push, ticket close, live window or scratch terminal.

The wide ticket tab row now ends with a Rail button. Its Lucide panel-right-close icon and “Hide decisions” name switch to panel-right-open and “Show decisions” when hidden. The hidden button shares the narrow Decisions tab’s total, including zero suppression and the 9+ cap. No new binding: click, Enter or Space sends the existing desk Focus event.

## Evidence

Captured: 758421511cfea3d3dd696118acd99117c276d9b7 ae0898a0fd68649fd4986b7a24a13f03a23b4ea6

Retook all four PNGs with `Request::Shot` and the `server.rs` capture_motion guard. Before used an archive of 7584215; after used the merged worktree. Cargo reused the baseline test binary on the first after attempt; discarded that output, cleaned docket-window and rebuilt. Both split views have a uniform #101019 divider at x=775–782. Verified all four delivered files against the guarded outputs. Updated the local `pr.md` Captured line. Coordinator still needs to publish the new PNGs and replace the old asset pins.

Whole-window GPUI captures, 1198×918 at 1×. Same temporary List fixture as the pick: alpha, six epics, 30 tasks, four questions and no waiting work approvals. Paths relative to this report:

- `evidence/toggle-shown/{before,after}.png` — compared with `toggle-shown/tab-row.png`, only the two generated question IDs differ. ImageMagick found no difference outside the ID regions (y=200–214 and 620–635). IDs also regenerate between before and after.
- `evidence/toggle-hidden/{before,after}.png` — pixel-identical to `toggle-hidden/tab-row.png`.

UX critique: clickability, state visibility, action clarity and discoverability pass. The icon reverses direction, so state does not depend on blue alone. The face stays distinct without competing with Accept. Balance, whitespace, rhythm and grouping pass: 20 px artwork on a 32 px face, 4 px between count and face, clear of the divider. Minor target issue fixed: the current base’s hidden text button spans 141 px with one digit, wider than the prototype’s 140 px. A 152×32 target allows for 9+ without moving the face or badge. Brand lens skipped: no mood, voice or tokens file.

## Standards

Ready. Reviewed the full diff from the captured base. The merged Tool changes leave the new Busy and menu row branches intact. `kit_busy_buttons_override_labels_and_stop_motion`, `menu_cells_keep_the_ellipsis_before_the_shortcut`, `rail_close` and `rail_decisions_toggle` passed together in the gate. Existing desk FSM, no new state or duplicate counting logic. The coordinator-approved `Tool` extension is opt-in; other buttons keep 16 px artwork and centered layout. Bundled both Lucide SVGs and updated NOTICES. No protected files or lint exceptions changed. No open findings.

## Spec

Ready. Tests first failed on missing “Hide decisions”. `rail_decisions_toggle` exercises both directions by mouse, Enter, Space and the CLI request handler, keyboard tooltips and absence at 658. Test builds read each Tool’s AccessKit node and check its label against the tooltip name. `hidden_decisions_share_the_narrow_tab_total` and `choose_project_tabs` cover the shared nine-item total, badge bounds and absence at zero. `rail_measure_list` checks the 160-character title and docket-dnc.37.17, ellipsis, line and column bounds, plus button containment at 1198 including the minimum split. No toggle geometry at 658 because it has no split; narrow List measurements and tab switching ran. No open findings.

## Risk

Ready. No persistence, protocol, public API, shared config or concurrency changes. Safety fact (level 4): the existing Close Tool retains 66×32 bounds and both keyboard activations; `test input_tests::kit::rail_close ... ok` before and after. Divider, scroll and selection tests passed. The built CLI sent `{"send":"focus"}` to an isolated scratch socket, which deliberately replied with a probe error. The real window handler separately returned Focused then SplitTickets in `rail_decisions_toggle`. Cheapest recheck: `cargo test --locked -p docket-window --lib -- rail_close rail_decisions_toggle hidden_decisions_share rail_measure_list`. No open findings.

## Verification

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Full log: `target/merge758.log` in the build worktree. Format, Clippy and workspace tests passed. The CLI fixture printed its missing evidence/recommendation warnings.

```text
test result: ok. 528 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 140.18s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (906 tests, 0 expectations)
Ran 10 tests in 0.316s
OK
```

`git diff --check` clean. Main checkout `docket check`: valid, no errors, unrelated warnings. No remaining implementation work.

## Not verified

No live desktop, pointer-hover delay, screen reader or end-to-end CLI against a running window. Keyboard tips and accessible labels checked offscreen. No browser preview, database, seed, walkthrough or recording applies to this native window.

## Try it

In the wide window with decisions waiting, hover the sidebar icon just past the ticket tabs. Expect “Hide decisions”. Click it: tickets fill the window and the waiting count appears beside the icon at the far right. Hover for “Show decisions”, then click to restore the split. Tab to the icon and press Enter or Space to toggle. Below 860 px, expect Tickets / Decisions tabs instead of the icon.
