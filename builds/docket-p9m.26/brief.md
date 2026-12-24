# Brief: docket-p9m.26

## This build
- Ticket: docket-p9m.26
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.26-type-design on design/docket-p9m.26-project-type
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.26-type-design
- Base: d410f7c37eef79757698c2b721cc548ee17edde9
- Report: ~/dev/utils/docket/builds/docket-p9m.26/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-p9m.26. Show the owner, in pictures, where a project's type (Production, Personal, Prototyping) shows in the window and how the owner changes it, with each choice saying in plain words what a pull request needs before it merges, and a change away from Production stating that agents can then merge without the owner's Approve before it applies. The project picker, beside Park, is one candidate place; show a real alternative only if there is one. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-p9m.26` in `~/dev/utils/docket`.
- the ticket's Details (types come from skills `factory/factory.yaml`, not a fixed list), the project picker and Park control in `crates/docket-window/src/`, and `crates/docket-window/src/pulls/view/project_type.rs` (today's card label).


## Tickets
docket-p9m.26

## Skills
- `prototype` on this throwaway branch; `ux-critique` on the result; `ui-patterns` for any wording.
- `verify-before-claiming`.


## Decisions already made
- One option unless a real alternative exists; then at most two, and say which you recommend.
- States, each at 1198 dark and 658 light where the change shows, plus `before.png`: the control showing the current type for a made-up project; the open choice list with each type's plain-words requirement; the confirmation for a switch away from Production; a project with no type (shows Production) and one with an unknown type (shown as unknown, not a choice). Before: the picker today.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: none building right now (docket-ys4, docket-nwi.52 and docket-nwi.53 are paused on a skills fix).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-p9m.26/<change>/<option-slug>.png`, one folder per state and width, with `before.png` in each. Crop tightly to the part that matters. At most 16 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-p9m.26 images] <folder>` with one line per picture to t5cg.
- Once I return the pinned commit, add one `Image:` line per picture in the order I give and send `[docket-p9m.26 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.26 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.26-type-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
