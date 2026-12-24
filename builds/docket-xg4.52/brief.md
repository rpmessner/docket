# Brief: docket-xg4.52

## This build
- Ticket: docket-xg4.52
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.52-limit-clip on design/docket-xg4.52-limit-clip
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.52-limit-clip
- Base: 2191c49974a0d1277c522e46c9466e48ee88a238
- Report: ~/dev/utils/docket/builds/docket-xg4.52/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-xg4.52. Show the owner, in pictures, the all-projects footer at mid widths with every control fully inside the window. Today at 900 px the 'Limit for all projects: 10' button is clipped at the right edge (its border cut), found by docket-xg4.50's sweep. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.52` in `~/dev/utils/docket`.
- the all-projects footer layout in `crates/docket-window/src/view.rs` (`footer`) and the limit control; `builds/docket-xg4.50/report.md` for the sweep. Sweep 600-1198 px in 20 px steps first and say in the report every width that clips.


## Tickets
docket-xg4.52

## Skills
- `prototype` on this throwaway branch; `ux-critique` on the result; `ui-patterns` for any wording.
- `verify-before-claiming`.


## Decisions already made
- One option unless a real alternative exists; then at most two, and say which you recommend.
- States, each at 1198 dark and 658 light where the change shows, plus `before.png`: the all-projects footer at 900 px and at the other clipping widths you find, plus 1198. Before: today's clipped button.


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
- Save each picture as `.pi/design/docket-xg4.52/<change>/<option-slug>.png`, one folder per state and width, with `before.png` in each. Crop tightly to the part that matters. At most 16 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-xg4.52 images] <folder>` with one line per picture to t5cg.
- Once I return the pinned commit, add one `Image:` line per picture in the order I give and send `[docket-xg4.52 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.52 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.52-limit-clip. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
