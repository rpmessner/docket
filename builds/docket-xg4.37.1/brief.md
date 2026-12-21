# Brief: docket-xg4.37.1

## This build
- Ticket: docket-xg4.37.1
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-xg4.37.1 on feat/docket-xg4.37.1-slot-lane
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): slotlane
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-xg4.37.1/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-xg4.37.1 as the owner picked (Separate Slot wait lane): on the Board, a ticket with Go that's waiting for a build slot sits in its own Slot wait lane, not in Blocked beside tickets held for the owner. Match the picked picture at 1198 dark and 658 light.


## Read first
- `AGENTS.md`; `docket show docket-xg4.37.1` in `~/dev/utils/docket`.
- The picked option's pictures in docket-q-5b216376968ba4f5 (`docket question show docket-q-5b216376968ba4f5 --json`) and the design round's records in `builds/docket-xg4.37/` and `~/dev/utils/docket-assets/docket-xg4.37.1/`.
- The Board's lane code (pickup_rows) and docket-xg4.37's merged status words (#463).


## Tickets
docket-xg4.37.1

## Skills
- `tdd` at the Board's rendered input tests.
- `ux-critique` on your captures against the picked picture.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Build exactly the picked change, board-slot. Lane order, counts and the empty-lane behaviour follow the picture and the existing lanes; if the picture doesn't say, match how Blocked behaves and list it under 'Differs from the pictures'.
- Leave the other status words (xg4.37) and xg4.24's marks alone.
- Native before/after captures with made-up data in private headless Sway at the current tip and your head, in builds/docket-xg4.37.1/evidence/board-slot/{before,after}.png at 1198 dark and 658 light with a manifest.json; put 'Captured: BASE HEAD' in report.md. Don't reuse the question's file names.
- The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.37.1 docket-q-5b216376968ba4f5 554488b921eac425f796e24182cfca82f8949148f208b0d646e6d37544d1ffe3 Separate Slot wait lane


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.37.1 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.37.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.37.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.37.1. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
