# docket-4kb.26 — Cursor only

Ready for coordinator publication. Clean `feat/docket-4kb.26-divider-cursor-only`, fast-forwarded to `origin/feat/docket-dnc.37.3-split-desk` at d1c1155 before implementation. Commits f47b9f212c1f9456292a0c55d649643f349fd21b and 36401302ddb02201fbf4fc46b366b352942fb675. No push, PR, ticket change, child terminal or desktop window.

`crates/docket-window/src/divider.rs` removes the painted line and hover-only state and listener. The 8 px target and both ResizeColumn paths stay. GPUI `.focus_visible` uses the tracked handle and the window's last input modality (keyboard) to apply the existing `kit::ring`. No new state, kit change or snapshot override.

## Verification

Four tests in `crates/docket-window/src/input_tests/divider.rs` failed on unchanged window code: accent on hover, foreground on click, mid-drag and release. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 cargo test -p docket-window --locked divider` then passed 21/21. At 1198 the tests sample all eight gap pixels at y350, query GPUI's cursor on hover and drag, check F6 and Tab (Shift-Tab away, then Tab back), both arrow keys, Escape, and a saved 716 px split restored after a 658 px restart with no divider.

Inspected the four `Request::Shot` captures with capture_motion in `builds/docket-4kb.26/evidence/divider-hover-1198/{before,after}.png` and `builds/docket-4kb.26/evidence/divider-drag-1198/{before,after}.png`. The only changed pixels in those pairs are the old 1 px lines at x779 and x716, y58–617 (2× scale). Both after images match the live headless frames pixel for pixel. No layout shift or leftover paint. The synthetic Board/Questions data differs from the mockup's List/Your steps.

**Before drag caveat:** Shot creates a new window without the original pointer focus, so its before image shows the line but not the original blue bar. For the full visual comparison use `divider-drag-1198/live-before.png` and `live-after.png` alongside the requested shots. The live before frame shows the blue bar. Hover live and Shot agree. The cursor is not in the PNGs.

## Standards

Reviewed against 34672225a513a1627368135e02a238eb3e3cafe9. Fixed two Clippy arithmetic findings in the frame helper with saturating integer offsets. No suppressions or open findings. Excluded merged PR #255's Mac scripts and docs from review; the branch adds only the two divider files relative to d1c1155.

## Spec

No open findings. Kept the keyboard ring distinct from the active pane edge. Verified the owner's Cursor only answer from the read-only question record rather than invoking a prohibited question command.

## Risk

No open findings. Hover had no persistence effect. The machine still commits only on release/reset; `only_release_and_reset_commit_the_split`, `divider_release_saves_width_without_leaving_a_ring` and `divider_remembers_share_and_double_click_resets_it` passed. No wire, public API, shared config, concurrency or storage format changes.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0 after the test arithmetic fix. Log: `/tmp/docket-4kb26-final.log`.

```
test result: ok. 576 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 99.40s
advisories ok, bans ok, licenses ok, sources ok
text guard ok (957 tests, 0 expectations)
Ran 10 tests in 0.245s
OK
Ran 3 tests in 0.000s
OK
```

Main checkout `docket check`: valid, no errors, 39 unrelated warnings. `git diff --check` clean.

## Not verified

No physical mouse, native OS cursor rendering or installed build check. Only GPUI headless windows with synthetic state. Publication and installation remain with the coordinator.

## Try it

After coordinator installation, open both panes. Hover over the gap, click, then drag and release. Only the resize cursor should appear; no line or outline should remain. Drag again and press Escape to restore the previous width. Press F6, then Shift-Tab and Tab back: the keyboard ring should return and Left/Right should move the divider 10 px. Narrow the window to 658 px and widen it again; the split should return.

Native window, no browser checks: preview unit, owner, URL, walkthrough JSON, database seed, recording and video not applicable.
