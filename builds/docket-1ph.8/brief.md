# Brief: docket-1ph.8

## This build
- Ticket: docket-1ph.8
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/panelrethink on design/docket-1ph.8-panel-rethink
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): panelrethink
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-1ph.8/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
First design round for docket-1ph.8: a ground-up rethink of the whole right-hand decisions panel. Draw at least six clearly different whole-panel concepts as rough mockups, not variations of one idea, starting from what the owner does there (read, decide, approve, do a step, look back at what is done) rather than from the existing tabs. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-1ph.8` in `~/dev/utils/docket`, especially all three owner notes of 2026-12-20 (scope change, the seven seed structures, 'more options').
- `docket question show docket-q-dd356fea552f1000 --json`: his earlier words-only pick; it is an input, not a decision.
- The panel as it is: the Needs you tab from docket-d9w (PR 451) is the base; docket-1ph.7 for how it grew; the six old tabs and every action they held.


## Tickets
docket-1ph.8

## Skills
- `prototype` on branch `design/docket-1ph.8-panel-rethink`; `design-pack`; `ux-critique` on every concept; `ux-laws` and `information-architecture` thinking for the structures; `ui-patterns` for empty and busy states.
- `verify-before-claiming`.


## Decisions already made
- Realistic amount of real work: use a scratch copy of this repo's own public records (docket tickets, questions, steps, pulls at the tip), docket only, never another project's records and never the owner's running window. Fake GitHub/Herdr data is fine where needed.
- Rough is right for this round: native window or real styles, but structure over polish. Each concept says in one line where every old action lives (answer, Go, Approve, steps, To read, Done/Saved/Dismissed).
- Picture budget: one question holds at most 16 images. Plan 7 concepts at most, each as one wide 1198 dark and one narrow 658 light picture, plus one before at each width (16). If you have more than 7 strong concepts, tell me and I'll split them into two questions.
- Pictures go in .pi/design/docket-1ph.8/<change>/<option>.png plus before.png, with change keys like panel-1198-dark and panel-658-light. Send me the folder; I publish them. Report concepts, action map and your recommendation in builds/docket-1ph.8/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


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
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.8 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/panelrethink. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
