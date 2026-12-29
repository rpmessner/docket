# Brief: docket-xg4.42

## This build
- Ticket: docket-xg4.42
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.42-footer-condense on feat/docket-xg4.42-footer-condense
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.42-footer-condense
- Base: 83131006d8cfdb908ba8706aca3f9f0b32d80c18
- Report: ~/dev/utils/docket/builds/docket-xg4.42/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick **Condense** for the narrow footer (docket-q-2aebe0f881676580): at narrow widths the footer stays one row and no control is cut. Check-ins shrinks to its icon and the right-hand text shortens to '1 running'. The wide footer does not change. Ticket: docket-xg4.42 (`docket show docket-xg4.42`, including both notes).


## This round
Tip merge of main at 7a422b75ccd0770afece2a6110f3cbfde73ea1b8 into https://github.com/rpmessner/docket/pull/549 at 4a60de1da510d5c60bd722ace9ff4bf4dcb52e3a failed. Nothing was pushed.
Fix the failure in the build worktree and report again.

    git merge failed:
    Auto-merging crates/docket-window/src/builds.rs
    Auto-merging crates/docket-window/src/connection.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/connection.rs
    Auto-merging crates/docket-window/src/connection/initiative.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/connection/initiative.rs
    Auto-merging crates/docket-window/src/input_tests/footer_scope.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/input_tests/footer_scope.rs
    Auto-merging crates/docket-window/src/input_tests/kit/footer.rs
    Auto-merging crates/docket-window/src/input_tests/wake.rs
    Auto-merging crates/docket-window/src/view.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/view.rs
    Automatic merge failed; fix conflicts and then commit the result.
    Recorded preimage for 'crates/docket-window/src/connection.rs'
    Recorded preimage for 'crates/docket-window/src/connection/initiative.rs'
    Recorded preimage for 'crates/docket-window/src/input_tests/footer_scope.rs'
    Recorded preimage for 'crates/docket-window/src/view.rs'

## Read first
- `docket show docket-xg4.42` and `docket question show docket-q-2aebe0f881676580 --json` (the ask and `design_options.Condense`).
- The picked pictures, one per change key. Download each `after` (condense.png) and `before` from the question's `design_options.Condense` URLs; they're on the `pr-assets` branch at 26cd26b9. Change keys: `start-658-dark`, `start-658-light`, `epic-658-dark`, `epic-658-light`, `epic-900-dark`.
- The footer code in `crates/docket-window/` (find it from the Check-ins and Limit controls), plus the existing footer width and stalled-chip tests.
- The earlier design round's mockup work is on branch `design/docket-xg4.42-narrow-footer` (worktree `~/dev/utils/narrowfoot`) and `archive/proto/docket-xg4.42-footer-fit`. Read them for fixture ideas only, and merge neither.


## Tickets
docket-xg4.42

## Skills
- `tdd`: add window tests for the switch point (when Check-ins becomes its icon and the text shortens), for no clipping across a width sweep, and for the epic-focused footer where the stalled chip covered Focus at 900 px.
- `verify-before-claiming` before the report.


## Decisions already made
- Condense, as pictured. Never wrap to a second row.
- Decide the switch from the space actually available, not from a window-width constant, and say exactly when it switches.
- The icon-only Check-ins keeps the same action, stays keyboard focusable, and has a tooltip and an accessible name of "Check-ins".
- c9s.2's pick is Popover, so the footer gets no Resume button.
- In the epic-focused footer, the stalled chip must never cover Focus at any width.
- The owner hates tab bars: crop the captures to the footer only, with no tab bar in frame.
- Never put the owner's real name or real window in a capture; use made-up data.


## Scope and boundaries
In: how the footer fits its controls at narrow widths, in the start, coordinator-row, stalled-chip and epic-focused variants, at dark and light.
Out: what each control does; the wide layout; the coordinator button's behaviour (docket-mrx, waiting to publish, changes what that button starts: if your branch conflicts with it after it merges, merge main and keep both).
Running siblings: docket-xg4.47 (footer stalled-check tests, test-only), docket-mrx (footer coordinator button, waiting to publish), docket-nwi.51 (gate timing).
Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
docket-xg4.42 docket-q-2aebe0f881676580 f2677c85493197ea510f0af8afc3f8c061ccca972d47cf401717cd0bdc17eab7 Condense

## Done when
- No control is cut in a width sweep from 1198 px down to the window's minimum, with and without a coordinator row and the stalled chip, in the epic-focused footer too, at dark and light. Tests cover the switch point and the 900 px Focus case.
- Final evidence: native captures in private headless Sway, made-up data, footer only. For each of the five change keys, Before is at the `main` you branched from and After is at your final head, at the same crops as the picked pictures. Compare each After with the picked `condense.png` using `magick compare -metric AE`, and explain any differing pixels under their own heading. Write `~/dev/utils/docket/builds/docket-xg4.42/evidence/manifest.json` with one row per change key (`change` as `docket-xg4.42/<key>`, `before`, `after`), using plain distinct file names in that folder.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.42 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
- Report with a `Captured: <base full sha> <head full sha>` line, a `Visual change:` line per change key, and `## Review notes`. Send `[docket-xg4.42 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.42 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.42-footer-condense. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
