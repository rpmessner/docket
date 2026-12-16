# docket-4kb.24 — hover reflow

Commit `8f8b287c8394b427d063b717bcaa462114627508` on `fix/docket-4kb.24-hover-reflow`. Clean worktree. Merge of `origin/feat/docket-dnc.37.3-split-desk` returned Already up to date (289473d). No push, PR or ticket closure.

## Cause and evidence

On 289473d the headless Board test at 1198 measured the active tile at (24,208), 733 × 54 px at rest and 733 × 68 px hovered. The next tile moved from (24,272) to (24,286). The border was already present. Board uses `beside_number` → `RailNumber`, not `Presentation::Board`. Hover switched an absolute zero-width wrapper into normal flow; keyboard focus also put it in flow. The 32 px icon button then set the height of an 18 px number line. The same test found Work approvals growing 419 → 433 px and Backlog 85.5 → 98 px.

`crates/docket-window/src/number.rs` now gives the wrapper an 18 px height and clips only horizontally, centering the unchanged 32 px target over the line. Resting size change: 0 px. No border, button or kit restyling. The active tile stays 54 px tall and the next starts at y=272.

`evidence/hover-1198/before.png` and `evidence/hover-1198/after.png` are inspected 1198 × 600 `Request::Shot` captures. The snapshot opens a fresh headless window, so a temporary test-only hook replayed the same pointer at (390,235) in both captures. Hook removed. The fixture's coordinator deprecation notices are unrelated.

## Regression coverage

`cargo test -p docket-window --locked row_reflow` checks painted row bounds and the next row's origin at rest, on reveal, over Copy and with keyboard focus. It verifies the control actually appears and hides before focus traversal.

| Row | 658 | 1198 |
| --- | --- | --- |
| Board active epic | pass | pass |
| Board finished epic | pass | pass |
| Board in-review card | pass | pass |
| Backlog | pass | pass |
| Work approvals | pass | pass |
| Timeline | pass | pass |
| List | pass | pass |

## Review against 289473d

- Standards: no open findings. Reused window fixtures and test-only bounds targets. Replaced disallowed fixture writes with create-new files before committing. No state transitions changed.
- Spec: no open reflow findings. The table caught the two additional rail cases. The new Inbox tab was not merged at this base.
- Risk: no persistence, wire, public API, config or concurrency changes. Existing keyboard and pointer copy tests passed, including 32 × 32 target geometry and clipboard identity.

## Verification

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Window: 562 passed, 0 failed, 0 ignored. Final output:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (940 tests, 0 expectations)
Ran 10 tests in 0.253s
OK
```

Main checkout `docket check`: valid, no errors. No scratch terminals or desktop windows started.

## Not verified

Fresh wide Timeline focus acquisition is separate (`docket-4kb.25`). The test acquires Timeline focus in narrow layout and restores the requested layout before measuring. No live owner session, new Inbox, or browser preview tested. No remaining reflow work identified.

## Try it

After the coordinator installs this build, open Board with at least two active epics. Move across the first row, onto its copy icon, then away. Tab to Copy. The outline and icon should appear without the number or next row moving. Repeat on Finished and Backlog. Native window only; no preview unit, URL, database seed, walkthrough or recording applies.
