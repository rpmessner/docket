# Brief: docket-c9s.1

## This build
- Ticket: docket-c9s.1
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/sendback on feat/docket-c9s.1-send-back
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): sendback
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-c9s.1/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
When the owner sends research back (a review question answered send_back), docket stalled --json and ready --go --json carry it on the ticket's row (the answered review question ID and the report or round it reviewed), and the reviewed report is no longer listed as unreported. Exactly the ticket's How to check.


## Read first
- tickets/docket-c9s.1.md
- crates/docket-core: stalled (stalled/board.rs unreported, needs_attention, accounted), ready --go rows (pickup, stale_claim), and question records of kind review (answer.review.decision)
- tickets/docket-aig.md (the pending rethink of 'stalled'; don't pre-empt it)
- AGENTS.md


## Tickets
docket-c9s.1

## Skills
- tdd
- verify-before-claiming


## Decisions already made
- Add one optional field, for example send_back: {question, reviewed}, to the stalled ticket row and the ready --go row; absent when there's no send-back. Don't rename or remove existing fields.
- A report counts as reviewed when an answered review question's evidence names it; a newer report than that makes the row unreported again.
- Text output gets one short line saying research was sent back and naming the question.
- Tests at the CLI seam with a scratch docket: send_back present and old report not unreported; after a new report, unreported again; no send-back, unchanged output.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.1 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-c9s.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/sendback. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
