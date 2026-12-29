# Brief: docket-1ph.16

## This build
- Ticket: docket-1ph.16
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.16-timeout-design on design/docket-1ph.16-answer-timeout
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.16-timeout-design
- Base: 12579cc532342c47ba0bf1d88511fe48c7b8ae18
- Report: ~/dev/utils/docket/builds/docket-1ph.16/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-1ph.16. Show the owner, in pictures, how an answer whose notice timed out reads: the warning names the question by its title and the terminal the notice went to, and a timed-out (uncertain) send offers Resend or Dismiss wherever the answered question shows, including Review desk -> History -> Answered questions. Today it says only 'Answers waiting for <repo>: 1. Choose Resend in Questions' and the '!' can't be cleared. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-1ph.16` in `~/dev/utils/docket`.
- `crates/docket-window/src/wake.rs` (around line 355, the warning), `crates/docket-window/src/control.rs` (`undelivered_answers`), the Answered history rows (`crates/docket-window/src/answered/`), and the ticket's note from the Mac session.


## Tickets
docket-1ph.16

## Skills
- `prototype` on this throwaway branch; `ux-critique` on the result; `ui-patterns` for any wording.
- `verify-before-claiming`.


## Decisions already made
- One option unless a real alternative exists; then at most two, and say which you recommend.
- States, each at 1198 dark and 658 light where the change shows, plus `before.png`: the warning for one timed-out answer (with the question title and target terminal); the answered row in History with Resend and Dismiss; the same row after Dismiss (no '!'). Before: today's warning and today's plain answered row.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-nwi.55 (slots), docket-e7x.10 and docket-e7x.9 (updater scripts), and design rounds docket-1ph.16, docket-1ph.17, docket-xg4.49, docket-xg4.50.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-1ph.16/<change>/<option-slug>.png`, one folder per state and width, with `before.png` in each. Crop tightly to the part that matters. At most 16 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-1ph.16 images] <folder>` with one line per picture to t5cg.
- Once I return the pinned commit, add one `Image:` line per picture in the order I give and send `[docket-1ph.16 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.16 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.16-timeout-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
