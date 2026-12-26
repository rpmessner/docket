# Brief: docket-xg4.50

## This build
- Ticket: docket-xg4.50
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.50-pill-design on design/docket-xg4.50-footer-pill
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.50-pill-design
- Base: 12579cc532342c47ba0bf1d88511fe48c7b8ae18
- Report: ~/dev/utils/docket/builds/docket-xg4.50/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-xg4.50. Find which footer control shows as an empty outlined pill (about 40 x 8 px, at the left of the footer beside 'Check-ins: 0 enrolled') and show the owner, in pictures, the footer with that control showing its words or not drawn. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.50` in `~/dev/utils/docket`.
- `footer` and `local_footer` in `crates/docket-window/src/view.rs`, `connection_controls` in `crates/docket-window/src/connection.rs`; the one-row layout from docket-xg4.42 stays. Reproduce the empty pill first and say in the report which control and state cause it.


## Tickets
docket-xg4.50

## Skills
- `prototype` on this throwaway branch; `ux-critique` on the result; `ui-patterns` for any wording.
- `verify-before-claiming`.


## Decisions already made
- One option unless a real alternative exists; then at most two, and say which you recommend.
- States, each at 1198 dark and 658 light where the change shows, plus `before.png`: the footer at the width and coordinator state that reproduces the pill, before and after; plus the narrowest supported width. Before: the reproduced empty pill.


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
- Save each picture as `.pi/design/docket-xg4.50/<change>/<option-slug>.png`, one folder per state and width, with `before.png` in each. Crop tightly to the part that matters. At most 16 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-xg4.50 images] <folder>` with one line per picture to t5cg.
- Once I return the pinned commit, add one `Image:` line per picture in the order I give and send `[docket-xg4.50 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.50 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.50-pill-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
