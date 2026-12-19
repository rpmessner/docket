# docket-a05 report: design round (mockups only), round 2

Status: **partial**. Mockups are done and published at pr-assets `256e6e5c30fbb8a713f87089dea50132b0e91b39`; the Image lines below are pinned to that commit. The final gate is **blocked** by a failing test (see Gate). The closeout gate list was not run, so there is no passing HEAD.

## Summary
- Three options, each with the same states at 1198 dark:
  - **A `pill`**: reuses the update pill slot beside Local. Amber tone (picked, "Relaunch: CLI is newer") beside a green tone for comparison.
  - **B `strip`**: a band under the whole header. "The CLI is newer than this window." plus "Relaunch to update".
  - **C `tab`**: an amber marker at the Local tab's corner. Resting = marker only. Click opens a popover card; an outside press (or Esc) closes it. The resting state never covers the tab row.
- Round-2 changes from the coordinator: C's card no longer covers the tab row at rest; B's copy says "relaunch" once; A shows the amber warning tone beside green; B and C now have the older and unknown pictures at 1198 dark.
- The CLI warning line is plain text in the pack (one line on stderr, only when the running window is older than the CLI).

## Evidence
Published at pr-assets `256e6e5c30fbb8a713f87089dea50132b0e91b39` (rpmessner/docket), rearranged by the coordinator as `docket-a05/<change>/<option>.png`. Pictures were rendered by `docket ui shot` from a window built on the mockup branch, on a headless sway with isolated XDG dirs and made-up data. Options: pill (amber tone), strip, tab. For tab at newer-dark-1198 the coordinator used the open popover; the resting marker is the `marker-rest-dark-1198` change.

Evidence order and pinned images:

1. Baseline, cleared after relaunch (before):
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/newer-dark-1198/before.png?raw=true
2. CLI newer, 1198 dark, pill:
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/newer-dark-1198/pill.png?raw=true
3. CLI newer, 1198 dark, strip:
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/newer-dark-1198/strip.png?raw=true
4. CLI newer, 1198 dark, tab (popover open):
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/newer-dark-1198/tab.png?raw=true
5. CLI newer, 658 dark, pill:
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/newer-dark-658/pill.png?raw=true
6. CLI newer, 658 dark, strip:
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/newer-dark-658/strip.png?raw=true
7. CLI newer, 658 dark, tab (popover open):
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/newer-dark-658/tab.png?raw=true
8. Window newer than CLI, 1198 dark, pill:
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/older-dark-1198/pill.png?raw=true
9. Window newer than CLI, 1198 dark, strip:
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/older-dark-1198/strip.png?raw=true
10. Window newer than CLI, 1198 dark, tab (popover open):
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/older-dark-1198/tab.png?raw=true
11. Window revision unknown, 1198 dark, pill:
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/unknown-dark-1198/pill.png?raw=true
12. Window revision unknown, 1198 dark, strip:
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/unknown-dark-1198/strip.png?raw=true
13. Window revision unknown, 1198 dark, tab (popover open):
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/unknown-dark-1198/tab.png?raw=true
14. Tab resting marker only, CLI newer, 1198 dark:
Image: https://github.com/rpmessner/docket/blob/256e6e5c30fbb8a713f87089dea50132b0e91b39/docket-a05/marker-rest-dark-1198/tab.png?raw=true

Also on the mockup branch (not published, not pinned): the amber-vs-green pill comparison (`pill/green-newer-dark-1198.png`), the strip light-theme picture, and the 658 resting marker (`tab/newer-rest-dark-658.png`). They are in `.pi/design/docket-a05/` in the worktree.

Design pack: `~/dev/utils/docket/builds/docket-a05/evidence/design-pack.md`. Mockup commits on `design/docket-a05-revision-warning`: `ee8c2188`, `6f3f34ad` (throwaway, not for merge).

## Merge Danger
- `design_mock.rs` reads env vars in the render path, and `theme.rs::for_appearance` forces light when `DOCKET_DESIGN_THEME=light`. Both are for mockups only and must not be merged.
- The branch is not proposed for merge. The build needs a fresh branch.

## Review notes
- **Standards** (`clippy --all-targets` for `docket-window`, `cargo fmt --check`): clean on round 2.
- **Spec** (docket-a05 "How to check"): the mock shows the states but does not detect them; real detection, relaunch wiring and the CLI line are build work, not done here.
- **Risk**: env-driven render overrides in production code paths (mock only). The theme override touches shared theme resolution. Both are noted above and are not for merge.
- **Open, design**:
  - Ordering. SHAs cannot tell which revision is newer. The install receipt `generation` can. Without it, the copy should say "different revisions", not "newer". This changes what gets built, so I did not decide it; it needs your answer.
  - A's wording: "Relaunch: CLI is newer" vs B/C "Relaunch to update". Pick one.
  - C's marker straddles the Local tab's top-right corner at 658 px. Confirm it reads as a badge.
- **Noted, not changed**: at 658 px the footer's "No coordinat…" truncates on the base too.
- Unverified: the older and unknown states of the real detection logic (not built); light theme for A's amber tone (not pictured).

## Gate
Ran `closeout.py gate docket-a05 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` under the shared flock. It failed at the test step:

```
FAIL: test_undo_dry_run_makes_no_changes_and_cli_refuses_non_root_apply (test_agent_user.UndoTests.test_undo_dry_run_makes_no_changes_and_cli_refuses_non_root_apply)
AssertionError: 2 != 0 : error: refusing undo while agent has running processes: dbus-daemon(3456165), gnome-keyring-d(3456171), dbus-daemon(3659328), gnome-keyring-d(3659334), bash(3853781)
```

This is the user's own session processes on this machine, not my diff (the diff touches only `docket-window` UI code, and the Rust clippy and fmt checks pass). I did not kill those processes. Log: `builds/docket-a05/gate-fail-1.log`. Next step: run the gate again on a machine (or session) with no agent processes running, or the owner decides about the test.

Closeout gate list after the final commit: not run (depends on a passing gate).

## Try it
Not applicable: mockups only, no product build run for the user. The scratch window was stopped and the scratch sway exited. Nothing is left running for the coordinator.

## Terminals
No `hc` terminals were started; no child sessions. Nothing to `hc kill`.

## Discovered work (not created here)
- Revision generation in `docket ui state` (or equivalent) so the window can say "newer/older" with confidence.
- The footer truncation at 658 px ("No coordinat…"), present on the base.
