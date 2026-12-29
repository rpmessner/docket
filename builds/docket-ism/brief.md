# Brief: docket-ism

## This build
- Ticket: docket-ism
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-ism-hidden-tab-design on design/docket-ism-hidden-tab
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-ism-hidden-tab-design
- Base: d44c67202d60fee5dc895f059992eed7f761973c
- Report: ~/dev/utils/docket/builds/docket-ism/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-ism. Show the owner, in pictures, how the window tells them that a project whose tab is hidden (dropped because the window is too narrow) has builds running, and how one click or key press gets them to that project, or to builds by project from the footer's running count. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-ism` in `~/dev/utils/docket`.
- `fit_tabs` in `crates/docket-window/src/view/picker/shortcuts.rs`: the overflow button counts only hidden projects that need the owner. The project tabs in the top bar and the footer's running count.


## Tickets
docket-ism

## Skills
- No tests: a throwaway prototype.
- `prototype` on this throwaway branch; `ux-critique` on the result; `ui-patterns` for any wording; `ux-laws` for sizing in the tight top bar.
- `verify-before-claiming`.


## Decisions already made
- One option unless a real alternative exists; then at most two, and say which you recommend.
- The owner dislikes tab bars and one control doing two things. Don't add a second row or a new tab strip.
- Leave alone: which projects are pinned and their order, the count of things waiting on each tab, the slot limit and its menu.
- States, each at 1087 and 1198 dark and 658 light where the change shows, plus `before.png` (today: five pinned projects, the last one hidden with five running builds, footer saying 6 running): the top bar with the hidden-project running hint; what one click or key press opens or where it lands; the footer's running count if you use it as a route; a hidden project that both needs the owner and has running builds.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running sibling: docket-nwi.61 (a dead build agent stops counting as running; `crates/docket-core/src/herdr.rs`), if it gets its slot.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-ism/<change>/<option-slug>.png`, one folder per state and width, with `before.png` in each. Crop tightly to the part that matters. At most 16 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-ism images] <folder>` with one line per picture to the coordinator.
- Once the coordinator returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-ism report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-ism --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-ism-hidden-tab-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
