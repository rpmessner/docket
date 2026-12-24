# Brief: docket-xg4.51

## This build
- Ticket: docket-xg4.51
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.51-epic-label on design/docket-xg4.51-epic-label
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.51-epic-label
- Base: 2191c49974a0d1277c522e46c9466e48ee88a238
- Report: ~/dev/utils/docket/builds/docket-xg4.51/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-xg4.51. Show the owner, in pictures, the footer's epic coordinator button between about 600 and 660 px saying something readable instead of 'Focus … coordinator' or 'Focus Atl… coordinator' (with doubled spaces). docket-xg4.50's round already sketched one option: switch to the word 'epic' (the narrow-window rule) wherever the title doesn't fit, full title in the tooltip. Its pictures are pinned on `pr-assets` at cfaaf36e under `docket-xg4.50/focus-600-dark`, `focus-620-dark`, `focus-658-light` and `start-658-light` (see `builds/docket-xg4.50/report.md`); recapture that option on current main and add a second only if it's a real alternative. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.51` in `~/dev/utils/docket`.
- the coordinator button label in the footer (`footer`/`local_footer` in `crates/docket-window/src/view.rs` and the coordinator control it calls) and `builds/docket-xg4.50/report.md`.


## Tickets
docket-xg4.51

## Skills
- `prototype` on this throwaway branch; `ux-critique` on the result; `ui-patterns` for any wording.
- `verify-before-claiming`.


## Decisions already made
- One option unless a real alternative exists; then at most two, and say which you recommend.
- States, each at 1198 dark and 658 light where the change shows, plus `before.png`: Focus and Start at 600, 620 and 658 px, with a long made-up epic title. Before: today's ellipsis.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-nwi.57 (publishing; slots), and design rounds docket-xg4.51 and docket-xg4.52 (both footer).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-xg4.51/<change>/<option-slug>.png`, one folder per state and width, with `before.png` in each. Crop tightly to the part that matters. At most 16 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-xg4.51 images] <folder>` with one line per picture to t5cg.
- Once I return the pinned commit, add one `Image:` line per picture in the order I give and send `[docket-xg4.51 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.51 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.51-epic-label. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
