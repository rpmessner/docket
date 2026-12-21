# Brief: docket-xg4.25

## This build
- Ticket: docket-xg4.25
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/prqueue on feat/docket-xg4.25-pr-queue
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): prqueue
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-xg4.25/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-xg4.25 as the owner picked: Inline labels, so the All projects Pull requests view reads as a decision queue: one Refresh with the oldest read, the waiting cards across repos oldest first, then sent-back cards grouped by repo, using the per-repo card with its status chip after the branch and thin group rules.


## Read first
- `AGENTS.md`; `docket show docket-xg4.25` and `builds/docket-xg4.25/report.md` (the Inline labels pictures, the coordinator findings, and every state pictured) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-xg4.25/`.


## Tickets
docket-xg4.25

## Skills
- `tdd`: pin each pictured state in a rendered window test first; the first must fail on the tip.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Inline labels on docket-q-90c587b84116eefc. Build only what's pictured; anything the pictures don't show stays as it is and goes in report.md's open list.
- xg4.24 (#440, unmerged) relabels statuses elsewhere and moved 'Ready -> Mergeable' in the PR bar to docket-xg4.37; use exactly the words in your approved pictures and say in report.md where they overlap xg4.37.
- xg4.35 (building) changes the per-repo pull request card's spacing (Fitted); don't change card internals, only how cards are queued and grouped here.
- For the PR, capture before/after pairs per approved change: before on the integration tip you last merged, after on your head, into builds/docket-xg4.25/evidence/compare/<change>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.25 docket-q-90c587b84116eefc 178be55db877d08f8677ab4dbc0d6d7dddf381c202295c232f8c8bcccce8ffc5 Inline labels


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.25 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.25 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.25 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/prqueue. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
