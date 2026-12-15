# docket-l4f — Marks everywhere

Every shortcut, named picker button and project menu row uses `Shell::marked_name` and the existing `Theme::mark`. All projects and the parked Projects fallback remain plain. Ranking, counts, pinning, click handlers and direct project buttons are unchanged.

## Try it

After the coordinator installs this head, open Docket with seven projects. Pin two, select a third and open the picker. At 658 and 1198 px, look for the same coloured initial before each project name in the bar and menu, but not All projects. With two projects and three machines at 658 px, both direct buttons should still fit. The picker shortens its name before scrolling a button away.

To reproduce the six headless views from this worktree, run:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_PICKER_SHOTS="$shots" cargo test --offline --locked -p docket-window --lib project_marks
ls "$shots"
```

Native GPUI, no browser checks. No preview unit, owner, URL, database, seed command, walkthrough JSON, recording or video applies. The tests seed temporary projects and render offscreen.

## Evidence

Paths relative to `/home/rpmessner/dev/utils/docket/builds/docket-l4f/`. The same seven fictional projects, two pins and 3/2/1 counts were used on base and head. Counts exclude picker and overflow control.

| Change | Before | After | Shortcuts |
|---|---|---|---|
| rest-658 | [before](evidence/rest-658/before.png) | [after](evidence/rest-658/after.png) | 3 → 3 |
| rest-1198 | [before](evidence/rest-1198/before.png) | [after](evidence/rest-1198/after.png) | 3 → 3 |
| overflow-658 | [before](evidence/overflow-658/before.png) | [after](evidence/overflow-658/after.png) | 2 → 1; +3 more need you unchanged |
| overflow-1198 | [before](evidence/overflow-1198/before.png) | [after](evidence/overflow-1198/after.png) | 4 → 3; +1 becomes +2 more need you |
| menu-658 | [before](evidence/menu-658/before.png) | [after](evidence/menu-658/after.png) | 3 → 3 |
| menu-1198 | [before](evidence/menu-1198/before.png) | [after](evidence/menu-1198/after.png) | 3 → 3 |

Differences from option A: none in the rendered UI. ImageMagick `compare -metric AE` returned 0 differing pixels for all 12 crops against their respective upper/lower panels. Evidence omits the mockup captions and other panel. All 12 PNGs and 12 original mockups have distinct SHA-256 hashes. Largest capture: 2396 × 962.

Additional layout measurements: with Local, laptop and workbench plus alpha and beta, the last width showing both buttons as the window narrows was 653 px with the base picker and is now 658 px. Scrolling starts at 652 and 657 px respectively. At 658 the picker shows `alp…`, the mark and arrow. The separate `waiting_projects` fixture has longer names than the approved rest views: at 658 it now fits one instead of three, and at 520 none instead of one. The overflow control exposes all remaining counted projects in rank order.

## Standards

Reviewed `git diff b6527d180fd1ad76ffb6688e7f2aba1f57caf905...HEAD`. Fixed one minor Clippy semicolon warning in the new machine test. No open findings. No prototype switches, new state, dependency, lint exceptions or protected edits. Only picker rendering and headless tests changed.

## Spec

Ready. Regression tests first failed for missing beacon and alpha marks. Bounds now cover both layouts, the seven menu rows, exclusions, truncation and overflow. The six approved pairs match exactly. No open findings.

## Risk

Fixed one important regression: the first gate found `inline_machine` lost beta at 658. Per coordinator direction, compact the named picker down to 66 px before scrolling direct buttons. The existing test is unchanged. `picker_shortens_before_scrolling_projects` checks the order and boundary. `input_tests::machines`: 11 passed. `input_tests::projects`: 19 passed. No persistence, wire format, public API, shared config or concurrency changes. No open findings or declined review items.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full log in worktree `.pi/gate-final.log`. The CLI scratch question fixture printed missing evidence/recommendation notices. No compiler warnings. Selected output:

```text
test result: ok. 434 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 39.05s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (780 tests, 0 expectations)
Ran 10 tests in 0.240s
OK
```

Main checkout `docket check`: valid, zero errors, three unrelated claimed/nothing running warnings (docket-4bo.13, docket-lqi.9, docket-lqi.16). `git diff --check` clean, worktree clean. No scratch terminals or live windows created.

## Commits

`git merge origin/feat/docket-dnc.37.3-split-desk` returned Already up to date (base b6527d180fd1ad76ffb6688e7f2aba1f57caf905). No merge commit needed.

- 3a00abe01719bf7c23550b139c18670a77dc93c3 — marks and project tests
- 17771028d1b1613370afc127b76e26397dfaa169 — picker shortening and scroll boundary
- cdf9409a9586e8ecf57f47efc83941e5ca4a0873 — Clippy fix

## Not verified

No live desktop or owner-data check. No installation, publication, PR, merge to integration or ticket close. Those remain with the coordinator.
