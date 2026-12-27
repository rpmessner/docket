# Brief: docket-m0e

## This build
- Ticket: docket-m0e
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-m0e-step-note-wrap on fix/docket-m0e-step-note-wrap
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-m0e-step-note-wrap
- Base: d02f13f66a3dc0b55b537eb8b63d813c083ed621
- Report: ~/dev/utils/docket/builds/docket-m0e/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-m0e: on a step card with numbered actions, a long intro note wraps inside the card like the other lines, instead of running past the card's right edge.


## Read first
- `AGENTS.md`; `docket show docket-m0e` in `~/dev/utils/docket`.
- `crates/docket-window/src/steps/rich.rs` around `rich_content` (line ~370): the branch for exactly one intro note and no pictures puts the note in the action-count row as a plain `div()` with no width limit. Two or more notes go through `annotate` and wrap.
- Every caller of `rich_content`.


## Tickets
docket-m0e

## Skills
- `tdd`: a window test draws an opened step card with actions, one long intro note (about 190 characters) and no pictures, at narrow and wide widths; the whole note stays inside the card and takes more than one line. It fails before the fix. A short note still sits beside the action count.
- `diagnosing-bugs` (reproduce it in the test first), `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Keep the current look; only the wrapping changes. Check the same card in every place that uses `rich_content`.


## Scope and boundaries
- docket-window only. Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only.
- Running siblings: docket-n0r.6, docket-n0r.7, docket-n0r.9 (settings and ticket page in the window), docket-n0r.13, docket-n0r.15.


## Browser checks
None.


## Design
Specified: the owner described the look
> visual defect on some cards

## Done when
- The test above fails before the fix and passes after.
- Captures before (cached `origin/main` build) and after of the opened step card with a long intro note, at wide and narrow widths, same theme and made-up data, in a private headless Sway. Write `builds/docket-m0e/evidence/manifest.json` with change `docket-m0e/long-note`.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-m0e --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the cause, the test, the captures, `Captured: <base> <head>` and `## Review notes`. Send `[docket-m0e report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-m0e --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-m0e-step-note-wrap. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
