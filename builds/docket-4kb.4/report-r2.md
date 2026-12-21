# docket-4kb.4 — State lanes

The Board now fits **17 complete tickets instead of 6 at 658**, and **19 instead of 16 at 1198**. The six-epic entry map shows all six epics and no individual tickets, before and after. A tile still focuses just one epic. The all-rows comparison is a headless fixture, not a new path through the map.

Captured: 7f8413e5b1b02374f39e535c524f86781cb5ea55 → ced393b48247d824d7155fb62583ccd2c97bb58f

Branch `feat/docket-4kb.4-state-lanes`, clean; merging `origin/feat/docket-dnc.37.3-split-desk` reported Already up to date. Commits 476679a0e385ab27efae9ac9ed9ddc335df41cc1 (window) and ced393b48247d824d7155fb62583ccd2c97bb58f (headless tests and decision 46). No push, PR, ticket close, child terminals or desktop windows.

## Evidence

Main checkout `builds/docket-4kb.4/evidence/{board-658,board-1198}/{before,after}.png`. Whole-window GPUI captures, 658×894 and 1198×987 logical pixels, native 2× PNGs. Same synthetic 30 children in six epics as the pick; counted full number, untruncated title, state and approval together. Narrow: 5 Blocked + 9 Ready + 3 Building. Wide: 5 + 11 + 3. Check = approved; blank = not approved. Done 11 stays hidden until Show Done. Core keeps three recent closures per epic, so Show Done displays nine closed cards and a View all link for the other two in the finished epic. Empty lanes retain zero counts without taking a column. No change to core eligibility, ordering or closure rules.

Additional whole-window captures in `/home/rpmessner/dev/utils/docket-lanes/.pi/`: `before/offscreen-fixture-map-{658,1198}.png` and `proof/offscreen-fixture-{map,focus,rows}-{658,1198}.png`. The wide rows capture shows the retained active links. No browser or live data.

## Different from the pick

- The real map keeps core order (dnc.37, k6f, m8p, q4a, v2z, then h3j), not the prototype’s creation order. The second tall row therefore moves up. The finished number sits slightly left to allow the existing hover/focus Copy number action, now a compact icon. Counts, filter controls, finished action and group totals match.
- Cards retain the specified 3 px stripe instead of the prototype’s 2 px; contents shift right 1 px. Same lines and complete tickets at each width. Native captures are 2× rather than the 1× pictures; scaling affects text edges.
- Per t1fx, active epic titles no longer separate ticket rows. They remain clickable Graph links with progress **below** the finished summary on a multi-epic Board. Three are visible at the bottom of `evidence/board-1198/after.png`; at 658 they are below the fold. Focused/single active epic keeps its clickable progress header above the lanes (`.pi/proof/offscreen-fixture-focus-658.png`). The wide finished summary uses the existing 160 px continuous bar rather than the mock’s 80 px segmented strip, a slightly tighter icon/title gap, and the existing progress/action typography and spacing.

## Standards

Reviewed the seven-file diff against 7f8413e under AGENTS.md and the house baseline. Fixed oversized rendering functions and unchecked fixture arithmetic; no suppressions or protected files changed. Existing mode, navigation, map and approval logic remain authoritative. No open important findings.

## Spec

The red test exposed the old tile grid and unaligned legend. `input_tests/board_lanes.rs` exercises real entry, map copy, Graph grid, state counts, card positions, filters, closure cap, click and Tab/Enter. Geometry caught the number overrunning a four-lane card at 480; it now wraps. Measured character positions through the end of a 160-character title, long number, first title and blocker plus lower bounds at 480, split minimum 548, 658 and 1198 with Done both hidden and shown. Existing compact and finished tests pass. No open important findings.

UX critique (information density): cognitive load, content priority, scanning and progressive disclosure pass in the final captures. Named, aligned columns and a separate number line make dependencies readable; shorter lanes leave blank space as picked. The narrow fourth-lane ID issue was fixed above. Brand lens skipped (no brand guide). No approval or backlog action added.

## Risk

Shared focus was the main regression risk. An early change to Graph focus broke the chooser, approvals and menu keyboard tests. Reverted it; only a non-split Dashboard with desk focus forwards the initial Tab. All three regressions and the new card keyboard test passed together. Graph uses its existing grid; `board_lanes` checks two Graph tiles share a row after opening the Board map. Copy still leaves the map open. No persistence, public API, wire, config or concurrency changes. No open critical or important findings.

## Verification

Focused window run: 34 passed. Clippy with warnings denied passed. `git diff --check` clean. Main checkout `docket check` valid, no errors; unrelated claimed/nothing-running warnings. Commit hook also reported pre-existing ticket warnings for docket-akf and docket-e7x. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0; CLI fixture warnings for missing evidence/recommendation. Final output excerpts:

```
test result: ok. 465 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (815 tests, 0 expectations)
Ran 10 tests in 0.264s
OK
```

## Try it

After coordinator installation, open Tickets → Board in a project with at least three epic pages. Compare the counts down the map, then open an active epic. Check that the green circle-check and number stay readable, Tab between cards and press Enter to open one. Return, try Blocked only, All work, Show Done and Epic map. In a two-epic project check the shared state lanes and scroll to the Graph links below them.

To reproduce the synthetic views from the branch without touching the desktop: `out=$(mktemp -d); DOCKET_BOARD_SHOTS="$out" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test --locked -p docket-window --lib input_tests::board_lanes; printf '%s\n' "$out"`. Inspect the six PNGs there. This is a native GPUI window; browser unit, URL, database, seed, walkthrough JSON and video do not apply.

## Not verified

No owner desktop, live data, macOS or installation check. Coordinator owns publication and live try-out. No further build work known.
