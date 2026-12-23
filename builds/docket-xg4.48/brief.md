# Brief: docket-xg4.48

## This build
- Ticket: docket-xg4.48
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.48-backlog-design on design/docket-xg4.48-backlog-muted
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.48-backlog-design
- Base: 80a001c7fc96bca99fc5d637671fe9bf0a8140eb
- Report: ~/dev/utils/docket/builds/docket-xg4.48/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.48. Show the owner, in pictures, the Graph with Backlog tickets muted and labelled Backlog instead of red Blocked, with red kept for real blockers and holds. He described the look: "Backlog tickets look muted and say Backlog, and red is only for real blockers or holds." The round captures that, not new styles. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.48` in `~/dev/utils/docket`.
- `crates/docket-core/src/graph.rs` `eligibility_with_parent` (falls through to `State::Blocked` for `is_backlogged()`), and the Graph's state colours and legend in `crates/docket-window/src/theme.rs` (Muted is "Backlog, draft and inactive work").
- How the Board shows Backlog today, so the Graph matches it.


## Tickets
docket-xg4.48

## Skills
- `prototype` on this throwaway branch; `ux-critique` on the result; `ui-patterns` for the label.
- `verify-before-claiming`.


## Decisions already made
- One option, matching the owner's words: a muted card with a "Backlog" state label, using the legend's Muted colour. Add a second option only if the muted card can't be told apart from Closed or Ready; then show both.
- States, each at 1198 dark and 658 light, plus `before.png` (today: red Blocked):
  - an epic with several Backlog tickets and one ticket with an open blocker, so muted and red are side by side;
  - a Backlog ticket that also has an open blocker: say in the report which wins, and show it.
- In the report, say which other readers of the graph `State` (filters, counts, legend) must change.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. If an "Issue chat unavailable" banner shows, seed launcher.json only in the fixture's temporary home as `{"version":1,"issue_chat":true,"executable":"<resolved path of the fixture's coordinator-start>"}`. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Siblings: docket-c9s.9 (Graph keyboard focus, real build) touches the Graph too; don't merge it.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-xg4.48/<change>/<option-slug>.png`, one folder per state and width, with `before.png` in each. Crop tightly to the cards that matter. At most 16 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-xg4.48 images] <folder>` with one line per picture.
- Once I return the pinned commit, add one `Image:` line per picture in the order I give and send `[docket-xg4.48 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.48 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.48-backlog-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
