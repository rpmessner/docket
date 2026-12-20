# Brief: docket-xg4.36

## This build
- Ticket: docket-xg4.36
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/idfont on feat/docket-xg4.36-id-font
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): idfont
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-xg4.36/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-xg4.36 as the owner picked: Ticket ID font, so the Board's outside-epic tickets show their IDs in the 12 px monospace ticket ID font like epic IDs, keeping their accent colour and 14 px line height.


## Read first
- `AGENTS.md`; `docket show docket-xg4.36` and `builds/docket-xg4.36/report.md` (the pictures; the throwaway prototype 7f9a6044 shows where the change goes in board/standalone.rs) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-xg4.36/`.


## Tickets
docket-xg4.36

## Skills
- `tdd`: a rendered window test that fails on the tip by finding a sans ID on an outside-epic row.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Ticket ID font on docket-q-abe3089f8bc79218. Use `Theme::ticket_id_cached`; rows must not change height at 658 or 1198.
- xg4.24 (#440, unmerged) changes Board card marks; don't touch marks or lanes.
- For the PR, capture before/after pairs per approved change: before on the integration tip you last merged, after on your head, into builds/docket-xg4.36/evidence/compare/<change>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.36 docket-q-abe3089f8bc79218 f0ad6830e9559bc0a72e4cfac708d958512b929a4d992df9857ecb22fd470ed6 Ticket ID font


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.36 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.36 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.36 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/idfont. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
