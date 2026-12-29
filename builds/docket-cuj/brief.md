# Brief: docket-cuj

## This build
- Ticket: docket-cuj
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-cuj-menu-arrows on design/docket-cuj-menu-arrows
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-cuj-menu-arrows
- Base: 72d3ad7662d28d4fcd24d9de359dd894ee4e8f97
- Report: ~/dev/utils/docket/builds/docket-cuj/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-cuj. Show the owner, in pictures, the Projects menu opened from "Projects · N running" with its place numbers, order arrows and type button back beside the "N running" labels, and how hidden running projects and saved order combine. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-cuj` and `docket show docket-ism` in `~/dev/utils/docket`.
- `project_menu` and `open_running_picker` in `crates/docket-window/src/view/picker.rs`: the arrows and type button show only when `menu.first` is empty, and `open_running_picker` fills `first` with hidden running projects (merged in #600). The footer's running count, which opens the same list.


## Tickets
docket-cuj

## Skills
- No tests: a throwaway prototype.
- `prototype` on this throwaway branch; `ux-critique` on the result; `ux-laws` for the row's spacing.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Saved order and "hidden running first" can't both hold while the arrows work. Option A (recommended by the ticket): keep saved order and rely on the "N running" label to show which projects are running. Option B only if a real alternative exists (for example running projects pinned at the top with arrows still moving within saved order); at most two options, say which you recommend.
- Leave alone: the count on the Projects button, the "N running" labels, the shorter "+N more need you" list, how order decides which builds start first.
- One row per project: running label, place number, arrows, type, Park and Pin must fit, in narrow and wide windows.
- States, each at 1198 dark and 658 light: the menu opened from "Projects · N running" today (`before`), and with each option; the menu from the footer's running count if it changes.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-yxv (Graph lines), docket-n0r.2 (settings CLI), docket-s24.1/.2/.3 (GitHub reads).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-cuj/<change>/<file>.png`, one folder per state and width. Every PNG basename is unique across all folders (for example `before-menu-1198.png`, `a-menu-1198.png`). Crop tightly to the menu. At most 12 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-cuj images] <folder>` with one line per picture to the coordinator.
- Once the coordinator returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-cuj report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-cuj --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-cuj-menu-arrows. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
