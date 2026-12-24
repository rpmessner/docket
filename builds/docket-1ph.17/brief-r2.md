# Brief: docket-1ph.17

## This build
- Ticket: docket-1ph.17
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.17-tooltip-design on design/docket-1ph.17-tooltip
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.17-tooltip-design
- Base: 12579cc532342c47ba0bf1d88511fe48c7b8ae18
- Report: ~/dev/utils/docket/builds/docket-1ph.17/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Second design round for docket-1ph.17. The owner answered the first round (docket-q-1bd4ac4ac2f7d9f9, pictures in builds/docket-1ph.17/report.md): "Maybe we can have the reason be in a tooltip instead." So: keep one short line on the card and put the reason in a tooltip on it. Show the owner, in pictures, the message the window gives when a chat starts but can't be brought to the front, saying what really went wrong: Herdr still opening after the wait, the terminal exiting, or a Herdr error (with its reason). The owner confirmed focus works on current code (docket-q-1102403d2f0747ff), so only the message changes. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-1ph.17` in `~/dev/utils/docket`.
- `crates/docket-window/src/issue_chat.rs` (`focus_until`, `focus_once` and the failure message) and the ticket's notes.


## Tickets
docket-1ph.17

## Skills
- `prototype` on this throwaway branch; `ux-critique` on the result; `ui-patterns` for any wording.
- `verify-before-claiming`.


## Decisions already made
- One option unless a real alternative exists; then at most two, and say which you recommend.
- States, each at 1198 dark and 658 light where the change shows, plus `before.png`: the card with the short line (no tooltip), then the tooltip open for each cause (still opening, exited, Herdr error with its text). Before: today's single generic message. Name the option folders tooltip.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-xg4.49 and docket-1ph.16 real builds; also docket-nwi.55 (slots), docket-e7x.10 and docket-e7x.9 (updater scripts), and design rounds docket-1ph.16, docket-1ph.17, docket-xg4.49, docket-xg4.50.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-1ph.17/<change>/<option-slug>.png`, one folder per state and width, with `before.png` in each. Crop tightly to the part that matters. At most 16 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-1ph.17 images] <folder>` with one line per picture to t5cg.
- Once I return the pinned commit, add one `Image:` line per picture in the order I give and send `[docket-1ph.17 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.17 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.17-tooltip-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
