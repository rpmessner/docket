# Confirm in place, round 2

Captured: 404e9d7f13935e70cd0da2dd3704a87e75f7209c 737e24c9072089efb06fd824d10fed2082002147

Design: Specified: the owner described the look

Merged `origin/main` without conflicts or changes to the fix. The branch is committed and not pushed. A final fetch confirmed main still matches the captured base.

## Try it

On Graph, open Epic map, filter to Finished, and open an epic. Click Close epic. Confirm takes its top and right edge, Cancel sits to its left, and the question replaces the count. Click Cancel to restore the row. Narrow the window and try again: the question wraps on the left, and Tab reaches both buttons.

## Evidence

[Wide before](evidence/r2-wide-before.png) · [Wide after](evidence/r2-wide-after.png) · [Narrow before](evidence/r2-narrow-before.png) · [Narrow after](evidence/r2-narrow-after.png)

Both binaries used the normal dev profile, the same fictional Atlas fixture, theme and stub services, and private Sway. Confirm matched the original button's top and right edge at 1200 and 410 px. Nothing below the wide row moved, and Cancel restored the resting view pixel for pixel at both widths. [Extras](evidence/extra/r2/) show resting, cancelled, and keyboard-focused states, plus the [Home menu](evidence/extra/r2/after-home-menu.png) and [compact map tile](evidence/extra/r2/after-map-tile.png) confirmations. The unrelated issue-chat notice still clips at 410 px on both builds. No scratch window remains.

## Checks

All six `docket-window` Finished tests passed. `scripts/gate.sh` passed formatting and stopped at Rust 1.101 Clippy. A keep-going comparison found the same seven lint errors and one warning at the same locations on the new main and merged head.

The remaining gate steps passed separately: no-desktop build, 2,803 Rust tests, dependency policy, lint floor, text guard, 116 script tests, and 35 Mac script tests with one skip. The gate and tests used a private `TMPDIR` under `/var/tmp`, removed after the run. `docket check` found no errors.
