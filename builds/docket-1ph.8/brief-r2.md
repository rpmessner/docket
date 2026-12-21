# Brief: docket-1ph.8

## This build
- Ticket: docket-1ph.8
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/reviewdesk on design/docket-1ph.8-review-desk
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): reviewdesk
- Base: ee9052ddaa91e9a4fefb92d3f67f156688522182
- Report: ~/dev/utils/docket/builds/docket-1ph.8/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round 2 for docket-1ph.8: the owner picked the Review desk direction (docket-q-9509c50471fee74b) for the right-hand panel. Draw Review desk properly so the owner can approve the exact pictures before any build. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-1ph.8` and `docket question show docket-q-9509c50471fee74b` in `~/dev/utils/docket` (the seven concepts and the Review desk picture the owner picked; its notes say what the panel must still do).
- Round 1's work on `design/docket-1ph.8-panel-rethink` (worktree `~/dev/utils/panelrethink`) and its report under `builds/docket-1ph.8/`: reuse its fixture and capture setup.
- The right-hand panel code in `crates/docket-window` at the integration tip (Needs you, Decisions, Work approvals, Pull requests, History, Your steps, document reader), so every current action has a place.


## Tickets
docket-1ph.8

## Skills
- `prototype` on branch `design/docket-1ph.8-review-desk`; `design-pack` (UI view, with the states each screen shows); `ux-critique` on every picture before sending; `ui-patterns` for empty, loading and error copy.
- `verify-before-claiming`.


## Decisions already made
- Direction is fixed: Review desk (queue on the left of the panel, the open item on the right, act without losing your place). Don't re-open the choice between concepts.
- Picture, at 1198 dark and 658 light with made-up data in private headless Sway: each kind of item open in the desk (design question with pictures, confirm, text question, owner step, pull request, work approval); switching the queue between kinds; History; the empty desk; and the narrow layout. Before = today's panel for the same data.
- Include a short table in the report: every action the current panel offers and where it lives in Review desk, so nothing is lost. Flag any action with no home as a question.
- Where a real sub-choice remains (for example how the narrow layout collapses), give at most two named options for that state only; otherwise one option per state.
- The owner noted that a set-aside question still showed under Open: show where set-aside items live.
- At most 16 images, each a distinct file: .pi/design/docket-1ph.8/<state>/<option>.png plus before.png per state. Send me the folder; I publish them. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-1ph.8 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-1ph.8 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.8 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/reviewdesk. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
