# Brief: docket-1ph.8

## This build
- Ticket: docket-1ph.8
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/reviewdesk on feat/docket-1ph.8-review-desk
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): reviewdesk
- Base: ee9052ddaa91e9a4fefb92d3f67f156688522182
- Report: ~/dev/utils/docket/builds/docket-1ph.8/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick for docket-1ph.8, **Review desk** (docket-q-9509c50471fee74b), as the new right-hand panel. Phase 1 (before any product code): draw Review desk in full detail and stop for the owner's approval of those pictures; phase 2 builds what they approve.


## Read first
- `AGENTS.md`; `docket show docket-1ph.8` and `docket question show docket-q-9509c50471fee74b` in `~/dev/utils/docket` (the seven concepts and the Review desk picture the owner picked; its notes say what the panel must still do).
- Round 1's pictures and notes in `builds/docket-1ph.8/evidence/` (the Review desk concept the owner picked); round 1's branch is archived as `archive/design/docket-1ph.8-panel-rethink`.
- The right-hand panel code in `crates/docket-window` at the integration tip (Needs you, Decisions, Work approvals, Pull requests, History, Your steps, document reader), so every current action has a place.


## Tickets
docket-1ph.8

## Skills
- `design-pack` (UI view, every state), `ux-critique` on each picture, `ui-patterns` for empty, loading and error copy (phase 1).
- `tdd`, `implement`, `code-review`, `verify-before-claiming` (phase 2).


## Decisions already made
- Phase 1 is a picture checkpoint: render the states below from real window code on your feat branch (or SVG mockups if the panel isn't buildable yet), send me the folder with `[docket-1ph.8 images] <folder>` and wait. I publish them and ask the owner; build nothing further until I send their answer.
- Direction is fixed: Review desk (queue on the left of the panel, the open item on the right, act without losing your place). Don't re-open the choice between concepts.
- Picture, at 1198 dark and 658 light with made-up data in private headless Sway: each kind of item open in the desk (design question with pictures, confirm, text question, owner step, pull request, work approval); switching the queue between kinds; History; the empty desk; and the narrow layout. Before = today's panel for the same data.
- Include a short table in the report: every action the current panel offers and where it lives in Review desk, so nothing is lost. Flag any action with no home as a question.
- Where a real sub-choice remains (for example how the narrow layout collapses), give at most two named options for that state only; otherwise one option per state.
- The owner noted that a set-aside question still showed under Open: show where set-aside items live.
- At most 16 images, each a distinct file: .pi/design/docket-1ph.8/<state>/<option>.png plus before.png per state.
- Phase 2: native captures with made-up data at 1198 dark and 658 light, before at the integration tip and after at your merged head; merge the current tip before the final capture. Until docket-nwi.31 lands, tests and gates run with a scratch XDG_RUNTIME_DIR and HC_SOCKET and no real hc on PATH; if the gate fails only on pull::observations::tests::records_pin_changes_..., rerun once.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-1ph.8 docket-q-9509c50471fee74b 0b8a6050c14eca24c86d5b9888eebd893eaedcd34b4561bdb9f57c5f95e26fbe Review desk


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.8 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-1ph.8 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.8 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/reviewdesk. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
