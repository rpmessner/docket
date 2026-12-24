# Brief: docket-xg4.49

## This build
- Ticket: docket-xg4.49
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.49-narrow-design on design/docket-xg4.49-withdrawn-narrow
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.49-narrow-design
- Base: 12579cc532342c47ba0bf1d88511fe48c7b8ae18
- Report: ~/dev/utils/docket/builds/docket-xg4.49/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-xg4.49. Show the owner, in pictures, a withdrawn question in Answered history in a narrow side panel (about 290 px) laid out like the answered rows beside it: title on the first line cut with an ellipsis, facts below, instead of one letter per line. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.49` in `~/dev/utils/docket`.
- `withdrawn_row` in `crates/docket-window/src/answered/withdrawn.rs` and the answered row layout beside it; the wide layout approved in docket-xg4.27 stays.


## Tickets
docket-xg4.49

## Skills
- `prototype` on this throwaway branch; `ux-critique` on the result; `ui-patterns` for any wording.
- `verify-before-claiming`.


## Decisions already made
- One option unless a real alternative exists; then at most two, and say which you recommend.
- States, each at 1198 dark and 658 light where the change shows, plus `before.png`: the narrow panel (about 290 px) with a withdrawn row between answered rows, a long title and a short one; the wide layout unchanged. Before: today's narrow panel.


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
- Save each picture as `.pi/design/docket-xg4.49/<change>/<option-slug>.png`, one folder per state and width, with `before.png` in each. Crop tightly to the part that matters. At most 16 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-xg4.49 images] <folder>` with one line per picture to t5cg.
- Once I return the pinned commit, add one `Image:` line per picture in the order I give and send `[docket-xg4.49 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.49 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.49-narrow-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
