# Brief: docket-fbu

## This build
- Ticket: docket-fbu
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-fbu on feat/docket-fbu-structure-needs-pictures
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): picsfirst
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-fbu/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-fbu: `docket question new` refuses a choice or multi question on a ticket with the design label when it has options and no image evidence, and the refusal names the next step (ask with --kind design and a capture for each option; a rough mockup is enough for a structure question).


## Read first
- `AGENTS.md`; `docket show docket-fbu` in `~/dev/utils/docket` (the blocks/passes examples are the spec).
- `crates/docket-cli/src/question.rs` and the existing design-question checks (how --kind design already validates evidence).


## Tickets
docket-fbu

## Skills
- `tdd` at the CLI seam: the ticket's 'blocks' and 'passes' examples as tests first.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Scope exactly as the ticket says: only choice and multi questions, only on tickets carrying the design label. Text, confirm and other kinds, and tickets without the label, behave as today. A --kind design question with one capture per option still passes.
- The refusal is one or two plain sentences naming the next step, in the same style as docket's other question refusals.
- The design-pack skill edit is the skills coordinator's, not yours; I've routed it.
- Nothing a user sees changes in the window. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-fbu --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-fbu report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-fbu --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-fbu. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
