# docket-xg4.49 report (round 3): merge main, recapture tighter

## What changed this round
- Merged cached `origin/main` (`f0b9d14a`, contains "Merge pull request #575") into the branch. No conflicts. Merge head: `ee317ee4ade48f2f4a72a425b1405de0d143a844`. No other code changes.
- Recaptured all five changes with before = `f0b9d14a` and after = this head, cropped from the filter chips down to the last row (the expanded picture runs to the panel bottom so the detail shows).
- Reran the final gate once.

Feature as before: in a split Answered panel under 500 px (`decision_width() < 500`) a withdrawn row is two lines, title cut with an ellipsis plus chevron, then ticket, pill and date; 60 px; wide layout and expanded detail unchanged. Files: `crates/docket-window/src/answered/withdrawn.rs`, test in `crates/docket-window/src/input_tests/answered.rs`. Overlap with docket-1ph.16 is now merged without conflict.

## Tests
Red before the change, green after: `input_tests::answered::narrow_withdrawn_row_stacks_title_over_facts` (red message `the title gets the row width, not 7px`; red/green shown in round 2). Existing wide-layout withdrawn tests still pass in the gate.

## Evidence
Captured: f0b9d14a47ba9e59f39e7d67f58d98aa525ff9bc ee317ee4ade48f2f4a72a425b1405de0d143a844

Method as round 2: private headless Sway, real `docket ui` window, made-up `ferry-*` fixture home with `launcher.json` seeded only there, real pointer clicks, `split 75`. The before binary is built from `f0b9d14a` (`withdrawn.rs` at main); the after binary from this head.

Manifest (list of rows, absolute paths): `~/dev/utils/docket/builds/docket-xg4.49/evidence/manifest.json`; files `before-NAME.png` and `after-NAME.png` in the same folder for narrow-long-1198-dark, narrow-short-1198-dark, narrow-long-1198-light, narrow-expanded-1198-dark, wide-658-light. wide-658-light is identical before and after (0 px differing). Fixture dates read "Withdrawn Dec 23"; the light theme is a made-up Latte-style palette.

## Final gate
`cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.49 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
Result: `gates fix/docket-xg4.49-withdrawn-narrow: ok` at `ee317ee4`. That one command is the listed gate and is recorded at this head. Gate terminal `t7sj` (ended).

## Review notes
- **Standards, Spec, Risk:** unchanged from round 2 (diff against the new base is the same two files); the merge brought no conflict in those files.
- **Unverified:** the light palette is made up, not an Omarchy theme. No pixel diff against the design-round mockups.
- **Discovered work:** none.
