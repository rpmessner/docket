# Brief: docket-1ph.16

## This build
- Ticket: docket-1ph.16
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.16-timeout-build on feat/docket-1ph.16-answer-timeout
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.16-timeout-build
- Base: b0731817059d58c9b8c74145e63ee9b9914a483e
- Report: ~/dev/utils/docket/builds/docket-1ph.16/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build the owner's pick for docket-1ph.16, "Name the question and terminal (mockup)". When an answer's notice times out (`DeliveryError::Uncertain`), the footer warning names the question by its title and the terminal it went to (name and address, e.g. `docket-chat (t28)`); the answered row in Review desk -> History -> Answered questions keeps its columns and adds a line under them: "! May not have reached <terminal> · Resend · Dismiss"; Dismiss clears it and the '!'. Ticket: `docket show docket-1ph.16` (body and notes).


## This round
One fix against the picked pictures, then recapture at your final head.

1. The 1198 warning doesn't match the pick. The picked 1198 picture reads `"Default map layer" may not have reached docket-chat (t28)`; yours reads `docket-chat · "Default map layer" → docket-chat (t28)?`. Use the full sentence whenever it fits, and the terse `"Title" → target?` form only where the footer is too narrow (the 658 picture). Where the coordinator prefix would repeat the same terminal name as the target, leave the prefix out so the name doesn't show twice.
2. Recapture all six changes at your final head (not e8c504f8), same names, and set `Captured: <main> <final head>` and the manifest's head to match.

Keep everything else as it is. Rerun the final gate once, then send `[docket-1ph.16 report] PATH`.

## Read first
- `builds/docket-1ph.16/report.md` in the main checkout: the design round's findings, including the terse 658 warning. Its prototype is on branch `archive/design/docket-1ph.16-answer-timeout`; use it as a guide only and don't merge it.
- The picked design: `docket question show docket-q-4db1110f020b9ce0 --json`.
- `crates/docket-window/src/wake.rs` (~line 355, the warning), `crates/docket-window/src/control.rs` (`undelivered_answers`), `crates/docket-wire/src/lib.rs`, and the Answered history rows in `crates/docket-window/src/answered/`.
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-1ph.16

## Skills
- `tdd`, red first:
  - A timed-out send is kept apart from a refused or failed one: it shows the row line with Resend and Dismiss, and the warning names the question title and the target terminal.
  - Dismiss clears the row line, the warning and the '!' without a restart; Resend retries delivery.
  - A refused or failed send still counts as undelivered and warns as today, now with the question and terminal named.
- `verify-before-claiming`.


## Decisions already made
- Exactly as pictured, at both widths, including the terse 658 warning form shown in the pictures.
- Resend and Dismiss show wherever the answered question shows, including History.


## Scope and boundaries
In: the window's delivery state, warning text and Answered history row, with tests. Out: how notices are sent; docket-1ph.10's Review desk work.
Running siblings: docket-xg4.49 (withdrawn row in `crates/docket-window/src/answered/withdrawn.rs`), docket-nwi.56 (slot ask message). Expect overlap with docket-xg4.49 in `answered/`; keep your change narrow and say which files overlap. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
docket-1ph.16 docket-q-4db1110f020b9ce0 61d6711551a2df38c04ceaa5ec8c6dd933e6f6bac902da983a498c1046f636eb Name the question and terminal (mockup)

## Done when
- The tests above fail before and pass after.
- Recapture the six pictured changes with the same names (warning-1198-dark, warning-658-light, history-1198-dark, history-658-light, dismissed-1198-dark, dismissed-658-light), before = main and after = your head. Use a private headless Sway, made-up data, and launcher.json seeded only in the fixture home. Crop tightly, no header bar. Write `builds/docket-1ph.16/evidence/manifest.json` with absolute paths, and give `Captured: <main> <head>`.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.16 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the pictures, and `## Review notes`. Send `[docket-1ph.16 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.16 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.16-timeout-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
