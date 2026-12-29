# Brief: docket-xg4.42

## This build
- Ticket: docket-xg4.42
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.42-footer-condense on feat/docket-xg4.42-footer-condense
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.42-footer-condense
- Base: 83131006d8cfdb908ba8706aca3f9f0b32d80c18
- Report: ~/dev/utils/docket/builds/docket-xg4.42/report-r6.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick **Condense** for the narrow footer (docket-q-2aebe0f881676580): at narrow widths the footer stays one row and no control is cut. Check-ins shrinks to its icon and the right-hand text shortens to '1 running'. The wide footer does not change. Ticket: docket-xg4.42 (`docket show docket-xg4.42`, including both notes).


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-xg4.42-footer-condense merge --no-ff -m "chore(docket-xg4.42): merge main into feat/docket-xg4.42-footer-condense" origin/main`. Use exactly that title, because publish's review check rejects any other. If the only conflict is your own `tickets/docket-xg4.42.md` and your side differs from main's only in its `stage:` line, take main's side (`git checkout --theirs` that file, then `git add` it) and say so in the report. Any other conflict: stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-xg4.42/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-xg4.42/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-xg4.42 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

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
docket-xg4.42 docket-q-3fa1059f38997d80 f7a39cfd7c9027814da8f9323b1ad54f539d5e3ddb606fe5eed4a03dc186662c One row, shorten the title

## Done when
- No control is cut in a width sweep from 1198 px down to the window's minimum, with and without a coordinator row and the stalled chip, in the epic-focused footer too, at dark and light. Tests cover the switch point and the 900 px Focus case.
- Final evidence: native captures in private headless Sway, made-up data, footer only. For each of the five change keys, Before is at the `main` you branched from and After is at your final head, at the same crops as the picked pictures. Compare each After with the picked `condense.png` using `magick compare -metric AE`, and explain any differing pixels under their own heading. Write `~/dev/utils/docket/builds/docket-xg4.42/evidence/manifest.json` with one row per change key (`change` as `docket-xg4.42/<key>`, `before`, `after`), using plain distinct file names in that folder.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.42 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
- Report with a `Captured: <base full sha> <head full sha>` line, a `Visual change:` line per change key, and `## Review notes`. Send `[docket-xg4.42 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.42 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.42-footer-condense. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
