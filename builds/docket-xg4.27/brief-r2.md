# Brief: docket-xg4.27

## This build
- Ticket: docket-xg4.27
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/ledger on feat/docket-xg4.27-withdrawn-ledger
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): ledger
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-xg4.27/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-xg4.27 as the owner picked: Ledger, so withdrawn questions move to Answered as flat history rows; expanded, Recommended sits beside its option; All and Withdrawn are grouped as the two broad views.


## Read first
- `AGENTS.md`; `docket show docket-xg4.27` and `builds/docket-xg4.27/report.md` (the Ledger pictures, every pictured state, and the note to keep the Answered column guides) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-xg4.27/`.


## Tickets
docket-xg4.27

## Skills
- `tdd`: pin each pictured state in a rendered window test first, failing on the tip.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Ledger on docket-q-fff66927cea31b30. Keep the Answered column guides. Build only what's pictured; anything else stays as it is and goes in report.md's open list.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- d9w (Needs you tab, queued) will later merge decision tabs; don't restructure tabs here.
- For the PR, capture before/after pairs per approved change key (see the question's design options): before on the integration tip you last merged, after on your head, into builds/docket-xg4.27/evidence/compare/<key>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.27 docket-q-fff66927cea31b30 87175d7ca91499ee6bc66494d3b4ca4874408b44096d43447cdb2df92819793b Ledger


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.27 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.27 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.27 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/ledger. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
